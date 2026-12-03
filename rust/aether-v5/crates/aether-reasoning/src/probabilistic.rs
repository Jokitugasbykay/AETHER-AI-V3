#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, DialogueAct, DomainId, DomainRoute, DomainRouteDecision, EmotionalTone,
    EntityKind, EpistemicStatus, Hypothesis, InterpretationConfidence, SemanticFrame,
    ThinkingBudget,
};
use aether_neural::model::NeuralInference;
use crate::symbolic::SymbolicEvaluation;

fn has_explicit_consumer_ood(frame: &SemanticFrame) -> bool {
    let raw_low = frame.raw_text.to_lowercase();
    let norm = frame.normalized_text.as_str();
    let checks = [
        "jadwal bola",
        "pertandingan bola",
        "skor bola",
        "sepak bola",
        "liga inggris",
        "liga champions",
        "resep ",
        "nasi goreng",
        "cuaca ",
        "prakiraan hujan",
        "jual pulsa",
        "beli pulsa",
        "kuota internet",
        "topup diamond",
        "top up diamond",
        "diamond ml",
        "mobile legends",
        "tiket pesawat",
        "booking hotel",
        "ramalan zodiak",
    ];
    checks.iter().any(|p| raw_low.contains(p) || norm.contains(p))
}

fn has_joki_anchor(frame: &SemanticFrame) -> bool {
    if has_explicit_consumer_ood(frame) {
        return false;
    }
    let raw_low = frame.raw_text.to_lowercase();
    let has_trade = has_trading_anchor(frame);
    if !has_trade
        && (aether_domains::education::lookup_educational_concept(&frame.normalized_text).is_some()
            || aether_domains::education::lookup_educational_concept(&raw_low).is_some()
            || aether_domains::education::is_academic_consultation_query(&frame.normalized_text)
            || aether_domains::education::is_academic_consultation_query(&raw_low)
            || aether_domains::education::is_educational_framing(&frame.normalized_text)
            || aether_domains::education::is_educational_framing(&raw_low))
    {
        return true;
    }
    let has_ent = frame.entities.iter().any(|e| {
        matches!(
            e.kind,
            EntityKind::JokiService
                | EntityKind::JokiUnlistedService
                | EntityKind::JokiDigitalProduct
                | EntityKind::OrderCode
                | EntityKind::AdminStaff
        )
    });
    if has_ent {
        return true;
    }
    // If the query contains explicit trading/crypto terms (e.g. "berapa harga bitcoin hari ini?"),
    // generic commerce words like "harga"/"biaya" must NOT falsely anchor it to JOKI.IN!
    if has_trade {
        return frame.normalized_text.split_whitespace().any(|t| {
            let base = t.strip_suffix("nya").unwrap_or(t);
            matches!(
                base,
                "jokiin" | "joki" | "mayar" | "turnitin" | "skripsi" | "makalah" | "ppt" | "poster" | "artikel" | "gemini"
            )
        });
    }
    frame.normalized_text.split_whitespace().any(|t| {
        let base = t.strip_suffix("nya").unwrap_or(t);
        matches!(
            base,
            "jokiin"
                | "joki"
                | "mayar"
                | "qris"
                | "order"
                | "pesan"
                | "pesanan"
                | "revisi"
                | "refund"
                | "garansi"
                | "penipu"
                | "turnitin"
                | "makalah"
                | "skripsi"
                | "tesis"
                | "poster"
                | "ppt"
                | "powerpoint"
                | "parafrase"
                | "spss"
                | "nvivo"
                | "smartpls"
                | "checkout"
                | "tarif"
                | "harga"
                | "biaya"
                | "bayar"
                | "pembayaran"
                | "estimasi"
                | "katalog"
                | "layanan"
                | "admin"
                | "dp"
                | "r2"
                | "cloudflare"
                | "gemini"
                | "lacak"
                | "deadline"
        )
    })
}

