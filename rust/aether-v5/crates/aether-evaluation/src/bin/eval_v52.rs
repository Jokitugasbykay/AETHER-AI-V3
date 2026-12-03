use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use aether_cognition::AetherCognitiveEngine;
use aether_core::{CognitiveIntent, DomainId, NlgStrategy, ThinkingBudget};
use aether_domains::{evaluate_trades_deterministic, sample_simulation_trades};
use aether_evaluation::memory_os::current_process_memory_bytes;
use aether_neural::decoder::QuantCompactGruDecoder;
use aether_neural::model::QuantMicroClauseEncoder;
use aether_neural::{parse_act_label, parse_intent_label};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct V52HoldoutCase {
    id: String,
    cluster: String,
    domain: String,
    #[serde(default)]
    setup_turns: Vec<String>,
    text: String,
    expected_intents: Vec<String>,
    expected_act: String,
    #[serde(default)]
    required_facts: Vec<String>,
    #[serde(default)]
    expected_ref: Option<String>,
    #[serde(default)]
    is_qualitative_tradeoff: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct V51DevCase {
    id: String,
    cluster: String,
    domain: String,
    text: String,
    acceptable_intents: Vec<String>,
    #[serde(default)]
    required_facts: Vec<String>,
}

fn parse_domain(s: &str) -> DomainId {
    match s {
        "trading" => DomainId::Trading,
        "general" => DomainId::General,
        _ => DomainId::Jokiin,
    }
}

fn eval_on_v51_dev(
    label: &str,
    model_path: &Path,
    decoder_path: &Path,
    cases: &[V51DevCase],
    trade_rep: &aether_domains::DeterministicTradeReport,
) {
    let mb = fs::read(model_path).expect("model");
    let db = fs::read(decoder_path).expect("decoder");
    let q = QuantMicroClauseEncoder::from_verified_bytes(&mb).expect("verified model");
    let d = QuantCompactGruDecoder::from_verified_bytes(&db).expect("verified decoder");
    let mut eng = AetherCognitiveEngine::new(q).with_decoder(d);

    let mut tot = 0usize;
    let mut ok = 0usize;
    let mut mi_tot = 0usize;
    let mut mi_ok = 0usize;
    let mut cs_tot = 0usize;
    let mut cs_ok = 0usize;
    let mut g_tot = 0usize;
    let mut g_ok = 0usize;
    for c in cases {
        let dom = parse_domain(&c.domain);
        let acc: Vec<CognitiveIntent> = c.acceptable_intents.iter().map(|s| parse_intent_label(s)).collect();
        let out = eng.think_and_respond(
            dom,
            "v51dev",
            &c.id,
            &c.text,
            ThinkingBudget::Standard,
            if dom == DomainId::Trading { Some(trade_rep) } else { None },
        );
        tot += 1;
        let hit = acc.contains(&out.intent) || out.secondary_intents.iter().any(|s| acc.contains(s));
        if hit { ok += 1; }
        if c.cluster == "multi_intent_holdout" {
            mi_tot += 1;
            if hit { mi_ok += 1; }
        }
        if c.cluster == "code_switching_holdout" {
            cs_tot += 1;
            if hit { cs_ok += 1; }
        }
        if !c.required_facts.is_empty() {
            g_tot += 1;
            let low = out.reply.to_lowercase();
            if c.required_facts.iter().all(|f| low.contains(&f.to_lowercase())) {
                g_ok += 1;
            }
        }
    }
    println!(
        "  [{label:32}] Dev-1016 Intent={:.2}% ({ok}/{tot}) | MultiIntent={:.2}% ({mi_ok}/{mi_tot}) | CodeSwitch={:.2}% ({cs_ok}/{cs_tot}) | Grounding={:.2}% ({g_ok}/{g_tot})",
        ok as f64 / tot.max(1) as f64 * 100.0,
        mi_ok as f64 / mi_tot.max(1) as f64 * 100.0,
        cs_ok as f64 / cs_tot.max(1) as f64 * 100.0,
        g_ok as f64 / g_tot.max(1) as f64 * 100.0
    );
}

fn eval_on_v52_holdout(
    label: &str,
    model_path: &Path,
    decoder_path: &Path,
    cases: &[V52HoldoutCase],
    trade_rep: &aether_domains::DeterministicTradeReport,
    print_details: bool,
) {
    let mb = fs::read(model_path).expect("model");
    let db = fs::read(decoder_path).expect("decoder");
    let q = QuantMicroClauseEncoder::from_verified_bytes(&mb).expect("verified model");
    let d = QuantCompactGruDecoder::from_verified_bytes(&db).expect("verified decoder");
    let mut eng = AetherCognitiveEngine::new(q).with_decoder(d);

    let mut total_ok = 0usize;
    let mut act_ok = 0usize;
    let mut ground_tot = 0usize;
    let mut ground_ok = 0usize;
    let mut ref_tot = 0usize;
    let mut ref_ok = 0usize;
    let mut lang_violations = 0usize;

    // Multi-intent Precision / Recall / F1 / Exact Match
    let mut mi_cases = 0usize;
    let mut mi_exact = 0usize;
    let mut mi_tp = 0usize;
    let mut mi_fp = 0usize;
    let mut mi_fn = 0usize;

    let mut cluster_stats: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut lats = Vec::with_capacity(cases.len());

    for c in cases {
        let dom = parse_domain(&c.domain);
        let sid = format!("v52_{}", c.id);
        let tr = if dom == DomainId::Trading { Some(trade_rep) } else { None };
        // Execute real prior conversation history BEFORE follow-up turn!
        for turn in &c.setup_turns {
            let _ = eng.think_and_respond(dom, "eval52", &sid, turn, ThinkingBudget::Standard, tr);
        }

        let t0 = Instant::now();
        let out = eng.think_and_respond(dom, "eval52", &sid, &c.text, ThinkingBudget::Standard, tr);
        lats.push(t0.elapsed().as_secs_f64() * 1000.0);

        let exp_set: HashSet<CognitiveIntent> = c.expected_intents.iter().map(|s| parse_intent_label(s)).collect();
        let mut pred_set: HashSet<CognitiveIntent> = HashSet::new();
        pred_set.insert(out.intent);
        for &si in &out.secondary_intents {
            pred_set.insert(si);
        }

        let hit = exp_set.iter().any(|e| pred_set.contains(e));
        if hit { total_ok += 1; }
        if out.dialogue_act == parse_act_label(&c.expected_act) { act_ok += 1; }

        if c.cluster == "multi_intent_v52" {
            mi_cases += 1;
            if exp_set.iter().all(|e| pred_set.contains(e)) {
                mi_exact += 1;
            }
            for e in &exp_set {
                if pred_set.contains(e) { mi_tp += 1; } else { mi_fn += 1; }
            }
            for p in &pred_set {
                if !exp_set.contains(p) { mi_fp += 1; }
            }
        }

        if let Some(ref er) = c.expected_ref {
            ref_tot += 1;
            if out.resolved_references.iter().any(|r| r == er) {
                ref_ok += 1;
            }
        }

        if !c.required_facts.is_empty() {
            ground_tot += 1;
            let low = out.reply.to_lowercase();
            if c.required_facts.iter().all(|f| low.contains(&f.to_lowercase())) {
                ground_ok += 1;
            }
        }

        // Language consistency check on non-English-dominant prompts
        if !out.semantic_frame.discourse.is_english_dominant {
            let low = out.reply.to_lowercase();
            if low.contains("sorry") || low.contains("confusion") || low.contains("how can i help") {
                lang_violations += 1;
            }
        }

        let ce = cluster_stats.entry(c.cluster.clone()).or_insert((0, 0));
        ce.0 += 1;
        if hit { ce.1 += 1; }
    }

    let mi_prec = mi_tp as f64 / (mi_tp + mi_fp).max(1) as f64;
    let mi_rec = mi_tp as f64 / (mi_tp + mi_fn).max(1) as f64;
    let mi_f1 = if (mi_prec + mi_rec) > 0.0 { 2.0 * mi_prec * mi_rec / (mi_prec + mi_rec) } else { 0.0 };

    lats.sort_by(|a, b| a.total_cmp(b));
    let p95 = lats[(lats.len() as f64 * 0.95) as usize];

    println!(
        "\n--- [{label}] (p95={p95:.3}ms | LangViolations={lang_violations}) ---"
    );
    println!(
        "  Overall Intent={:.2}% ({total_ok}/{}) | DialogueAct={:.2}% ({act_ok}/{}) | Grounding={:.2}% ({ground_ok}/{ground_tot}) | RefRes={:.2}% ({ref_ok}/{ref_tot})",
        total_ok as f64 / cases.len() as f64 * 100.0,
        cases.len(),
        act_ok as f64 / cases.len() as f64 * 100.0,
        cases.len(),
        ground_ok as f64 / ground_tot.max(1) as f64 * 100.0,
        ref_ok as f64 / ref_tot.max(1) as f64 * 100.0
    );
    println!(
        "  Multi-Intent: ExactCover={:.2}% ({mi_exact}/{mi_cases}) | Precision={:.2}% | Recall={:.2}% | F1={:.2}%",
        mi_exact as f64 / mi_cases.max(1) as f64 * 100.0,
        mi_prec * 100.0,
        mi_rec * 100.0,
        mi_f1 * 100.0
    );
    if print_details {
        for (cl, (t, p)) in &cluster_stats {
            println!("    {cl:30} : {:.2}% ({p}/{t})", *p as f64 / *t as f64 * 100.0);
        }
    }
}

fn main() {
    let (rss0, peak0) = current_process_memory_bytes();
    let v51_cases: Vec<V51DevCase> = fs::read_to_string("data/v51_sealed_holdout.jsonl")
        .expect("v51 dev")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("row"))
        .collect();
    let v52_cases: Vec<V52HoldoutCase> = fs::read_to_string("data/v52_sealed_holdout.jsonl")
        .expect("v52 holdout")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("row"))
        .collect();

    let trades = sample_simulation_trades();
    let trade_rep = evaluate_trades_deterministic(&trades, 10_000.0);

    println!("=== PART 1: DEV-1016 (V5.1 BENCHMARK) COMPARISON: V5.1 vs V5.2 NO-QWEN vs V5.2 SELECTIVE-QWEN ===");
    eval_on_v51_dev("V5.1 MICRO (Baseline)", Path::new("assets/aether_v51_micro_int8.aeth"), Path::new("assets/aether_v51_decoder_int8.aethd"), &v51_cases, &trade_rep);
    eval_on_v51_dev("V5.2 MICRO NO-QWEN", Path::new("assets/aether_v52_micro_noqwen.aeth"), Path::new("assets/aether_v52_decoder_int8.aethd"), &v51_cases, &trade_rep);
    eval_on_v51_dev("V5.2 MICRO SELECTIVE-QWEN", Path::new("assets/aether_v52_micro_int8.aeth"), Path::new("assets/aether_v52_decoder_int8.aethd"), &v51_cases, &trade_rep);

    println!("\n=== PART 2: NEW FROZEN V5.2 SEALED HOLDOUT ({} CASES, MULTI-TURN + MULTI-INTENT + QUALITATIVE) ===", v52_cases.len());
    eval_on_v52_holdout("V5.1 MICRO (Frozen Baseline)", Path::new("assets/aether_v51_micro_int8.aeth"), Path::new("assets/aether_v51_decoder_int8.aethd"), &v52_cases, &trade_rep, false);
    eval_on_v52_holdout("V5.2 MICRO NO-QWEN", Path::new("assets/aether_v52_micro_noqwen.aeth"), Path::new("assets/aether_v52_decoder_int8.aethd"), &v52_cases, &trade_rep, false);
    eval_on_v52_holdout("V5.2 MICRO SELECTIVE-QWEN", Path::new("assets/aether_v52_micro_int8.aeth"), Path::new("assets/aether_v52_decoder_int8.aethd"), &v52_cases, &trade_rep, true);

    // Part 3: Qualitative Non-Numeric Thinking Budget Test (FAST vs STANDARD vs DEEP vs EXTENDED vs ADAPTIVE)
    let qual_cases: Vec<&V52HoldoutCase> = v52_cases.iter().filter(|c| c.is_qualitative_tradeoff).collect();
    let mb = fs::read("assets/aether_v52_micro_int8.aeth").expect("v52 micro");
    let db = fs::read("assets/aether_v52_decoder_int8.aethd").expect("v52 dec");
    let mut eng = AetherCognitiveEngine::new(QuantMicroClauseEncoder::from_verified_bytes(&mb).unwrap())
        .with_decoder(QuantCompactGruDecoder::from_verified_bytes(&db).unwrap());

    println!("\n=== PART 3: QUALITATIVE NON-NUMERIC THINKING BUDGET ({} MULTI-FACTOR TRADEOFF CASES) ===", qual_cases.len());
    for (name, bud, adaptive) in [
        ("FAST (fixed)     ", ThinkingBudget::Fast, false),
        ("STANDARD (fixed) ", ThinkingBudget::Standard, false),
        ("DEEP (fixed)     ", ThinkingBudget::Deep, false),
        ("EXTENDED (fixed) ", ThinkingBudget::Extended, false),
        ("ADAPTIVE (auto)  ", ThinkingBudget::Standard, true),
    ] {
        let mut solved = 0usize;
        let mut steps = 0usize;
        let mut contr = 0usize;
        let mut esc = 0usize;
        for c in &qual_cases {
            let out = eng.think_and_respond_with_options(
                DomainId::Jokiin, "qual", &format!("{name}_{}", c.id), &c.text, bud, adaptive, NlgStrategy::HybridConstrained, None
            );
            let low = out.reply.to_lowercase();
            if c.required_facts.iter().all(|f| low.contains(&f.to_lowercase())) {
                solved += 1;
            }
            steps += out.thinking.inference_steps;
            contr += out.thinking.contradictions_detected;
            if out.thinking.auto_escalated { esc += 1; }
        }
        println!(
            "  {name} | TradeoffSolved={:.2}% ({solved}/{}) | avg_steps={:.2} | avg_contradictions={:.2} | auto_escalated={esc}",
            solved as f64 / qual_cases.len().max(1) as f64 * 100.0,
            qual_cases.len(),
            steps as f64 / qual_cases.len().max(1) as f64,
            contr as f64 / qual_cases.len().max(1) as f64
        );
    }

    let (rss1, peak1) = current_process_memory_bytes();
    println!(
        "\n=== OS PEAK MEMORY (V5.2 EVAL) === Start={:.2}MB | End={:.2}MB | Peak={:.2}MB (Delta=+{:.2}MB)",
        rss0 as f64 / 1_048_576.0,
        rss1 as f64 / 1_048_576.0,
        peak1 as f64 / 1_048_576.0,
        peak1.saturating_sub(peak0) as f64 / 1_048_576.0
    );
}
