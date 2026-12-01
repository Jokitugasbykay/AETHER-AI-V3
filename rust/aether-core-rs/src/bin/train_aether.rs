#![forbid(unsafe_code)]

use std::fs::File;
use std::io::Write;

use aether_core_rs::knowledge::KNOWLEDGE_DOCS;
use aether_core_rs::memory::new_memory;
use aether_core_rs::negation::analyze_negation_and_clauses;
use aether_core_rs::neural::{
    HIDDEN1_DIM, HIDDEN2_DIM, INPUT_DIM, NEURAL_PARAM_COUNT, NUM_CTX_REL, NUM_DOCS, NUM_ESC,
    NUM_FOCUS, NUM_INTENTS, NeuralWeights, encode_semantic_with_weights, featurize_for_neural,
    featurize_knowledge_doc, focus_to_index, predict_with_weights,
};
use aether_core_rs::normalizer::normalize_text;
use aether_core_rs::training_corpus::training_samples;

struct Rng(u64);
impl Rng {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u = ((self.0 >> 32) as u32) as f32 / (u32::MAX as f32);
        (u - 0.5) * 0.14
    }
}

fn format_f32_array(name: &str, data: &[f32]) -> String {
    let mut s = format!("pub static {name}: [f32; {}] = [\n", data.len());
    for (idx, v) in data.iter().enumerate() {
        if idx % 10 == 0 {
            s.push_str("    ");
        }
        s.push_str(&format!("{:.5},", v));
        if idx % 10 == 9 || idx + 1 == data.len() {
            s.push('\n');
        } else {
            s.push(' ');
        }
    }
    s.push_str("];\n\n");
    s
}

fn softmax_slice(logits: &[f32]) -> Vec<f32> {
    let max_v = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut exps: Vec<f32> = logits.iter().map(|&v| (v - max_v).exp()).collect();
    let sum: f32 = exps.iter().sum::<f32>().max(1e-8);
    for e in &mut exps {
        *e /= sum;
    }
    exps
}

struct PreparedSample {
    x: [f32; INPUT_DIM],
    intent: usize,
    focus: usize,
    ctx_rel: usize,
    esc: usize,
    doc_idx: Option<usize>,
}

fn build_memory_from_hint(hint: Option<&str>) -> aether_core_rs::types::ConversationMemory {
    let mut mem = new_memory("train-ctx");
    if let Some(h) = hint {
        mem.short_term.turn_count = 2;
        if let Some(svc_part) = h.split_whitespace().find(|p| p.starts_with("ctx_svc:")) {
            let svc = svc_part.trim_start_matches("ctx_svc:");
            mem.session.interested_service_id = Some(svc.to_string());
            if svc == "gemini-pro-18-bulan" {
                mem.session.product_mentioned = Some("Gemini Pro 18 Bulan".to_string());
            }
        }
        if let Some(top_part) = h.split_whitespace().find(|p| p.starts_with("ctx_top:")) {
            let top = top_part.trim_start_matches("ctx_top:");
            mem.short_term.active_topic = Some(top.to_string());
            if !["warranty_claim", "payment"].contains(&top) {
                mem.session.unlisted_service_topic = Some(top.to_string());
            }
        }
    }
    mem
}

