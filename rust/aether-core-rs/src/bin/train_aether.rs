#![forbid(unsafe_code)]

use aether_core_rs::memory::new_memory;
use aether_core_rs::negation::analyze_negation_and_clauses;
use aether_core_rs::neural::{
    FOCUS_LIST, HIDDEN_DIM, INPUT_DIM, NUM_FOCUS, NUM_INTENTS, featurize_for_neural,
    predict_with_weights,
};
use aether_core_rs::normalizer::normalize_text;
use aether_core_rs::training_corpus::training_samples;
use aether_core_rs::types::{ConversationMemory, CustomerIntent, QuestionFocus};
use std::fs::File;
use std::io::Write;

fn apply_ctx_hint(mem: &mut ConversationMemory, hint: Option<&str>) {
    let Some(h) = hint else {
        return;
    };
    for part in h.split_whitespace() {
        if let Some(svc) = part.strip_prefix("ctx_svc:") {
            mem.session.interested_service_id = Some(svc.to_string());
        } else if let Some(top) = part.strip_prefix("ctx_top:") {
            mem.short_term.active_topic = Some(top.to_string());
            if top == "warranty_claim" {
                mem.session.product_mentioned = Some("Gemini".into());
                mem.session.interested_service_id = Some("gemini-pro-18-bulan".into());
            } else if top == "metodologi" {
                mem.session.unlisted_service_topic = Some("metodologi".into());
            }
        }
    }
}

fn focus_index(f: QuestionFocus) -> usize {
    FOCUS_LIST.iter().position(|&x| x == f).unwrap_or(0)
}

/// Deterministic LCG PRNG for reproducible neural weight initialization
struct Lcg(u64);
impl Lcg {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let bits = ((self.0 >> 32) as u32) as f32 / (u32::MAX as f32);
        (bits - 0.5) * 0.12
    }
}

fn format_f32_array(name: &str, data: &[f32]) -> String {
    let mut s = format!("pub static {name}: [f32; {}] = [\n", data.len());
    for (i, v) in data.iter().enumerate() {
        if i % 10 == 0 {
            s.push_str("    ");
        }
        s.push_str(&format!("{:.5},", v));
        if i % 10 == 9 || i + 1 == data.len() {
            s.push('\n');
        } else {
            s.push(' ');
        }
    }
    s.push_str("];\n");
    s
}