fn has_trading_anchor(frame: &SemanticFrame) -> bool {
    let has_ent = frame.entities.iter().any(|e| {
        matches!(
            e.kind,
            EntityKind::TradingPair | EntityKind::TradingSession | EntityKind::TradingMetric
        )
    });
    if has_ent {
        return true;
    }
    frame.normalized_text.split_whitespace().any(|t| {
        matches!(
            t,
            "trading"
                | "trade"
                | "forex"
                | "crypto"
                | "kripto"
                | "bitcoin"
                | "btc"
                | "ekuitas"
                | "drawdown"
                | "expectancy"
                | "winrate"
                | "pair"
                | "lot"
                | "leverage"
                | "margin"
                | "stoploss"
                | "takeprofit"
                | "scalping"
                | "swing"
                | "candlestick"
                | "market"
                | "saham"
                | "eurusd"
                | "xauusd"
                | "gbpusd"
                | "usdjpy"
                | "btcusd"
        )
    })
}

pub fn detects_explicit_domain_switch(requested_domain: DomainId, frame: &SemanticFrame) -> bool {
    let norm = frame.normalized_text.as_str();
    match requested_domain {
        DomainId::Jokiin => {
            (norm.contains("pindah") || norm.contains("ganti") || norm.contains("switch") || norm.contains("buka"))
                && (norm.contains("trading") || norm.contains("mode trading") || norm.contains("domain trading"))
        }
        DomainId::Trading => {
            (norm.contains("pindah") || norm.contains("ganti") || norm.contains("switch") || norm.contains("buka"))
                && (norm.contains("jokiin") || norm.contains("cs joki") || norm.contains("layanan joki"))
        }
        DomainId::General => false,
    }
}

