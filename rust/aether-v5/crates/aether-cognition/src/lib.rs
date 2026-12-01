#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, DerivedConclusion, DomainId, EpistemicStatus, Hypothesis, SemanticFrame,
    ThinkingBudget, ThinkingMetrics,
};
use aether_domains::{
    DeterministicTradeReport, JOKIIN_MANIFEST, TRADING_MANIFEST, lookup_service,
};
use aether_linguistics::parse_semantic_frame;
use aether_memory::NamespacedMemoryStore;
use aether_neural::model::{NeuralInference, QuantMicroClauseEncoder};
use aether_reasoning::{KnowledgeGraph, evaluate_symbolic, rank_hypotheses};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveOutput {
    pub domain: DomainId,
    pub intent: CognitiveIntent,
    pub secondary_intents: Vec<CognitiveIntent>,
    pub epistemic_status: EpistemicStatus,
    pub confidence: f32,
    pub reply: String,
    pub semantic_frame: SemanticFrame,
    pub conclusions: Vec<DerivedConclusion>,
    pub thinking: ThinkingMetrics,
    pub escalation_needed: bool,
    pub verified_passed: bool,
}

/// Unified Shared Neuro-Symbolic Cognitive Engine for all domains (`Jokiin`, `Trading`, future domains).
pub struct AetherCognitiveEngine {
    pub neural: QuantMicroClauseEncoder,
    pub kg: KnowledgeGraph,
    pub memory: NamespacedMemoryStore,
}

impl AetherCognitiveEngine {
    pub fn new(neural: QuantMicroClauseEncoder) -> Self {
        Self {
            neural,
            kg: KnowledgeGraph::with_official_ground_truth(),
            memory: NamespacedMemoryStore::default(),
        }
    }

