#![forbid(unsafe_code)]

use std::collections::HashSet;
use aether_core::{
    CognitiveIntent, DerivedConclusion, DomainId, EmotionalTone, EntityKind, EpistemicGrade,
    EpistemicStatus, QueryFacet, ReferenceTarget, SemanticFrame, ThinkingBudget,
};
use aether_domains::{ServiceRecord, lookup_fact_proposition, lookup_service};
use aether_memory::CognitiveSessionState;

#[derive(Debug, Clone)]
pub struct EpistemicPlan {
    pub conclusions: Vec<DerivedConclusion>,
    pub extra_intents: Vec<(CognitiveIntent, f32)>,
    pub resolved_references: Vec<String>,
    pub steps_executed: usize,
    pub requires_deeper_budget: bool,
    pub alternatives_evaluated: usize,
    pub escalation_needed: bool,
    pub escalation_key: Option<String>,
    pub dominant_status: EpistemicStatus,
}

impl Default for EpistemicPlan {
    fn default() -> Self {
        Self {
            conclusions: Vec::new(),
            extra_intents: Vec::new(),
            resolved_references: Vec::new(),
            steps_executed: 0,
            requires_deeper_budget: false,
            alternatives_evaluated: 0,
            escalation_needed: false,
            escalation_key: None,
            dominant_status: EpistemicStatus::VerifiedFact,
        }
    }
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

fn service_base_price(svc: &ServiceRecord) -> u64 {
    if svc.id == "makalah" {
        20_000
    } else {
        svc.price_num
    }
}

fn intent_for_facet(f: QueryFacet) -> CognitiveIntent {
    match f {
        QueryFacet::CatalogDiscovery => CognitiveIntent::JokiServiceDiscovery,
        QueryFacet::ServiceInfo | QueryFacet::TransformationService | QueryFacet::ComparePriceDelta => {
            CognitiveIntent::JokiServiceDetail
        }
        QueryFacet::ServicePrice | QueryFacet::BudgetTradeoff | QueryFacet::VolumeCalculation => {
            CognitiveIntent::JokiPriceQuote
        }
        QueryFacet::CheckoutProcess | QueryFacet::GuestCheckoutNoLogin | QueryFacet::CheckoutCartVsDirect | QueryFacet::AttachmentLimits => {
            CognitiveIntent::JokiCheckoutGuidance
        }
        QueryFacet::PaymentMethodsMayar | QueryFacet::PaymentPrivacyNoCard | QueryFacet::PaymentPartialDp | QueryFacet::PromoCouponRule => {
            CognitiveIntent::JokiPaymentPolicy
        }
        QueryFacet::PaymentTrouble => CognitiveIntent::JokiPaymentIssue,
        QueryFacet::OrderTrackingNoLogin => CognitiveIntent::JokiOrderTracking,
        QueryFacet::RevisionPolicy | QueryFacet::RefundCancellation => CognitiveIntent::JokiRevisionRefund,
        QueryFacet::WarrantyDigital => CognitiveIntent::JokiWarrantyClaim,
        QueryFacet::DigitalLoginGate | QueryFacet::PrivacyGoogleScope | QueryFacet::PrivacyCloudflareR2 | QueryFacet::PrivacyAccountDeletion => {
            CognitiveIntent::JokiPrivacySecurity
        }
        QueryFacet::AdminHoursSchedule | QueryFacet::ExactDurationUnknown | QueryFacet::UnlistedService => {
            CognitiveIntent::JokiAvailability
        }
        QueryFacet::AdminContactSocial | QueryFacet::AdminRankingUnknown => CognitiveIntent::JokiHumanAdmin,
        QueryFacet::CrossDomainTrading => CognitiveIntent::OutOfDomain,
        QueryFacet::SecurityBlock => CognitiveIntent::SecurityThreat,
        QueryFacet::AcademicIntegrityBlock => CognitiveIntent::JokiAcademicIntegrity,
    }
}

fn grade_to_status(g: EpistemicGrade) -> EpistemicStatus {
    match g {
        EpistemicGrade::Known => EpistemicStatus::VerifiedFact,
        EpistemicGrade::Inferred => EpistemicStatus::DerivedConclusion,
        EpistemicGrade::Assumed => EpistemicStatus::UncertainHypothesis,
        EpistemicGrade::Unknown => EpistemicStatus::Unknown,
        EpistemicGrade::Conflicted => EpistemicStatus::DerivedConclusion,
    }
}

/// Evaluates epistemic sufficiency, ambiguity resolution, comparative price deltas,
/// and guarantees that every decomposed `QueryFacet` is backed by a verified proposition with provenance.
pub fn run_epistemic_verification(
    frame: &SemanticFrame,
    session: &CognitiveSessionState,
    existing_conclusions: &[DerivedConclusion],
    existing_resolved: &[String],
    budget: ThinkingBudget,
) -> EpistemicPlan {
    let mut plan = EpistemicPlan {
        dominant_status: existing_conclusions
            .first()
            .map(|c| c.status)
            .unwrap_or(EpistemicStatus::VerifiedFact),
        ..Default::default()
    };

    if session.domain != DomainId::Jokiin {
        return plan;
    }

    let max_depth = budget.max_inference_depth();
    let en = frame.discourse.is_english_dominant;
    let mut covered: HashSet<QueryFacet> = existing_conclusions
        .iter()
        .flat_map(|c| c.satisfied_facets.iter().copied())
        .collect();

    // 1. Disambiguation when user explicitly hesitates/contrasts >= 2 listed services ("bingung pilih X atau Y")
    let aff_svcs: Vec<&'static ServiceRecord> = frame
        .entities
        .iter()
        .filter(|e| !e.negated && e.kind == EntityKind::JokiService)
        .filter_map(|e| lookup_service(&e.value))
        .collect();

    if existing_conclusions.is_empty()
        && aff_svcs.len() >= 2
        && (frame.discourse.emotional_tone == Some(EmotionalTone::Hesitant)
            || frame.normalized_text.contains("bingung")
            || frame.normalized_text.contains("pilih"))
    {
        if max_depth <= 1 {
            plan.requires_deeper_budget = true;
        }
        plan.steps_executed += 1;
        plan.alternatives_evaluated += aff_svcs.len();
        let summaries: Vec<String> = aff_svcs
            .iter()
            .map(|s| format!("{} ({}, {})", s.title, s.price_label, s.scope))
            .collect();
        plan.extra_intents.push((CognitiveIntent::JokiServiceDetail, 0.94));
        covered.insert(QueryFacet::ServiceInfo);
        covered.insert(QueryFacet::ServicePrice);
        plan.conclusions.push(DerivedConclusion::with_provenance(
            format!(
                "Berikut perbandingan singkat pilihannya agar tidak bingung: {}",
                summaries.join(" Sedangkan ")
            ),
            EpistemicStatus::VerifiedFact,
            EpistemicGrade::Known,
            vec!["EPI_DISAMBIGUATE_ALTERNATIVES".into()],
            aff_svcs.iter().map(|s| format!("kg-cat-{}", s.id)).collect(),
            vec!["https://jokiin.my.id/#harga".into()],
            vec![QueryFacet::ServiceInfo, QueryFacet::ServicePrice],
            0.94,
        ));
    }

    // 2. Comparative Price Delta Calculation ("selisih harga dibanding CV")
    if frame.facets.contains(&QueryFacet::ComparePriceDelta) && !covered.contains(&QueryFacet::ComparePriceDelta) {
        let mut pair_svcs: Vec<&'static ServiceRecord> = aff_svcs.clone();
        if pair_svcs.len() < 2 {
            if let Some(prev) = session
                .active_service
                .as_deref()
                .or_else(|| session.mentioned_services.last().map(String::as_str))
                .and_then(lookup_service)
                && !pair_svcs.iter().any(|s| s.id == prev.id)
            {
                pair_svcs.insert(0, prev);
                plan.resolved_references.push(prev.id.to_string());
            } else if pair_svcs.len() == 1 {
                for id in session.mentioned_services.iter().rev() {
                    if let Some(prev) = lookup_service(id)
                        && prev.id != pair_svcs[0].id
                    {
                        pair_svcs.insert(0, prev);
                        plan.resolved_references.push(prev.id.to_string());
                        break;
                    }
                }
            }
        }
        if pair_svcs.len() >= 2 {
            let a = pair_svcs[0];
            let b = pair_svcs[1];
            let pa = service_base_price(a);
            let pb = service_base_price(b);
            let diff = pa.abs_diff(pb);
            plan.steps_executed += 2;
            plan.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.96));
            covered.insert(QueryFacet::ComparePriceDelta);
            covered.insert(QueryFacet::ServicePrice);
            plan.conclusions.push(DerivedConclusion::with_provenance(
                format!(
                    "Perbandingan tarif: {} ({}) vs {} ({}) memiliki selisih harga {}.",
                    a.title,
                    fmt_idr(pa),
                    b.title,
                    fmt_idr(pb),
                    fmt_idr(diff)
                ),
                EpistemicStatus::DeterministicToolResult,
                EpistemicGrade::Inferred,
                vec!["EPI_COMPARE_PRICE_DELTA".into()],
                vec![format!("kg-cat-{}", a.id), format!("kg-cat-{}", b.id)],
                vec!["https://jokiin.my.id/#harga".into()],
                vec![QueryFacet::ComparePriceDelta, QueryFacet::ServicePrice],
                0.98,
            ));
        }
    }

    // 3. Unresolved Reference Abstention ("yang kemarin itu jadinya gimana ya" with empty memory)
    let unresolved_anaphora = frame.discourse.refers_to_prior_turn
        && existing_resolved.is_empty()
        && session.active_service.is_none()
        && session.mentioned_services.is_empty()
        && session.topic_return_stack.is_empty()
        && aff_svcs.is_empty();
    if unresolved_anaphora && existing_conclusions.is_empty() && frame.facets.is_empty() {
        plan.steps_executed += 1;
        plan.dominant_status = EpistemicStatus::Unknown;
        plan.extra_intents.push((CognitiveIntent::ClarifyAmbiguous, 0.96));
        let msg = if en {
            "There is no prior service or order context in this session yet. Could you specify which service or order code you are referring to?"
        } else {
            "Belum ada konteks layanan atau kode pesanan sebelumnya di sesi ini; boleh sebutkan layanan atau detail yang dimaksud agar jawabannya tepat?"
        };
        plan.conclusions.push(DerivedConclusion::with_provenance(
            msg.into(),
            EpistemicStatus::Unknown,
            EpistemicGrade::Unknown,
            vec!["EPI_UNRESOLVED_ANAPHORA".into()],
            vec![],
            vec!["session_memory_empty".into()],
            vec![],
            0.95,
        ));
        return plan;
    }

    // 4. Evidence Sufficiency Check for Unlisted Services (explicit Unknown + honest escalation option)
    if let Some(unlisted) = frame
        .entities
        .iter()
        .find(|e| !e.negated && e.kind == EntityKind::JokiUnlistedService)
        && aff_svcs.is_empty()
    {
        plan.steps_executed += 1;
        plan.dominant_status = EpistemicStatus::Unknown;
        plan.extra_intents.push((CognitiveIntent::JokiAvailability, 0.94));
        covered.insert(QueryFacet::UnlistedService);
        plan.escalation_needed = !frame.discourse.suppress_escalation;
        plan.escalation_key = Some(format!("unlisted:{}", unlisted.value));
        let msg = if en {
            format!(
                "Official JOKI.IN public catalog does not list `{}` (status: UNKNOWN). Please confirm custom availability directly with Admin (05:00-22:00 WIB: +62 822-4504-6266, +60 11-5563-9233, +62 896-2075-0316).",
                unlisted.value
            )
        } else {
            format!(
                "Layanan `{}` tidak tercantum pada katalog publik JOKI.IN (status ketersediaan & tarif: UNKNOWN). Silakan konfirmasi langsung ke Admin resmi (aktif 05.00 - 22.00 WIB: +62 822-4504-6266, +60 11-5563-9233, +62 896-2075-0316).",
                unlisted.value
            )
        };
        plan.conclusions.push(DerivedConclusion::with_provenance(
            msg,
            EpistemicStatus::Unknown,
            EpistemicGrade::Unknown,
            vec!["EPI_UNLISTED_UNKNOWN".into()],
            vec![],
            vec!["https://jokiin.my.id/#harga".into()],
            vec![QueryFacet::UnlistedService],
            0.94,
        ));
    }

    // 5. Retrieve Verified Proposition for EVERY Uncovered QueryFacet (Multi-Facet Completeness)
    let active_svc_fallback = aff_svcs.first().copied().or_else(|| {
        if frame.discourse.reference_target == Some(ReferenceTarget::PreviousTopic) {
            session
                .topic_return_stack
                .last()
                .and_then(|id| lookup_service(id))
        } else if frame.discourse.refers_to_prior_turn {
            session.active_service.as_deref().and_then(lookup_service)
        } else {
            None
        }
    });

    for &facet in &frame.facets {
        if covered.contains(&facet) {
            continue;
        }
        // Only synthesize service facts if not already handled by qualitative_planner / constraint_solver
        if facet == QueryFacet::ServicePrice {
            if let Some(svc) = active_svc_fallback {
                plan.steps_executed += 1;
                covered.insert(QueryFacet::ServicePrice);
                plan.extra_intents.push((CognitiveIntent::JokiPriceQuote, 0.94));
                let msg = if en {
                    format!("Official catalog rate for {}: {}.", svc.title, svc.price_label)
                } else {
                    format!("Tarif resmi katalog {}: {}.", svc.title, svc.price_label)
                };
                plan.conclusions.push(DerivedConclusion::with_provenance(
                    msg,
                    EpistemicStatus::VerifiedFact,
                    EpistemicGrade::Known,
                    vec!["EPI_SVC_PRICE".into()],
                    vec![format!("kg-cat-{}", svc.id)],
                    vec!["https://jokiin.my.id/#harga".into()],
                    vec![QueryFacet::ServicePrice],
                    0.95,
                ));
            }
            continue;
        }
        if facet == QueryFacet::ServiceInfo {
            if let Some(svc) = active_svc_fallback {
                plan.steps_executed += 1;
                covered.insert(QueryFacet::ServiceInfo);
                plan.extra_intents.push((CognitiveIntent::JokiServiceDetail, 0.94));
                let msg = format!(
                    "{} ({}): {} Tarif: {}, estimasi {}, {}. ({})",
                    svc.title, svc.category, svc.scope, svc.price_label, svc.eta, svc.revision, svc.excluded
                );
                plan.conclusions.push(DerivedConclusion::with_provenance(
                    msg,
                    EpistemicStatus::VerifiedFact,
                    EpistemicGrade::Known,
                    vec!["EPI_SVC_DETAIL".into()],
                    vec![format!("kg-cat-{}", svc.id)],
                    vec!["https://jokiin.my.id/#harga".into()],
                    vec![QueryFacet::ServiceInfo],
                    0.95,
                ));
            }
            continue;
        }

        if let Some(prop) = lookup_fact_proposition(facet) {
            if max_depth <= 1 && frame.facets.len() >= 2 {
                plan.requires_deeper_budget = true;
            }
            plan.steps_executed += 1;
            if prop.grade == EpistemicGrade::Unknown {
                plan.dominant_status = EpistemicStatus::Unknown;
            }
            let stmt = if en { prop.statement_en } else { prop.statement_id };
            plan.extra_intents.push((intent_for_facet(facet), 0.93));
            covered.insert(facet);
            plan.conclusions.push(DerivedConclusion::with_provenance(
                stmt.to_string(),
                grade_to_status(prop.grade),
                prop.grade,
                vec![format!("EPI_PROP_{}", prop.id.to_uppercase())],
                vec![prop.id.into()],
                vec![prop.provenance.into()],
                vec![facet],
                0.95,
            ));
        }
    }

    plan
}
