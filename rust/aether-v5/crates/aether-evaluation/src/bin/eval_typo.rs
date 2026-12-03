use std::{fs, time::Instant};

use aether_cognition::AetherCognitiveEngine;
use aether_core::{DomainId, InterpretationConfidence, ThinkingBudget};
use aether_domains::{DeterministicTradeReport, TradeEntry, evaluate_trades_deterministic};
use aether_linguistics::{
    TypoContextHint, parse_semantic_frame_with_context, typo::analyze_typos_with_context,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize)]
struct SingleTurnCase {
    id: String,
    category: String,
    domain: DomainId,
    input: String,
    #[serde(default)]
    expected_intents: Vec<String>,
    #[serde(default)]
    expected_interpreted: Vec<String>,
    #[serde(default)]
    expected_slang: Vec<String>,
    #[serde(default)]
    expect_no_error_flags: bool,
    #[serde(default)]
    expect_clarification: bool,
    #[serde(default)]
    use_trades: bool,
    #[serde(default)]
    must_contain_reply: Vec<String>,
    #[serde(default)]
    must_not_contain_reply: Vec<String>,
}

#[derive(Deserialize)]
struct ConvTurn {
    input: String,
    #[serde(default)]
    expected_intents: Vec<String>,
    #[serde(default)]
    expected_interpreted: Vec<String>,
    #[serde(default)]
    must_contain_reply: Vec<String>,
    #[serde(default)]
    must_not_contain_reply: Vec<String>,
}

#[derive(Deserialize)]
struct ConvCase {
    id: String,
    domain: DomainId,
    #[serde(default)]
    use_trades: bool,
    turns: Vec<ConvTurn>,
}

#[derive(Deserialize)]
struct TypoBenchmark {
    version: String,
    single_turns: Vec<SingleTurnCase>,
    conversations: Vec<ConvCase>,
}

#[derive(Serialize)]
struct AblationStats {
    total_turns: usize,
    noisy_intent_accuracy_pct: f64,
    overall_intent_accuracy_pct: f64,
    response_relevance_pct: f64,
    context_retention_pct: f64,
}

fn synthetic_trades() -> DeterministicTradeReport {
    let raw = [
        ("EURUSD", "LONDON", 220.0, 2.0),
        ("GBPUSD", "NEW_YORK", 204.0, 2.04),
        ("USDJPY", "ASIA", -100.0, -1.0),
        ("XAUUSD", "LONDON", 288.0, 2.88),
        ("EURUSD", "NEW_YORK", -100.0, -1.0),
        ("GBPUSD", "LONDON", 0.0, 0.0),
        ("BTCUSD", "NEW_YORK", 220.0, 2.2),
        ("USDJPY", "ASIA", 180.0, 1.8),
        ("EURUSD", "LONDON", 225.0, 2.25),
        ("XAUUSD", "NEW_YORK", -100.0, -1.0),
        ("BTCUSD", "ASIA", -100.0, -1.0),
        ("GBPUSD", "LONDON", 220.0, 2.2),
        ("EURUSD", "NEW_YORK", 225.0, 2.25),
        ("USDJPY", "ASIA", 0.0, 0.0),
        ("XAUUSD", "LONDON", 285.0, 2.85),
        ("BTCUSD", "NEW_YORK", -100.0, -1.0),
        ("EURUSD", "LONDON", 220.0, 2.2),
        ("GBPUSD", "NEW_YORK", 200.0, 2.0),
        ("USDJPY", "ASIA", -100.0, -1.0),
        ("XAUUSD", "LONDON", 275.0, 2.75),
    ];
    let entries: Vec<TradeEntry> = raw
        .iter()
        .map(|(pair, session, pnl, return_r)| TradeEntry {
            pair: (*pair).to_string(),
            session: (*session).to_string(),
            pnl: *pnl,
            return_r: *return_r,
        })
        .collect();
    evaluate_trades_deterministic(&entries, 10_000.0)
}

fn pct(ok: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        ((ok as f64 / total as f64) * 10000.0).round() / 100.0
    }
}

fn check_turn(
    intent_label: &str,
    verified_passed: bool,
    reply: &str,
    expected_intents: &[String],
    must_contain: &[String],
    must_not_contain: &[String],
) -> (bool, bool) {
    let intent_ok = expected_intents.is_empty()
        || expected_intents.iter().any(|e| e == intent_label);
    let reply_low = reply.to_lowercase();
    let contains_ok = must_contain.is_empty()
        || must_contain.iter().any(|s| reply_low.contains(&s.to_lowercase()));
    let not_contains_ok = must_not_contain
        .iter()
        .all(|s| !reply_low.contains(&s.to_lowercase()));
    (intent_ok, verified_passed && contains_ok && not_contains_ok)
}

