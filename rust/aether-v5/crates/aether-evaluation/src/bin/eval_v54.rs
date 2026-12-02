use std::{fs, path::Path, time::Instant};

use aether_cognition::AetherCognitiveEngine;
use aether_core::{ConstraintSpec, DomainId, NlgStrategy, ThinkingBudget};
use aether_domains::{evaluate_trades_deterministic, sample_simulation_trades};
use aether_evaluation::memory_os::current_process_memory_bytes;
use aether_linguistics::parse_semantic_frame;
use aether_memory::CognitiveSessionState;
use aether_neural::{JsonlTrainRow, parse_act_label, parse_intent_label};
use aether_reasoning::evaluate_symbolic;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Row {
    #[serde(flatten)]
    sample: JsonlTrainRow,
    #[serde(default)]
    skill: String,
    #[serde(default)]
    domain: Option<DomainId>,
    #[serde(default)]
    setup: Vec<String>,
    #[serde(default)]
    answer: Vec<String>,
    #[serde(default)]
    forbidden: Vec<String>,
    #[serde(default)]
    active: Vec<String>,
    #[serde(default)]
    negated: Vec<String>,
    reference: Option<String>,
    capital: Option<f64>,
    risk: Option<f32>,
}

#[derive(Default)]
struct Metrics {
    neural: usize,
    hybrid: usize,
    symbolic: usize,
    symbolic_covered: usize,
    act: usize,
    implicit: [usize; 3],
    answers: [usize; 2],
    symbolic_answers: [usize; 2],
    number: [usize; 2],
    entity: [usize; 2],
    scope: [usize; 2],
    frame: [usize; 2],
    reference: [usize; 2],
    unsupported: [usize; 2],
    calibration: [(usize, f64, usize); 10],
}

fn hit(counter: &mut [usize; 2], correct: bool) {
    counter[0] += usize::from(correct);
    counter[1] += 1;
}

