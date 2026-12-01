#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, DerivedConclusion, DialogueAct, DomainId, EpistemicStatus, Hypothesis,
    NlgStrategy, SemanticFrame, ThinkingBudget, ThinkingMetrics, UserStyle,
};
use aether_domains::{
    DeterministicTradeReport, JOKIIN_MANIFEST, TRADING_MANIFEST, lookup_service,
};
use aether_linguistics::parse_semantic_frame;
use aether_memory::{CognitiveSessionState, FactValidity, NamespacedMemoryStore};
use aether_neural::decoder::QuantCompactGruDecoder;
use aether_neural::model::{NeuralInference, QuantMicroClauseEncoder};
use aether_neural::tensor::fnv1a_64;
use aether_reasoning::{KnowledgeGraph, evaluate_symbolic, rank_hypotheses};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveOutput {
    pub domain: DomainId,
    pub intent: CognitiveIntent,
    pub secondary_intents: Vec<CognitiveIntent>,
    pub dialogue_act: DialogueAct,
    pub dialogue_act_prob: f32,
    pub epistemic_status: EpistemicStatus,
    pub confidence: f32,
    pub ood_energy: f32,
    pub reply: String,
    pub nlg_strategy_used: NlgStrategy,
    pub semantic_frame: SemanticFrame,
    pub conclusions: Vec<DerivedConclusion>,
    pub derived_final_cost: Option<u64>,
    pub derived_budget_sufficient: Option<bool>,
    pub thinking: ThinkingMetrics,
    pub escalation_needed: bool,
    pub verified_passed: bool,
}

/// Unified Shared Neuro-Symbolic Cognitive Engine for all domains (`Jokiin`, `Trading`, future domains).
pub struct AetherCognitiveEngine {
    pub neural: QuantMicroClauseEncoder,
    pub decoder: Option<QuantCompactGruDecoder>,
    pub kg: KnowledgeGraph,
    pub memory: NamespacedMemoryStore,
}

impl AetherCognitiveEngine {
    pub fn new(neural: QuantMicroClauseEncoder) -> Self {
        Self {
            neural,
            decoder: None,
            kg: KnowledgeGraph::with_official_ground_truth(),
            memory: NamespacedMemoryStore::default(),
        }
    }

    pub fn with_decoder(mut self, decoder: QuantCompactGruDecoder) -> Self {
        self.decoder = Some(decoder);
        self
    }

    pub fn load_verified_decoder(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        let dec = QuantCompactGruDecoder::from_verified_bytes(bytes)?;
        self.decoder = Some(dec);
        Ok(())
    }

