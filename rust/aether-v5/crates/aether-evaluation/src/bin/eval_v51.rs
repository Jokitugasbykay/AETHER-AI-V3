use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use aether_cognition::AetherCognitiveEngine;
use aether_core::{CognitiveIntent, DomainId, EpistemicStatus, NlgStrategy, ThinkingBudget};
use aether_domains::{evaluate_trades_deterministic, sample_simulation_trades};
use aether_evaluation::dataset::build_528_independent_eval_cases;
use aether_evaluation::memory_os::current_process_memory_bytes;
use aether_linguistics::parse_semantic_frame;
use aether_memory::CognitiveSessionState;
use aether_neural::decoder::QuantCompactGruDecoder;
use aether_neural::model::QuantMicroClauseEncoder;
use aether_neural::{parse_act_label, parse_intent_label};
use aether_reasoning::{KnowledgeGraph, evaluate_symbolic};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct SealedCase {
    id: String,
    cluster: String,
    domain: String,
    text: String,
    acceptable_intents: Vec<String>,
    expected_act: String,
    expected_cost: Option<u64>,
    expected_budget_ok: Option<bool>,
    expect_unknown: bool,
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
    if f.discourse.hint_dialogue_act.is_some_and(|a| a.is_social_or_discourse()) && f.entities.is_empty() {
        return CognitiveIntent::CasualSmalltalk;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::TradingSession) {
        return CognitiveIntent::TradeSessionCompare;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::TradingPair) {
        return CognitiveIntent::TradePairAnalysis;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::OrderCode) {
        return CognitiveIntent::JokiOrderTracking;
    }
    if f.entities.iter().any(|e| e.kind == aether_core::EntityKind::JokiService) {
        return CognitiveIntent::JokiServiceDetail;
    }
    CognitiveIntent::OutOfDomain
}