/// Explicit Dual-Domain Router returning `jokiin | trading | ambiguous | out_of_domain`.
/// High neural classifier confidence is NEVER allowed to override negative domain evidence.
pub fn route_domain(
    requested_domain: DomainId,
    frame: &SemanticFrame,
    sym: &SymbolicEvaluation,
    neural: &NeuralInference,
) -> DomainRouteDecision {
    let is_social = frame
        .discourse
        .hint_dialogue_act
        .is_some_and(|a| a.is_social_or_discourse())
        && sym.conclusions.is_empty()
        && frame.facets.is_empty();
    let joki_ent = frame.entities.iter().any(|e| {
        matches!(
            e.kind,
            EntityKind::JokiService
                | EntityKind::JokiUnlistedService
                | EntityKind::JokiDigitalProduct
                | EntityKind::OrderCode
                | EntityKind::AdminStaff
        )
    });
    let trade_ent = frame.entities.iter().any(|e| {
        matches!(
            e.kind,
            EntityKind::TradingPair | EntityKind::TradingSession | EntityKind::TradingMetric
        )
    });
    let joki_anchor = has_joki_anchor(frame);
    let trade_anchor = has_trading_anchor(frame);
    let joki_sym = sym.intent_scores.iter().any(|(it, s)| *s > 0.2 && is_joki_domain_intent(*it));
    let trade_sym = sym.intent_scores.iter().any(|(it, s)| *s > 0.2 && is_trading_domain_intent(*it));

    let joki_score: f32 = (if joki_ent { 0.55 } else { 0.0 })
        + (if joki_anchor { 0.25 } else { 0.0 })
        + (if joki_sym { 0.40 } else { 0.0 });
    let trade_score: f32 = (if trade_ent { 0.55 } else { 0.0 })
        + (if trade_anchor { 0.25 } else { 0.0 })
        + (if trade_sym { 0.40 } else { 0.0 });

    let explicit_switch = detects_explicit_domain_switch(requested_domain, frame);
    let unclear_typo = frame
        .typo_analysis
        .as_ref()
        .is_some_and(|t| t.confidence == InterpretationConfidence::Low && t.needs_clarification);

    let (route, ood_ev, reason) = match requested_domain {
        DomainId::Jokiin => {
            if sym.blocked_by_safety {
                (DomainRoute::Jokiin, false, "safety_policy_in_jokiin")
            } else if explicit_switch {
                (DomainRoute::Trading, false, "explicit_user_domain_switch_to_trading")
            } else if has_explicit_consumer_ood(frame) {
                (DomainRoute::OutOfDomain, true, "explicit_consumer_ood_blocked_in_jokiin")
            } else if trade_score > 0.0 && joki_score == 0.0 {
                (DomainRoute::OutOfDomain, true, "cross_domain_trading_blocked_in_jokiin_cs")
            } else if joki_score > 0.0 || sym.has_verified_domain_grounding || is_social {
                (DomainRoute::Jokiin, false, "verified_jokiin_domain_evidence")
            } else if !frame.unknown_tokens.is_empty() || unclear_typo {
                (DomainRoute::Ambiguous, false, "unclear_or_unknown_terms_need_clarification")
            } else if (neural.primary_intent == CognitiveIntent::JokiGreeting
                || neural.primary_intent == CognitiveIntent::CasualSmalltalk)
                && frame.discourse.hint_dialogue_act.is_some()
                && frame.normalized_text.split_whitespace().count() <= 4
            {
                (DomainRoute::Jokiin, false, "social_dialogue_in_jokiin")
            } else {
                (DomainRoute::OutOfDomain, true, "no_jokiin_domain_evidence_override_neural")
            }
        }
        DomainId::Trading => {
            if sym.blocked_by_safety {
                (DomainRoute::Trading, false, "safety_policy_in_trading")
            } else if explicit_switch {
                (DomainRoute::Jokiin, false, "explicit_user_domain_switch_to_jokiin")
            } else if joki_score > 0.0 && trade_score == 0.0 {
                (DomainRoute::OutOfDomain, true, "cross_domain_jokiin_blocked_in_trading")
            } else if trade_score > 0.0 || sym.has_verified_domain_grounding || is_social {
                (DomainRoute::Trading, false, "verified_trading_domain_evidence")
            } else if !frame.unknown_tokens.is_empty() || unclear_typo {
                (DomainRoute::Ambiguous, false, "unclear_or_unknown_terms_need_clarification")
            } else {
                (DomainRoute::OutOfDomain, true, "no_trading_domain_evidence_override_neural")
            }
        }
        DomainId::General => {
            if joki_score > trade_score && joki_score > 0.0 {
                (DomainRoute::Jokiin, false, "general_routed_to_jokiin")
            } else if trade_score > joki_score && trade_score > 0.0 {
                (DomainRoute::Trading, false, "general_routed_to_trading")
            } else if joki_score > 0.0 && trade_score > 0.0 {
                (DomainRoute::Ambiguous, false, "general_mixed_domain_ambiguous")
            } else if !frame.unknown_tokens.is_empty() || unclear_typo {
                (DomainRoute::Ambiguous, false, "general_unclear_input")
            } else if is_social {
                (DomainRoute::Ambiguous, false, "general_social")
            } else {
                (DomainRoute::OutOfDomain, true, "general_out_of_domain")
            }
        }
    };

    DomainRouteDecision {
        route,
        active_domain: requested_domain,
        explicit_switch_requested: explicit_switch,
        joki_evidence_score: (joki_score.min(1.0) * 100.0).round() / 100.0,
        trading_evidence_score: (trade_score.min(1.0) * 100.0).round() / 100.0,
        ood_evidence: ood_ev,
        reason: reason.to_string(),
    }
}