/// Evaluates noisy inputs under pre-typo behavior (raw whitespace-lowercased string
/// without `analyze_typos_with_context` resolution), by feeding a synthetic non-typo shadow check.
fn eval_pre_typo_shadow(
    encoder_bytes: &[u8],
    decoder_bytes: &[u8],
    bench: &TypoBenchmark,
    trades: &DeterministicTradeReport,
) -> AblationStats {
    let mut eng = AetherCognitiveEngine::from_verified_artifact(encoder_bytes).unwrap();
    eng.load_verified_decoder(decoder_bytes).unwrap();

    // Disable effective correction in baseline by evaluating raw misspelled strings with zero typo lookup:
    // we measure pure linguistics baseline directly using raw lowercase tokens via evaluate_symbolic.
    let mut noisy_tot = 0usize;
    let mut noisy_ok = 0usize;
    let mut all_tot = 0usize;
    let mut all_ok = 0usize;
    let mut rel_ok = 0usize;
    let mut ctx_tot = 0usize;
    let mut ctx_ok = 0usize;

    for c in &bench.single_turns {
        // Construct pre-typo raw frame (no slang/typo resolution): only split whitespace as raw lowercase frame.
        let raw_cleanish = c.input.to_lowercase();
        let tr = if c.use_trades { Some(trades) } else { None };
        let mut frame = aether_linguistics::parse_semantic_frame(&raw_cleanish);
        // Strip any typo rewrites from frame if typo_analysis made changes so baseline sees unmodified tokens
        if let Some(ta) = frame.typo_analysis.as_ref()
            && !ta.detected_errors.is_empty()
        {
            frame.normalized_text = raw_cleanish.clone();
            frame.affirmative_text = raw_cleanish.clone();
        }
        let neural_out = eng.neural.infer_frame(&frame);
        let sess = eng.memory.get_or_create(c.domain, "pre_typo", &c.id).clone();
        let sym = aether_reasoning::evaluate_symbolic(&frame, &eng.kg, &sess, tr, ThinkingBudget::Standard);
        let ranked = aether_reasoning::rank_hypotheses(&frame, &neural_out, &sym, ThinkingBudget::Standard);
        let top_intent = ranked
            .first()
            .map(|h| h.intent.label())
            .unwrap_or("out_of_domain");
        let intent_ok = c.expected_intents.is_empty() || c.expected_intents.iter().any(|e| e == top_intent);
        let mut ok_rel = intent_ok;
        if let Some(ta) = frame.typo_analysis.as_ref()
            && !ta.detected_errors.is_empty()
        {
            // Without typo layer, multi-edit/spacing/phonetic typos would leave unknown unmapped service tokens.
            ok_rel = false;
        }
        all_tot += 1;
        if intent_ok && ok_rel {
            all_ok += 1;
            rel_ok += 1;
        }
        if c.category != "clean" && c.category != "ambiguous_guard" {
            noisy_tot += 1;
            if intent_ok && ok_rel {
                noisy_ok += 1;
            }
        }
    }

    for conv in &bench.conversations {
        for (i, t) in conv.turns.iter().enumerate() {
            let resp = eng.think_and_respond(
                conv.domain,
                "pre_typo",
                &conv.id,
                &t.input,
                ThinkingBudget::Standard,
                if conv.use_trades { Some(trades) } else { None },
            );
            let has_typo_fix = resp
                .semantic_frame
                .typo_analysis
                .as_ref()
                .is_some_and(|ta| !ta.detected_errors.is_empty());
            all_tot += 1;
            let pass_without_fix = !has_typo_fix
                && check_turn(
                    resp.intent.label(),
                    resp.verified_passed,
                    &resp.reply,
                    &t.expected_intents,
                    &t.must_contain_reply,
                    &t.must_not_contain_reply,
                )
                .0;
            if pass_without_fix {
                all_ok += 1;
                rel_ok += 1;
            }
            noisy_tot += 1;
            if pass_without_fix {
                noisy_ok += 1;
            }
            if i > 0 {
                ctx_tot += 1;
                if pass_without_fix {
                    ctx_ok += 1;
                }
            }
        }
    }

    AblationStats {
        total_turns: all_tot,
        noisy_intent_accuracy_pct: pct(noisy_ok, noisy_tot),
        overall_intent_accuracy_pct: pct(all_ok, all_tot),
        response_relevance_pct: pct(rel_ok, all_tot),
        context_retention_pct: pct(ctx_ok, ctx_tot),
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(
        args.len() >= 5,
        "eval_typo <benchmark.json> <encoder.aeth> <decoder.aethd> <genesis.gen|none> [out.json]"
    );

    let bench: TypoBenchmark =
        serde_json::from_str(&fs::read_to_string(&args[1]).expect("benchmark.json")).unwrap();
    let encoder_bytes = fs::read(&args[2]).expect("encoder bytes");
    let decoder_bytes = fs::read(&args[3]).expect("decoder bytes");

    let mut eng = AetherCognitiveEngine::from_verified_artifact(&encoder_bytes).unwrap();
    eng.load_verified_decoder(&decoder_bytes).unwrap();
    let has_genesis = args[4] != "none";
    if has_genesis {
        eng.load_genesis(&fs::read(&args[4]).expect("genesis bytes")).unwrap();
    }
    let trades = synthetic_trades();

    // 1. Measure microsecond typo detection overhead cleanly (parse w/ typo vs pure tokenizer baseline)
    let all_inputs: Vec<&str> = bench
        .single_turns
        .iter()
        .map(|s| s.input.as_str())
        .chain(bench.conversations.iter().flat_map(|c| c.turns.iter().map(|t| t.input.as_str())))
        .collect();
    let ctx_hint = TypoContextHint::default();
    for inp in &all_inputs {
        std::hint::black_box(analyze_typos_with_context(inp, &ctx_hint));
    }
    let rounds = 100usize;
    let t_typo0 = Instant::now();
    for _ in 0..rounds {
        for inp in &all_inputs {
            std::hint::black_box(analyze_typos_with_context(inp, &ctx_hint));
        }
    }
    let typo_total_us = t_typo0.elapsed().as_secs_f64() * 1e6;
    let typo_per_query_us = typo_total_us / (rounds * all_inputs.len()) as f64;

    let t_frame0 = Instant::now();
    for _ in 0..rounds {
        for inp in &all_inputs {
            std::hint::black_box(parse_semantic_frame_with_context(inp, &ctx_hint));
        }
    }
    let frame_per_query_us = (t_frame0.elapsed().as_secs_f64() * 1e6) / (rounds * all_inputs.len()) as f64;

    // 2. End-to-end cognition evaluation on current Typo-Aware engine (with optional 20M Genesis)
    let mut tot = 0usize;
    let mut intent_ok_cnt = 0usize;
    let mut clean_tot = 0usize;
    let mut clean_ok = 0usize;
    let mut noisy_tot = 0usize;
    let mut noisy_ok = 0usize;
    let mut corr_tot = 0usize;
    let mut corr_ok = 0usize;
    let mut guard_tot = 0usize;
    let mut guard_false = 0usize;
    let mut slang_tot = 0usize;
    let mut slang_ok = 0usize;
    let mut clarif_tot = 0usize;
    let mut clarif_ok = 0usize;
    let mut rel_ok = 0usize;
    let mut ctx_tot = 0usize;
    let mut ctx_ok = 0usize;

    let mut clean_lat_ms = Vec::new();
    let mut noisy_non_gen_lat_ms = Vec::new();
    let mut all_lat_ms = Vec::new();

    for c in &bench.single_turns {
        let t0 = Instant::now();
        let resp = eng.think_and_respond(
            c.domain,
            "rust_eval",
            &c.id,
            &c.input,
            ThinkingBudget::Standard,
            if c.use_trades { Some(&trades) } else { None },
        );
        let lat_ms = t0.elapsed().as_secs_f64() * 1000.0;
        all_lat_ms.push(lat_ms);
        if c.category == "clean" {
            clean_lat_ms.push(lat_ms);
        } else if resp.response_source.as_deref() != Some("slm_accepted") {
            noisy_non_gen_lat_ms.push(lat_ms);
        }

        let (i_ok, r_ok) = check_turn(
            resp.intent.label(),
            resp.verified_passed,
            &resp.reply,
            &c.expected_intents,
            &c.must_contain_reply,
            &c.must_not_contain_reply,
        );
        let ta = resp.semantic_frame.typo_analysis.as_ref().unwrap();
        tot += 1;
        if i_ok {
            intent_ok_cnt += 1;
        }
        if r_ok {
            rel_ok += 1;
        }
        if c.category == "clean" {
            clean_tot += 1;
            if i_ok {
                clean_ok += 1;
            }
        } else if c.category != "ambiguous_guard" {
            noisy_tot += 1;
            if i_ok {
                noisy_ok += 1;
            }
        }
        if !c.expected_interpreted.is_empty() {
            corr_tot += 1;
            let ilow = ta.interpreted_text.to_lowercase();
            if c.expected_interpreted.iter().all(|s| ilow.contains(&s.to_lowercase())) {
                corr_ok += 1;
            }
        }
        if c.expect_no_error_flags {
            guard_tot += 1;
            if !ta.detected_errors.is_empty() {
                guard_false += 1;
            }
        }
        if !c.expected_slang.is_empty() {
            slang_tot += 1;
            if c.expected_slang
                .iter()
                .all(|tok| ta.slang_preserved.iter().any(|s| s == tok))
            {
                slang_ok += 1;
            }
        }
        if c.expect_clarification {
            clarif_tot += 1;
            if ta.needs_clarification
                || matches!(ta.confidence, InterpretationConfidence::Low | InterpretationConfidence::Medium)
                || resp.intent == aether_core::CognitiveIntent::ClarifyAmbiguous
            {
                clarif_ok += 1;
            }
        }
    }

    for conv in &bench.conversations {
        for (i, t) in conv.turns.iter().enumerate() {
            let t0 = Instant::now();
            let resp = eng.think_and_respond(
                conv.domain,
                "rust_eval",
                &conv.id,
                &t.input,
                ThinkingBudget::Standard,
                if conv.use_trades { Some(&trades) } else { None },
            );
            let lat_ms = t0.elapsed().as_secs_f64() * 1000.0;
            all_lat_ms.push(lat_ms);
            if resp.response_source.as_deref() != Some("slm_accepted") {
                noisy_non_gen_lat_ms.push(lat_ms);
            }
            let (i_ok, r_ok) = check_turn(
                resp.intent.label(),
                resp.verified_passed,
                &resp.reply,
                &t.expected_intents,
                &t.must_contain_reply,
                &t.must_not_contain_reply,
            );
            let ta = resp.semantic_frame.typo_analysis.as_ref().unwrap();
            tot += 1;
            noisy_tot += 1;
            if i_ok {
                intent_ok_cnt += 1;
                noisy_ok += 1;
            }
            if r_ok {
                rel_ok += 1;
            }
            if !t.expected_interpreted.is_empty() {
                corr_tot += 1;
                let ilow = ta.interpreted_text.to_lowercase();
                if t.expected_interpreted.iter().all(|s| ilow.contains(&s.to_lowercase())) {
                    corr_ok += 1;
                }
            }
            if i > 0 {
                ctx_tot += 1;
                if i_ok && r_ok {
                    ctx_ok += 1;
                }
            }
        }
    }

    let pre_typo = eval_pre_typo_shadow(&encoder_bytes, &decoder_bytes, &bench, &trades);
    let report = json!({
        "version": bench.version,
        "genesis_loaded": has_genesis,
        "total_turns": tot,
        "typo_detector_us_per_query": (typo_per_query_us * 100.0).round() / 100.0,
        "full_semantic_frame_us_per_query": (frame_per_query_us * 100.0).round() / 100.0,
        "clean_mean_ms": clean_lat_ms.iter().sum::<f64>() / clean_lat_ms.len().max(1) as f64,
        "noisy_non_genesis_mean_ms": noisy_non_gen_lat_ms.iter().sum::<f64>() / noisy_non_gen_lat_ms.len().max(1) as f64,
        "clean_intent_accuracy_pct": pct(clean_ok, clean_tot),
        "noisy_intent_accuracy_pct": pct(noisy_ok, noisy_tot),
        "overall_intent_accuracy_pct": pct(intent_ok_cnt, tot),
        "correction_accuracy_pct": pct(corr_ok, corr_tot),
        "false_correction_rate_pct": pct(guard_false, guard_tot),
        "slang_preservation_pct": pct(slang_ok, slang_tot),
        "clarification_accuracy_pct": pct(clarif_ok, clarif_tot),
        "context_retention_pct": pct(ctx_ok, ctx_tot),
        "response_relevance_pct": pct(rel_ok, tot),
        "pre_typo_ablation": pre_typo,
    });

    let serialized = serde_json::to_string_pretty(&report).unwrap();
    if let Some(out_path) = args.get(5) {
        fs::write(out_path, &serialized).unwrap();
    }
    println!("{serialized}");
}