fn main() {
    let raw_samples = training_samples();
    let doc_xs: Vec<[f32; INPUT_DIM]> = (0..NUM_DOCS).map(featurize_knowledge_doc).collect();

    let mut dataset: Vec<PreparedSample> = Vec::with_capacity(raw_samples.len());
    for ts in &raw_samples {
        let full_norm = normalize_text(ts.text);
        let neg = analyze_negation_and_clauses(ts.text);
        let mem = build_memory_from_hint(ts.ctx_hint);
        let x = featurize_for_neural(ts.text, &full_norm, &neg, &mem);
        let doc_idx = ts
            .doc_id
            .and_then(|id| KNOWLEDGE_DOCS.iter().position(|d| d.id == id));
        dataset.push(PreparedSample {
            x,
            intent: ts.intent.index(),
            focus: focus_to_index(ts.focus),
            ctx_rel: ts.ctx_rel.index(),
            esc: usize::from(ts.needs_escalation),
            doc_idx,
        });
    }

    let mut rng = Rng(20261202);
    let mut w1 = vec![0.0f32; HIDDEN1_DIM * INPUT_DIM];
    let mut b1 = vec![0.0f32; HIDDEN1_DIM];
    let mut w2 = vec![0.0f32; HIDDEN2_DIM * HIDDEN1_DIM];
    let mut b2 = vec![0.0f32; HIDDEN2_DIM];
    let mut w_intent = vec![0.0f32; NUM_INTENTS * HIDDEN2_DIM];
    let mut w_skip_intent = vec![0.0f32; NUM_INTENTS * INPUT_DIM];
    let mut b_intent = vec![0.0f32; NUM_INTENTS];
    let mut w_focus = vec![0.0f32; NUM_FOCUS * HIDDEN2_DIM];
    let mut b_focus = vec![0.0f32; NUM_FOCUS];
    let mut w_ctx = vec![0.0f32; NUM_CTX_REL * HIDDEN2_DIM];
    let mut b_ctx = vec![0.0f32; NUM_CTX_REL];
    let mut w_esc = vec![0.0f32; NUM_ESC * HIDDEN2_DIM];
    let mut b_esc = vec![0.0f32; NUM_ESC];

    for arr in [
        &mut w1,
        &mut w2,
        &mut w_intent,
        &mut w_skip_intent,
        &mut w_focus,
        &mut w_ctx,
        &mut w_esc,
    ] {
        for w in arr {
            *w = rng.next_f32();
        }
    }

    let lr = 0.085f32;
    let wd = 1e-4f32;
    let epochs = 260usize;

    for ep in 0..epochs {
        let scale = lr * (1.0 - (ep as f32) / ((epochs + 50) as f32));
        let mut total_loss = 0.0f32;

        for sample in &dataset {
            let x = &sample.x;

            // Layer 1 forward
            let mut h1 = [0.0f32; HIDDEN1_DIM];
            for hi in 0..HIDDEN1_DIM {
                let off = hi * INPUT_DIM;
                let mut acc = b1[hi];
                for xi in 0..INPUT_DIM {
                    acc += w1[off + xi] * x[xi];
                }
                h1[hi] = if acc > 0.0 { acc } else { 0.0 };
            }

            // Layer 2 forward (semantic bottleneck)
            let mut h2 = [0.0f32; HIDDEN2_DIM];
            for hi in 0..HIDDEN2_DIM {
                let off = hi * HIDDEN1_DIM;
                let mut acc = b2[hi];
                for k in 0..HIDDEN1_DIM {
                    acc += w2[off + k] * h1[k];
                }
                h2[hi] = if acc > 0.0 { acc } else { 0.0 };
            }

            // Intent logits
            let mut ilogits = [0.0f32; NUM_INTENTS];
            for c in 0..NUM_INTENTS {
                let hoff = c * HIDDEN2_DIM;
                let soff = c * INPUT_DIM;
                let mut acc = b_intent[c];
                for hi in 0..HIDDEN2_DIM {
                    acc += w_intent[hoff + hi] * h2[hi];
                }
                for xi in 0..INPUT_DIM {
                    acc += w_skip_intent[soff + xi] * x[xi];
                }
                ilogits[c] = acc;
            }
            let iprobs = softmax_slice(&ilogits);
            total_loss -= iprobs[sample.intent].max(1e-8).ln();

            // Focus logits
            let mut flogits = [0.0f32; NUM_FOCUS];
            for f in 0..NUM_FOCUS {
                let off = f * HIDDEN2_DIM;
                let mut acc = b_focus[f];
                for hi in 0..HIDDEN2_DIM {
                    acc += w_focus[off + hi] * h2[hi];
                }
                flogits[f] = acc;
            }
            let fprobs = softmax_slice(&flogits);

            // ContextRelation logits
            let mut clogits = [0.0f32; NUM_CTX_REL];
            for r in 0..NUM_CTX_REL {
                let off = r * HIDDEN2_DIM;
                let mut acc = b_ctx[r];
                for hi in 0..HIDDEN2_DIM {
                    acc += w_ctx[off + hi] * h2[hi];
                }
                clogits[r] = acc;
            }
            let cprobs = softmax_slice(&clogits);

            // Escalation logits
            let mut elogits = [0.0f32; NUM_ESC];
            for e in 0..NUM_ESC {
                let off = e * HIDDEN2_DIM;
                let mut acc = b_esc[e];
                for hi in 0..HIDDEN2_DIM {
                    acc += w_esc[off + hi] * h2[hi];
                }
                elogits[e] = acc;
            }
            let eprobs = softmax_slice(&elogits);

            // Backprop into h2
            let mut dh2 = [0.0f32; HIDDEN2_DIM];
            for c in 0..NUM_INTENTS {
                let tgt = if c == sample.intent { 0.96 } else { 0.04 / ((NUM_INTENTS - 1) as f32) };
                let dz = iprobs[c] - tgt;
                b_intent[c] -= scale * dz;
                let hoff = c * HIDDEN2_DIM;
                let soff = c * INPUT_DIM;
                for hi in 0..HIDDEN2_DIM {
                    dh2[hi] += w_intent[hoff + hi] * dz;
                    w_intent[hoff + hi] -= scale * (dz * h2[hi] + wd * w_intent[hoff + hi]);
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
                let tgt = if f == sample.focus { 0.96 } else { 0.04 / ((NUM_FOCUS - 1) as f32) };
                let dz = 0.65 * (fprobs[f] - tgt);
                b_focus[f] -= scale * dz;
                let off = f * HIDDEN2_DIM;
                for hi in 0..HIDDEN2_DIM {
                    dh2[hi] += w_focus[off + hi] * dz;
                    w_focus[off + hi] -= scale * (dz * h2[hi] + wd * w_focus[off + hi]);
                }
            }
            for r in 0..NUM_CTX_REL {
                let tgt = if r == sample.ctx_rel { 0.96 } else { 0.04 / ((NUM_CTX_REL - 1) as f32) };
                let dz = 0.55 * (cprobs[r] - tgt);
                b_ctx[r] -= scale * dz;
                let off = r * HIDDEN2_DIM;
                for hi in 0..HIDDEN2_DIM {
                    dh2[hi] += w_ctx[off + hi] * dz;
                    w_ctx[off + hi] -= scale * (dz * h2[hi] + wd * w_ctx[off + hi]);
                }
            }
            for e in 0..NUM_ESC {
                let tgt = if e == sample.esc { 0.96 } else { 0.04 };
                let dz = 0.45 * (eprobs[e] - tgt);
                b_esc[e] -= scale * dz;
                let off = e * HIDDEN2_DIM;
                for hi in 0..HIDDEN2_DIM {
                    dh2[hi] += w_esc[off + hi] * dz;
                    w_esc[off + hi] -= scale * (dz * h2[hi] + wd * w_esc[off + hi]);
                }
            }

            // Semantic alignment pull between query h2 and aligned KnowledgeDoc embedding
            if let Some(didx) = sample.doc_idx {
                let d_vec = encode_semantic_with_weights(&doc_xs[didx], &w1, &b1, &w2, &b2);
                let norm_h2 = h2.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
                for hi in 0..HIDDEN2_DIM {
                    let q_unit = h2[hi] / norm_h2;
                    dh2[hi] += 0.12 * (q_unit - d_vec[hi]);
                }
            }

            // Backprop h2 -> h1 -> x
            let mut dh1 = [0.0f32; HIDDEN1_DIM];
            for hi in 0..HIDDEN2_DIM {
                if h2[hi] > 0.0 {
                    b2[hi] -= scale * dh2[hi];
                    let off = hi * HIDDEN1_DIM;
                    for k in 0..HIDDEN1_DIM {
                        dh1[k] += w2[off + k] * dh2[hi];
                        w2[off + k] -= scale * (dh2[hi] * h1[k] + wd * w2[off + k]);
                    }
                }
            }
            for hi in 0..HIDDEN1_DIM {
                if h1[hi] > 0.0 {
                    b1[hi] -= scale * dh1[hi];
                    let off = hi * INPUT_DIM;
                    for xi in 0..INPUT_DIM {
                        if x[xi] != 0.0 {
                            w1[off + xi] -= scale * (dh1[hi] * x[xi] + wd * w1[off + xi]);
                        }
                    }
                }
            }
        }

        if ep % 65 == 0 || ep + 1 == epochs {
            println!("epoch {:>3} | avg_loss = {:.4}", ep, total_loss / (dataset.len() as f32));
        }
    }

    let weights = NeuralWeights {
        w1: &w1,
        b1: &b1,
        w2: &w2,
        b2: &b2,
        w_intent: &w_intent,
        w_skip_intent: &w_skip_intent,
        b_intent: &b_intent,
        w_focus: &w_focus,
        b_focus: &b_focus,
        w_ctx: &w_ctx,
        b_ctx: &b_ctx,
        w_esc: &w_esc,
        b_esc: &b_esc,
    };

    let mut intent_ok = 0usize;
    let mut focus_ok = 0usize;
    let mut ctx_ok = 0usize;
    let mut esc_ok = 0usize;
    for sample in &dataset {
        let pred = predict_with_weights(&sample.x, &weights);
        if pred.intent.index() == sample.intent {
            intent_ok += 1;
        }
        if focus_to_index(pred.focus) == sample.focus {
            focus_ok += 1;
        }
        if pred.context_relation.index() == sample.ctx_rel {
            ctx_ok += 1;
        }
        if usize::from(pred.escalation_prob >= 0.5) == sample.esc {
            esc_ok += 1;
        }
    }
    let n = dataset.len();
    println!(
        "Neural Core (params={NEURAL_PARAM_COUNT}): intent={intent_ok}/{n}, focus={focus_ok}/{n}, ctx_rel={ctx_ok}/{n}, esc={esc_ok}/{n}"
    );

    // Precompute aligned 64-d KnowledgeDoc semantic embeddings in the exact same trained latent space
    let mut doc_embs_flat = Vec::with_capacity(NUM_DOCS * HIDDEN2_DIM);
    for dx in &doc_xs {
        let emb = encode_semantic_with_weights(dx, &w1, &b1, &w2, &b2);
        doc_embs_flat.extend_from_slice(&emb);
    }

    let mut out = String::new();
    out.push_str("#![forbid(unsafe_code)]\n#![allow(clippy::approx_constant)]\n\n");
    out.push_str("// Generated by `cargo run --bin train_aether` purely from `training_corpus.rs` + `knowledge.rs`.\n");
    out.push_str(&format_f32_array("W1", &w1));
    out.push_str(&format_f32_array("B1", &b1));
    out.push_str(&format_f32_array("W2", &w2));
    out.push_str(&format_f32_array("B2", &b2));
    out.push_str(&format_f32_array("W_INTENT", &w_intent));
    out.push_str(&format_f32_array("W_SKIP_INTENT", &w_skip_intent));
    out.push_str(&format_f32_array("B_INTENT", &b_intent));
    out.push_str(&format_f32_array("W_FOCUS", &w_focus));
    out.push_str(&format_f32_array("B_FOCUS", &b_focus));
    out.push_str(&format_f32_array("W_CTX", &w_ctx));
    out.push_str(&format_f32_array("B_CTX", &b_ctx));
    out.push_str(&format_f32_array("W_ESC", &w_esc));
    out.push_str(&format_f32_array("B_ESC", &b_esc));
    out.push_str("pub static DOC_EMBEDDINGS: [[f32; 64]; 21] = [\n");
    for d in 0..NUM_DOCS {
        out.push_str("    [\n        ");
        for i in 0..HIDDEN2_DIM {
            out.push_str(&format!("{:.5},", doc_embs_flat[d * HIDDEN2_DIM + i]));
            if i % 8 == 7 && i + 1 < HIDDEN2_DIM {
                out.push_str("\n        ");
            } else if i + 1 < HIDDEN2_DIM {
                out.push(' ');
            }
        }
        out.push_str("\n    ],\n");
    }
    out.push_str("];\n");

    let path = "src/model_weights.rs";
    let mut file = File::create(path).expect("create model_weights.rs");
    file.write_all(out.as_bytes()).expect("write model_weights.rs");
    println!("Wrote {path} ({} bytes source)", out.len());
}