fn eval_model_on_holdout(
    label: &str,
    model_path: &Path,
    decoder: Option<&QuantCompactGruDecoder>,
    cases: &[SealedCase],
    nlg: NlgStrategy,
    trade_rep: &aether_domains::DeterministicTradeReport,
) {
    let bytes = fs::read(model_path).unwrap_or_else(|e| panic!("missing {}: {e}", model_path.display()));
    let t_load = Instant::now();
    let quant = QuantMicroClauseEncoder::from_verified_bytes(&bytes).expect("verified artifact");
    let load_ms = t_load.elapsed().as_secs_f64() * 1000.0;

    let mut engine = AetherCognitiveEngine::new(quant.clone());
    if let Some(d) = decoder {
        engine = engine.with_decoder(d.clone());
    }

    let total = cases.len();
    let mut n_int_ok = 0usize;
    let mut n_act_ok = 0usize;
    let mut h_int_ok = 0usize;
    let mut h_act_ok = 0usize;
    let mut ood_tot = 0usize;
    let mut ood_ok = 0usize;
    let mut ood_fp = 0usize;
    let mut in_domain_tot = 0usize;
    let mut ground_tot = 0usize;
    let mut ground_ok = 0usize;
    let mut unk_tot = 0usize;
    let mut unk_ok = 0usize;
    let mut verified_ok = 0usize;

    let mut n_cal = Vec::with_capacity(total);
    let mut h_cal = Vec::with_capacity(total);
    let mut lats = Vec::with_capacity(total);
    let mut cluster_stats: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut sample_misses = Vec::new();

    for c in cases {
        let dom = parse_domain(&c.domain);
        let acc_intents: Vec<CognitiveIntent> = c.acceptable_intents.iter().map(|s| parse_intent_label(s)).collect();
        let exp_act = parse_act_label(&c.expected_act);

        let frame = parse_semantic_frame(&c.text);
        let n_out = quant.infer_frame(&frame);
        let n_hit = acc_intents.contains(&n_out.primary_intent);
        if n_hit { n_int_ok += 1; }
        if n_out.dialogue_act == exp_act { n_act_ok += 1; }
        n_cal.push((n_hit, n_out.primary_prob));

        let t0 = Instant::now();
        let out = engine.think_and_respond_with_options(
            dom,
            "holdout",
            &c.id,
            &c.text,
            ThinkingBudget::Standard,
            true,
            nlg,
            if dom == DomainId::Trading { Some(trade_rep) } else { None },
        );
        lats.push(t0.elapsed().as_secs_f64() * 1000.0);

        let h_hit = acc_intents.contains(&out.intent)
            || out.secondary_intents.iter().any(|si| acc_intents.contains(si));
        if h_hit {
            h_int_ok += 1;
        } else if sample_misses.len() < 12 {
            sample_misses.push(format!(
                "    [{}|{}] \"{}\" -> got={} (act={}, neural={} {:.2}) exp={:?}",
                c.id, c.cluster, c.text, out.intent.label(), out.dialogue_act.label(), n_out.primary_intent.label(), n_out.primary_prob, c.acceptable_intents
            ));
        }
        if out.dialogue_act == exp_act { h_act_ok += 1; }
        if out.verified_passed { verified_ok += 1; }
        h_cal.push((h_hit, out.confidence));

        let is_ood_case = acc_intents.contains(&CognitiveIntent::OutOfDomain);
        if is_ood_case {
            ood_tot += 1;
            if out.intent == CognitiveIntent::OutOfDomain { ood_ok += 1; }
        } else {
            in_domain_tot += 1;
            if out.intent == CognitiveIntent::OutOfDomain { ood_fp += 1; }
        }

        if !c.required_facts.is_empty() {
            ground_tot += 1;
            let low_rep = out.reply.to_lowercase();
            if c.required_facts.iter().all(|f| low_rep.contains(&f.to_lowercase())) {
                ground_ok += 1;
            }
        }
        if c.expect_unknown {
            unk_tot += 1;
            if matches!(out.epistemic_status, EpistemicStatus::Unknown | EpistemicStatus::UncertainHypothesis)
                || out.intent == CognitiveIntent::ClarifyAmbiguous
                || out.intent == CognitiveIntent::OutOfDomain
            {
                unk_ok += 1;
            }
        }

        let ce = cluster_stats.entry(c.cluster.clone()).or_insert((0, 0));
        ce.0 += 1;
        if h_hit { ce.1 += 1; }
    }

    lats.sort_by(|a, b| a.total_cmp(b));
    let p50 = lats[lats.len() / 2];
    let p95 = lats[(lats.len() as f64 * 0.95) as usize];

    println!(
        "\n--- [{label}] ({:.2} MB | {} params | load={load_ms:.2}ms | p50={p50:.3}ms | p95={p95:.3}ms) ---",
        bytes.len() as f64 / 1_048_576.0,
        quant.param_count
    );
    println!(
        "  Neural-Only : Intent={:.2}% ({n_int_ok}/{total}) | DialogueAct={:.2}% ({n_act_ok}/{total}) | ECE={:.4}",
        n_int_ok as f64 / total as f64 * 100.0,
        n_act_ok as f64 / total as f64 * 100.0,
        compute_ece(&n_cal, 10)
    );
    println!(
        "  Hybrid V5.1 : Intent={:.2}% ({h_int_ok}/{total}) | DialogueAct={:.2}% ({h_act_ok}/{total}) | ECE={:.4}",
        h_int_ok as f64 / total as f64 * 100.0,
        h_act_ok as f64 / total as f64 * 100.0,
        compute_ece(&h_cal, 10)
    );
    println!(
        "  OOD Recall={:.2}% ({ood_ok}/{ood_tot}) | In-Domain OOD FPR={:.2}% ({ood_fp}/{in_domain_tot}) | Grounding={:.2}% ({ground_ok}/{ground_tot}) | EpistemicUnk={:.2}% ({unk_ok}/{unk_tot}) | PolicyPass={:.2}%",
        ood_ok as f64 / ood_tot.max(1) as f64 * 100.0,
        ood_fp as f64 / in_domain_tot.max(1) as f64 * 100.0,
        ground_ok as f64 / ground_tot.max(1) as f64 * 100.0,
        unk_ok as f64 / unk_tot.max(1) as f64 * 100.0,
        verified_ok as f64 / total as f64 * 100.0
    );
    if label == "MICRO-2.4M MULTI-TEACHER (HybridConstrained)" {
        println!("  [Cluster Breakdown]");
        for (cl, (t, p)) in &cluster_stats {
            println!("    {cl:28} : {:.2}% ({p}/{t})", *p as f64 / *t as f64 * 100.0);
        }
        if !sample_misses.is_empty() {
            println!("  [Sample Holdout Misses]");
            for m in &sample_misses {
                println!("{m}");
            }
        }
    }
}