fn answer_ok(reply: &str, row: &Row) -> bool {
    let low = reply.to_lowercase();
    row.answer
        .iter()
        .all(|part| low.contains(&part.to_lowercase()))
        && row
            .forbidden
            .iter()
            .all(|part| !low.contains(&part.to_lowercase()))
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(
        matches!(args.len(), 4 | 5),
        "eval_v54 <development-jsonl> <encoder> <decoder> [compositional]"
    );
    let (_, before_peak) = current_process_memory_bytes();
    let weights = fs::read(&args[2]).expect("encoder bytes");
    let mut engine =
        AetherCognitiveEngine::from_verified_artifact(&weights).expect("verified encoder");
    engine
        .load_verified_decoder(&fs::read(&args[3]).expect("decoder bytes"))
        .expect("verified decoder");
    let strategy = if args.get(4).is_some() {
        NlgStrategy::Compositional
    } else {
        NlgStrategy::HybridConstrained
    };
    let rows: Vec<Row> = fs::read_to_string(Path::new(&args[1]))
        .expect("data")
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid development row"))
        .collect();
    let report = evaluate_trades_deterministic(&sample_simulation_trades(), 10_000.0);
    let mut m = Metrics::default();
    let mut timing = Vec::new();
    let mut cases: Vec<Value> = Vec::new();

    for (i, row) in rows.iter().enumerate() {
        let domain = row
            .domain
            .unwrap_or(if row.sample.intent.starts_with("trade_") {
                DomainId::Trading
            } else {
                DomainId::Jokiin
            });
        let trade = (domain == DomainId::Trading).then_some(&report);
        let intent = parse_intent_label(&row.sample.intent);
        let act = parse_act_label(&row.sample.dialogue_act);
        let frame = parse_semantic_frame(&row.sample.text);
        let neural = engine.neural.infer_frame(&frame);
        let neural_correct = neural.primary_intent == intent;
        m.neural += usize::from(neural_correct);
        m.act += usize::from(neural.dialogue_act == act);
        let prob = f64::from(neural.primary_prob);
        let bucket = &mut m.calibration[((prob * 10.0) as usize).min(9)];
        bucket.0 += 1;
        bucket.1 += prob;
        bucket.2 += usize::from(neural_correct);
        let session = format!("case-{i}");
        let symbol = evaluate_symbolic(
            &frame,
            &engine.kg,
            &CognitiveSessionState::new(domain, "phase2", &session),
            trade,
            ThinkingBudget::Standard,
        );
        let symbol_intent = symbol
            .intent_scores
            .iter()
            .max_by(|a, b| {
                a.1.total_cmp(b.1)
                    .then_with(|| b.0.index().cmp(&a.0.index()))
            })
            .map(|(intent, _)| *intent);
        m.symbolic_covered += usize::from(symbol_intent.is_some());
        m.symbolic += usize::from(symbol_intent == Some(intent));
        for text in &row.setup {
            engine.think_and_respond_with_options(
                domain,
                "phase2",
                &session,
                text,
                ThinkingBudget::Standard,
                true,
                strategy,
                trade,
            );
        }
        let start = Instant::now();
        let output = engine.think_and_respond_with_options(
            domain,
            "phase2",
            &session,
            &row.sample.text,
            ThinkingBudget::Standard,
            true,
            strategy,
            trade,
        );
        timing.push(start.elapsed().as_secs_f64() * 1000.0);
        m.hybrid += usize::from(output.intent == intent);
        if row.skill == "implicit" {
            m.implicit[0] += usize::from(neural_correct);
            m.implicit[1] += usize::from(output.intent == intent);
            m.implicit[2] += 1;
        }
        if !row.answer.is_empty() {
            hit(&mut m.answers, answer_ok(&output.reply, row));
            if row.setup.is_empty() {
                let evidence = symbol
                    .conclusions
                    .iter()
                    .map(|claim| claim.statement.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                hit(&mut m.symbolic_answers, answer_ok(&evidence, row));
            }
        }
        if !row.forbidden.is_empty() {
            hit(
                &mut m.unsupported,
                row.forbidden
                    .iter()
                    .any(|part| output.reply.to_lowercase().contains(&part.to_lowercase())),
            );
        }
        let mut scored_frame = false;
        let mut frame_ok = true;
        if let Some(risk) = row.risk {
            let capital = frame.constraints.iter().find_map(|c| {
                if let ConstraintSpec::CapitalAmount(v) = c {
                    Some(*v)
                } else {
                    None
                }
            });
            let correct = capital == row.capital
                && frame
                    .constraints
                    .iter()
                    .any(|c| matches!(c, ConstraintSpec::RiskPercent(v) if (*v-risk).abs() < 1e-5));
            hit(&mut m.number, correct);
            scored_frame = true;
            frame_ok &= correct;
        }
        if !row.active.is_empty() || !row.negated.is_empty() {
            let has = |name: &str, negated| {
                frame
                    .entities
                    .iter()
                    .any(|e| e.value == name && e.negated == negated)
            };
            let entity = row.active.iter().all(|name| has(name, false));
            let scope = row
                .negated
                .iter()
                .all(|name| has(name, true) && !has(name, false));
            hit(&mut m.entity, entity);
            hit(&mut m.scope, scope);
            scored_frame = true;
            frame_ok &= entity && scope;
        }
        if scored_frame {
            hit(&mut m.frame, frame_ok);
        }
        if let Some(reference) = &row.reference {
            hit(
                &mut m.reference,
                output.resolved_references.contains(reference),
            );
        }
        if !row.skill.is_empty() {
            cases.push(json!({"skill":row.skill,"intentExpected":intent,"neural":neural.primary_intent,
                "symbolic":symbol_intent,"hybrid":output.intent,"reply":output.reply,"expected":row.answer,
                "answerPass":(!row.answer.is_empty()).then(|| answer_ok(&output.reply, row)), "verified":output.verified_passed,
                "dialogueAct":output.dialogue_act,"resolvedReferences":output.resolved_references}));
        }
    }
    timing.sort_by(f64::total_cmp);
    let (_, peak) = current_process_memory_bytes();
    let ece = m
        .calibration
        .iter()
        .map(|(_, probs, right)| (*probs - *right as f64).abs())
        .sum::<f64>()
        / rows.len() as f64;
    println!("{}", serde_json::to_string_pretty(&json!({
        "model":args[2], "decoderStrategy":strategy,"bytes":weights.len(),"rows":rows.len(),
        "neuralIntent":m.neural,"neuralDialogueAct":m.act,"neuralEce":ece,"hybridIntent":m.hybrid,
        "symbolicIntent":m.symbolic,"symbolicCovered":m.symbolic_covered,
        "implicitIntentNeuralHybridTotal":m.implicit,"hybridAnswer":m.answers,"symbolicEvidenceAnswerNoSetup":m.symbolic_answers,
        "semanticFrameAnnotatedFields":m.frame,"numericBinding":m.number,"negationScope":m.scope,"activeEntities":m.entity,
        "referenceResolution":m.reference,"unsupportedPhraseHits":m.unsupported,
        "p95Ms":timing[(timing.len()*95).div_ceil(100) - 1], "peakRamDeltaBytes":peak.saturating_sub(before_peak), "cases":cases,
    })).expect("serialize metrics"));
}
