#![forbid(unsafe_code)]

use aether_core::{
    ConstraintSpec, DerivedConclusion, DomainId, EntityKind, EpistemicGrade, EpistemicStatus, QueryFacet,
    SemanticFrame, ThinkingBudget,
};
use aether_memory::CognitiveSessionState;

#[derive(Debug, Clone, Default)]
pub struct ConstraintSolution {
    pub conclusions: Vec<DerivedConclusion>,
    pub steps_executed: usize,
    pub constraints_solved: usize,
    pub contradictions_found: usize,
    pub requires_deeper_budget: bool,
    pub derived_unit_price: Option<u64>,
    pub derived_min_vol: Option<u64>,
    pub derived_req_vol: Option<u64>,
    pub derived_budget: Option<u64>,
    pub derived_final_cost: Option<u64>,
    pub budget_sufficient: Option<bool>,
}

fn format_idr(amount: u64) -> String {
    let s = amount.to_string();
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

/// Multi-hop Constraint Propagation & Contradiction Solver (Reasoning Beyond Classification).
/// Dynamically combines arbitrary novel premises from `frame` and active `session` working memory
/// under the depth budget specified by `ThinkingBudget`.
pub fn solve_constraints(
    frame: &SemanticFrame,
    session: &CognitiveSessionState,
    budget: ThinkingBudget,
) -> ConstraintSolution {
    let mut sol = ConstraintSolution::default();
    let max_depth = budget.max_inference_depth();

    // Never re-trigger prior working-memory calculations on bare social/correction/complaint/topic-switch turns
    if frame.constraints.is_empty()
        && (frame
            .discourse
            .hint_dialogue_act
            .is_some_and(|a| a.is_social_or_discourse())
            || frame.discourse.is_topic_switch
            || frame.discourse.is_self_correction)
    {
        return sol;
    }

    let active_joki_svc_count = frame
        .entities
        .iter()
        .filter(|e| !e.negated && e.kind == EntityKind::JokiService)
        .count();
    let has_makalah = frame
        .entities
        .iter()
        .any(|e| !e.negated && e.kind == EntityKind::JokiService && e.value == "makalah")
        || (active_joki_svc_count == 0 && session.active_service.as_deref() == Some("makalah"));

    let mut unit_price = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::UnitPriceIdr(v) => Some(*v),
        _ => None,
    });
    let mut min_vol = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::MinimumVolume(v) => Some(*v),
        _ => None,
    });
    let req_vol = frame
        .constraints
        .iter()
        .find_map(|c| match c {
            ConstraintSpec::VolumeCount(v) => Some(*v),
            _ => None,
        })
        .or(session.working.active_requested_volume);
    let budget_idr = frame
        .constraints
        .iter()
        .find_map(|c| match c {
            ConstraintSpec::BudgetIdr(v) => Some(*v),
            _ => None,
        })
        .or(session.working.active_budget_idr);
    let discount_pct = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::DiscountPercent(p) => Some(*p),
        _ => None,
    });

    // Inherit active premises from working memory when the user revises one premise in a follow-up turn
    if unit_price.is_none() {
        unit_price = session.working.active_unit_price;
    }
    if min_vol.is_none() {
        min_vol = session.working.active_min_volume;
    }
    // Retrieve verified catalog defaults for Makalah ONLY when Makalah is the sole service requested
    if has_makalah && active_joki_svc_count <= 1 && unit_price.is_none() && (req_vol.is_some() || budget_idr.is_some()) {
        unit_price = Some(2_000);
        if min_vol.is_none() {
            min_vol = Some(10);
        }
    }

    sol.derived_unit_price = unit_price;
    sol.derived_min_vol = min_vol;
    sol.derived_req_vol = req_vol;
    sol.derived_budget = budget_idr;

    let constraint_count = usize::from(unit_price.is_some())
        + usize::from(min_vol.is_some())
        + usize::from(req_vol.is_some())
        + usize::from(budget_idr.is_some())
        + usize::from(discount_pct.is_some());

    // Multi-constraint pricing / minimum / budget problem
    if let Some(up) = unit_price
        && (min_vol.is_some() || req_vol.is_some())
    {
        // Depth 1 (FAST): Only immediate single-fact multiplication without minimum-order or budget propagation
        sol.steps_executed += 1;
        sol.constraints_solved += 1;

        if max_depth <= 1 {
            if constraint_count >= 3 {
                sol.requires_deeper_budget = true;
            }
            if let Some(rv) = req_vol {
                let naive = up.saturating_mul(rv);
                sol.derived_final_cost = Some(naive);
                sol.conclusions.push(DerivedConclusion::with_provenance(
                    format!(
                        "Estimasi awal untuk {rv} unit dengan tarif {} per unit adalah {}.",
                        format_idr(up),
                        format_idr(naive)
                    ),
                    EpistemicStatus::UncertainHypothesis,
                    EpistemicGrade::Assumed,
                    vec!["CS_STEP1_SHALLOW_ESTIMATE".into()],
                    vec!["premise_unit_price".into()],
                    vec!["premise_arithmetic".into()],
                    vec![QueryFacet::VolumeCalculation, QueryFacet::ServicePrice],
                    0.65,
                ));
            }
            return sol;
        }

        // Depth 2 (STANDARD): Apply minimum order floor constraint
        sol.steps_executed += 1;
        let mv = min_vol.unwrap_or(1);
        let rv = req_vol.unwrap_or(mv);
        let effective_qty = rv.max(mv);
        let min_total = up.saturating_mul(mv);
        let gross_total = up.saturating_mul(effective_qty);
        let under_min = min_vol.is_some() && rv < mv;
        sol.constraints_solved += usize::from(min_vol.is_some()) + usize::from(req_vol.is_some());

        if max_depth == 2 && (budget_idr.is_some() || discount_pct.is_some()) {
            sol.requires_deeper_budget = true;
            sol.derived_final_cost = Some(gross_total);
            sol.conclusions.push(DerivedConclusion::with_provenance(
                if under_min {
                    format!(
                        "Tarif {} per unit dengan minimum {mv} unit menghasilkan transaksi minimum {}. Kebutuhan {rv} unit masih di bawah batas minimum.",
                        format_idr(up),
                        format_idr(min_total)
                    )
                } else {
                    format!(
                        "Untuk {effective_qty} unit dengan tarif {} per unit, total dasar adalah {}.",
                        format_idr(up),
                        format_idr(gross_total)
                    )
                },
                EpistemicStatus::DerivedConclusion,
                if under_min { EpistemicGrade::Conflicted } else { EpistemicGrade::Inferred },
                vec!["CS_STEP1_UNIT_COST".into(), "CS_STEP2_MIN_FLOOR".into()],
                vec!["premise_unit_price".into(), "premise_min_volume".into()],
                vec!["https://jokiin.my.id/#harga".into()],
                vec![QueryFacet::VolumeCalculation, QueryFacet::ServicePrice],
                0.86,
            ));
            return sol;
        }

        // Depth >= 4 (DEEP / EXTENDED): Full multi-hop constraint propagation + discount + budget satisfiability & contradiction resolution
        sol.steps_executed += 1;
        let mut rule_ids = vec!["CS_STEP1_UNIT_COST".into(), "CS_STEP2_MIN_FLOOR".into()];
        let mut evidence_ids = vec!["premise_unit_price".into()];
        if min_vol.is_some() {
            evidence_ids.push("premise_min_volume".into());
        }
        if req_vol.is_some() {
            evidence_ids.push("premise_requested_volume".into());
        }

        let final_cost = if let Some(dp) = discount_pct {
            sol.steps_executed += 1;
            sol.constraints_solved += 1;
            rule_ids.push("CS_STEP3_DISCOUNT_APPLY".into());
            evidence_ids.push("premise_discount".into());
            ((gross_total as f64) * (1.0 - f64::from(dp) / 100.0)).round() as u64
        } else {
            gross_total
        };
        sol.derived_final_cost = Some(final_cost);

        let mut parts: Vec<String> = Vec::new();
        if under_min {
            sol.contradictions_found += 1;
            parts.push(format!(
                "Berdasarkan tarif {} per unit dan ketentuan minimum {mv} unit, nilai transaksi minimum adalah {} (kebutuhan {rv} unit berada di bawah batas minimum sehingga tetap mengacu minimal {mv} unit).",
                format_idr(up),
                format_idr(min_total)
            ));
        } else {
            parts.push(format!(
                "Dengan tarif {} per unit untuk {effective_qty} unit, total biaya adalah {}.",
                format_idr(up),
                format_idr(gross_total)
            ));
        }

        if let Some(dp) = discount_pct {
            parts.push(format!(
                "Setelah diskon {dp:.0}%, total biaya menjadi {}.",
                format_idr(final_cost)
            ));
        }

        if let Some(b) = budget_idr {
            sol.steps_executed += 1;
            sol.constraints_solved += 1;
            rule_ids.push("CS_STEP4_BUDGET_SATISFIABILITY".into());
            evidence_ids.push("premise_budget".into());
            if b < final_cost {
                sol.contradictions_found += 1;
                sol.budget_sufficient = Some(false);
                let gap = final_cost - b;
                rule_ids.push("CS_CONTRADICTION_BUDGET_SHORTFALL".into());
                parts.push(format!(
                    "Budget {} belum memenuhi ketentuan minimum {}; masih kurang {}.",
                    format_idr(b),
                    format_idr(final_cost),
                    format_idr(gap)
                ));
            } else {
                sol.budget_sufficient = Some(true);
                let surplus = b - final_cost;
                let max_units = b.checked_div(up).unwrap_or(effective_qty);
                parts.push(format!(
                    "Budget {} mencukupi total {} dengan sisa {} (secara nominal cukup hingga maksimal {max_units} unit pada tarif standar).",
                    format_idr(b),
                    format_idr(final_cost),
                    format_idr(surplus)
                ));
            }
        }

        sol.conclusions.push(DerivedConclusion::with_provenance(
            parts.join(" "),
            EpistemicStatus::DeterministicToolResult,
            if sol.contradictions_found > 0 { EpistemicGrade::Conflicted } else { EpistemicGrade::Inferred },
            rule_ids,
            evidence_ids,
            vec!["https://jokiin.my.id/#harga".into()],
            vec![QueryFacet::VolumeCalculation, QueryFacet::BudgetTradeoff, QueryFacet::ServicePrice],
            0.99,
        ));
    }

    // Extended multi-step Trading consecutive-loss compounding check
    let cap = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::CapitalAmount(a) => Some(*a),
        _ => None,
    });
    let risk_pct = frame.constraints.iter().find_map(|c| match c {
        ConstraintSpec::RiskPercent(p) => Some(*p),
        _ => None,
    });
    if session.domain != DomainId::Jokiin
        && let (Some(c_amt), Some(rp)) = (cap, risk_pct)
        && max_depth >= 4
    {
        // Detect consecutive loss count if user asks e.g. "kalau rugi 3 kali beruntun"
        let toks: Vec<&str> = frame.normalized_text.split_whitespace().collect();
        let consec_losses = toks.windows(2).find_map(|w| {
            if matches!(w[1], "kali" | "x" | "loss" | "trade") {
                w[0].parse::<u32>().ok().filter(|&n| (2..=20).contains(&n))
            } else {
                None
            }
        });
        if let Some(k) = consec_losses
            && (frame.affirmative_text.contains("rugi")
                || frame.affirmative_text.contains("loss")
                || frame.affirmative_text.contains("kalah")
                || frame.affirmative_text.contains("beruntun"))
        {
            sol.steps_executed += 2;
            sol.constraints_solved += 3;
            let fixed_loss = c_amt * (f64::from(rp) / 100.0) * f64::from(k);
            let fixed_rem = (c_amt - fixed_loss).max(0.0);
            let comp_rem = c_amt * (1.0 - f64::from(rp) / 100.0).powi(k as i32);
            let comp_loss = c_amt - comp_rem;
            sol.conclusions.push(DerivedConclusion::with_provenance(
                format!(
                    "Jika terjadi {k} kali rugi beruntun dengan risiko {rp:.2}% dari modal ${c_amt:.2}: pada risiko tetap (fixed fractional awal) total rugi ${fixed_loss:.2} (sisa ekuitas ${fixed_rem:.2}); pada risiko majemuk (compounding) total rugi ${comp_loss:.2} (sisa ekuitas ${comp_rem:.2})."
                ),
                EpistemicStatus::DeterministicToolResult,
                EpistemicGrade::Inferred,
                vec![
                    "CS_TRADE_RISK_BASE".into(),
                    "CS_TRADE_CONSECUTIVE_LOSS_COMPOUND".into(),
                ],
                vec!["premise_capital".into(), "premise_risk_pct".into()],
                vec!["trading_risk_math".into()],
                vec![],
                1.0,
            ));
        }
    }

    sol
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_linguistics::parse_semantic_frame;

    #[test]
    fn solves_novel_four_fact_minimum_budget_contradiction_at_deep_budget() {
        let sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        let frame = parse_semantic_frame(
            "Harga layanan adalah Rp2.000 per lembar, minimal 10 lembar. Aku butuh 8 lembar dan budgetku Rp15.000, cukup gak?",
        );
        let fast = solve_constraints(&frame, &sess, ThinkingBudget::Fast);
        let deep = solve_constraints(&frame, &sess, ThinkingBudget::Deep);

        assert!(fast.requires_deeper_budget);
        assert!(fast.budget_sufficient.is_none());

        assert_eq!(deep.derived_final_cost, Some(20_000));
        assert_eq!(deep.budget_sufficient, Some(false));
        assert!(deep.contradictions_found >= 2);
        let txt = &deep.conclusions[0].statement;
        assert!(txt.contains("Rp20.000") && txt.contains("Rp15.000") && txt.contains("Rp5.000"));
    }

    #[test]
    fn solves_unseen_numbers_and_discount_dynamically() {
        let sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        let frame = parse_semantic_frame(
            "Misalkan tarif Rp3.500 per halaman minimal 12 halaman, dapat diskon 10%, aku butuh 10 halaman dan punya dana Rp40.000. Cukup?",
        );
        let deep = solve_constraints(&frame, &sess, ThinkingBudget::Deep);
        // min 12 * 3500 = 42000; -10% = 37800 <= 40000 (surplus Rp2.200)
        assert_eq!(deep.derived_final_cost, Some(37_800));
        assert_eq!(deep.budget_sufficient, Some(true));
        assert!(deep.conclusions[0].statement.contains("Rp37.800"));
        assert!(deep.conclusions[0].statement.contains("Rp2.200"));
    }
}
