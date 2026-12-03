#![forbid(unsafe_code)]

pub mod constraint_solver;
pub mod epistemic;
pub mod graph;
pub mod probabilistic;
pub mod qualitative_planner;
pub mod symbolic;

pub use constraint_solver::{ConstraintSolution, solve_constraints};
pub use epistemic::{EpistemicPlan, run_epistemic_verification};
pub use graph::{KnowledgeEdge, KnowledgeGraph, RelationType};
pub use probabilistic::{rank_hypotheses, route_domain};
pub use qualitative_planner::{QualitativePlanResult, plan_qualitative_reasoning};
pub use symbolic::{SymbolicEvaluation, evaluate_symbolic};

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{CognitiveIntent, DomainId, EpistemicStatus, ThinkingBudget};
    use aether_domains::sample_simulation_trades;
    use aether_domains::evaluate_trades_deterministic;
    use aether_linguistics::parse_semantic_frame;
    use aether_memory::CognitiveSessionState;

    #[test]
    fn forward_chains_dp_and_tomorrow_schedule_cleanly() {
        let kg = KnowledgeGraph::with_official_ground_truth();
        let sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        let frame = parse_semantic_frame("Kalau aku bayar setengah sekarang, tugasnya bisa mulai besok?");
        let ev = evaluate_symbolic(&frame, &kg, &sess, None, ThinkingBudget::Deep);
        assert!(ev.intent_scores.contains_key(&CognitiveIntent::JokiPaymentPolicy));
        assert!(ev.conclusions.iter().any(|c| c.statement.contains("UNKNOWN") && c.statement.contains("Mayar")));
        assert!(ev.inference_steps >= 2);
    }

    #[test]
    fn refuses_fake_trading_stats_when_data_empty_and_computes_real_stats_when_present() {
        let kg = KnowledgeGraph::with_official_ground_truth();
        let sess = CognitiveSessionState::new(DomainId::Trading, "u1", "s1");
        let frame = parse_semantic_frame("Bandingkan performa sesi London, New York, dan Asia.");
        let empty = evaluate_trades_deterministic(&[], 10_000.0);
        let ev_empty = evaluate_symbolic(&frame, &kg, &sess, Some(&empty), ThinkingBudget::Standard);
        assert_eq!(ev_empty.dominant_status, EpistemicStatus::Unknown);

        let trades = sample_simulation_trades();
        let rep = evaluate_trades_deterministic(&trades, 10_000.0);
        let ev_full = evaluate_symbolic(&frame, &kg, &sess, Some(&rep), ThinkingBudget::Standard);
        assert_eq!(ev_full.dominant_status, EpistemicStatus::DeterministicToolResult);
        assert!(ev_full.conclusions[0].statement.contains("LONDON"));
    }
}