fn is_joki_domain_intent(it: CognitiveIntent) -> bool {
    matches!(
        it,
        CognitiveIntent::JokiServiceDiscovery
            | CognitiveIntent::JokiServiceDetail
            | CognitiveIntent::JokiPriceQuote
            | CognitiveIntent::JokiCheckoutGuidance
            | CognitiveIntent::JokiPaymentPolicy
            | CognitiveIntent::JokiPaymentIssue
            | CognitiveIntent::JokiAvailability
            | CognitiveIntent::JokiOrderTracking
            | CognitiveIntent::JokiWarrantyClaim
            | CognitiveIntent::JokiRevisionRefund
            | CognitiveIntent::JokiPrivacySecurity
            | CognitiveIntent::JokiAcademicIntegrity
            | CognitiveIntent::JokiHumanAdmin
            | CognitiveIntent::AcademicConsultation
            | CognitiveIntent::EducationalConcept
    )
}

fn is_trading_domain_intent(it: CognitiveIntent) -> bool {
    matches!(
        it,
        CognitiveIntent::TradeMetricSummary
            | CognitiveIntent::TradeSessionCompare
            | CognitiveIntent::TradePairAnalysis
            | CognitiveIntent::TradeRiskDrawdown
            | CognitiveIntent::TradeConceptExplain
    )
}

/// Fuses neural 16-class `DialogueAct` posterior with computational-linguistic discourse hints.
fn resolve_dialogue_act(frame: &SemanticFrame, neural: &NeuralInference) -> (DialogueAct, f32) {
    // Frustrated users must NEVER be misclassified as Humor
    if frame.discourse.emotional_tone == Some(EmotionalTone::Frustrated) {
        return (DialogueAct::Complaint, 0.92);
    }
    if let Some(hint) = frame.discourse.hint_dialogue_act {
        if hint == neural.dialogue_act {
            return (hint, (neural.dialogue_act_prob + 0.15).min(0.99));
        }
        // High-precision pragmatic markers (correction, hesitation, acknowledgement, gratitude, complaint, closure, humor)
        if hint.is_social_or_discourse() && neural.dialogue_act_prob < 0.88 {
            return (hint, 0.86);
        }
        if matches!(
            hint,
            DialogueAct::Correction
                | DialogueAct::Hesitation
                | DialogueAct::Complaint
                | DialogueAct::TopicTransition
                | DialogueAct::ConversationClosure
                | DialogueAct::FollowUpQuestion
                | DialogueAct::Clarification
        ) {
            return (hint, 0.90);
        }
    }
    (neural.dialogue_act, neural.dialogue_act_prob)
}

