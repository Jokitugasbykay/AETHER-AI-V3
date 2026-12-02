use std::{fs, time::Instant};

use aether_cognition::AetherCognitiveEngine;
use aether_core::{DomainId, ThinkingBudget, UserStyle};
use aether_evaluation::memory_os::current_process_memory_bytes;
use aether_neural::decoder::QuantCompactGruDecoder;
use aether_neural::genesis::{BOS, EOS, MAX_CONTEXT};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Example {
    prompt: String,
    target: String,
    family: String,
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        5,
        "eval_genesis <validation.jsonl> <encoder> <gru> <genesis|gru>"
    );
    let (_, start_peak) = current_process_memory_bytes();
    let mut engine =
        AetherCognitiveEngine::from_verified_artifact(&fs::read(&args[2]).unwrap()).unwrap();
    let gru_bytes = fs::read(&args[3]).unwrap();
    let gru = QuantCompactGruDecoder::from_verified_bytes(&gru_bytes).unwrap();
    let bytes = if args[4] == "gru" {
        gru_bytes.len()
    } else {
        let artifact = fs::read(&args[4]).unwrap();
        engine.load_genesis(&artifact).unwrap();
        artifact.len()
    };
    let mut rows: Vec<Example> = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Example>(line).unwrap())
        .filter(|row| !row.prompt.is_empty())
        .collect();
    let requested_cases = rows.len();
    if let Some(model) = &engine.genesis {
        rows.retain(|row| model.encode(&row.prompt).len() + model.encode(&row.target).len() < model.context_window());
    }
    let mut loss = 0.0;
    let mut tokens = 0;
    let mut unknown = 0;
    let mut cache_probe = None;
    if let Some(model) = &engine.genesis {
        let bilingual = "Nggk gitu, please check déjà-vu 🧪.";
        let bytes: Vec<u8> = model
            .encode(bilingual)
            .into_iter()
            .flat_map(|id| model.piece(id).iter().copied())
            .collect();
        assert_eq!(bytes, bilingual.as_bytes());
        let prefix: Vec<_> = std::iter::once(BOS)
            .chain(model.encode(&rows[0].prompt))
            .collect();
        let extension = model.encode(" Halo, apa kabar?");
        let suffix = &extension[..4.min(extension.len())];
        let started = Instant::now();
        let mut state = model.state();
        for &id in &prefix {
            model.logits(&mut state, id).unwrap();
        }
        let cached: Vec<_> = suffix
            .iter()
            .map(|&id| model.logits(&mut state, id).unwrap())
            .collect();
        let cached_ms = started.elapsed().as_secs_f64() * 1000.0;
        let started = Instant::now();
        for length in 1..=suffix.len() {
            let mut replay = model.state();
            let replayed = prefix
                .iter()
                .chain(&suffix[..length])
                .map(|&id| model.logits(&mut replay, id).unwrap())
                .last()
                .unwrap();
            assert_eq!(cached[length - 1], replayed);
        }
        cache_probe = Some(
            json!({"prefixTokens":prefix.len(), "suffixTokens":suffix.len(), "allLogitsIdentical":true,
            "cachedMs":cached_ms,"recomputedMs":started.elapsed().as_secs_f64()*1000.0}),
        );
    }
    let mut cases: Vec<Value> = Vec::new();
    for (idx, row) in rows.iter().enumerate() {
        let user = row
            .prompt
            .rsplit_once("\nU:")
            .unwrap()
            .1
            .trim_end_matches("\nA:");
        let (loss_before, tokens_before) = (loss, tokens);
        let mut first_ms = None;
        let mut generated_ids: Vec<usize> = Vec::new();
        let session = format!("genesis-eval-{idx}");
        let mut started = Instant::now();
        let raw = if let Some(model) = &engine.genesis {
            let limit = if row.family.starts_with("v57-composition-") {
                84.min(model.context_window().saturating_sub(model.encode(&row.prompt).len() + 1))
            } else {
                40
            };
            let mut stream = model.start(&row.prompt, limit);
            let mut decoded = Vec::new();
            while let Some(token) = model.next_token(&mut stream) {
                first_ms.get_or_insert(started.elapsed().as_secs_f64() * 1000.0);
                generated_ids.push(token);
                decoded.extend_from_slice(model.piece(token));
            }
            String::from_utf8_lossy(&decoded).into_owned()
        } else {
            let frame = aether_linguistics::parse_semantic_frame(user);
            let prediction = engine.neural.infer_frame(&frame);
            let style = frame.discourse.style.unwrap_or(UserStyle::Neutral);
            let (value, n, unk) = gru.reply_loss(
                prediction.dialogue_act,
                prediction.primary_intent,
                style,
                &row.target,
            );
            loss += value;
            tokens += n;
            unknown += unk;
            let decoder_start = Instant::now();
            let _ = gru.generate(
                prediction.dialogue_act,
                prediction.primary_intent,
                style,
                1,
                0,
            );
            first_ms = Some(decoder_start.elapsed().as_secs_f64() * 1000.0);
            started = Instant::now();
            gru.generate(
                prediction.dialogue_act,
                prediction.primary_intent,
                style,
                36,
                0,
            )
        };
        let elapsed = started.elapsed().as_secs_f64();
        if let Some(model) = &engine.genesis {
            let prompt = model.encode(&row.prompt);
            let reply = model.encode(&row.target);
            assert!(prompt.len() + reply.len() < MAX_CONTEXT);
            let mut state = model.state();
            let mut logits = model.logits(&mut state, BOS).unwrap();
            for id in prompt {
                logits = model.logits(&mut state, id).unwrap();
            }
            for expected in reply.into_iter().chain(std::iter::once(EOS)) {
                let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                loss += logits
                    .iter()
                    .map(|v| f64::from(*v - max).exp())
                    .sum::<f64>()
                    .ln()
                    + f64::from(max - logits[expected]);
                tokens += 1;
                logits = model.logits(&mut state, expected).unwrap_or_default();
            }
        }
        let words: Vec<_> = raw.split_whitespace().map(str::to_lowercase).collect();
        let unique: std::collections::HashSet<_> = words.windows(3).collect();
        let numeric = |text: &str| {
            text.split(|ch: char| !ch.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let supported_numbers = numeric(row.prompt.split_once("\nU:").unwrap().0);
        let unsupported_numbers = numeric(&raw)
            .into_iter()
            .any(|n| !supported_numbers.contains(&n));
        let output = engine.think_and_respond(
            DomainId::General,
            "genesis-dev",
            &session,
            user,
            ThinkingBudget::Standard,
            None,
        );
        let length = if args[4] == "gru" {
            aether_neural::decoder::tokenize_reply(&raw).len()
        } else {
            generated_ids.len()
        };
        cases.push(json!({"family":row.family,"input":row.prompt,"expected":row.target,"raw":raw,"core":output.reply,
            "genesisAccepted":output.genesis_accepted,"verified":output.verified_passed, "rawUnsupportedNumeric":unsupported_numbers,
            "repeatedTrigrams":words.windows(3).count()-unique.len(),"trigrams":words.windows(3).count(),
            "tokens":length,"ttftMs":first_ms,"seconds":elapsed,
            "targetLoss":loss-loss_before,"targetTokens":tokens-tokens_before}));
    }
    let (_, final_peak) = current_process_memory_bytes();
    println!("{}", serde_json::to_string_pretty(&json!({"model":args[4],"bytes":bytes,
        "requestedCases":requested_cases,"skippedContextCases":requested_cases-rows.len(),
        "tokensScored":tokens,"unknownTargets":unknown,"replyPerplexity":(loss/tokens as f64).exp(),
        "bitsPerTargetByte":loss/(std::f64::consts::LN_2 * rows.iter().map(|r|r.target.len()).sum::<usize>() as f64),
        "peakDeltaBytes":final_peak.saturating_sub(start_peak),"cacheProbe":cache_probe,"cases":cases})).unwrap());
}