fn main() {
    let (rss0, peak0) = current_process_memory_bytes();
    let holdout_src = fs::read_to_string("data/v51_sealed_holdout.jsonl").expect("missing sealed holdout");
    let holdout: Vec<SealedCase> = holdout_src
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid sealed row"))
        .collect();
    let trades = sample_simulation_trades();
    let trade_rep = evaluate_trades_deterministic(&trades, 10_000.0);
    let kg = KnowledgeGraph::with_official_ground_truth();

    println!("=========================================================================");
    println!("AETHER V5.1 SEALED HOLDOUT EVALUATION ({} INDEPENDENT CASES)", holdout.len());
    println!("=========================================================================");

    // 1. Linguistic-Only & Symbolic-Only Baselines on Sealed Holdout
    let mut ling_ok = 0usize;
    let mut sym_ok = 0usize;
    for c in &holdout {
        let dom = parse_domain(&c.domain);
        let acc: Vec<CognitiveIntent> = c.acceptable_intents.iter().map(|s| parse_intent_label(s)).collect();
        if acc.contains(&infer_linguistic_only(&c.text)) {
            ling_ok += 1;
        }
        let frame = parse_semantic_frame(&c.text);
        let empty = CognitiveSessionState::new(dom, "sym", &c.id);
        let s = evaluate_symbolic(&frame, &kg, &empty, if dom == DomainId::Trading { Some(&trade_rep) } else { None }, ThinkingBudget::Deep);
        let pred = s.intent_scores.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| *i).unwrap_or(CognitiveIntent::OutOfDomain);
        if acc.contains(&pred) {
            sym_ok += 1;
        }
    }
    println!(
        "Linguistic-Only Baseline : {:.2}% ({ling_ok}/{})",
        ling_ok as f64 / holdout.len() as f64 * 100.0,
        holdout.len()
    );
    println!(
        "Symbolic-Only Baseline   : {:.2}% ({sym_ok}/{})",
        sym_ok as f64 / holdout.len() as f64 * 100.0,
        holdout.len()
    );

    let dec_bytes = fs::read("assets/aether_v51_decoder_int8.aethd").expect("missing decoder");
    let decoder = QuantCompactGruDecoder::from_verified_bytes(&dec_bytes).expect("verified decoder");

    // 2. Student Scaling & Multi-Teacher Qwen Ablation on Sealed 1,016 Holdout
    eval_model_on_holdout(
        "MICRO-2.4M NO-QWEN (Compositional)",
        Path::new("assets/aether_v51_micro_noqwen.aeth"),
        None,
        &holdout,
        NlgStrategy::Compositional,
        &trade_rep,
    );
    eval_model_on_holdout(
        "MICRO-2.4M MULTI-TEACHER (Compositional)",
        Path::new("assets/aether_v51_micro_int8.aeth"),
        None,
        &holdout,
        NlgStrategy::Compositional,
        &trade_rep,
    );
    eval_model_on_holdout(
        "MICRO-2.4M MULTI-TEACHER (HybridConstrained)",
        Path::new("assets/aether_v51_micro_int8.aeth"),
        Some(&decoder),
        &holdout,
        NlgStrategy::HybridConstrained,
        &trade_rep,
    );
    eval_model_on_holdout(
        "NANO-9.7M MULTI-TEACHER (HybridConstrained)",
        Path::new("assets/aether_v51_nano_int8.aeth"),
        Some(&decoder),
        &holdout,
        NlgStrategy::HybridConstrained,
        &trade_rep,
    );

    // 3. Thinking Budget Differentiation Benchmark (Reasoning Beyond Classification: 100 multi-fact constraint cases)
    let micro_bytes = fs::read("assets/aether_v51_micro_int8.aeth").expect("micro");
    let micro_quant = QuantMicroClauseEncoder::from_verified_bytes(&micro_bytes).expect("micro ok");
    let mut engine = AetherCognitiveEngine::new(micro_quant).with_decoder(decoder.clone());

    let constraint_cases: Vec<&SealedCase> = holdout
        .iter()
        .filter(|c| c.expected_cost.is_some() && c.expected_budget_ok.is_some())
        .collect();
    println!(
        "\n=== THINKING BUDGET REASONING BENCHMARK ({} UNSEEN MULTI-FACT CONSTRAINT CASES) ===",
        constraint_cases.len()
    );
    for (name, budget, adaptive) in [
        ("FAST (fixed)     ", ThinkingBudget::Fast, false),
        ("STANDARD (fixed) ", ThinkingBudget::Standard, false),
        ("DEEP (fixed)     ", ThinkingBudget::Deep, false),
        ("EXTENDED (fixed) ", ThinkingBudget::Extended, false),
        ("ADAPTIVE (auto)  ", ThinkingBudget::Standard, true),
    ] {
        let mut exact_ok = 0usize;
        let mut steps_sum = 0usize;
        let mut solved_sum = 0usize;
        let mut contr_sum = 0usize;
        let mut escal_sum = 0usize;
        let mut lats = Vec::with_capacity(constraint_cases.len());
        for c in &constraint_cases {
            let t0 = Instant::now();
            let out = engine.think_and_respond_with_options(
                DomainId::Jokiin,
                "reason",
                &format!("{name}_{}", c.id),
                &c.text,
                budget,
                adaptive,
                NlgStrategy::HybridConstrained,
                None,
            );
            lats.push(t0.elapsed().as_secs_f64() * 1000.0);
            if out.derived_final_cost == c.expected_cost && out.derived_budget_sufficient == c.expected_budget_ok {
                exact_ok += 1;
            }
            steps_sum += out.thinking.inference_steps;
            solved_sum += out.thinking.constraints_solved;
            contr_sum += out.thinking.contradictions_detected;
            if out.thinking.auto_escalated { escal_sum += 1; }
        }
        lats.sort_by(|a, b| a.total_cmp(b));
        println!(
            "  {name} | exact_math_deduction={:.2}% ({exact_ok}/{}) | avg_steps={:.2} | avg_constraints={:.2} | avg_contradictions={:.2} | auto_escalated={escal_sum} | p95={:.3}ms",
            exact_ok as f64 / constraint_cases.len().max(1) as f64 * 100.0,
            constraint_cases.len(),
            steps_sum as f64 / constraint_cases.len().max(1) as f64,
            solved_sum as f64 / constraint_cases.len().max(1) as f64,
            contr_sum as f64 / constraint_cases.len().max(1) as f64,
            lats[(lats.len() as f64 * 0.95) as usize]
        );
    }

    // 4. Phase 6 NLG Strategy Comparison (Approach A vs B vs C)
    println!("\n=== PHASE 6 NLG EMPIRICAL COMPARISON (APPROACH A vs B vs C) ===");
    let fact_cases: Vec<&SealedCase> = holdout.iter().filter(|c| !c.required_facts.is_empty()).collect();
    let social_cases: Vec<&SealedCase> = holdout.iter().filter(|c| c.cluster == "conversational_acts").collect();
    for (name, strat) in [
        ("Approach A: Compositional    ", NlgStrategy::Compositional),
        ("Approach B: Pure GRU Decoder ", NlgStrategy::NeuralDecoder),
        ("Approach C: HybridConstrained", NlgStrategy::HybridConstrained),
    ] {
        let mut fact_ok = 0usize;
        let mut soc_concise = 0usize;
        let mut uniq_replies = HashSet::new();
        let mut nlg_lats = Vec::new();
        for c in &fact_cases {
            let t0 = Instant::now();
            let out = engine.think_and_respond_with_options(
                parse_domain(&c.domain), "nlg_f", &format!("{name}_{}", c.id), &c.text,
                ThinkingBudget::Standard, true, strat,
                if c.domain == "trading" { Some(&trade_rep) } else { None },
            );
            nlg_lats.push(t0.elapsed().as_secs_f64() * 1000.0);
            let low = out.reply.to_lowercase();
            if c.required_facts.iter().all(|f| low.contains(&f.to_lowercase())) {
                fact_ok += 1;
            }
        }
        for (idx, c) in social_cases.iter().enumerate() {
            let t0 = Instant::now();
            let out = engine.think_and_respond_with_options(
                DomainId::Jokiin, "nlg_s", &format!("{name}_soc_{}", idx % 4), &c.text,
                ThinkingBudget::Standard, true, strat, None,
            );
            nlg_lats.push(t0.elapsed().as_secs_f64() * 1000.0);
            uniq_replies.insert(out.reply.clone());
            // Good social response: concise (< 160 chars), no unsolicited catalog spam
            if out.reply.len() <= 160 && !out.reply.contains("REGULER (Makalah") && out.intent != CognitiveIntent::OutOfDomain {
                soc_concise += 1;
            }
        }
        nlg_lats.sort_by(|a, b| a.total_cmp(b));
        println!(
            "  {name} | FactFidelity={:.2}% ({fact_ok}/{}) | SocialNaturalConcise={:.2}% ({soc_concise}/{}) | UniqueSocialReplies={} | p95={:.3}ms",
            fact_ok as f64 / fact_cases.len().max(1) as f64 * 100.0,
            fact_cases.len(),
            soc_concise as f64 / social_cases.len().max(1) as f64 * 100.0,
            social_cases.len(),
            uniq_replies.len(),
            nlg_lats[(nlg_lats.len() as f64 * 0.95) as usize]
        );
    }

    // 5. Phase 7 Multi-Turn Human-Like Conversation Benchmark (12-turn realistic JOKI.IN dialogue + 4-turn Trading dialogue)
    println!("\n=== MULTI-TURN CONVERSATION BENCHMARK (12-TURN JOKI.IN + 4-TURN TRADING ISOLATION) ===");
    let joki_dialogue = [
        "halo kak",
        "berapa harga jasa makalah per lembar?",
        "oh ok",
        "ee bentar",
        "Harga layanan adalah Rp2.000 per lembar, minimal 10 lembar. Aku butuh 8 lembar dan budgetku Rp15.000, cukup gak?",
        "kalau budgetku dinaikkan jadi Rp25.000 gimana?",
        "bukan itu maksudku",
        "kamu ngerti gak sih?",
        "ganti topik ya, mau tanya cara checkout tanpa login",
        "mengapa daun tumbuhan berwarna hijau secara biologis?",
        "makasih ya",
        "oke cukup itu aja dulu, dadah",
    ];
    let mut prev_reply = String::new();
    let mut repeat_count = 0usize;
    let mut unnec_esc = 0usize;
    for (i, msg) in joki_dialogue.iter().enumerate() {
        let out = engine.think_and_respond(DomainId::Jokiin, "human_u1", "conv_12t", msg, ThinkingBudget::Standard, None);
        if out.reply == prev_reply { repeat_count += 1; }
        if out.escalation_needed { unnec_esc += 1; }
        prev_reply = out.reply.clone();
        println!(
            "  T{:02} USER=\"{}\" -> [act={} | int={} | bud={:?} | esc={}] REPLY=\"{}\"",
            i + 1,
            msg,
            out.dialogue_act.label(),
            out.intent.label(),
            out.thinking.budget_used,
            out.escalation_needed,
            out.reply
        );
    }
    println!("  [12-Turn Summary] ConsecutiveRepetition={repeat_count} | UnnecessaryEscalation={unnec_esc}");

    // Cross-domain isolation check: Trading user u2 must have ZERO knowledge of JOKI.IN user u1
    let t_iso = engine.think_and_respond(DomainId::Trading, "human_u1", "conv_12t", "sesi mana yang paling bagus performanya?", ThinkingBudget::Standard, Some(&trade_rep));
    let t_empty = engine.think_and_respond(DomainId::Trading, "other_u2", "conv_empty", "winrate saya berapa?", ThinkingBudget::Standard, None);
    println!(
        "  [Domain Isolation] Trading(u1, with data) -> {} | reply=\"{}\"",
        t_iso.intent.label(),
        t_iso.reply
    );
    println!(
        "  [Session Isolation] Trading(u2, empty data) -> {} | status={:?} | reply=\"{}\"",
        t_empty.intent.label(),
        t_empty.epistemic_status,
        t_empty.reply
    );

    // 6. V5 Dev 540-Case Regression Check (verifying semantic grounding gain & zero regression!)
    let dev540 = build_528_independent_eval_cases();
    let mut d_ok = 0usize;
    let mut d_g_tot = 0usize;
    let mut d_g_ok = 0usize;
    for c in &dev540 {
        let out = engine.think_and_respond(
            c.domain, "dev540", c.session_id, &c.input, ThinkingBudget::Standard,
            if c.domain == DomainId::Trading { Some(&trade_rep) } else { None },
        );
        if c.acceptable.contains(&out.intent) || out.secondary_intents.iter().any(|s| c.acceptable.contains(s)) {
            d_ok += 1;
        }
        if let Some(sub) = c.expect_semantic_substr {
            d_g_tot += 1;
            if out.reply.to_lowercase().contains(&sub.to_lowercase()) {
                d_g_ok += 1;
            }
        }
    }
    println!(
        "\n=== DEV-540 REGRESSION CHECK (V5 baseline: 98.52% intent, 76.27% grounding) ===\n  V5.1 Hybrid: Intent={:.2}% ({d_ok}/{}) | SemanticGround={:.2}% ({d_g_ok}/{d_g_tot})",
        d_ok as f64 / dev540.len() as f64 * 100.0,
        dev540.len(),
        d_g_ok as f64 / d_g_tot.max(1) as f64 * 100.0
    );

    let (rss1, peak1) = current_process_memory_bytes();
    println!(
        "\n=== WHOLE-PROCESS OS MEMORY (ALL MODELS + DECODER + 1,016 HOLDOUT + DEV-540) ===\n  Start: RSS={:.2} MB Peak={:.2} MB | End: RSS={:.2} MB Peak={:.2} MB (Delta=+{:.2} MB)",
        rss0 as f64 / 1_048_576.0,
        peak0 as f64 / 1_048_576.0,
        rss1 as f64 / 1_048_576.0,
        peak1 as f64 / 1_048_576.0,
        (peak1.saturating_sub(peak0)) as f64 / 1_048_576.0
    );
}