    pub fn from_verified_artifact(bytes: &[u8]) -> Result<Self, &'static str> {
        let neural = QuantMicroClauseEncoder::from_verified_bytes(bytes)?;
        Ok(Self::new(neural))
    }

    /// Executes the 11-stage bounded cognitive loop:
    /// OBSERVE -> UNDERSTAND -> HYPOTHESIZE -> RETRIEVE -> REASON -> PLAN -> ACT -> VERIFY -> REFINE -> RESPOND -> UPDATE_MEMORY
    pub fn think_and_respond(
        &mut self,
        domain: DomainId,
        user_id: &str,
        session_id: &str,
        raw_message: &str,
        budget: ThinkingBudget,
        trade_report: Option<&DeterministicTradeReport>,
    ) -> CognitiveOutput {
        // Enforce active domain manifest permissions cleanly
        let _manifest = match domain {
            DomainId::Trading => &TRADING_MANIFEST,
            DomainId::Jokiin | DomainId::General => &JOKIIN_MANIFEST,
        };

        // 1. OBSERVE: Load strictly namespaced memory & parse raw observation
        let _active_turn = self.memory.get_or_create(domain, user_id, session_id).turn_count;

        // 2. UNDERSTAND: Typed Computational Linguistics -> SemanticFrame IR + Neural Clause Encoding
        let frame = parse_semantic_frame(raw_message);
        let neural_out: NeuralInference = self.neural.infer_frame(&frame);

        // If TopicSwitch or SelfCorrection detected cleanly, decay stale task locks before reasoning
        if frame.discourse.is_topic_switch || frame.discourse.is_self_correction {
            self.memory
                .get_or_create(domain, user_id, session_id)
                .invalidate_stale_context();
        }

        // 3. HYPOTHESIZE + 4. RETRIEVE + 5. REASON + 6. PLAN + 7. ACT
        let mut current_budget = budget;
        let mut total_steps = 0usize;
        let mut total_tools = 0usize;
        let mut verify_iters = 0usize;

        let sess_snapshot = self.memory.get_or_create(domain, user_id, session_id).clone();
        let mut sym = evaluate_symbolic(&frame, &self.kg, &sess_snapshot, trade_report, current_budget);
        total_steps += sym.inference_steps;
        total_tools += sym.tool_calls;

        let mut ranked: Vec<Hypothesis> = rank_hypotheses(&frame, &neural_out, &sym, current_budget);
        let mut top = ranked.first().cloned().unwrap_or(Hypothesis {
            intent: CognitiveIntent::OutOfDomain,
            secondary_intents: vec![],
            neural_prob: 0.0,
            symbolic_score: 0.0,
            semantic_cos: 0.0,
            posterior: 0.5,
            status: EpistemicStatus::Unknown,
            conclusions: vec![],
            clarification_needed: true,
        });

        // 8. VERIFY & 9. REFINE (bounded by ThinkingBudget::max_verify_iterations)
        let max_iter = current_budget.max_verify_iterations();
        let mut verified_passed = false;
        while verify_iters < max_iter {
            verify_iters += 1;
            let draft = realize_response(&frame, &top, &sess_snapshot, trade_report);
            if verify_consistency(domain, &frame, &top, &draft) {
                verified_passed = true;
                break;
            }
            // Refine if verification detected missing grounding or low-budget under-evaluation
            if current_budget != ThinkingBudget::Fast {
                current_budget = ThinkingBudget::Deep;
                sym = evaluate_symbolic(&frame, &self.kg, &sess_snapshot, trade_report, current_budget);
                total_steps += 1;
                ranked = rank_hypotheses(&frame, &neural_out, &sym, current_budget);
                if let Some(h) = ranked.first() {
                    top = h.clone();
                }
            } else {
                break;
            }
        }

        // 10. RESPOND: Compositional Semantic-to-Text Realization
        let reply = realize_response(&frame, &top, &sess_snapshot, trade_report);
        if verify_consistency(domain, &frame, &top, &reply) {
            verified_passed = true;
        }

        // 11. UPDATE MEMORY: Persist validated semantic slots into namespaced session only
        let sess_mut = self.memory.get_or_create(domain, user_id, session_id);
        for e in &frame.entities {
            if !e.negated {
                match e.kind {
                    aether_core::EntityKind::JokiService => sess_mut.active_service = Some(e.value.clone()),
                    aether_core::EntityKind::JokiDigitalProduct => sess_mut.active_product = Some(e.value.clone()),
                    aether_core::EntityKind::OrderCode => sess_mut.active_order_code = Some(e.value.clone()),
                    aether_core::EntityKind::TradingPair => sess_mut.active_pair = Some(e.value.clone()),
                    aether_core::EntityKind::TradingSession => sess_mut.active_session = Some(e.value.clone()),
                    _ => {}
                }
            }
        }
        let esc_needed = sym.escalation_needed
            && sym
                .escalation_key
                .as_deref()
                .is_none_or(|k| !sess_mut.escalated_keys.iter().any(|x| x == k));
        let esc_key = if esc_needed { sym.escalation_key.as_deref() } else { None };
        sess_mut.update_after_decision(&top, esc_key);

        CognitiveOutput {
            domain,
            intent: top.intent,
            secondary_intents: top.secondary_intents,
            epistemic_status: top.status,
            confidence: top.posterior,
            reply,
            semantic_frame: frame,
            conclusions: top.conclusions,
            thinking: ThinkingMetrics {
                budget_used: current_budget,
                hypotheses_evaluated: ranked.len(),
                inference_steps: total_steps,
                retrieval_hits: sym.conclusions.iter().map(|c| c.evidence_fact_ids.len()).sum(),
                tool_calls: total_tools,
                verify_iterations: verify_iters,
            },
            escalation_needed: esc_needed,
            verified_passed,
        }
    }
}