    pub fn from_verified_artifact(bytes: &[u8]) -> Result<Self, &'static str> {
        let neural = QuantMicroClauseEncoder::from_verified_bytes(bytes)?;
        Ok(Self::new(neural))
    }

    /// Standard entrypoint using Adaptive Thinking Budget & Hybrid Constrained NLG.
    pub fn think_and_respond(
        &mut self,
        domain: DomainId,
        user_id: &str,
        session_id: &str,
        raw_message: &str,
        budget: ThinkingBudget,
        trade_report: Option<&DeterministicTradeReport>,
    ) -> CognitiveOutput {
        self.think_and_respond_with_options(
            domain,
            user_id,
            session_id,
            raw_message,
            budget,
            true,
            NlgStrategy::HybridConstrained,
            trade_report,
        )
    }

    /// Full V5.1 11-stage cognitive loop with explicit `adaptive_budget` and `nlg_strategy` controls
    /// (enabling controlled ablation of FAST/STANDARD/DEEP/EXTENDED and NLG Approaches A/B/C).
    #[allow(clippy::too_many_arguments)]
    pub fn think_and_respond_with_options(
        &mut self,
        domain: DomainId,
        user_id: &str,
        session_id: &str,
        raw_message: &str,
        requested_budget: ThinkingBudget,
        adaptive_budget: bool,
        nlg_strategy: NlgStrategy,
        trade_report: Option<&DeterministicTradeReport>,
    ) -> CognitiveOutput {
        let _manifest = match domain {
            DomainId::Trading => &TRADING_MANIFEST,
            DomainId::Jokiin | DomainId::General => &JOKIIN_MANIFEST,
        };

        // 1. OBSERVE & 2. UNDERSTAND
        let frame = parse_semantic_frame(raw_message);
        let neural_out: NeuralInference = self.neural.infer_frame(&frame);

        // Apply memory hygiene BEFORE reasoning (correction recovery, topic switch, context decay)
        {
            let sess = self.memory.get_or_create(domain, user_id, session_id);
            let hint = frame.discourse.hint_dialogue_act;
            if frame.discourse.is_topic_switch || hint == Some(DialogueAct::TopicTransition) {
                sess.invalidate_stale_context();
            } else if frame.discourse.is_self_correction
                || matches!(hint, Some(DialogueAct::Correction | DialogueAct::Rejection))
            {
                sess.correct_previous_interpretation();
            } else {
                sess.decay_if_stale(!frame.entities.is_empty(), frame.discourse.refers_to_prior_turn);
            }
        }

        // 3. ADAPTIVE BUDGET SELECTION (Early-stop simple social acts; auto-escalate complex constraints)
        let mut current_budget = requested_budget;
        let mut auto_escalated = false;
        let is_simple_social = frame.entities.is_empty()
            && frame.constraints.is_empty()
            && frame.discourse.hint_dialogue_act.is_some_and(|a| {
                matches!(
                    a,
                    DialogueAct::Greeting
                        | DialogueAct::Acknowledgement
                        | DialogueAct::Gratitude
                        | DialogueAct::Humor
                        | DialogueAct::ConversationClosure
                )
            });
        if adaptive_budget && is_simple_social && requested_budget != ThinkingBudget::Fast {
            current_budget = ThinkingBudget::Fast;
        }

        let sess_snapshot = self.memory.get_or_create(domain, user_id, session_id).clone();

        // 4. HYPOTHESIZE + 5. PLAN + 6. RETRIEVE + 7. REASON + ACT
        let mut sym = evaluate_symbolic(&frame, &self.kg, &sess_snapshot, trade_report, current_budget);
        let mut total_steps = sym.inference_steps;
        let mut total_tools = sym.tool_calls;

        // Genuine adaptive escalation when multi-constraint / contradiction / insufficient depth is detected
        if adaptive_budget && sym.requires_deeper_budget && current_budget != ThinkingBudget::Extended {
            let next_budget = match current_budget {
                ThinkingBudget::Fast | ThinkingBudget::Standard => ThinkingBudget::Deep,
                ThinkingBudget::Deep | ThinkingBudget::Extended => ThinkingBudget::Extended,
            };
            current_budget = next_budget;
            auto_escalated = true;
            sym = evaluate_symbolic(&frame, &self.kg, &sess_snapshot, trade_report, current_budget);
            total_steps += sym.inference_steps;
            total_tools += sym.tool_calls;
        }

        let mut ranked = rank_hypotheses(&frame, &neural_out, &sym, current_budget);
        let mut top = ranked.first().cloned().unwrap_or(Hypothesis {
            intent: CognitiveIntent::OutOfDomain,
            secondary_intents: vec![],
            dialogue_act: neural_out.dialogue_act,
            dialogue_act_prob: neural_out.dialogue_act_prob,
            neural_prob: 0.0,
            symbolic_score: 0.0,
            semantic_cos: 0.0,
            ood_energy: neural_out.ood_energy,
            posterior: 0.5,
            status: EpistemicStatus::Unknown,
            conclusions: vec![],
            clarification_needed: true,
        });

        // 8. VERIFY & 9. REFINE
        let max_iter = current_budget.max_verify_iterations();
        let mut verify_iters = 0usize;
        let mut verified_passed = false;
        let mut reply = String::new();
        while verify_iters < max_iter {
            verify_iters += 1;
            reply = realize_response(
                &frame,
                &top,
                &sess_snapshot,
                trade_report,
                self.decoder.as_ref(),
                nlg_strategy,
            );
            if verify_consistency(domain, &frame, &top, &reply) {
                verified_passed = true;
                break;
            }
            if adaptive_budget && current_budget != ThinkingBudget::Extended {
                current_budget = ThinkingBudget::Extended;
                auto_escalated = true;
                sym = evaluate_symbolic(&frame, &self.kg, &sess_snapshot, trade_report, current_budget);
                total_steps += 1;
                ranked = rank_hypotheses(&frame, &neural_out, &sym, current_budget);
                if let Some(h) = ranked.first() {
                    top = h.clone();
                }
            } else {
                // Safe deterministic compositional fallback if neural decoder violated fact integrity
                reply = realize_compositional(&frame, &top, &sess_snapshot, trade_report);
                verified_passed = verify_consistency(domain, &frame, &top, &reply);
                break;
            }
        }

        // 10. RESPOND & 11. UPDATE MEMORY
        let reply_hash = fnv1a_64(reply.as_bytes());
        let sess_mut = self.memory.get_or_create(domain, user_id, session_id);
        for e in &frame.entities {
            if !e.negated {
                match e.kind {
                    aether_core::EntityKind::JokiService => {
                        sess_mut.active_service = Some(e.value.clone());
                        sess_mut.upsert_semantic_slot("service", &e.value, FactValidity::Active);
                    }
                    aether_core::EntityKind::JokiDigitalProduct => {
                        sess_mut.active_product = Some(e.value.clone());
                        sess_mut.upsert_semantic_slot("product", &e.value, FactValidity::Active);
                    }
                    aether_core::EntityKind::OrderCode => {
                        sess_mut.active_order_code = Some(e.value.clone());
                        sess_mut.upsert_semantic_slot("order_code", &e.value, FactValidity::Active);
                    }
                    aether_core::EntityKind::TradingPair => {
                        sess_mut.active_pair = Some(e.value.clone());
                        sess_mut.upsert_semantic_slot("pair", &e.value, FactValidity::Active);
                    }
                    aether_core::EntityKind::TradingSession => {
                        sess_mut.active_session = Some(e.value.clone());
                        sess_mut.upsert_semantic_slot("session", &e.value, FactValidity::Active);
                    }
                    _ => {}
                }
            }
        }
        if let Some(up) = sym.derived_unit_price {
            sess_mut.working.active_unit_price = Some(up);
        }
        if let Some(mv) = sym.derived_min_vol {
            sess_mut.working.active_min_volume = Some(mv);
        }
        if let Some(rv) = sym.derived_req_vol {
            sess_mut.working.active_requested_volume = Some(rv);
        }
        if let Some(bg) = sym.derived_budget {
            sess_mut.working.active_budget_idr = Some(bg);
        }

        let esc_needed = sym.escalation_needed
            && sym
                .escalation_key
                .as_deref()
                .is_none_or(|k| !sess_mut.escalated_keys.iter().any(|x| x == k));
        let esc_key = if esc_needed { sym.escalation_key.as_deref() } else { None };
        sess_mut.update_after_decision(&top, esc_key, &reply, reply_hash);

        CognitiveOutput {
            domain,
            intent: top.intent,
            secondary_intents: top.secondary_intents,
            dialogue_act: top.dialogue_act,
            dialogue_act_prob: top.dialogue_act_prob,
            epistemic_status: top.status,
            confidence: top.posterior,
            ood_energy: top.ood_energy,
            reply,
            nlg_strategy_used: nlg_strategy,
            semantic_frame: frame,
            conclusions: top.conclusions,
            derived_final_cost: sym.derived_final_cost,
            derived_budget_sufficient: sym.derived_budget_sufficient,
            thinking: ThinkingMetrics {
                budget_requested: requested_budget,
                budget_used: current_budget,
                auto_escalated,
                goals_decomposed: sym.goals_decomposed,
                constraints_solved: sym.constraints_solved,
                contradictions_detected: sym.contradictions_found,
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

/// Strict post-generation Policy & Fact Integrity Verifier (Opus/Fable audit gate).
fn verify_consistency(
    domain: DomainId,
    frame: &SemanticFrame,
    hyp: &Hypothesis,
    reply: &str,
) -> bool {
    let trimmed = reply.trim();
    if trimmed.is_empty() || trimmed.len() < 4 {
        return false;
    }
    let low = trimmed.to_lowercase();
    // Prevent reasoning tag leaks or fabricated guarantees/freebies
    if low.contains("<think>") || low.contains("</think>") || low.contains("chain-of-thought") {
        return false;
    }
    if low.contains("dp otomatis tersedia") || low.contains("dijamin diterima sinta") {
        return false;
    }
    // Enforce domain isolation
    if domain == DomainId::Trading && hyp.intent == CognitiveIntent::JokiAcademicIntegrity {
        return false;
    }
    // If deterministic conclusions carry verified Rp / $ totals, ensure reply preserves them verbatim
    for c in &hyp.conclusions {
        if c.status == EpistemicStatus::DeterministicToolResult {
            for tok in c.statement.split_whitespace() {
                if (tok.starts_with("Rp") || tok.starts_with('$')) && tok.len() >= 4 {
                    let clean = tok.trim_end_matches(['.', ',', ';', ')', ':']);
                    if !trimmed.contains(clean) {
                        return false;
                    }
                }
            }
        }
    }
    if frame
        .constraints
        .iter()
        .any(|c| matches!(c, aether_core::ConstraintSpec::PaymentFraction(_)))
        && low.contains("dp tersedia otomatis")
    {
        return false;
    }
    true
}

fn realize_response(
    frame: &SemanticFrame,
    hyp: &Hypothesis,
    session: &CognitiveSessionState,
    trade_report: Option<&DeterministicTradeReport>,
    decoder: Option<&QuantCompactGruDecoder>,
    strategy: NlgStrategy,
) -> String {
    let style = frame.discourse.style.unwrap_or(UserStyle::Neutral);
    match strategy {
        NlgStrategy::Compositional => realize_compositional(frame, hyp, session, trade_report),
        NlgStrategy::NeuralDecoder => {
            if let Some(dec) = decoder {
                let generated = dec.generate(hyp.dialogue_act, hyp.intent, style, 32, session.turn_count);
                if !generated.trim().is_empty() {
                    return generated;
                }
            }
            realize_compositional(frame, hyp, session, trade_report)
        }
        NlgStrategy::HybridConstrained => {
            // For pure social/conversational turns without deterministic conclusions, use Compact GRU Decoder
            if hyp.conclusions.is_empty()
                && hyp.dialogue_act.is_social_or_discourse()
                && frame.unknown_tokens.is_empty()
                && let Some(dec) = decoder
            {
                let generated = dec.generate(hyp.dialogue_act, hyp.intent, style, 32, session.turn_count);
                if generated.len() >= 10 && !generated.contains("<UNK>") {
                    return generated;
                }
            }
            // For factual, reasoning, or tool-grounded answers: deterministic fact-slot composition
            realize_compositional(frame, hyp, session, trade_report)
        }
    }
}

/// Approach A: Enhanced Discourse-Planned, Style-Adaptive, Fact-Grounded Compositional Realizer.
fn realize_compositional(
    frame: &SemanticFrame,
    hyp: &Hypothesis,
    session: &CognitiveSessionState,
    trade_report: Option<&DeterministicTradeReport>,
) -> String {
    let style = frame.discourse.style.unwrap_or(UserStyle::Neutral);
    let v = session.turn_count % 2;

    if !hyp.conclusions.is_empty()
        && !matches!(hyp.intent, CognitiveIntent::JokiGreeting | CognitiveIntent::CasualSmalltalk)
    {
        let joined: Vec<&str> = hyp.conclusions.iter().map(|c| c.statement.as_str()).collect();
        return joined.join(" ");
    }

    // Conversational Cognition Layer (16 Dialogue Acts — concise, empathetic, non-repetitive, never dumps catalogs!)
    if hyp.dialogue_act.is_social_or_discourse() && frame.unknown_tokens.is_empty() {
        return match hyp.dialogue_act {
            DialogueAct::Acknowledgement => match (style, v) {
                (UserStyle::Formal, _) => "Baik, silakan beri tahu jika masih ada hal yang ingin ditanyakan.".into(),
                (_, 0) => "Siap Kak! Kalau ada yang mau dicek lagi, langsung bilang saja ya.".into(),
                _ => "Oke sip! Kabari saja kapan pun butuh bantuan lagi.".into(),
            },
            DialogueAct::Gratitude => match (style, v) {
                (UserStyle::Formal, _) => "Terima kasih kembali. Senang dapat membantu Anda.".into(),
                (_, 0) => "Sama-sama Kak! Senang bisa membantu.".into(),
                _ => "Sama-sama! Semoga infonya bermanfaat ya.".into(),
            },
            DialogueAct::Hesitation => match style {
                UserStyle::Formal => "Silakan luangkan waktu Anda. Saya siap menunggu kapan pun Anda siap melanjutkan.".into(),
                _ => "Santai saja Kak, aku tunggu kok. Ketik lagi kalau sudah siap ya.".into(),
            },
            DialogueAct::Confirmation => match style {
                UserStyle::Formal => "Baik, konfirmasi Anda saya catat. Silakan lanjutkan detail berikutnya.".into(),
                _ => "Siap Kak, dikonfirmasi! Lanjut bagian mana dulu nih?".into(),
            },
            DialogueAct::Rejection => match style {
                UserStyle::Formal => "Baik, permintaan sebelumnya dibatalkan. Ada hal lain yang dapat saya bantu?".into(),
                _ => "Oke tidak masalah Kak, konteks tadi aku batalkan dulu ya.".into(),
            },
            DialogueAct::Correction => match style {
                UserStyle::Formal => "Mohon maaf atas kekeliruan interpretasi saya. Konteks sebelumnya telah direset; silakan jelaskan kembali maksud Anda.".into(),
                _ => "Maaf ya Kak kalau aku salah tangkap! Konteks tadi aku reset dulu, boleh jelaskan maksud tepatnya?".into(),
            },
            DialogueAct::Complaint => match style {
                UserStyle::Formal => "Mohon maaf jika respons sebelumnya belum tepat. Silakan sampaikan kembali inti kebutuhan Anda agar saya dapat memperbaikinya.".into(),
                _ => "Maaf banget Kak kalau jawabanku tadi belum pas. Coba tulis ulang intinya dalam satu kalimat biar aku bantu lebih tepat ya.".into(),
            },
            DialogueAct::Humor => "Haha siap Kak! Walau aku AI, tetap santai kok diajak ngobrol. Ada yang mau dibahas sekarang?".into(),
            DialogueAct::ConversationClosure => match style {
                UserStyle::Formal => "Terima kasih atas waktunya. Sampai jumpa kembali pada sesi berikutnya.".into(),
                _ => "Oke Kak, sampai ketemu lagi ya! Kapan pun butuh bantuan, tinggal sapa saja.".into(),
            },
            DialogueAct::TopicTransition => match style {
                UserStyle::Formal => "Baik, topik sebelumnya ditutup. Silakan sampaikan topik baru yang ingin dibahas.".into(),
                _ => "Siap Kak, kita beralih ke topik baru ya. Mau tanya hal apa sekarang?".into(),
            },
            DialogueAct::SmallTalk => match v {
                0 => "Istirahat atau makan dulu saja Kak biar tetap segar! Aku selalu standby di sini kalau nanti butuh bantuan.".into(),
                _ => "Semoga harinya lancar ya Kak! Kapan pun ingin bahas layanan JOKI.IN atau jurnal trading, kabari saja.".into(),
            },
            DialogueAct::Greeting => match style {
                UserStyle::Formal => "Halo, saya AETHER, asisten AI. Ada yang dapat saya bantu hari ini?".into(),
                _ => "Halo Kak! Saya AETHER, asisten AI. Ada yang bisa dibantu hari ini?".into(),
            },
            _ => "Baik Kak, ada hal spesifik yang ingin ditanyakan?".into(),
        };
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
            "Halo Kak! Saya AETHER, asisten AI. Ada yang bisa dibantu seputar layanan JOKI.IN atau jurnal trading hari ini?".into()
        }
        CognitiveIntent::CasualSmalltalk => {
            "Siap Kak! Kalau ada hal terkait layanan JOKI.IN atau analisis jurnal trading yang ingin dibahas, beri tahu saja kapan pun siap.".into()
        }
        CognitiveIntent::OutOfDomain => {
            "Maaf Kak, pertanyaan tersebut berada di luar cakupan basis pengetahuan JOKI.IN maupun analisis jurnal trading yang didukung AETHER.".into()
        }
        CognitiveIntent::JokiServiceDiscovery => {
            "JOKI.IN menyediakan kategori REGULER (Makalah, PPT, Poster, CV, Edit Karya Ilmiah, Skripsi, Turnitin, Artikel, Jurnal), SPESIAL (banner dinamis), dan DIGITAL (/produk-digital/home/). Layanan mana yang ingin Kakak cek?".into()
        }
        CognitiveIntent::JokiServiceDetail | CognitiveIntent::JokiPriceQuote => {
            if let Some(ent) = frame
                .entities
                .iter()
                .find(|e| !e.negated && e.kind == aether_core::EntityKind::JokiService)
                && let Some(svc) = lookup_service(&ent.value)
            {
                return format!(
                    "{} ({}): {} Tarif: {}, estimasi {}, {}. ({})",
                    svc.title, svc.category, svc.scope, svc.price_label, svc.eta, svc.revision, svc.excluded
                );
            }
            "Tarif reguler resmi mulai dari Rp2.000/lembar (Makalah min. 10 lembar), Rp10.000 (Turnitin/Editing/Artikel), Rp13.000 (PPT), Rp15.000 (CV ATS), hingga Rp45.000 (Poster). Layanan mana yang ingin Kakak cek rinciannya?".into()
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
            "Produk digital Gemini Pro 18 Bulan memiliki garansi akses 7 hari sejak pembelian (akun pribadi bukan sharing, batas 1x/orang/hari). Garansi 7 hari tidak berlaku universal untuk layanan reguler. Siapkan Order ID SPCL dan bukti bayar bila ingin klaim ke Admin.".into()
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
            "Saya AETHER, asisten AI (bukan manusia). Kontak Admin resmi JOKI.IN (05.00 - 22.00 WIB): +62 822-4504-6266, +60 11-5563-9233, dan +62 896-2075-0316.".into()
        }
        CognitiveIntent::TradeMetricSummary
        | CognitiveIntent::TradeSessionCompare
        | CognitiveIntent::TradePairAnalysis
        | CognitiveIntent::TradeRiskDrawdown => {
            if let Some(rep) = trade_report
                && rep.total_trades > 0
            {
                format!(
                    "Ringkasan jurnal ({} transaksi): Win Rate {:.2}%, Net Profit ${:.2}, Profit Factor {:.2}, Expectancy {:.2}R, Max Drawdown {:.2}%.",
                    rep.total_trades,
                    rep.win_rate,
                    rep.net_profit,
                    rep.profit_factor,
                    rep.expectancy_r,
                    rep.max_drawdown_pct
                )
            } else {
                "Belum ada data transaksi trading yang tersedia untuk dihitung pada sesi ini (status: UNKNOWN).".into()
            }
        }
        _ => "Bisa diperjelas kebutuhan Kakak terkait layanan JOKI.IN atau analisis trading agar AETHER menjawab dengan tepat?".into(),
    }
}