fn main() {
    let raw_samples = training_samples();
    let mut dataset: Vec<([f32; INPUT_DIM], usize, usize)> = Vec::new();
    for (text, intent, focus, ctx_hint) in &raw_samples {
        let mut mem = new_memory("train");
        apply_ctx_hint(&mut mem, *ctx_hint);
        let full_norm = normalize_text(text);
        let neg = analyze_negation_and_clauses(text);
        let feat = featurize_for_neural(text, &full_norm, &neg, &mem);
        dataset.push((feat, intent.index(), focus_index(*focus)));
    }

    let mut rng = Lcg(20261201);
    let mut w1 = vec![0.0f32; HIDDEN_DIM * INPUT_DIM];
    for w in &mut w1 {
        *w = rng.next_f32();
    }
    let mut b1 = vec![0.01f32; HIDDEN_DIM];
    let mut w2_intent = vec![0.0f32; NUM_INTENTS * HIDDEN_DIM];
    for w in &mut w2_intent {
        *w = rng.next_f32();
    }
    let mut w_skip_intent = vec![0.0f32; NUM_INTENTS * INPUT_DIM];
    let mut b2_intent = vec![0.0f32; NUM_INTENTS];
    let mut w2_focus = vec![0.0f32; NUM_FOCUS * HIDDEN_DIM];
    for w in &mut w2_focus {
        *w = rng.next_f32();
    }
    let mut b2_focus = vec![0.0f32; NUM_FOCUS];

    // Train with momentum SGD + weight decay purely on the disjoint training set
    let lr = 0.08f32;
    let wd = 1e-4f32;
    let epochs = 220;

    for ep in 0..epochs {
        let scale = lr * (1.0 - (ep as f32) / ((epochs + 40) as f32));
        let mut total_loss = 0.0f32;

        for (x, tgt_intent, tgt_focus) in &dataset {
            // Forward hidden
            let mut h = [0.0f32; HIDDEN_DIM];
            for hi in 0..HIDDEN_DIM {
                let off = hi * INPUT_DIM;
                let mut acc = b1[hi];
                for xi in 0..INPUT_DIM {
                    acc += w1[off + xi] * x[xi];
                }
                h[hi] = if acc > 0.0 { acc } else { 0.0 };
            }

            // Forward intent logits
            let mut ilogits = [0.0f32; NUM_INTENTS];
            for c in 0..NUM_INTENTS {
                let hoff = c * HIDDEN_DIM;
                let soff = c * INPUT_DIM;
                let mut acc = b2_intent[c];
                for hi in 0..HIDDEN_DIM {
                    acc += w2_intent[hoff + hi] * h[hi];
                }
                for xi in 0..INPUT_DIM {
                    acc += w_skip_intent[soff + xi] * x[xi];
                }
                ilogits[c] = acc;
            }
            let max_il = ilogits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let mut iprobs = [0.0f32; NUM_INTENTS];
            let mut isum = 0.0f32;
            for c in 0..NUM_INTENTS {
                let e = (ilogits[c] - max_il).exp();
                iprobs[c] = e;
                isum += e;
            }
            for p in &mut iprobs {
                *p /= isum.max(1e-8);
            }
            total_loss -= iprobs[*tgt_intent].max(1e-8).ln();

            // Forward focus logits
            let mut flogits = [0.0f32; NUM_FOCUS];
            for f in 0..NUM_FOCUS {
                let hoff = f * HIDDEN_DIM;
                let mut acc = b2_focus[f];
                for hi in 0..HIDDEN_DIM {
                    acc += w2_focus[hoff + hi] * h[hi];
                }
                flogits[f] = acc;
            }
            let max_fl = flogits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let mut fprobs = [0.0f32; NUM_FOCUS];
            let mut fsum = 0.0f32;
            for f in 0..NUM_FOCUS {
                let e = (flogits[f] - max_fl).exp();
                fprobs[f] = e;
                fsum += e;
            }
            for p in &mut fprobs {
                *p /= fsum.max(1e-8);
            }

            // Backprop hidden gradient
            let mut dh = [0.0f32; HIDDEN_DIM];
            for c in 0..NUM_INTENTS {
                let smooth_t = if c == *tgt_intent { 0.96 } else { 0.04 / ((NUM_INTENTS - 1) as f32) };
                let dz = iprobs[c] - smooth_t;
                b2_intent[c] -= scale * dz;
                let hoff = c * HIDDEN_DIM;
                let soff = c * INPUT_DIM;
                for hi in 0..HIDDEN_DIM {
                    dh[hi] += w2_intent[hoff + hi] * dz;
                    w2_intent[hoff + hi] -= scale * (dz * h[hi] + wd * w2_intent[hoff + hi]);
                }
                for xi in 0..INPUT_DIM {
                    if x[xi] != 0.0 {
                        w_skip_intent[soff + xi] -= scale * (dz * x[xi] + wd * w_skip_intent[soff + xi]);
                    } else {
                        w_skip_intent[soff + xi] -= scale * wd * w_skip_intent[soff + xi];
                    }
                }
            }
            for f in 0..NUM_FOCUS {
                let smooth_f = if f == *tgt_focus { 0.96 } else { 0.04 / ((NUM_FOCUS - 1) as f32) };
                let dz = 0.65 * (fprobs[f] - smooth_f);
                b2_focus[f] -= scale * dz;
                let hoff = f * HIDDEN_DIM;
                for hi in 0..HIDDEN_DIM {
                    dh[hi] += w2_focus[hoff + hi] * dz;
                    w2_focus[hoff + hi] -= scale * (dz * h[hi] + wd * w2_focus[hoff + hi]);
                }
            }
            for hi in 0..HIDDEN_DIM {
                if h[hi] > 0.0 {
                    b1[hi] -= scale * dh[hi];
                    let off = hi * INPUT_DIM;
                    for xi in 0..INPUT_DIM {
                        if x[xi] != 0.0 {
                            w1[off + xi] -= scale * (dh[hi] * x[xi] + wd * w1[off + xi]);
                        }
                    }
                }
            }
        }

        if ep % 50 == 0 || ep + 1 == epochs {
            println!("epoch {:>3} | avg_loss = {:.4}", ep, total_loss / (dataset.len() as f32));
        }
    }

    // Verify train convergence
    let mut ok = 0usize;
    for (i, (text, intent, _, ctx_hint)) in raw_samples.iter().enumerate() {
        let _ = (text, ctx_hint);
        let pred = predict_with_weights(
            &dataset[i].0,
            &w1,
            &b1,
            &w2_intent,
            &w_skip_intent,
            &b2_intent,
            &w2_focus,
            &b2_focus,
        );
        if pred.intent == *intent {
            ok += 1;
        }
    }
    println!(
        "Training corpus convergence: {}/{} ({:.2}%)",
        ok,
        raw_samples.len(),
        (ok as f32) * 100.0 / (raw_samples.len() as f32)
    );
    let _ = CustomerIntent::Greeting;

    // Emit compact Rust weights file (no held-out data touched!)
    let mut out = String::new();
    out.push_str("#![forbid(unsafe_code)]\n#![allow(clippy::approx_constant)]\n\n");
    out.push_str("// Generated by `cargo run --bin train_aether` purely from `training_corpus.rs`.\n");
    out.push_str(&format_f32_array("W1", &w1));
    out.push_str(&format_f32_array("B1", &b1));
    out.push_str(&format_f32_array("W2_INTENT", &w2_intent));
    out.push_str(&format_f32_array("W_SKIP_INTENT", &w_skip_intent));
    out.push_str(&format_f32_array("B2_INTENT", &b2_intent));
    out.push_str(&format_f32_array("W2_FOCUS", &w2_focus));
    out.push_str(&format_f32_array("B2_FOCUS", &b2_focus));

    let path = "src/model_weights.rs";
    let mut file = File::create(path).expect("create model_weights.rs");
    file.write_all(out.as_bytes()).expect("write model_weights.rs");
    println!("Wrote {path} ({} bytes source)", out.len());
}