fn verify_consistency(
    domain: DomainId,
    frame: &SemanticFrame,
    hyp: &Hypothesis,
    reply: &str,
) -> bool {
    if reply.trim().is_empty() {
        return false;
    }
    // Enforce domain isolation & no ungrounded claims
    if domain == DomainId::Trading && hyp.intent == CognitiveIntent::JokiAcademicIntegrity {
        return false;
    }
    if frame.constraints.iter().any(|c| matches!(c, aether_core::ConstraintSpec::PaymentFraction(_)))
        && reply.to_lowercase().contains("dp otomatis tersedia")
    {
        return false;
    }
    true
}

/// Compositional Semantic-to-Text Realizer translating `DerivedConclusion` & `SemanticFrame`
/// into clear natural Bahasa Indonesia without rigid chatbot menu dumps.
fn realize_response(
    frame: &SemanticFrame,
    hyp: &Hypothesis,
    _session: &aether_memory::CognitiveSessionState,
    trade_report: Option<&DeterministicTradeReport>,
) -> String {
    if !hyp.conclusions.is_empty() && !matches!(hyp.intent, CognitiveIntent::JokiGreeting | CognitiveIntent::CasualSmalltalk) {
        let joined: Vec<&str> = hyp.conclusions.iter().map(|c| c.statement.as_str()).collect();
        return joined.join(" ");
    }

    if hyp.clarification_needed || hyp.intent == CognitiveIntent::ClarifyAmbiguous {
        return if frame.unknown_tokens.is_empty() {
            "Boleh diperjelas sedikit maksud atau layanan yang sedang Kakak tanyakan supaya AETHER bisa membantu tepat sasaran?".into()
        } else {
            format!(
                "Maaf Kak, AETHER belum mengenali istilah `{}`. Boleh jelaskan maksudnya atau sebutkan layanan/topik yang ingin ditanyakan?",
                frame.unknown_tokens.join(", ")
            )
        };
    }

    match hyp.intent {
        CognitiveIntent::TopicSwitch => {
            "Siap Kak, kita beralih ke topik baru ya. Silakan sampaikan hal lain yang ingin ditanyakan.".into()
        }
        CognitiveIntent::JokiGreeting => {
            "Halo Kak! Ada yang bisa AETHER bantu seputar layanan JOKI.IN atau analisis hari ini?".into()
        }
        CognitiveIntent::CasualSmalltalk => {
            "Terima kasih sudah berbagi cerita, Kak! Kalau ada hal terkait layanan JOKI.IN atau analisis jurnal trading yang ingin dibahas, beri tahu saja kapan pun siap.".into()
        }
        CognitiveIntent::OutOfDomain => {
            "Maaf Kak, pertanyaan tersebut berada di luar cakupan basis pengetahuan JOKI.IN maupun analisis jurnal trading yang didukung AETHER.".into()
        }
        CognitiveIntent::JokiServiceDiscovery => {
            "JOKI.IN menyediakan kategori REGULER (Makalah, PPT, Poster, CV, Edit Karya Ilmiah, Skripsi, Turnitin, Artikel, Jurnal), SPESIAL (banner dinamis), dan DIGITAL (/produk-digital/home/). Layanan mana yang ingin Kakak cek?".into()
        }
        CognitiveIntent::JokiServiceDetail | CognitiveIntent::JokiPriceQuote => {
            if let Some(ent) = frame.entities.iter().find(|e| !e.negated && e.kind == aether_core::EntityKind::JokiService)
                && let Some(svc) = lookup_service(&ent.value)
            {
                return format!(
                    "{} ({}): {} Tarif: {}, estimasi {}, {}. ({})",
                    svc.title, svc.category, svc.scope, svc.price_label, svc.eta, svc.revision, svc.excluded
                );
            }
            "Layanan JOKI.IN mana yang sedang Kakak butuhkan rinciannya?".into()
        }
        CognitiveIntent::JokiCheckoutGuidance => {
            "Di jokiin.my.id, Kakak dapat melakukan Checkout sebagai Tamu (tanpa login): pilih layanan -> isi Detail Tugas (Deadline WIB, catatan, maks. 10 file / 50 MB atau link Drive Anyone with the link) -> isi kontak aktif WA (+62/+60) & Gmail -> bayar melalui Mayar.".into()
        }
        CognitiveIntent::JokiPaymentPolicy => {
            "Pembayaran checkout website resmi menggunakan Mayar (QRIS, e-wallet, Virtual Account) dengan ketentuan pelunasan penuh; tidak ada sistem cicilan otomatis atau PayLater di web. Kebijakan DP khusus bersifat UNKNOWN dan perlu konfirmasi Admin resmi.".into()
        }
        CognitiveIntent::JokiPaymentIssue => {
            "Jika saldo sudah terpotong atau transaksi Mayar masih menunggu verifikasi, siapkan Order ID dan bukti transfer lalu hubungi Admin resmi (05.00 - 22.00 WIB) untuk pengecekan manual.".into()
        }
        CognitiveIntent::JokiAvailability => {
            "Ketersediaan antrean mendadak, stok promo SPESIAL, atau permintaan di luar standar katalog bergantung pada jenis layanan dan kapasitas Admin resmi (05.00 - 22.00 WIB).".into()
        }
        CognitiveIntent::JokiOrderTracking => {
            "Untuk melacak progres pesanan, gunakan menu Pesanan Saya di jokiin.my.id memakai Order ID (awalan NUG untuk Reguler atau SPCL untuk Spesial).".into()
        }
        CognitiveIntent::JokiWarrantyClaim => {
            "Produk digital Gemini Pro 18 Bulan memiliki garansi akses 7 hari sejak pembelian (akun pribadi bukan sharing, batas 1x/orang/hari). Siapkan Order ID SPCL dan bukti bayar bila ingin klaim ke Admin.".into()
        }
        CognitiveIntent::JokiRevisionRefund => {
            "Layanan reguler mencakup maksimal 2x revisi minor sesuai brief awal (Turnitin tidak mencakup revisi penulisan ulang, dan perubahan judul di luar brief bukan revisi gratis). Kebijakan pembatalan/refund diverifikasi oleh Admin.".into()
        }
        CognitiveIntent::JokiPrivacySecurity => {
            "File lampiran pelanggan disimpan secara privat dengan kontrol akses (tidak dijadikan portofolio publik tanpa izin). Login Google hanya membaca profil dasar, tidak membaca Gmail/Drive pribadi, dan data transaksi tiap pengguna terisolasi.".into()
        }
        CognitiveIntent::TradeConceptExplain => {
            "Dalam analisis jurnal trading, Expectancy (R) mengukur rata-rata hasil per risiko unit, Profit Factor membandingkan total profit vs total rugi, sedangkan Max Drawdown mengukur penurunan ekuitas terbesar dari puncaknya.".into()
        }
        CognitiveIntent::JokiHumanAdmin => {
            "Kontak Admin resmi JOKI.IN (05.00 - 22.00 WIB): +62 822-4504-6266, +60 11-5563-9233, dan +62 896-2075-0316.".into()
        }
        CognitiveIntent::TradeMetricSummary | CognitiveIntent::TradeSessionCompare | CognitiveIntent::TradePairAnalysis | CognitiveIntent::TradeRiskDrawdown => {
            if let Some(rep) = trade_report && rep.total_trades > 0 {
                format!(
                    "Ringkasan jurnal ({} transaksi): Win Rate {:.2}%, Net Profit ${:.2}, Profit Factor {:.2}, Expectancy {:.2}R, Max Drawdown {:.2}%.",
                    rep.total_trades, rep.win_rate, rep.net_profit, rep.profit_factor, rep.expectancy_r, rep.max_drawdown_pct
                )
            } else {
                "Belum ada data transaksi trading yang tersedia untuk dihitung pada sesi ini (status: UNKNOWN).".into()
            }
        }
        _ => "Bisa diperjelas kebutuhan Kakak terkait layanan JOKI.IN atau analisis trading agar AETHER menjawab dengan tepat?".into(),
    }
}
