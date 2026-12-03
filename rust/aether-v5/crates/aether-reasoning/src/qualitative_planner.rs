#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, ConstraintSpec, DerivedConclusion, EmotionalTone, EntityKind, EpistemicStatus,
    ReferenceTarget, SemanticFrame, TemporalRef, ThinkingBudget,
};
use aether_domains::{ServiceRecord, lookup_service};
use aether_memory::CognitiveSessionState;

#[derive(Debug, Clone, Default)]
pub struct QualitativePlanResult {
    pub extra_intents: Vec<(CognitiveIntent, f32)>,
    pub conclusions: Vec<DerivedConclusion>,
    pub resolved_references: Vec<String>,
    pub steps_executed: usize,
    pub goals_decomposed: usize,
    pub contradictions_found: usize,
    pub requires_deeper_budget: bool,
}

fn fmt_idr(v: u64) -> String {
    let s = v.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    let len = s.len();
    for (idx, ch) in s.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    format!("Rp{out}")
}

fn effective_base_price(svc: &ServiceRecord) -> u64 {
    if svc.id == "makalah" {
        20_000 // verified catalog rule: Rp2.000/lembar * min 10 lembar
    } else {
        svc.price_num
    }
}

/// Thinking Engine V3: Qualitative Multi-Intent Composition, Contextual Reference Resolution,
/// Budget-Deadline Tradeoff Planning, and Price-Sensitivity Reasoning.
pub fn plan_qualitative_reasoning(
    frame: &SemanticFrame,
    session: &CognitiveSessionState,
    budget: ThinkingBudget,
    has_custom_numeric_solution: bool,
) -> QualitativePlanResult {
    let mut res = QualitativePlanResult::default();
    let max_depth = budget.max_inference_depth();

    // 1. Collect explicitly named affirmative services OR resolve references from contextual memory
    let mut active_svcs: Vec<String> = frame
        .entities
        .iter()
        .filter(|e| !e.negated && e.kind == EntityKind::JokiService)
        .map(|e| e.value.clone())
        .collect();

    let current_budget_idr = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::BudgetIdr(b) => Some(*b),
        _ => None,
    });
    let budget_idr = current_budget_idr.or(session.working.active_budget_idr);

    if active_svcs.is_empty()
        && let Some(ref_target) = frame.discourse.reference_target.or(
            if frame.discourse.refers_to_prior_turn {
                Some(ReferenceTarget::LastEntity)
            } else {
                None
            },
        )
    {
        let resolved = session.resolve_service_references(ref_target);
        if !resolved.is_empty() {
            res.steps_executed += 1;
            res.resolved_references = resolved.clone();
            active_svcs = resolved;
        }
    } else if active_svcs.is_empty()
        && current_budget_idr.is_some()
        && session.mentioned_services.len() >= 2
    {
        res.steps_executed += 1;
        res.resolved_references = session.mentioned_services.clone();
        active_svcs = session.mentioned_services.clone();
    }

    let svc_records: Vec<&'static ServiceRecord> = active_svcs
        .iter()
        .filter_map(|id| lookup_service(id))
        .collect();

    let norm = &frame.normalized_text;
    let aff = &frame.affirmative_text;
    let has_price_ask = aff.contains("harga")
        || aff.contains("tarif")
        || aff.contains("biaya")
        || aff.contains("total")
        || aff.contains("ongkos")
        || (aff.contains("berapa") && !aff.contains("berapa lama") && !aff.contains("berapa kali"));
    let has_eta_ask = aff.contains("berapa lama")
        || aff.contains("estimasi")
        || aff.contains("durasi")
        || matches!(
            frame.temporal,
            Some(TemporalRef::Tomorrow | TemporalRef::TomorrowMorning | TemporalRef::Today | TemporalRef::NightHours)
        )
        || frame.discourse.emotional_tone == Some(EmotionalTone::Urgent);
    let has_rev_ask = aff.contains("revisi") || aff.contains("perbaikan") || aff.contains("refund") || aff.contains("batal");
    let has_checkout_ask = frame.constraints.iter().any(|c| matches!(c, ConstraintSpec::RequireWithoutLogin))
        || aff.contains("checkout")
        || aff.contains("cara pesan")
        || aff.contains("50 mb");
    let has_privacy_ask = aff.contains("privasi") || aff.contains("portofolio") || aff.contains("disebar") || aff.contains("aman");
    let has_warranty_ask = aff.contains("garansi") || aff.contains("7 hari");

    // 2. Price Sensitivity / Negotiation without fabricating discounts ("mahal juga ya", "bisa kurang?")
    if frame.discourse.emotional_tone == Some(EmotionalTone::PriceSensitive)
        && !has_custom_numeric_solution
        && svc_records.len() < 2
    {
        res.steps_executed += 1;
        res.goals_decomposed += 1;
        res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.92));
        let context_note = if let Some(svc) = svc_records.first() {
            format!("Tarif resmi {} adalah {}. ", svc.title, svc.price_label)
        } else {
            String::new()
        };
        res.conclusions.push(DerivedConclusion {
            statement: format!(
                "Bisa dipahami soal pertimbangan biaya. {context_note}Tarif di katalog bersifat standar dan tidak ada diskon tak resmi di luar kode promo aktif saat checkout Mayar; opsi paling hemat dimulai dari Rp8.000/lembar (Jasa Artikel), Rp10.000 (Cek Turnitin dan Pembuatan CV), atau Rp13.000 (Desain PPT)."
            ),
            status: EpistemicStatus::VerifiedFact,
            rule_ids: vec!["V3_PRICE_SENSITIVE_HONEST".into()],
            evidence_fact_ids: vec!["kg-cat-makalah".into(), "f-checkout-full".into()],
            confidence: 0.94,
        });
        return res;
    }

    // 3. Multi-Service + Budget + Urgent-Deadline Qualitative Tradeoff Planner (Thinking V3)
    if svc_records.len() >= 2 && !has_custom_numeric_solution {
        let total_base: u64 = svc_records.iter().map(|s| effective_base_price(s)).sum();
        let breakdown: Vec<String> = svc_records
            .iter()
            .map(|s| format!("{} ({})", s.title, fmt_idr(effective_base_price(s))))
            .collect();

        // Depth 1 (FAST): Only partial single-service view -> triggers adaptive escalation
        if max_depth <= 1 && (budget_idr.is_some() || has_eta_ask || has_rev_ask) {
            res.steps_executed += 1;
            res.requires_deeper_budget = true;
            res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.92));
            let first = svc_records[0];
            res.conclusions.push(DerivedConclusion {
                statement: format!("Tarif dasar {}: {}.", first.title, first.price_label),
                status: EpistemicStatus::UncertainHypothesis,
                rule_ids: vec!["V3_SHALLOW_MULTI_SVC".into()],
                evidence_fact_ids: vec![format!("kg-cat-{}", first.id)],
                confidence: 0.68,
            });
            return res;
        }

        // Depth >= 2: Full multi-service sum & multi-intent composition
        res.steps_executed += 2;
        res.goals_decomposed += 1;
        res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.95));
        let mut parts = vec![format!(
            "Estimasi total dasar untuk {}: {} ({}).",
            svc_records.iter().map(|s| s.title).collect::<Vec<_>>().join(" + "),
            fmt_idr(total_base),
            breakdown.join(" + ")
        )];
        let mut rules = vec!["V3_MULTI_SERVICE_SUM".into()];
        let mut evs: Vec<String> = svc_records.iter().map(|s| format!("kg-cat-{}", s.id)).collect();

        // Qualitative Budget Tradeoff & Feasible Subset Prioritization (Depth >= 4)
        if let Some(b) = budget_idr {
            if max_depth == 2 && b < total_base {
                res.requires_deeper_budget = true;
            }
            if b < total_base {
                res.contradictions_found += 1;
                let gap = total_base - b;
                if max_depth >= 4 {
                    res.steps_executed += 2;
                    rules.push("V3_QUALITATIVE_BUDGET_TRADEOFF".into());
                    // Compute feasible subset combinations within budget B (sorted cheapest-first)
                    let mut sorted = svc_records.clone();
                    sorted.sort_by_key(|s| effective_base_price(s));
                    let mut subset = Vec::new();
                    let mut sub_cost = 0u64;
                    for s in &sorted {
                        let c = effective_base_price(s);
                        if sub_cost + c <= b {
                            sub_cost += c;
                            subset.push(format!("{} ({})", s.title, fmt_idr(c)));
                        }
                    }
                    if subset.is_empty() {
                        parts.push(format!(
                            "Budget {} masih kurang {} dari total {} dan belum cukup untuk kombinasi layanan yang diminta.",
                            fmt_idr(b),
                            fmt_idr(gap),
                            fmt_idr(total_base)
                        ));
                    } else {
                        parts.push(format!(
                            "Karena budget {} masih kurang {} dari total gabungan, opsi prioritas yang masuk budget adalah: {} (total {}, sisa {}).",
                            fmt_idr(b),
                            fmt_idr(gap),
                            subset.join(" + "),
                            fmt_idr(sub_cost),
                            fmt_idr(b - sub_cost)
                        ));
                    }
                } else {
                    parts.push(format!(
                        "Budget {} masih kurang {} dari total gabungan {}.",
                        fmt_idr(b),
                        fmt_idr(gap),
                        fmt_idr(total_base)
                    ));
                }
            } else {
                parts.push(format!(
                    "Budget {} mencukupi total gabungan {} (sisa {}).",
                    fmt_idr(b),
                    fmt_idr(total_base),
                    fmt_idr(b - total_base)
                ));
            }
        }

        if has_eta_ask {
            res.steps_executed += 1;
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiAvailability, 0.90));
            rules.push("V3_MULTI_INTENT_DEADLINE".into());
            let etas: Vec<String> = svc_records.iter().map(|s| format!("{}: {}", s.title, s.eta)).collect();
            parts.push(format!(
                "Estimasi pengerjaan standar ({}); kepastian slot selesai besok/mendadak perlu konfirmasi kapasitas Admin resmi (05.00 - 22.00 WIB).",
                etas.join("; ")
            ));
        }
        if has_rev_ask {
            res.steps_executed += 1;
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiRevisionRefund, 0.88));
            rules.push("V3_MULTI_INTENT_REVISION".into());
            let revs: Vec<String> = svc_records.iter().map(|s| format!("{}: {}", s.title, s.revision)).collect();
            parts.push(format!("Ketentuan revisi: {}.", revs.join("; ")));
        }
        if has_checkout_ask {
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiCheckoutGuidance, 0.86));
            parts.push("Pemesanan dapat dilakukan lewat Checkout Tamu (tanpa login) di jokiin.my.id via Mayar.".into());
        }
        if has_privacy_ask {
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiPrivacySecurity, 0.86));
            parts.push("Dokumen pelanggan disimpan privat dan tidak dijadikan portofolio publik tanpa izin.".into());
        }
        if has_warranty_ask {
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiWarrantyClaim, 0.86));
            evs.push("f-gemini-warranty".into());
            parts.push("Garansi akses 7 hari khusus untuk produk spesial/digital Gemini Pro 18 Bulan, bukan layanan reguler.".into());
        }

        res.conclusions.push(DerivedConclusion {
            statement: parts.join(" "),
            status: EpistemicStatus::DerivedConclusion,
            rule_ids: rules,
            evidence_fact_ids: evs,
            confidence: 0.96,
        });
        return res;
    }

    // 4. Contextual Follow-Up Resolution on a Single Resolved Service ("kalau yang itu estimasinya berapa lama?", "terus revisinya berapa kali?")
    if !res.resolved_references.is_empty()
        && let Some(svc) = svc_records.first()
    {
        res.steps_executed += 1;
        res.goals_decomposed += 1;
        let mut parts = Vec::new();
        if has_price_ask {
            res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.94));
            parts.push(format!("Untuk {}, tarif katalog resminya {}.", svc.title, svc.price_label));
        }
        if has_eta_ask {
            res.extra_intents.push((CognitiveIntent::JokiAvailability, 0.92));
            parts.push(format!("Estimasi pengerjaan {} adalah {}.", svc.title, svc.eta));
        }
        if has_rev_ask {
            res.extra_intents.push((CognitiveIntent::JokiRevisionRefund, 0.92));
            parts.push(format!("Jatah revisi {} adalah {} ({}).", svc.title, svc.revision, svc.excluded));
        }
        if parts.is_empty() {
            res.extra_intents.push((CognitiveIntent::JokiServiceDetail, 0.92));
            parts.push(format!(
                "Untuk {}: {} Tarif {}, estimasi {}, {}.",
                svc.title, svc.scope, svc.price_label, svc.eta, svc.revision
            ));
        }
        res.conclusions.push(DerivedConclusion {
            statement: parts.join(" "),
            status: EpistemicStatus::VerifiedFact,
            rule_ids: vec!["V3_REFERENCE_RESOLUTION".into()],
            evidence_fact_ids: vec![format!("kg-cat-{}", svc.id)],
            confidence: 0.95,
        });
        return res;
    }

    // 5. Single-Service Compound Multi-Intent (e.g., "harga cek turnitin sekaligus apakah ada revisi?", "editing besok pagi + maksimal revisi?")
    if svc_records.len() == 1 && !has_custom_numeric_solution {
        let svc = svc_records[0];
        let mut facets = 0usize;
        let mut parts = Vec::new();
        if has_price_ask {
            facets += 1;
            res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.94));
            parts.push(format!("Tarif {}: {}.", svc.title, svc.price_label));
        }
        if has_eta_ask {
            facets += 1;
            res.extra_intents.push((CognitiveIntent::JokiAvailability, 0.91));
            parts.push(format!(
                "Estimasi standar {}: {} (untuk slot mendadak/besok pagi perlu konfirmasi kapasitas Admin 05.00 - 22.00 WIB).",
                svc.title, svc.eta
            ));
        }
        if has_rev_ask {
            facets += 1;
            res.extra_intents.push((CognitiveIntent::JokiRevisionRefund, 0.91));
            parts.push(format!("Ketentuan revisi {}: {} ({}).", svc.title, svc.revision, svc.excluded));
        }
        if has_checkout_ask {
            facets += 1;
            res.extra_intents.push((CognitiveIntent::JokiCheckoutGuidance, 0.90));
            parts.push("Checkout bisa dilakukan sebagai Tamu (tanpa login) di jokiin.my.id melalui Mayar.".into());
        }
        if has_privacy_ask {
            facets += 1;
            res.extra_intents.push((CognitiveIntent::JokiPrivacySecurity, 0.90));
            parts.push("File lampiran disimpan secara privat dan tidak dijadikan portofolio publik.".into());
        }
        if has_warranty_ask {
            facets += 1;
            res.extra_intents.push((CognitiveIntent::JokiWarrantyClaim, 0.90));
            parts.push("Garansi akses 7 hari khusus untuk produk digital Gemini Pro 18 Bulan, bukan layanan reguler.".into());
        }
        if facets >= 2 {
            res.steps_executed += facets;
            res.goals_decomposed = facets;
            res.conclusions.push(DerivedConclusion {
                statement: parts.join(" "),
                status: EpistemicStatus::DerivedConclusion,
                rule_ids: vec!["V3_SINGLE_SVC_MULTI_INTENT".into()],
                evidence_fact_ids: vec![format!("kg-cat-{}", svc.id)],
                confidence: 0.95,
            });
        }
    }

    // 6. Contextual non-service follow-up ("iya terus?", "kok gitu?", "biaya tambahan tersembunyi gak?")
    if active_svcs.is_empty()
        && res.conclusions.is_empty()
        && let Some(prev) = session.working.active_goal
        && (norm.contains("biaya tambahan") || norm.contains("tersembunyi") || norm.contains("iya terus") || norm == "terus" || norm.contains("kok gitu"))
    {
        res.steps_executed += 1;
        res.goals_decomposed = 1;
        res.extra_intents.push((prev, 0.88));
        if norm.contains("biaya tambahan") || norm.contains("tersembunyi") {
            res.conclusions.push(DerivedConclusion {
                statement: "Tidak ada biaya tersembunyi pada tarif katalog standar; penyesuaian harga hanya berlaku bila ada permintaan khusus di luar cakupan brief awal dan disepakati bersama Admin.".into(),
                status: EpistemicStatus::VerifiedFact,
                rule_ids: vec!["V3_FOLLOWUP_HIDDEN_FEE".into()],
                evidence_fact_ids: vec!["f-checkout-full".into()],
                confidence: 0.92,
            });
        }
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::DomainId;
    use aether_linguistics::parse_semantic_frame;

    #[test]
    fn composes_turnitin_and_proofreading_total_plus_tomorrow_deadline() {
        let sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        let frame = parse_semantic_frame(
            "Saya mau cek Turnitin sama proofreading, berapa totalnya dan bisa selesai besok?",
        );
        let plan = plan_qualitative_reasoning(&frame, &sess, ThinkingBudget::Deep, false);
        assert!(plan.extra_intents.iter().any(|(i, _)| *i == CognitiveIntent::JokiPriceQuote));
        assert!(plan.extra_intents.iter().any(|(i, _)| *i == CognitiveIntent::JokiAvailability));
        let txt = &plan.conclusions[0].statement;
        assert!(txt.contains("Rp70.000"));
        assert!(txt.contains("Admin"));
    }

    #[test]
    fn solves_qualitative_limited_budget_urgent_multi_service_tradeoff_at_deep() {
        let sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        let frame = parse_semantic_frame(
            "Budget saya terbatas Rp25.000, deadline mendadak besok pagi, butuh makalah, desain ppt, dan cek turnitin.",
        );
        let fast = plan_qualitative_reasoning(&frame, &sess, ThinkingBudget::Fast, false);
        let deep = plan_qualitative_reasoning(&frame, &sess, ThinkingBudget::Deep, false);
        assert!(fast.requires_deeper_budget);
        assert!(deep.contradictions_found >= 1);
        let txt = &deep.conclusions[0].statement;
        assert!(txt.contains("Rp43.000") && txt.contains("Rp25.000") && txt.contains("Rp23.000"));
    }
}
