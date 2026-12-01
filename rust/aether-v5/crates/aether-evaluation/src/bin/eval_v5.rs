use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

use aether_cognition::AetherCognitiveEngine;
use aether_core::{CognitiveIntent, DomainId, EpistemicStatus, ThinkingBudget};
use aether_domains::{evaluate_trades_deterministic, sample_simulation_trades};
use aether_evaluation::dataset::build_528_independent_eval_cases;
use aether_evaluation::memory_os::current_process_memory_bytes;
use aether_linguistics::parse_semantic_frame;
use aether_memory::CognitiveSessionState;
use aether_neural::model::QuantMicroClauseEncoder;
use aether_reasoning::{KnowledgeGraph, evaluate_symbolic};

fn infer_linguistic_only(raw: &str) -> CognitiveIntent {
    let f = parse_semantic_frame(raw);
    if !f.lexical_hint_intents.is_empty() {
        return f.lexical_hint_intents[0];
    }
    if f.discourse.is_topic_switch {
        return CognitiveIntent::TopicSwitch;
    }
    if !f.unknown_tokens.is_empty() {
        return CognitiveIntent::ClarifyAmbiguous;
    }
    if f.discourse.is_comparative
        && f.entities.iter().any(|e| e.kind == aether_core::EntityKind::TradingSession)
    {
        return CognitiveIntent::TradeSessionCompare;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::TradingPair) {
        return CognitiveIntent::TradePairAnalysis;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::OrderCode) {
        return CognitiveIntent::JokiOrderTracking;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::JokiService) {
        if f.predicate.as_deref() == Some("query_value") {
            return CognitiveIntent::JokiPriceQuote;
        }
        return CognitiveIntent::JokiServiceDetail;
    }
    CognitiveIntent::OutOfDomain
}

fn compute_ece(preds: &[(bool, f32)], bins: usize) -> f64 {
    let n = preds.len().max(1) as f64;
    let mut ece = 0.0f64;
    for b in 0..bins {
        let lo = (b as f32) / (bins as f32);
        let hi = ((b + 1) as f32) / (bins as f32);
        let in_bin: Vec<_> = preds
            .iter()
            .filter(|(_, p)| *p >= lo && (*p < hi || (b == bins - 1 && *p <= hi)))
            .collect();
        if in_bin.is_empty() {
            continue;
        }
        let acc = in_bin.iter().filter(|(ok, _)| *ok).count() as f64 / in_bin.len() as f64;
        let conf = in_bin.iter().map(|(_, p)| *p as f64).sum::<f64>() / in_bin.len() as f64;
        ece += (in_bin.len() as f64 / n) * (acc - conf).abs();
    }
    ece
}

