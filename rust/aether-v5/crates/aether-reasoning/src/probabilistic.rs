#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, DialogueAct, DomainId, EmotionalTone, EpistemicStatus, Hypothesis,
    InterpretationConfidence, SemanticFrame, ThinkingBudget,
};
use aether_neural::model::NeuralInference;
use crate::symbolic::SymbolicEvaluation;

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
    let is_social = dialogue_act.is_social_or_discourse() && sym.conclusions.is_empty() && frame.facets.is_empty();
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
    let has_broad_domain_anchor = frame.normalized_text.split_whitespace().any(|t| {
        matches!(
            t,
            "jokiin"
                | "joki"
                | "mayar"
                | "qris"
                | "order"
                | "pesanan"
                | "revisi"
                | "refund"
                | "garansi"
                | "penipu"
                | "trading"
                | "trade"
                | "forex"
                | "ekuitas"
                | "turnitin"
                | "makalah"
                | "skripsi"
        )
    });

    // Multi-signal OOD gate: never misclassify valid social dialogue acts as OutOfDomain!
    let ood_evidence = !sym.has_verified_domain_grounding
        && !is_social
        && frame.unknown_tokens.is_empty()
        && !has_broad_domain_anchor
        && (neural.is_ood_neural
            || (sym_empty && neural_is_specific_domain && neural.max_proto_cos < 0.97))
        && neural.primary_intent != CognitiveIntent::JokiGreeting
        && neural.primary_intent != CognitiveIntent::CasualSmalltalk;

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
        let p_neural = neural_score_map.get(&it).copied().unwrap_or(0.01);
        let s_sym = sym.intent_scores.get(&it).copied().unwrap_or(0.0);

        let log_prior = p_neural.max(0.005).ln();
        let sym_llr = s_sym * 6.0;
        let ood_llr = if it == CognitiveIntent::OutOfDomain && ood_evidence {
            5.0
        } else if it == CognitiveIntent::OutOfDomain
            && s_sym < 0.5
            && (sym.has_verified_domain_grounding || has_broad_domain_anchor || is_social)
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
            .filter(|&m| m != it)
            .collect();
        // Include verified multi-intent symbolic goals (`s >= 0.70`) so multi-intent recall & F1 reflect full clause composition
        for (&sym_it, &sym_sc) in &sym.intent_scores {
            if sym_it != it && sym_sc >= 0.70 && !sec_intents.contains(&sym_it) {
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
