use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use aether_cognition::AetherCognitiveEngine;
use aether_core::{CognitiveIntent, DomainId, NlgStrategy, ThinkingBudget};
use aether_domains::{evaluate_trades_deterministic, sample_simulation_trades};
use aether_evaluation::memory_os::current_process_memory_bytes;
use aether_linguistics::parse_semantic_frame;
use aether_neural::attention_model::UnifiedNeuralModel;
use aether_neural::decoder::QuantCompactGruDecoder;
use aether_neural::{JsonlTrainRow, parse_act_label, parse_facet_label, parse_intent_label};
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

fn load_engine(model_path: &Path, decoder_path: &Path) -> AetherCognitiveEngine {
    let mb = fs::read(model_path).unwrap_or_else(|e| panic!("read {}: {e}", model_path.display()));
    let db = fs::read(decoder_path).unwrap_or_else(|e| panic!("read {}: {e}", decoder_path.display()));
    let m = UnifiedNeuralModel::from_verified_bytes(&mb).expect("verified model");
    let d = QuantCompactGruDecoder::from_verified_bytes(&db).expect("verified decoder");
    AetherCognitiveEngine::new(m).with_decoder(d)
}

fn eval_neural_only_on_v53_val(label: &str, model_path: &Path, val_rows: &[JsonlTrainRow]) {
    let mb = fs::read(model_path).expect("model");
    let m = UnifiedNeuralModel::from_verified_bytes(&mb).expect("verified");
    let mut tot = 0usize;
    let mut int_ok = 0usize;
    let mut act_ok = 0usize;
    let mut f_tp = 0usize;
    let mut f_fp = 0usize;
    let mut f_fn = 0usize;
    let mut lats = Vec::with_capacity(val_rows.len());

    for r in val_rows {
        let f = parse_semantic_frame(&r.text);
        let t0 = Instant::now();
        let inf = m.infer_frame(&f);
        lats.push(t0.elapsed().as_secs_f64() * 1000.0);
        tot += 1;
        if inf.primary_intent == parse_intent_label(&r.intent) {
            int_ok += 1;
        }
        if inf.dialogue_act == parse_act_label(&r.dialogue_act) {
            act_ok += 1;
        }
        let gt: HashSet<usize> = if !r.facets.is_empty() {
            r.facets.iter().filter_map(|s| parse_facet_label(s).map(|q| q.index())).collect()
        } else {
            f.facets.iter().map(|q| q.index()).collect()
        };
        if !gt.is_empty() {
            let pred: HashSet<usize> = inf.predicted_facets.iter().map(|(q, _)| q.index()).collect();
            for &g in &gt {
                if pred.contains(&g) { f_tp += 1; } else { f_fn += 1; }
            }
            for &p in &pred {
                if !gt.contains(&p) { f_fp += 1; }
            }
        }
    }
    lats.sort_by(|a, b| a.total_cmp(b));
    let p95 = lats.get((lats.len() as f64 * 0.95) as usize).copied().unwrap_or(0.0);
    let f_p = f_tp as f64 / (f_tp + f_fp).max(1) as f64;
    let f_r = f_tp as f64 / (f_tp + f_fn).max(1) as f64;
    let f1 = if f_p + f_r > 0.0 { 2.0 * f_p * f_r / (f_p + f_r) * 100.0 } else { 0.0 };
    println!(
        "  [{label:32}] Size={:.2}MB | Neural-Intent={:.2}% ({int_ok}/{tot}) | Act={:.2}% ({act_ok}/{tot}) | 32-FacetF1={f1:.2}% | P95={p95:.3}ms",
        mb.len() as f64 / 1_048_576.0,
        int_ok as f64 / tot.max(1) as f64 * 100.0,
        act_ok as f64 / tot.max(1) as f64 * 100.0,
    );
}