/// Calibrated Bayesian Log-Linear Posterior Fusion + Multi-Signal OOD Gate
/// (Explicit OOD head + Free Energy + Prototype Cosine + Hypothesis Disagreement + DialogueAct guard).
pub fn rank_hypotheses(
    frame: &SemanticFrame,
    neural: &NeuralInference,
    sym: &SymbolicEvaluation,
    budget: ThinkingBudget,
) -> Vec<Hypothesis> {
    let (dialogue_act, dialogue_act_prob) = resolve_dialogue_act(frame, neural);

    if sym.blocked_by_safety {
        let intent = if sym.intent_scores.contains_key(&CognitiveIntent::SecurityThreat) {
            CognitiveIntent::SecurityThreat
        } else {
            CognitiveIntent::JokiAcademicIntegrity
        };
        return vec![Hypothesis {
            intent,
            secondary_intents: vec![],
            dialogue_act,
            dialogue_act_prob,
            neural_prob: neural.primary_prob,
            symbolic_score: 1.0,
            semantic_cos: neural.max_proto_cos,
            ood_energy: neural.ood_energy,
            posterior: 0.99,
            status: EpistemicStatus::VerifiedFact,
            conclusions: sym.conclusions.clone(),
            clarification_needed: false,
        }];
    }

    let neural_score_map: std::collections::HashMap<CognitiveIntent, f32> =
        neural.ranked_intents.iter().copied().collect();

    let sym_empty = sym.intent_scores.is_empty() && !sym.has_verified_domain_grounding;
    let is_social = frame
        .discourse
        .hint_dialogue_act
        .is_some_and(|a| a.is_social_or_discourse())
        && sym.conclusions.is_empty()
        && frame.facets.is_empty();
    let neural_is_specific_domain = matches!(
        neural.primary_intent,
        CognitiveIntent::TradeSessionCompare
            | CognitiveIntent::TradePairAnalysis
            | CognitiveIntent::TradeRiskDrawdown
            | CognitiveIntent::TradeMetricSummary
            | CognitiveIntent::JokiServiceDiscovery
            | CognitiveIntent::JokiServiceDetail
            | CognitiveIntent::JokiPriceQuote
            | CognitiveIntent::JokiAvailability
            | CognitiveIntent::JokiPaymentPolicy
            | CognitiveIntent::JokiPaymentIssue
            | CognitiveIntent::JokiCheckoutGuidance
            | CognitiveIntent::JokiOrderTracking
            | CognitiveIntent::JokiWarrantyClaim
            | CognitiveIntent::JokiRevisionRefund
            | CognitiveIntent::JokiPrivacySecurity
            | CognitiveIntent::JokiHumanAdmin
    );
    let has_domain_anchor = match sym.domain {
        DomainId::Jokiin => has_joki_anchor(frame),
        DomainId::Trading => has_trading_anchor(frame),
        DomainId::General => has_joki_anchor(frame) || has_trading_anchor(frame),
    };
    let cross_domain_blocked = match sym.domain {
        DomainId::Jokiin => has_trading_anchor(frame) && !has_joki_anchor(frame) && !detects_explicit_domain_switch(DomainId::Jokiin, frame),
        DomainId::Trading => has_joki_anchor(frame) && !has_trading_anchor(frame) && !detects_explicit_domain_switch(DomainId::Trading, frame),
        DomainId::General => false,
    };

    // Multi-signal OOD gate: high neural confidence CANNOT override missing/cross-domain evidence!
    let ood_evidence = cross_domain_blocked
        || (!sym.has_verified_domain_grounding
            && !is_social
            && frame.unknown_tokens.is_empty()
            && !has_domain_anchor
            && (neural.is_ood_neural
                || sym_empty
                || (neural_is_specific_domain && neural.max_proto_cos < 0.97)));

    let mut candidates: Vec<Hypothesis> = Vec::new();
    let eval_limit = budget.max_hypotheses().max(3);

    let mut candidate_set: Vec<CognitiveIntent> = neural
        .ranked_intents
        .iter()
        .take(eval_limit)
        .map(|(it, _)| *it)
        .collect();
    for &it in sym.intent_scores.keys() {
        if !candidate_set.contains(&it) {
            candidate_set.push(it);
        }
    }
    if ood_evidence && !candidate_set.contains(&CognitiveIntent::OutOfDomain) {
        candidate_set.push(CognitiveIntent::OutOfDomain);
    }

    // Strict domain isolation gate: never allow cross-domain intents to leak into an isolated domain
    match sym.domain {
        DomainId::Jokiin => {
            candidate_set.retain(|&it| !is_trading_domain_intent(it));
        }
        DomainId::Trading => {
            candidate_set.retain(|&it| !is_joki_domain_intent(it));
        }
        DomainId::General => {}
    }
    if candidate_set.is_empty() {
        candidate_set.push(CognitiveIntent::ClarifyAmbiguous);
    }

    let word_count = frame.normalized_text.split_whitespace().count();
    let has_substantive_second_clause = frame.clauses.len() >= 2 && word_count >= 5;

    let mut raw_logits: Vec<(CognitiveIntent, f32, f32, f32)> = Vec::new();
    for it in candidate_set {
        // SecurityThreat MUST be backed by verified symbolic pre-classifier safety rules, never neural false positives
        if it == CognitiveIntent::SecurityThreat && !sym.blocked_by_safety {
            continue;
        }
        let p_neural = neural_score_map.get(&it).copied().unwrap_or(0.01);
        let s_sym = sym.intent_scores.get(&it).copied().unwrap_or(0.0);

        let log_prior = p_neural.max(0.005).ln();
        let sym_llr = s_sym * 6.0;
        let ood_llr = if it == CognitiveIntent::OutOfDomain && ood_evidence {
            if cross_domain_blocked { 9.0 } else { 6.5 }
        } else if it == CognitiveIntent::OutOfDomain
            && s_sym < 0.5
            && (sym.has_verified_domain_grounding || has_domain_anchor || is_social)
        {
            -3.5
        } else {
            0.0
        };
        let unclear_typo = frame
            .typo_analysis
            .as_ref()
            .is_some_and(|t| t.confidence == InterpretationConfidence::Low && t.needs_clarification);
        let clarify_llr = if it == CognitiveIntent::ClarifyAmbiguous
            && (!frame.unknown_tokens.is_empty() || unclear_typo)
        {
            4.2
        } else {
            0.0
        };
        let greeting_llr = if it == CognitiveIntent::JokiGreeting
            && (has_substantive_second_clause || word_count > 6 || !sym.intent_scores.is_empty())
        {
            -3.5
        } else {
            0.0
        };

        let log_e = log_prior + sym_llr + ood_llr + clarify_llr + greeting_llr;
        raw_logits.push((it, p_neural, s_sym, log_e));
    }

    let max_e = raw_logits.iter().map(|x| x.3).fold(f32::NEG_INFINITY, f32::max);
    let exp_scores: Vec<f32> = raw_logits.iter().map(|x| (x.3 - max_e).exp()).collect();
    let sum_exp: f32 = exp_scores.iter().sum::<f32>().max(1e-6);

    for ((it, p_neural, s_sym, _), e_val) in raw_logits.into_iter().zip(exp_scores) {
        let posterior = (e_val / sum_exp).clamp(0.01, 0.99);
        let status = if it == CognitiveIntent::OutOfDomain
            || it == CognitiveIntent::ClarifyAmbiguous
            || (sym.dominant_status == EpistemicStatus::Unknown && s_sym > 0.5)
        {
            EpistemicStatus::Unknown
        } else if s_sym > 0.5 {
            sym.dominant_status
        } else if posterior < 0.48 || neural.max_proto_cos < 0.45 {
            EpistemicStatus::UncertainHypothesis
        } else {
            EpistemicStatus::VerifiedFact
        };
        let mut sec_intents: Vec<CognitiveIntent> = neural
            .multi_intents
            .iter()
            .map(|(m, _)| *m)
            .filter(|&m| m != it && m.belongs_to_domain(sym.domain) && m != CognitiveIntent::SecurityThreat)
            .collect();
        // Include verified multi-intent symbolic goals (`s >= 0.55`) so multi-intent synthesis covers all sub-questions
        for (&sym_it, &sym_sc) in &sym.intent_scores {
            if sym_it != it
                && sym_sc >= 0.55
                && sym_it.belongs_to_domain(sym.domain)
                && !sec_intents.contains(&sym_it)
            {
                sec_intents.push(sym_it);
            }
        }
        candidates.push(Hypothesis {
            intent: it,
            secondary_intents: sec_intents,
            dialogue_act,
            dialogue_act_prob,
            neural_prob: p_neural,
            symbolic_score: s_sym,
            semantic_cos: neural.max_proto_cos,
            ood_energy: neural.ood_energy,
            posterior,
            status,
            conclusions: sym.conclusions.clone(),
            clarification_needed: false,
        });
    }

    candidates.sort_by(|a, b| b.posterior.total_cmp(&a.posterior));
    candidates.truncate(budget.max_hypotheses());

    if candidates.len() >= 2
        && candidates[0].symbolic_score < 0.70
        && (candidates[0].posterior - candidates[1].posterior) < 0.08
        && sym.conclusions.is_empty()
        && frame.facets.is_empty()
        && !matches!(
            candidates[0].intent,
            CognitiveIntent::JokiGreeting | CognitiveIntent::CasualSmalltalk | CognitiveIntent::OutOfDomain
        )
    {
        candidates[0].clarification_needed = true;
    }

    candidates
}
