#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, ConstraintSpec, DerivedConclusion, EmotionalTone, EntityKind, EpistemicGrade,
    EpistemicStatus, QueryFacet, ReferenceTarget, SemanticAction, SemanticFrame, TemporalRef,
    ThinkingBudget,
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

fn effective_base_price(svc: &ServiceRecord, req_vol: Option<u64>) -> (u64, EpistemicGrade, String) {
    if svc.id == "makalah" {
        if let Some(v) = req_vol {
            let eff_v = v.max(10);
            let cost = eff_v.saturating_mul(2_000);
            (
                cost,
                if v < 10 { EpistemicGrade::Conflicted } else { EpistemicGrade::Inferred },
                format!("{} ({} lembar: {})", svc.title, eff_v, fmt_idr(cost)),
            )
        } else {
            (
                20_000,
                EpistemicGrade::Assumed,
                format!("{} (asumsi min. 10 lembar: Rp20.000)", svc.title),
            )
        }
    } else if svc.id == "artikel" {
        if let Some(v) = req_vol {
            let cost = v.saturating_mul(8_000);
            (cost, EpistemicGrade::Inferred, format!("{} ({} lembar: {})", svc.title, v, fmt_idr(cost)))
        } else {
            (8_000, EpistemicGrade::Assumed, format!("{} (Rp8.000/lembar)", svc.title))
        }
    } else {
        (svc.price_num, EpistemicGrade::Known, format!("{} ({})", svc.title, fmt_idr(svc.price_num)))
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
        res.conclusions.push(DerivedConclusion::with_provenance(
            format!(
                "Bisa dipahami soal pertimbangan biaya. {context_note}Tarif di katalog bersifat standar dan promo yang berlaku mengikuti potongan aktif di website (seperti promo Joki Skripsi Rp13.000.000) atau kode promo saat checkout Mayar; opsi paling hemat dimulai dari Rp2.000/lembar (Makalah min. 10 lembar = Rp20.000), Rp8.000/lembar (Jasa Artikel), Rp10.000 (Pembuatan CV), Rp13.000 (Desain PPT), atau mulai Rp45.000 (Desain Poster)."
            ),
            EpistemicStatus::VerifiedFact,
            EpistemicGrade::Known,
            vec!["V3_PRICE_SENSITIVE_HONEST".into()],
            vec!["kg-cat-makalah".into(), "f-checkout-full".into()],
            vec!["https://jokiin.my.id/#harga".into()],
            vec![QueryFacet::ServicePrice],
            0.94,
        ));
        return res;
    }

    // 2b. Single-target Transformation Relation ("skripsi diubah jadi artikel jurnal" -> Konversi Artikel)
    if frame.semantic_action == SemanticAction::TransformDocument
        && svc_records.len() == 1
        && svc_records[0].id == "konversi-artikel"
        && !has_custom_numeric_solution
    {
        let svc = svc_records[0];
        res.steps_executed += 2;
        res.goals_decomposed += 1;
        res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.95));
        res.extra_intents.push((CognitiveIntent::JokiServiceDetail, 0.93));
        res.conclusions.push(DerivedConclusion::with_provenance(
            format!(
                "Untuk mengubah skripsi/tesis/laporan menjadi artikel jurnal terstruktur IMRAD, layanan yang sesuai adalah {} ({}): {} Tarif resmi: {}.",
                svc.title, svc.category, svc.scope, svc.price_label
            ),
            EpistemicStatus::DerivedConclusion,
            EpistemicGrade::Inferred,
            vec!["V4_SEMANTIC_TRANSFORM_CONVERSION".into()],
            vec![format!("kg-cat-{}", svc.id)],
            vec!["https://jokiin.my.id/#harga".into()],
            vec![
                QueryFacet::TransformationService,
                QueryFacet::ServicePrice,
                QueryFacet::ServiceInfo,
            ],
            0.96,
        ));
        return res;
    }

    let req_vol = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::VolumeCount(v) => Some(*v),
        _ => None,
    });

    // 3. Multi-Service + Budget + Urgent-Deadline Qualitative Tradeoff Planner (Thinking V4)
    if svc_records.len() >= 2 && !has_custom_numeric_solution && !frame.facets.contains(&QueryFacet::ComparePriceDelta) && frame.discourse.emotional_tone != Some(EmotionalTone::Hesitant) && !norm.contains("bingung") {
        let mut total_base: u64 = 0;
        let mut breakdown: Vec<String> = Vec::with_capacity(svc_records.len());
        let mut any_assumed = false;
        let mut any_conflicted = false;
        for s in &svc_records {
            let (cost, grade, label) = effective_base_price(s, req_vol);
            if grade == EpistemicGrade::Assumed {
                any_assumed = true;
            }
            if grade == EpistemicGrade::Conflicted {
                any_conflicted = true;
            }
            total_base = total_base.saturating_add(cost);
            breakdown.push(label);
        }

        // Depth 1 (FAST): Only partial single-service view -> triggers adaptive escalation
        if max_depth <= 1 && (budget_idr.is_some() || has_eta_ask || has_rev_ask) {
            res.steps_executed += 1;
            res.requires_deeper_budget = true;
            res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.92));
            let first = svc_records[0];
            res.conclusions.push(DerivedConclusion::with_provenance(
                format!("Tarif dasar {}: {}.", first.title, first.price_label),
                EpistemicStatus::UncertainHypothesis,
                EpistemicGrade::Assumed,
                vec!["V3_SHALLOW_MULTI_SVC".into()],
                vec![format!("kg-cat-{}", first.id)],
                vec!["https://jokiin.my.id/#harga".into()],
                vec![QueryFacet::ServicePrice],
                0.68,
            ));
            return res;
        }

        // Depth >= 2: Full multi-service sum & multi-intent composition
        res.steps_executed += 2;
        res.goals_decomposed += 1;
        res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.95));
        let prefix = if frame.semantic_action == SemanticAction::TransformDocument {
            "Layanan yang sesuai meliputi "
        } else {
            "Estimasi total dasar untuk "
        };
        let mut parts = vec![format!(
            "{}{}: {} ({}).",
            prefix,
            svc_records.iter().map(|s| s.title).collect::<Vec<_>>().join(" + "),
            fmt_idr(total_base),
            breakdown.join(" + ")
        )];
        let mut rules = vec!["V3_MULTI_SERVICE_SUM".into()];
        let mut evs: Vec<String> = svc_records.iter().map(|s| format!("kg-cat-{}", s.id)).collect();
        let mut sat_facets = vec![QueryFacet::ServicePrice, QueryFacet::ServiceInfo];
        if req_vol.is_some() {
            sat_facets.push(QueryFacet::VolumeCalculation);
        }
        if frame.semantic_action == SemanticAction::TransformDocument {
            sat_facets.push(QueryFacet::TransformationService);
        }

        // Qualitative Budget Tradeoff & Feasible Subset Prioritization (Depth >= 4)
        if let Some(b) = budget_idr {
            sat_facets.push(QueryFacet::BudgetTradeoff);
            if max_depth == 2 && b < total_base {
                res.requires_deeper_budget = true;
            }
            if b < total_base {
                res.contradictions_found += 1;
                any_conflicted = true;
                let gap = total_base - b;
                if max_depth >= 4 {
                    res.steps_executed += 2;
                    rules.push("V3_QUALITATIVE_BUDGET_TRADEOFF".into());
                    let mut sorted = svc_records.clone();
                    sorted.sort_by_key(|s| effective_base_price(s, req_vol).0);
                    let mut subset = Vec::new();
                    let mut sub_cost = 0u64;
                    for s in &sorted {
                        let c = effective_base_price(s, req_vol).0;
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
            sat_facets.push(QueryFacet::AdminHoursSchedule);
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
            sat_facets.push(QueryFacet::RevisionPolicy);
            let revs: Vec<String> = svc_records.iter().map(|s| format!("{}: {}", s.title, s.revision)).collect();
            parts.push(format!("Ketentuan revisi: {}.", revs.join("; ")));
        }
        if has_checkout_ask {
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiCheckoutGuidance, 0.86));
            sat_facets.push(QueryFacet::CheckoutProcess);
            parts.push("Pemesanan dapat dilakukan lewat Checkout Tamu (tanpa login) di jokiin.my.id via Mayar.".into());
        }
        if has_privacy_ask {
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiPrivacySecurity, 0.86));
            sat_facets.push(QueryFacet::PrivacyCloudflareR2);
            parts.push("Dokumen pelanggan disimpan privat dan tidak dijadikan portofolio publik tanpa izin.".into());
        }
        if has_warranty_ask {
            res.goals_decomposed += 1;
            res.extra_intents.push((CognitiveIntent::JokiWarrantyClaim, 0.86));
            sat_facets.push(QueryFacet::WarrantyDigital);
            evs.push("f-gemini-warranty".into());
            parts.push("Garansi akses 7 hari khusus untuk produk spesial/digital Gemini Pro 18 Bulan, bukan layanan reguler.".into());
        }

        let final_grade = if any_conflicted {
            EpistemicGrade::Conflicted
        } else if any_assumed {
            EpistemicGrade::Assumed
        } else {
            EpistemicGrade::Inferred
        };
        res.conclusions.push(DerivedConclusion::with_provenance(
            parts.join(" "),
            EpistemicStatus::DerivedConclusion,
            final_grade,
            rules,
            evs,
            vec!["https://jokiin.my.id/#harga".into()],
            sat_facets,
            0.96,
        ));
        return res;
    }

    // 4. Contextual Follow-Up Resolution on a Single Resolved Service
    if !res.resolved_references.is_empty()
        && !frame.facets.contains(&QueryFacet::ComparePriceDelta)
        && let Some(svc) = svc_records.first()
    {
        res.steps_executed += 1;
        res.goals_decomposed += 1;
        let mut parts = Vec::new();
        let mut sat = Vec::new();
        if has_price_ask {
            res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.94));
            sat.push(QueryFacet::ServicePrice);
            parts.push(format!("Untuk {}, tarif katalog resminya {}.", svc.title, svc.price_label));
        }
        if has_eta_ask {
            res.extra_intents.push((CognitiveIntent::JokiAvailability, 0.92));
            sat.push(QueryFacet::AdminHoursSchedule);
            parts.push(format!("Estimasi pengerjaan {} adalah {}.", svc.title, svc.eta));
        }
        if has_rev_ask {
            res.extra_intents.push((CognitiveIntent::JokiRevisionRefund, 0.92));
            sat.push(QueryFacet::RevisionPolicy);
            parts.push(format!("Jatah revisi {} adalah {} ({}).", svc.title, svc.revision, svc.excluded));
        }
        if parts.is_empty() {
            res.extra_intents.push((CognitiveIntent::JokiServiceDetail, 0.92));
            sat.push(QueryFacet::ServiceInfo);
            sat.push(QueryFacet::ServicePrice);
            parts.push(format!(
                "Untuk {}: {} Tarif {}, estimasi {}, {}.",
                svc.title, svc.scope, svc.price_label, svc.eta, svc.revision
            ));
        }
        res.conclusions.push(DerivedConclusion::with_provenance(
            parts.join(" "),
            EpistemicStatus::VerifiedFact,
            EpistemicGrade::Known,
            vec!["V3_REFERENCE_RESOLUTION".into()],
            vec![format!("kg-cat-{}", svc.id)],
            vec!["https://jokiin.my.id/#harga".into()],
            sat,
            0.95,
        ));
        return res;
    }

    // 5. Single-Service Compound Multi-Intent
    if svc_records.len() == 1 && !has_custom_numeric_solution && !frame.facets.contains(&QueryFacet::ComparePriceDelta) {
        let svc = svc_records[0];
        let mut facets_cnt = 0usize;
        let mut parts = Vec::new();
        let mut sat = Vec::new();
        if has_price_ask {
            facets_cnt += 1;
            res.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.94));
            sat.push(QueryFacet::ServicePrice);
            parts.push(format!("Tarif {}: {}.", svc.title, svc.price_label));
        }
        if has_eta_ask {
            facets_cnt += 1;
            res.extra_intents.push((CognitiveIntent::JokiAvailability, 0.91));
            sat.push(QueryFacet::AdminHoursSchedule);
            parts.push(format!(
                "Estimasi standar {}: {} (untuk slot mendadak/besok pagi perlu konfirmasi kapasitas Admin 05.00 - 22.00 WIB).",
                svc.title, svc.eta
            ));
        }
        if has_rev_ask {
            facets_cnt += 1;
            res.extra_intents.push((CognitiveIntent::JokiRevisionRefund, 0.91));
            sat.push(QueryFacet::RevisionPolicy);
            parts.push(format!("Ketentuan revisi {}: {} ({}).", svc.title, svc.revision, svc.excluded));
        }
        if has_checkout_ask {
            facets_cnt += 1;
            res.extra_intents.push((CognitiveIntent::JokiCheckoutGuidance, 0.90));
            sat.push(QueryFacet::CheckoutProcess);
            parts.push("Checkout bisa dilakukan sebagai Tamu (tanpa login) di jokiin.my.id melalui Mayar.".into());
        }
        if has_privacy_ask {
            facets_cnt += 1;
            res.extra_intents.push((CognitiveIntent::JokiPrivacySecurity, 0.90));
            sat.push(QueryFacet::PrivacyCloudflareR2);
            parts.push("File lampiran disimpan secara privat dan tidak dijadikan portofolio publik.".into());
        }
        if has_warranty_ask {
            facets_cnt += 1;
            res.extra_intents.push((CognitiveIntent::JokiWarrantyClaim, 0.90));
            sat.push(QueryFacet::WarrantyDigital);
            parts.push("Garansi akses 7 hari khusus untuk produk digital Gemini Pro 18 Bulan, bukan layanan reguler.".into());
        }
        if facets_cnt >= 2 {
            res.steps_executed += facets_cnt;
            res.goals_decomposed = facets_cnt;
            res.conclusions.push(DerivedConclusion::with_provenance(
                parts.join(" "),
                EpistemicStatus::DerivedConclusion,
                EpistemicGrade::Inferred,
                vec!["V3_SINGLE_SVC_MULTI_INTENT".into()],
                vec![format!("kg-cat-{}", svc.id)],
                vec!["https://jokiin.my.id/#harga".into()],
                sat,
                0.95,
            ));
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
            res.conclusions.push(DerivedConclusion::with_provenance(
                "Tidak ada biaya tersembunyi pada tarif katalog standar; penyesuaian harga hanya berlaku bila ada permintaan khusus di luar cakupan brief awal dan disepakati bersama Admin.".into(),
                EpistemicStatus::VerifiedFact,
                EpistemicGrade::Known,
                vec!["V3_FOLLOWUP_HIDDEN_FEE".into()],
                vec!["f-checkout-full".into()],
                vec!["https://jokiin.my.id/terms#04".into()],
                vec![QueryFacet::ServicePrice],
                0.92,
            ));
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