fn eval_on_v51_dev(
    label: &str,
    model_path: &Path,
    decoder_path: &Path,
    cases: &[V51DevCase],
    trade_rep: &aether_domains::DeterministicTradeReport,
) {
    let mut eng = load_engine(model_path, decoder_path);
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
            "v53dev",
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
    let mut eng = load_engine(model_path, decoder_path);
    let mut total_ok = 0usize;
    let mut act_ok = 0usize;
    let mut ground_tot = 0usize;
    let mut ground_ok = 0usize;
    let mut ref_tot = 0usize;
    let mut ref_ok = 0usize;
    let mut lang_violations = 0usize;

    let mut mi_cases = 0usize;
    let mut mi_exact = 0usize;
    let mut mi_tp = 0usize;
    let mut mi_fp = 0usize;
    let mut mi_fn = 0usize;

    let mut cluster_stats: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut lats = Vec::with_capacity(cases.len());

    for c in cases {
        let dom = parse_domain(&c.domain);
        let sid = format!("v53_{}", c.id);
        let tr = if dom == DomainId::Trading { Some(trade_rep) } else { None };
        for turn in &c.setup_turns {
            let _ = eng.think_and_respond(dom, "eval53", &sid, turn, ThinkingBudget::Standard, tr);
        }

        let t0 = Instant::now();
        let out = eng.think_and_respond(dom, "eval53", &sid, &c.text, ThinkingBudget::Standard, tr);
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

        if !out.semantic_frame.discourse.is_english_dominant {
            let low = out.reply.to_lowercase();
            if low.contains("sorry") || low.contains("confusion") || low.contains("how can i help") {
                lang_violations += 1;
            }
        }

        let ce = cluster_stats.entry(c.cluster.clone()).or_insert((0, 0));
        ce.0 += 1;
        if hit { ce.1 += 1; }
        if print_details && !hit && matches!(c.cluster.as_str(), "ood_unseen_v52" | "security_v52" | "qualitative_tradeoff_v52" | "multi_intent_v52" | "contextual_followup_v52") {
            println!("    [MISS cl={} id={}] pred={:?} exp={:?}\n      Q: {}",
                c.cluster, c.id, pred_set, exp_set, c.text);
        }
    }

    let mi_prec = mi_tp as f64 / (mi_tp + mi_fp).max(1) as f64;
    let mi_rec = mi_tp as f64 / (mi_tp + mi_fn).max(1) as f64;
    let mi_f1 = if (mi_prec + mi_rec) > 0.0 { 2.0 * mi_prec * mi_rec / (mi_prec + mi_rec) } else { 0.0 };

    lats.sort_by(|a, b| a.total_cmp(b));
    let p95 = lats[(lats.len() as f64 * 0.95) as usize];

    println!("\n--- [{label}] (p95={p95:.3}ms | LangViolations={lang_violations}) ---");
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
    let v53_val: Vec<JsonlTrainRow> = fs::read_to_string("data/v53_val.jsonl")
        .expect("v53 val")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("row"))
        .collect();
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
    let dec = Path::new("assets/aether_v52_decoder_int8.aethd");

    println!("=== PART 0: NEURAL-ONLY ABLATION ON DISJOINT V5.3 VALIDATION ({} CASES) ===", v53_val.len());
    eval_neural_only_on_v53_val("V5.2 MICRO ResMLP (Baseline)", Path::new("assets/aether_v52_micro_int8.aeth"), &v53_val);
    eval_neural_only_on_v53_val("V5.3 ContextResMLP-2.4M", Path::new("assets/aether_v53_context_resmlp_int8.aeth"), &v53_val);
    eval_neural_only_on_v53_val("V5.3 RoleAttention No-Distill", Path::new("assets/aether_v53_role_attention_nodistill.aeth"), &v53_val);
    eval_neural_only_on_v53_val("V5.3 RoleAttention Distill", Path::new("assets/aether_v53_role_attention_int8.aeth"), &v53_val);

    println!("\n=== PART 1: DEV-1016 (V5.1 HOLDOUT) COMPARISON ===");
    eval_on_v51_dev("V5.2 ResMLP + V5.3 Hybrid", Path::new("assets/aether_v52_micro_int8.aeth"), dec, &v51_cases, &trade_rep);
    eval_on_v51_dev("V5.3 ContextResMLP Hybrid", Path::new("assets/aether_v53_context_resmlp_int8.aeth"), dec, &v51_cases, &trade_rep);
    eval_on_v51_dev("V5.3 RoleAttention Hybrid", Path::new("assets/aether_v53_role_attention_int8.aeth"), dec, &v51_cases, &trade_rep);

    println!("\n=== PART 2: V5.2 SEALED HOLDOUT ({} CASES, MULTI-TURN + MULTI-INTENT + QUALITATIVE) ===", v52_cases.len());
    eval_on_v52_holdout("V5.2 ResMLP + V5.3 Engine", Path::new("assets/aether_v52_micro_int8.aeth"), dec, &v52_cases, &trade_rep, false);
    eval_on_v52_holdout("V5.3 ContextResMLP Hybrid", Path::new("assets/aether_v53_context_resmlp_int8.aeth"), dec, &v52_cases, &trade_rep, false);
    eval_on_v52_holdout("V5.3 RoleAttention Hybrid", Path::new("assets/aether_v53_role_attention_int8.aeth"), dec, &v52_cases, &trade_rep, true);

    let qual_cases: Vec<&V52HoldoutCase> = v52_cases.iter().filter(|c| c.is_qualitative_tradeoff).collect();
    let mut eng = load_engine(Path::new("assets/aether_v53_role_attention_int8.aeth"), dec);
    println!("\n=== PART 3: THINKING BUDGET V4 ({} MULTI-FACTOR TRADEOFF CASES) ===", qual_cases.len());
    for (name, bud, adaptive) in [
        ("FAST (fixed)     ", ThinkingBudget::Fast, false),
        ("STANDARD (fixed) ", ThinkingBudget::Standard, false),
        ("DEEP (fixed)     ", ThinkingBudget::Deep, false),
        ("EXTENDED (fixed) ", ThinkingBudget::Extended, false),
        ("ADAPTIVE (auto)  ", ThinkingBudget::Standard, true),
    ] {
        let mut solved = 0usize;
        let mut steps = 0usize;
        let mut alts = 0usize;
        let mut esc = 0usize;
        for c in &qual_cases {
            let out = eng.think_and_respond_with_options(
                DomainId::Jokiin, "qual53", &format!("{name}_{}", c.id), &c.text, bud, adaptive, NlgStrategy::HybridConstrained, None
            );
            let low = out.reply.to_lowercase();
            if c.required_facts.iter().all(|f| low.contains(&f.to_lowercase())) {
                solved += 1;
            }
            steps += out.thinking.inference_steps;
            alts += out.alternatives_considered;
            if out.thinking.auto_escalated { esc += 1; }
        }
        println!(
            "  {name} | TradeoffSolved={:.2}% ({solved}/{}) | avg_steps={:.2} | avg_alts={:.2} | auto_escalated={esc}",
            solved as f64 / qual_cases.len().max(1) as f64 * 100.0,
            qual_cases.len(),
            steps as f64 / qual_cases.len().max(1) as f64,
            alts as f64 / qual_cases.len().max(1) as f64
        );
    }

    let (rss1, peak1) = current_process_memory_bytes();
    println!(
        "\n=== OS PEAK MEMORY (V5.3 EVAL) === Start={:.2}MB | End={:.2}MB | Peak={:.2}MB (Delta=+{:.2}MB)",
        rss0 as f64 / 1_048_576.0,
        rss1 as f64 / 1_048_576.0,
        peak1 as f64 / 1_048_576.0,
        peak1.saturating_sub(peak0) as f64 / 1_048_576.0
    );
}