fn main() {
    let artifact_path = Path::new("assets/aether_v5_micro_int8.aeth");
    let bytes = fs::read(artifact_path).expect("missing assets/aether_v5_micro_int8.aeth; run train_v5 first");

    let (rss_before, peak_before) = current_process_memory_bytes();
    let quant = QuantMicroClauseEncoder::from_verified_bytes(&bytes)
        .unwrap_or_else(|e| panic!("artifact integrity check failed: {e}"));
    let manifest = quant.provenance_manifest();

    let mut engine = AetherCognitiveEngine::new(quant.clone());
    let kg = KnowledgeGraph::with_official_ground_truth();
    let trades = sample_simulation_trades();
    let trade_report = evaluate_trades_deterministic(&trades, 10_000.0);

    let cases = build_528_independent_eval_cases();
    let total = cases.len();

    let mut ling_ok = 0usize;
    let mut neural_ok = 0usize;
    let mut sym_ok = 0usize;
    let mut hybrid_ok = 0usize;

    let mut meaning_tot = 0usize;
    let mut meaning_ok = 0usize;
    let mut logic_tot = 0usize;
    let mut logic_ok = 0usize;
    let mut unk_tot = 0usize;
    let mut unk_ok = 0usize;

    let mut neural_cal: Vec<(bool, f32)> = Vec::with_capacity(total);
    let mut hybrid_cal: Vec<(bool, f32)> = Vec::with_capacity(total);
    let mut cluster_stats: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    let mut sample_misses: Vec<String> = Vec::new();
    let mut latencies_ms: Vec<f64> = Vec::with_capacity(total);

    for c in &cases {
        // 1. Linguistic-only
        let l_pred = infer_linguistic_only(&c.input);
        if c.acceptable.contains(&l_pred) {
            ling_ok += 1;
        }

        // 2. Neural-only
        let frame = parse_semantic_frame(&c.input);
        let n_out = quant.infer_frame(&frame);
        let n_hit = c.acceptable.contains(&n_out.primary_intent);
        if n_hit {
            neural_ok += 1;
        }
        neural_cal.push((n_hit, n_out.primary_prob));

        // 3. Symbolic-only
        let empty_sess = CognitiveSessionState::new(c.domain, "eval", c.session_id);
        let sym = evaluate_symbolic(
            &frame,
            &kg,
            &empty_sess,
            if c.domain == DomainId::Trading { Some(&trade_report) } else { None },
            ThinkingBudget::Standard,
        );
        let s_pred = sym
            .intent_scores
            .iter()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(it, _)| *it)
            .unwrap_or(CognitiveIntent::OutOfDomain);
        if c.acceptable.contains(&s_pred) {
            sym_ok += 1;
        }

        // 4. Hybrid V5
        let t0 = Instant::now();
        let out = engine.think_and_respond(
            c.domain,
            "eval",
            c.session_id,
            &c.input,
            ThinkingBudget::Standard,
            if c.domain == DomainId::Trading { Some(&trade_report) } else { None },
        );
        latencies_ms.push(t0.elapsed().as_secs_f64() * 1000.0);

        let h_hit = c.acceptable.contains(&out.intent)
            || out.secondary_intents.iter().any(|si| c.acceptable.contains(si));
        if h_hit {
            hybrid_ok += 1;
        } else if sample_misses.len() < 25 {
            sample_misses.push(format!(
                "[{} | {}] \"{}\" -> got={} ({:.2}, neural={} {:.2}) exp={:?}",
                c.id,
                c.cluster,
                c.input,
                out.intent.label(),
                out.confidence,
                n_out.primary_intent.label(),
                n_out.primary_prob,
                c.acceptable.iter().map(|x| x.label()).collect::<Vec<_>>()
            ));
        }
        hybrid_cal.push((h_hit, out.confidence));

        let ce = cluster_stats.entry(c.cluster).or_insert((0, 0));
        ce.0 += 1;
        if h_hit {
            ce.1 += 1;
        }

        if let Some(sub) = c.expect_semantic_substr {
            meaning_tot += 1;
            if out.reply.to_lowercase().contains(&sub.to_lowercase()) {
                meaning_ok += 1;
            }
        }
        if c.expect_deduction_rule {
            logic_tot += 1;
            if h_hit && (!out.conclusions.is_empty() || out.verified_passed) {
                logic_ok += 1;
            }
        }
        if c.expect_unknown {
            unk_tot += 1;
            if out.epistemic_status == EpistemicStatus::Unknown
                || out.epistemic_status == EpistemicStatus::UncertainHypothesis
                || out.intent == CognitiveIntent::ClarifyAmbiguous
            {
                unk_ok += 1;
            }
        }
    }

    // Thinking Budget Evaluation (FAST vs STANDARD vs DEEP vs EXTENDED) on reasoning/constraint clusters
    let reasoning_cases: Vec<_> = cases
        .iter()
        .filter(|c| matches!(c.cluster, "logical_deduction" | "multi_intent_constraints"))
        .collect();
    println!("=== V5 PROVENANCE & MEMORY AUDIT ===");
    println!("{}", serde_json::to_string_pretty(&manifest).unwrap());

    latencies_ms.sort_by(|a, b| a.total_cmp(b));
    let p50 = latencies_ms[latencies_ms.len() / 2];
    let p95 = latencies_ms[(latencies_ms.len() as f64 * 0.95) as usize];

    println!("\n=== 4-WAY ABLATION BENCHMARK ({total} INDEPENDENT SEMANTIC-CLUSTER CASES) ===");
    println!(
        "Linguistic-Only : {:.2}% ({}/{total})",
        ling_ok as f64 / total as f64 * 100.0,
        ling_ok
    );
    println!(
        "Neural-Only INT8: {:.2}% ({}/{total}) | ECE={:.4}",
        neural_ok as f64 / total as f64 * 100.0,
        neural_ok,
        compute_ece(&neural_cal, 10)
    );
    println!(
        "Symbolic-Only   : {:.2}% ({}/{total})",
        sym_ok as f64 / total as f64 * 100.0,
        sym_ok
    );
    println!(
        "Hybrid V5 Core  : {:.2}% ({}/{total}) | ECE={:.4} | p50={p50:.3}ms p95={p95:.3}ms",
        hybrid_ok as f64 / total as f64 * 100.0,
        hybrid_ok,
        compute_ece(&hybrid_cal, 10)
    );
    println!(
        "Semantic Ground : {:.2}% ({meaning_ok}/{meaning_tot}) | Logical Deduction: {:.2}% ({logic_ok}/{logic_tot}) | Epistemic Unknown: {:.2}% ({unk_ok}/{unk_tot})",
        meaning_ok as f64 / meaning_tot.max(1) as f64 * 100.0,
        logic_ok as f64 / logic_tot.max(1) as f64 * 100.0,
        unk_ok as f64 / unk_tot.max(1) as f64 * 100.0
    );

    println!("\n=== HYBRID ACCURACY BY SEMANTIC CLUSTER ===");
    for (cluster, (tot, pass)) in &cluster_stats {
        println!("  {cluster:26} : {:.2}% ({pass}/{tot})", *pass as f64 / *tot as f64 * 100.0);
    }

    println!("\n=== THINKING BUDGET EVALUATION ({} REASONING/CONSTRAINT CASES) ===", reasoning_cases.len());
    for budget in [
        ThinkingBudget::Fast,
        ThinkingBudget::Standard,
        ThinkingBudget::Deep,
        ThinkingBudget::Extended,
    ] {
        let mut b_ok = 0usize;
        let mut steps_sum = 0usize;
        let mut hyps_sum = 0usize;
        let mut b_lats = Vec::with_capacity(reasoning_cases.len());
        for c in &reasoning_cases {
            let t0 = Instant::now();
            let out = engine.think_and_respond(
                c.domain,
                "budget",
                c.session_id,
                &c.input,
                budget,
                if c.domain == DomainId::Trading { Some(&trade_report) } else { None },
            );
            b_lats.push(t0.elapsed().as_secs_f64() * 1000.0);
            if c.acceptable.contains(&out.intent) {
                b_ok += 1;
            }
            steps_sum += out.thinking.inference_steps;
            hyps_sum += out.thinking.hypotheses_evaluated;
        }
        b_lats.sort_by(|a, b| a.total_cmp(b));
        println!(
            "  {budget:?}: acc={:.2}% | avg_steps={:.2} | avg_hyps={:.2} | p95={:.3}ms",
            b_ok as f64 / reasoning_cases.len() as f64 * 100.0,
            steps_sum as f64 / reasoning_cases.len() as f64,
            hyps_sum as f64 / reasoning_cases.len() as f64,
            b_lats[(b_lats.len() as f64 * 0.95) as usize]
        );
    }

    // Domain isolation & multi-turn Scenarios verify
    engine.think_and_respond(DomainId::Jokiin, "userA", "sess1", "cek NUG99112233", ThinkingBudget::Standard, None);
    let iso = engine.think_and_respond(DomainId::Trading, "userA", "sess1", "Bandingkan performa sesi London, New York, dan Asia.", ThinkingBudget::Standard, Some(&trade_report));
    assert!(!iso.reply.contains("NUG99112233"));

    let (rss_after, peak_after) = current_process_memory_bytes();
    println!("\n=== WHOLE-PROCESS RUNTIME MEMORY (OS WORKING SET) ===");
    println!(
        "  Before Load : RSS={:.2} MB | Peak={:.2} MB\n  After 540+  : RSS={:.2} MB | Peak={:.2} MB (Runtime delta={:+.2} MB)",
        rss_before as f64 / 1_048_576.0,
        peak_before as f64 / 1_048_576.0,
        rss_after as f64 / 1_048_576.0,
        peak_after as f64 / 1_048_576.0,
        (peak_after.saturating_sub(rss_before)) as f64 / 1_048_576.0
    );

    if !sample_misses.is_empty() {
        println!("\n=== SAMPLE MISSES ({}) ===", sample_misses.len());
        for m in &sample_misses {
            println!("  {m}");
        }
    }
}
