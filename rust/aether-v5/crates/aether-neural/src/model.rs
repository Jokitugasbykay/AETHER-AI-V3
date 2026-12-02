#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, DialogueAct, ModelProvenanceManifest, NUM_COG_INTENTS, NUM_DIALOGUE_ACTS,
    QueryFacet, SemanticFrame,
};
use crate::tensor::{
    AdamBuf, FrameNeuralInput, QuantMatrix, Rng, STRUCT_DIM, featurize_semantic_frame_buckets,
    fnv1a_64, l2_normalize, read_f32, read_u32, read_u64, sigmoid, softmax_temp,
};

pub const MAGIC_V51: &[u8; 8] = b"AETHV510";
pub const TEACHER_E5_DIM: usize = 384;

pub type TrainBatchItem<'a> = (FrameNeuralInput, usize, usize, Vec<usize>, Option<&'a [f32]>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StudentConfig {
    pub name: &'static str,
    pub buckets: usize,
    pub d_emb: usize,
    pub hidden_dim: usize,
    pub repr_dim: usize,
}

impl StudentConfig {
    /// Original V5 MICRO baseline capacity (~1.25M params).
    pub const fn micro_v50() -> Self {
        Self {
            name: "MICRO-1.25M",
            buckets: 8192,
            d_emb: 128,
            hidden_dim: 384,
            repr_dim: 128,
        }
    }

    /// V5.1 MICRO enhanced capacity (~2.38M params, ~2.3 MB INT8).
    pub const fn micro_v51() -> Self {
        Self {
            name: "MICRO-2.4M",
            buckets: 12288,
            d_emb: 160,
            hidden_dim: 512,
            repr_dim: 160,
        }
    }

    /// V5.1 NANO capacity (~9.7M params, ~9.5 MB INT8) for student scaling study.
    pub const fn nano_v51() -> Self {
        Self {
            name: "NANO-9.7M",
            buckets: 32768,
            d_emb: 256,
            hidden_dim: 768,
            repr_dim: 256,
        }
    }

    pub const fn input_dim(self) -> usize {
        self.d_emb * 2 + STRUCT_DIM
    }
}

#[derive(Debug, Clone)]
pub struct NeuralInference {
    pub primary_intent: CognitiveIntent,
    pub primary_prob: f32,
    pub ranked_intents: Vec<(CognitiveIntent, f32)>,
    pub multi_intents: Vec<(CognitiveIntent, f32)>,
    pub dialogue_act: DialogueAct,
    pub dialogue_act_prob: f32,
    pub ranked_acts: Vec<(DialogueAct, f32)>,
    pub predicted_facets: Vec<(QueryFacet, f32)>,
    pub semantic_vec: Vec<f32>,
    pub max_proto_cos: f32,
    pub best_proto_intent: CognitiveIntent,
    pub ood_energy: f32,
    pub entropy: f32,
    pub is_ood_neural: bool,
}

/// Clause-Aware Residual Subword MLP with Multi-Task Heads:
/// - 24 CognitiveIntent softmax + Energy-based OOD
/// - 24 Multi-Intent BCE
/// - 16 DialogueAct conversational cognition softmax
/// - 384-d Offline E5-small (MIT) semantic alignment projector (training-only, dropped at INT8 export)
pub struct MicroClauseEncoder {
    pub cfg: StudentConfig,
    pub emb: Vec<f32>,      // [buckets x d_emb]
    pub w1: Vec<f32>,       // [hidden_dim x input_dim]
    pub b1: Vec<f32>,       // [hidden_dim]
    pub w2: Vec<f32>,       // [repr_dim x hidden_dim]
    pub b2: Vec<f32>,       // [repr_dim]
    pub w_skip: Vec<f32>,   // [repr_dim x input_dim]
    pub w_intent: Vec<f32>, // [24 x repr_dim]
    pub b_intent: Vec<f32>, // [24]
    pub w_multi: Vec<f32>,  // [24 x repr_dim]
    pub b_multi: Vec<f32>,  // [24]
    pub w_act: Vec<f32>,    // [16 x repr_dim]
    pub b_act: Vec<f32>,    // [16]
    pub w_e5: Vec<f32>,     // [384 x repr_dim] training-only distillation projector
    pub centroids: Vec<f32>, // [24 x repr_dim]
    pub temperature: f32,
    pub ood_cos_threshold: f32,
    pub ood_energy_threshold: f32,
    pub teacher_tag: String,
}

impl MicroClauseEncoder {
    pub fn new(seed: u64) -> Self {
        Self::with_config(StudentConfig::micro_v51(), seed, "Multi-Teacher: Qwen2.5-1.5B (Apache-2.0) + E5-small (MIT) + Symbolic")
    }

    pub fn with_config(cfg: StudentConfig, seed: u64, teacher_tag: &str) -> Self {
        let mut rng = Rng::new(seed);
        let in_dim = cfg.input_dim();
        let mut emb = vec![0.0; cfg.buckets * cfg.d_emb];
        let mut w1 = vec![0.0; cfg.hidden_dim * in_dim];
        let mut w2 = vec![0.0; cfg.repr_dim * cfg.hidden_dim];
        let mut w_skip = vec![0.0; cfg.repr_dim * in_dim];
        let mut w_intent = vec![0.0; NUM_COG_INTENTS * cfg.repr_dim];
        let mut w_multi = vec![0.0; NUM_COG_INTENTS * cfg.repr_dim];
        let mut w_act = vec![0.0; NUM_DIALOGUE_ACTS * cfg.repr_dim];
        let mut w_e5 = vec![0.0; TEACHER_E5_DIM * cfg.repr_dim];

        rng.fill_uniform(&mut emb, 0.06);
        rng.fill_xavier(&mut w1, in_dim, cfg.hidden_dim);
        rng.fill_xavier(&mut w2, cfg.hidden_dim, cfg.repr_dim);
        rng.fill_xavier(&mut w_skip, in_dim, cfg.repr_dim);
        rng.fill_xavier(&mut w_intent, cfg.repr_dim, NUM_COG_INTENTS);
        rng.fill_xavier(&mut w_multi, cfg.repr_dim, NUM_COG_INTENTS);
        rng.fill_xavier(&mut w_act, cfg.repr_dim, NUM_DIALOGUE_ACTS);
        rng.fill_xavier(&mut w_e5, cfg.repr_dim, TEACHER_E5_DIM);

        Self {
            cfg,
            emb,
            w1,
            b1: vec![0.0; cfg.hidden_dim],
            w2,
            b2: vec![0.0; cfg.repr_dim],
            w_skip,
            w_intent,
            b_intent: vec![0.0; NUM_COG_INTENTS],
            w_multi,
            b_multi: vec![-1.5; NUM_COG_INTENTS],
            w_act,
            b_act: vec![0.0; NUM_DIALOGUE_ACTS],
            w_e5,
            centroids: vec![0.0; NUM_COG_INTENTS * cfg.repr_dim],
            temperature: 1.0,
            ood_cos_threshold: 0.45,
            ood_energy_threshold: -2.0,
            teacher_tag: teacher_tag.to_string(),
        }
    }

    pub fn param_count(&self) -> usize {
        self.emb.len()
            + self.w1.len()
            + self.b1.len()
            + self.w2.len()
            + self.b2.len()
            + self.w_skip.len()
            + self.w_intent.len()
            + self.b_intent.len()
            + self.w_multi.len()
            + self.b_multi.len()
            + self.w_act.len()
            + self.b_act.len()
            + self.centroids.len()
    }

    fn pool_ids_f32(&self, ids: &[usize]) -> Vec<f32> {
        let d = self.cfg.d_emb;
        let mut out = vec![0.0f32; d];
        let inv = 1.0 / (ids.len().max(1) as f32).sqrt();
        for &id in ids {
            let off = (id % self.cfg.buckets) * d;
            for (dst, &val) in out.iter_mut().zip(self.emb[off..off + d].iter()) {
                *dst += val * inv;
            }
        }
        out
    }

    fn encode_input_f32(&self, inp: &FrameNeuralInput) -> Vec<f32> {
        let p_full = self.pool_ids_f32(&inp.full_ids);
        let p_aff = self.pool_ids_f32(&inp.aff_ids);
        let mut x = Vec::with_capacity(self.cfg.input_dim());
        x.extend_from_slice(&p_full);
        x.extend_from_slice(&p_aff);
        x.extend_from_slice(&inp.struct_feats);
        x
    }

    pub fn forward_f32(&self, inp: &FrameNeuralInput) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
        let in_dim = self.cfg.input_dim();
        let h_dim = self.cfg.hidden_dim;
        let r_dim = self.cfg.repr_dim;
        let x = self.encode_input_f32(inp);

        let mut h = vec![0.0f32; h_dim];
        linear_fwd(&x, &self.w1, &self.b1, h_dim, in_dim, &mut h);
        for v in &mut h {
            if *v < 0.0 {
                *v = 0.0;
            }
        }
        let mut repr = vec![0.0f32; r_dim];
        linear_fwd(&h, &self.w2, &self.b2, r_dim, h_dim, &mut repr);
        let zero_b = vec![0.0f32; r_dim];
        let mut skip_v = vec![0.0f32; r_dim];
        linear_fwd(&x, &self.w_skip, &zero_b, r_dim, in_dim, &mut skip_v);
        for c in 0..r_dim {
            repr[c] += skip_v[c];
        }
        l2_normalize(&mut repr);

        let mut logits = vec![0.0f32; NUM_COG_INTENTS];
        linear_fwd(&repr, &self.w_intent, &self.b_intent, NUM_COG_INTENTS, r_dim, &mut logits);
        let mut m_logits = vec![0.0f32; NUM_COG_INTENTS];
        linear_fwd(&repr, &self.w_multi, &self.b_multi, NUM_COG_INTENTS, r_dim, &mut m_logits);
        let mut act_logits = vec![0.0f32; NUM_DIALOGUE_ACTS];
        linear_fwd(&repr, &self.w_act, &self.b_act, NUM_DIALOGUE_ACTS, r_dim, &mut act_logits);

        (logits, m_logits, act_logits, repr)
    }

    pub fn train_epoch(
        &mut self,
        batch: &[TrainBatchItem<'_>],
        opt: &mut EncoderAdamOpt,
        lr: f32,
        step: &mut usize,
    ) -> f32 {
        let in_dim = self.cfg.input_dim();
        let h_dim = self.cfg.hidden_dim;
        let r_dim = self.cfg.repr_dim;
        let d_emb = self.cfg.d_emb;
        let ls = 0.04f32;
        let mut loss_sum = 0.0f32;

        // Mini-batch SGD (batch_size = 8) for high throughput on 12K+ training sets
        for mini in batch.chunks(8) {
            *step += 1;
            let inv_bs = 1.0 / (mini.len().max(1) as f32);
            let mut d_w1_acc = vec![0.0f32; self.w1.len()];
            let mut d_b1_acc = vec![0.0f32; self.b1.len()];
            let mut d_w2_acc = vec![0.0f32; self.w2.len()];
            let mut d_b2_acc = vec![0.0f32; self.b2.len()];
            let mut d_wskip_acc = vec![0.0f32; self.w_skip.len()];
            let mut d_wint_acc = vec![0.0f32; self.w_intent.len()];
            let mut d_bint_acc = vec![0.0f32; self.b_intent.len()];
            let mut d_wm_acc = vec![0.0f32; self.w_multi.len()];
            let mut d_bm_acc = vec![0.0f32; self.b_multi.len()];
            let mut d_wact_acc = vec![0.0f32; self.w_act.len()];
            let mut d_bact_acc = vec![0.0f32; self.b_act.len()];
            let mut d_we5_acc = vec![0.0f32; self.w_e5.len()];
            let mut has_teacher = false;
            let mut gmap: std::collections::HashMap<usize, Vec<f32>> = std::collections::HashMap::new();

            for (inp, y_pri, y_act, y_sec, teacher_opt) in mini {
                let x = self.encode_input_f32(inp);
                let mut h_pre = vec![0.0f32; h_dim];
                linear_fwd(&x, &self.w1, &self.b1, h_dim, in_dim, &mut h_pre);
                let h: Vec<f32> = h_pre.iter().map(|&v| if v > 0.0 { v } else { 0.0 }).collect();

                let mut pre_norm = vec![0.0f32; r_dim];
                linear_fwd(&h, &self.w2, &self.b2, r_dim, h_dim, &mut pre_norm);
                let zero_b = vec![0.0f32; r_dim];
                let mut skip_v = vec![0.0f32; r_dim];
                linear_fwd(&x, &self.w_skip, &zero_b, r_dim, in_dim, &mut skip_v);
                for c in 0..r_dim {
                    pre_norm[c] += skip_v[c];
                }

                let sq: f32 = pre_norm.iter().map(|v| v * v).sum();
                let norm = sq.sqrt().max(1e-6);
                let repr: Vec<f32> = pre_norm.iter().map(|v| v / norm).collect();

                // 1. Primary Intent loss
                let mut logits = vec![0.0f32; NUM_COG_INTENTS];
                linear_fwd(&repr, &self.w_intent, &self.b_intent, NUM_COG_INTENTS, r_dim, &mut logits);
                let probs = softmax_temp(&logits, 1.0);
                loss_sum += -(probs[*y_pri].max(1e-7)).ln();
                let mut d_logits = vec![0.0f32; NUM_COG_INTENTS];
                let smooth_other = ls / (NUM_COG_INTENTS as f32);
                for c in 0..NUM_COG_INTENTS {
                    let target = if c == *y_pri { 1.0 - ls + smooth_other } else { smooth_other };
                    d_logits[c] = (probs[c] - target) * inv_bs;
                }

                // 2. DialogueAct 16-class loss
                let mut a_logits = vec![0.0f32; NUM_DIALOGUE_ACTS];
                linear_fwd(&repr, &self.w_act, &self.b_act, NUM_DIALOGUE_ACTS, r_dim, &mut a_logits);
                let a_probs = softmax_temp(&a_logits, 1.0);
                let mut d_a_logits = vec![0.0f32; NUM_DIALOGUE_ACTS];
                let a_smooth = ls / (NUM_DIALOGUE_ACTS as f32);
                for c in 0..NUM_DIALOGUE_ACTS {
                    let tgt = if c == *y_act { 1.0 - ls + a_smooth } else { a_smooth };
                    d_a_logits[c] = (a_probs[c] - tgt) * 0.65 * inv_bs;
                }

                // 3. Multi-Intent BCE loss
                let mut m_logits = vec![0.0f32; NUM_COG_INTENTS];
                linear_fwd(&repr, &self.w_multi, &self.b_multi, NUM_COG_INTENTS, r_dim, &mut m_logits);
                let mut d_m_logits = vec![0.0f32; NUM_COG_INTENTS];
                for c in 0..NUM_COG_INTENTS {
                    let is_pos = c == *y_pri || y_sec.contains(&c);
                    let p = sigmoid(m_logits[c]);
                    d_m_logits[c] = (p - if is_pos { 1.0 } else { 0.0 }) * 0.25 * inv_bs;
                }

                let mut d_repr = vec![0.0f32; r_dim];
                linear_bwd(&repr, &d_logits, &self.w_intent, NUM_COG_INTENTS, r_dim, &mut d_repr, &mut d_wint_acc, &mut d_bint_acc);
                linear_bwd(&repr, &d_a_logits, &self.w_act, NUM_DIALOGUE_ACTS, r_dim, &mut d_repr, &mut d_wact_acc, &mut d_bact_acc);
                linear_bwd(&repr, &d_m_logits, &self.w_multi, NUM_COG_INTENTS, r_dim, &mut d_repr, &mut d_wm_acc, &mut d_bm_acc);

                // 4. Offline E5-small (MIT) 384-d Representation Distillation
                if let Some(tvec) = teacher_opt {
                    has_teacher = true;
                    let z_e5 = [0.0f32; TEACHER_E5_DIM];
                    let mut proj = vec![0.0f32; TEACHER_E5_DIM];
                    linear_fwd(&repr, &self.w_e5, &z_e5, TEACHER_E5_DIM, r_dim, &mut proj);
                    let p_norm = proj.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
                    let mut cos = 0.0f32;
                    for i in 0..TEACHER_E5_DIM {
                        cos += (proj[i] / p_norm) * tvec[i];
                    }
                    let mut d_proj = vec![0.0f32; TEACHER_E5_DIM];
                    let w_d = 0.55f32 * inv_bs;
                    for i in 0..TEACHER_E5_DIM {
                        let pn = proj[i] / p_norm;
                        d_proj[i] = w_d * (cos * pn - tvec[i]) / p_norm;
                    }
                    let mut d_b_unused = [0.0f32; TEACHER_E5_DIM];
                    linear_bwd(&repr, &d_proj, &self.w_e5, TEACHER_E5_DIM, r_dim, &mut d_repr, &mut d_we5_acc, &mut d_b_unused);
                }

                // Backprop through L2 normalize
                let dot_dr_r: f32 = d_repr.iter().zip(repr.iter()).map(|(&a, &b)| a * b).sum();
                let mut d_pre = vec![0.0f32; r_dim];
                for c in 0..r_dim {
                    d_pre[c] = (d_repr[c] - repr[c] * dot_dr_r) / norm;
                }

                let mut d_h = vec![0.0f32; h_dim];
                linear_bwd(&h, &d_pre, &self.w2, r_dim, h_dim, &mut d_h, &mut d_w2_acc, &mut d_b2_acc);
                for i in 0..h_dim {
                    if h_pre[i] <= 0.0 {
                        d_h[i] = 0.0;
                    }
                }

                let mut d_x = vec![0.0f32; in_dim];
                let mut d_bskip_unused = vec![0.0f32; r_dim];
                linear_bwd(&x, &d_pre, &self.w_skip, r_dim, in_dim, &mut d_x, &mut d_wskip_acc, &mut d_bskip_unused);
                linear_bwd(&x, &d_h, &self.w1, h_dim, in_dim, &mut d_x, &mut d_w1_acc, &mut d_b1_acc);

                let inv_full = 1.0 / (inp.full_ids.len().max(1) as f32).sqrt();
                for &raw_id in &inp.full_ids {
                    let id = raw_id % self.cfg.buckets;
                    let entry = gmap.entry(id).or_insert_with(|| vec![0.0f32; d_emb]);
                    for c in 0..d_emb {
                        entry[c] += d_x[c] * inv_full;
                    }
                }
                let inv_aff = 1.0 / (inp.aff_ids.len().max(1) as f32).sqrt();
                for &raw_id in &inp.aff_ids {
                    let id = raw_id % self.cfg.buckets;
                    let entry = gmap.entry(id).or_insert_with(|| vec![0.0f32; d_emb]);
                    for c in 0..d_emb {
                        entry[c] += d_x[d_emb + c] * inv_aff;
                    }
                }
            }

            let grads: Vec<(usize, Vec<f32>)> = gmap.into_iter().collect();
            opt.emb.step_sparse_rows(&mut self.emb, &grads, d_emb, lr, 1e-4, *step);
            opt.w1.step(&mut self.w1, &d_w1_acc, lr, 2e-4, *step);
            opt.b1.step(&mut self.b1, &d_b1_acc, lr, 0.0, *step);
            opt.w2.step(&mut self.w2, &d_w2_acc, lr, 2e-4, *step);
            opt.b2.step(&mut self.b2, &d_b2_acc, lr, 0.0, *step);
            opt.w_skip.step(&mut self.w_skip, &d_wskip_acc, lr, 2e-4, *step);
            opt.w_intent.step(&mut self.w_intent, &d_wint_acc, lr, 2e-4, *step);
            opt.b_intent.step(&mut self.b_intent, &d_bint_acc, lr, 0.0, *step);
            opt.w_multi.step(&mut self.w_multi, &d_wm_acc, lr, 2e-4, *step);
            opt.b_multi.step(&mut self.b_multi, &d_bm_acc, lr, 0.0, *step);
            opt.w_act.step(&mut self.w_act, &d_wact_acc, lr, 2e-4, *step);
            opt.b_act.step(&mut self.b_act, &d_bact_acc, lr, 0.0, *step);
            if has_teacher {
                opt.w_e5.step(&mut self.w_e5, &d_we5_acc, lr, 1e-4, *step);
            }
        }
        loss_sum / (batch.len().max(1) as f32)
    }

    pub fn recompute_centroids(&mut self, train: &[(FrameNeuralInput, usize)]) {
        let r_dim = self.cfg.repr_dim;
        self.centroids.fill(0.0);
        let mut counts = [0usize; NUM_COG_INTENTS];
        for (inp, y) in train {
            let (_, _, _, repr) = self.forward_f32(inp);
            let off = y * r_dim;
            for (dst, &val) in self.centroids[off..off + r_dim].iter_mut().zip(repr.iter()) {
                *dst += val;
            }
            counts[*y] += 1;
        }
        for (idx, &cnt) in counts.iter().enumerate() {
            if cnt > 0 {
                let off = idx * r_dim;
                l2_normalize(&mut self.centroids[off..off + r_dim]);
            }
        }
    }

    /// Calibrates softmax temperature `T`, `ood_cos_threshold`, AND `ood_energy_threshold`
    /// strictly on the disjoint validation set.
    pub fn calibrate_on_validation(&mut self, val: &[(FrameNeuralInput, usize)]) {
        let cached: Vec<(Vec<f32>, usize, f32)> = val
            .iter()
            .map(|(inp, y)| {
                let (logits, _, _, repr) = self.forward_f32(inp);
                let max_cos = self.max_centroid_cos(&repr);
                (logits, *y, max_cos)
            })
            .collect();

        let mut best_t = 1.0f32;
        let mut best_nll = f32::INFINITY;
        for step in 5..=25 {
            let t = (step as f32) * 0.1;
            let mut nll = 0.0f32;
            for (logits, y, _) in &cached {
                let probs = softmax_temp(logits, t);
                nll += -(probs[*y].max(1e-6)).ln();
            }
            if nll < best_nll {
                best_nll = nll;
                best_t = t;
            }
        }
        self.temperature = best_t;

        let mut in_cos_vals = Vec::new();
        let mut ood_cos_vals = Vec::new();
        let mut in_energy_vals = Vec::new();
        let mut ood_energy_vals = Vec::new();
        for (logits, y, cos) in &cached {
            let energy = compute_in_domain_energy(logits, self.temperature);
            if *y == CognitiveIntent::OutOfDomain.index() {
                ood_cos_vals.push(*cos);
                ood_energy_vals.push(energy);
            } else {
                in_cos_vals.push(*cos);
                in_energy_vals.push(energy);
            }
        }
        if !in_cos_vals.is_empty() && !ood_cos_vals.is_empty() {
            in_cos_vals.sort_by(|a, b| a.total_cmp(b));
            ood_cos_vals.sort_by(|a, b| a.total_cmp(b));
            let in_p10 = in_cos_vals[(in_cos_vals.len() as f32 * 0.10) as usize];
            let ood_p90 = ood_cos_vals[((ood_cos_vals.len() as f32 * 0.90) as usize).min(ood_cos_vals.len() - 1)];
            self.ood_cos_threshold = ((in_p10 + ood_p90) * 0.5).clamp(0.32, 0.72);

            in_energy_vals.sort_by(|a, b| a.total_cmp(b));
            ood_energy_vals.sort_by(|a, b| a.total_cmp(b));
            let in_e90 = in_energy_vals[((in_energy_vals.len() as f32 * 0.90) as usize).min(in_energy_vals.len() - 1)];
            let ood_e10 = ood_energy_vals[(ood_energy_vals.len() as f32 * 0.10) as usize];
            self.ood_energy_threshold = (in_e90 + ood_e10) * 0.5;
        }
    }

    fn max_centroid_cos(&self, repr: &[f32]) -> f32 {
        let r_dim = self.cfg.repr_dim;
        let mut best = -1.0f32;
        for idx in 0..NUM_COG_INTENTS {
            let c = CognitiveIntent::from_index(idx);
            if c == CognitiveIntent::OutOfDomain {
                continue;
            }
            let off = idx * r_dim;
            let dot: f32 = repr
                .iter()
                .zip(self.centroids[off..off + r_dim].iter())
                .map(|(&a, &b)| a * b)
                .sum();
            if dot > best {
                best = dot;
            }
        }
        best
    }

    pub fn quantize(&self) -> QuantMicroClauseEncoder {
        let in_dim = self.cfg.input_dim();
        QuantMicroClauseEncoder {
            tier_name: self.cfg.name.to_string(),
            buckets: self.cfg.buckets,
            d_emb: self.cfg.d_emb,
            hidden_dim: self.cfg.hidden_dim,
            repr_dim: self.cfg.repr_dim,
            param_count: self.param_count(),
            emb: QuantMatrix::from_f32(&self.emb, self.cfg.buckets, self.cfg.d_emb),
            w1: QuantMatrix::from_f32(&self.w1, self.cfg.hidden_dim, in_dim),
            b1: self.b1.clone(),
            w2: QuantMatrix::from_f32(&self.w2, self.cfg.repr_dim, self.cfg.hidden_dim),
            b2: self.b2.clone(),
            w_skip: QuantMatrix::from_f32(&self.w_skip, self.cfg.repr_dim, in_dim),
            w_intent: QuantMatrix::from_f32(&self.w_intent, NUM_COG_INTENTS, self.cfg.repr_dim),
            b_intent: self.b_intent.clone(),
            w_multi: QuantMatrix::from_f32(&self.w_multi, NUM_COG_INTENTS, self.cfg.repr_dim),
            b_multi: self.b_multi.clone(),
            w_act: QuantMatrix::from_f32(&self.w_act, NUM_DIALOGUE_ACTS, self.cfg.repr_dim),
            b_act: self.b_act.clone(),
            centroids: QuantMatrix::from_f32(&self.centroids, NUM_COG_INTENTS, self.cfg.repr_dim),
            temperature: self.temperature,
            ood_cos_threshold: self.ood_cos_threshold,
            ood_energy_threshold: self.ood_energy_threshold,
            teacher_tag: self.teacher_tag.clone(),
            checksum: 0,
        }
        .with_checksum()
    }
}

pub struct EncoderAdamOpt {
    emb: AdamBuf,
    w1: AdamBuf,
    b1: AdamBuf,
    w2: AdamBuf,
    b2: AdamBuf,
    w_skip: AdamBuf,
    w_intent: AdamBuf,
    b_intent: AdamBuf,
    w_multi: AdamBuf,
    b_multi: AdamBuf,
    w_act: AdamBuf,
    b_act: AdamBuf,
    w_e5: AdamBuf,
}

impl EncoderAdamOpt {
    pub fn new(m: &MicroClauseEncoder) -> Self {
        Self {
            emb: AdamBuf::new(m.emb.len()),
            w1: AdamBuf::new(m.w1.len()),
            b1: AdamBuf::new(m.b1.len()),
            w2: AdamBuf::new(m.w2.len()),
            b2: AdamBuf::new(m.b2.len()),
            w_skip: AdamBuf::new(m.w_skip.len()),
            w_intent: AdamBuf::new(m.w_intent.len()),
            b_intent: AdamBuf::new(m.b_intent.len()),
            w_multi: AdamBuf::new(m.w_multi.len()),
            b_multi: AdamBuf::new(m.b_multi.len()),
            w_act: AdamBuf::new(m.w_act.len()),
            b_act: AdamBuf::new(m.b_act.len()),
            w_e5: AdamBuf::new(m.w_e5.len()),
        }
    }
}

/// Free-energy OOD score over in-domain logits (`-T * log sum_{c != OOD} exp(z_c / T)`).
/// Higher (less negative) energy indicates lower in-domain support (higher OOD likelihood).
pub fn compute_in_domain_energy(logits: &[f32], temperature: f32) -> f32 {
    let t = temperature.max(0.2);
    let ood_idx = CognitiveIntent::OutOfDomain.index();
    let max_l = logits
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != ood_idx)
        .map(|(_, &v)| v / t)
        .fold(f32::NEG_INFINITY, f32::max);
    let sum_exp: f32 = logits
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != ood_idx)
        .map(|(_, &v)| (v / t - max_l).exp())
        .sum();
    -t * (max_l + sum_exp.max(1e-8).ln())
}

/// INT8 Quantized Inference Engine deployed into WASM / CPU runtimes.
#[derive(Debug, Clone)]
pub struct QuantMicroClauseEncoder {
    pub tier_name: String,
    pub buckets: usize,
    pub d_emb: usize,
    pub hidden_dim: usize,
    pub repr_dim: usize,
    pub param_count: usize,
    pub emb: QuantMatrix,
    pub w1: QuantMatrix,
    pub b1: Vec<f32>,
    pub w2: QuantMatrix,
    pub b2: Vec<f32>,
    pub w_skip: QuantMatrix,
    pub w_intent: QuantMatrix,
    pub b_intent: Vec<f32>,
    pub w_multi: QuantMatrix,
    pub b_multi: Vec<f32>,
    pub w_act: QuantMatrix,
    pub b_act: Vec<f32>,
    pub centroids: QuantMatrix,
    pub temperature: f32,
    pub ood_cos_threshold: f32,
    pub ood_energy_threshold: f32,
    pub teacher_tag: String,
    pub checksum: u64,
}

impl QuantMicroClauseEncoder {
    fn compute_payload_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.weight_bytes() + 512);
        buf.extend_from_slice(MAGIC_V51);
        buf.extend_from_slice(&(self.buckets as u32).to_le_bytes());
        buf.extend_from_slice(&(self.d_emb as u32).to_le_bytes());
        buf.extend_from_slice(&(self.hidden_dim as u32).to_le_bytes());
        buf.extend_from_slice(&(self.repr_dim as u32).to_le_bytes());
        buf.extend_from_slice(&(self.param_count as u32).to_le_bytes());
        buf.extend_from_slice(&self.temperature.to_le_bytes());
        buf.extend_from_slice(&self.ood_cos_threshold.to_le_bytes());
        buf.extend_from_slice(&self.ood_energy_threshold.to_le_bytes());

        let write_str = |b: &mut Vec<u8>, s: &str| {
            let sb = s.as_bytes();
            b.extend_from_slice(&(sb.len() as u32).to_le_bytes());
            b.extend_from_slice(sb);
        };
        write_str(&mut buf, &self.tier_name);
        write_str(&mut buf, &self.teacher_tag);

        self.emb.write_to(&mut buf);
        self.w1.write_to(&mut buf);
        for &v in &self.b1 { buf.extend_from_slice(&v.to_le_bytes()); }
        self.w2.write_to(&mut buf);
        for &v in &self.b2 { buf.extend_from_slice(&v.to_le_bytes()); }
        self.w_skip.write_to(&mut buf);
        self.w_intent.write_to(&mut buf);
        for &v in &self.b_intent { buf.extend_from_slice(&v.to_le_bytes()); }
        self.w_multi.write_to(&mut buf);
        for &v in &self.b_multi { buf.extend_from_slice(&v.to_le_bytes()); }
        self.w_act.write_to(&mut buf);
        for &v in &self.b_act { buf.extend_from_slice(&v.to_le_bytes()); }
        self.centroids.write_to(&mut buf);
        buf
    }

    pub fn with_checksum(mut self) -> Self {
        self.checksum = fnv1a_64(&self.compute_payload_bytes());
        self
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut payload = self.compute_payload_bytes();
        let sum = fnv1a_64(&payload);
        payload.extend_from_slice(&sum.to_le_bytes());
        payload
    }

    pub fn from_verified_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 48 {
            return Err("artifact too small");
        }
        let (payload, tail) = bytes.split_at(bytes.len() - 8);
        let expected_sum = u64::from_le_bytes(tail.try_into().map_err(|_| "bad checksum")?);
        let actual_sum = fnv1a_64(payload);
        if actual_sum != expected_sum {
            return Err("artifact checksum mismatch (possible tampering or corruption)");
        }
        let mut cur = payload;
        if cur.len() < 8 || &cur[..8] != MAGIC_V51 {
            return Err("invalid V5.1 artifact magic");
        }
        cur = &cur[8..];
        let buckets = read_u32(&mut cur)? as usize;
        let d_emb = read_u32(&mut cur)? as usize;
        let hidden_dim = read_u32(&mut cur)? as usize;
        let repr_dim = read_u32(&mut cur)? as usize;
        let param_count = read_u32(&mut cur)? as usize;
        let temperature = read_f32(&mut cur)?;
        let ood_cos_threshold = read_f32(&mut cur)?;
        let ood_energy_threshold = read_f32(&mut cur)?;

        let read_str = |c: &mut &[u8]| -> Result<String, &'static str> {
            let len = read_u32(c)? as usize;
            if c.len() < len {
                return Err("truncated string");
            }
            let (h, r) = c.split_at(len);
            *c = r;
            String::from_utf8(h.to_vec()).map_err(|_| "invalid utf8")
        };
        let tier_name = read_str(&mut cur)?;
        let teacher_tag = read_str(&mut cur)?;

        let emb = QuantMatrix::read_from(&mut cur)?;
        let w1 = QuantMatrix::read_from(&mut cur)?;
        let b1 = read_f32_vec(&mut cur, hidden_dim)?;
        let w2 = QuantMatrix::read_from(&mut cur)?;
        let b2 = read_f32_vec(&mut cur, repr_dim)?;
        let w_skip = QuantMatrix::read_from(&mut cur)?;
        let w_intent = QuantMatrix::read_from(&mut cur)?;
        let b_intent = read_f32_vec(&mut cur, NUM_COG_INTENTS)?;
        let w_multi = QuantMatrix::read_from(&mut cur)?;
        let b_multi = read_f32_vec(&mut cur, NUM_COG_INTENTS)?;
        let w_act = QuantMatrix::read_from(&mut cur)?;
        let b_act = read_f32_vec(&mut cur, NUM_DIALOGUE_ACTS)?;
        let centroids = QuantMatrix::read_from(&mut cur)?;
        if !cur.is_empty() {
            return Err("unexpected trailing bytes in artifact");
        }
        Ok(Self {
            tier_name,
            buckets,
            d_emb,
            hidden_dim,
            repr_dim,
            param_count,
            emb,
            w1,
            b1,
            w2,
            b2,
            w_skip,
            w_intent,
            b_intent,
            w_multi,
            b_multi,
            w_act,
            b_act,
            centroids,
            temperature,
            ood_cos_threshold,
            ood_energy_threshold,
            teacher_tag,
            checksum: actual_sum,
        })
    }

    pub fn weight_bytes(&self) -> usize {
        self.emb.byte_size()
            + self.w1.byte_size()
            + self.w2.byte_size()
            + self.w_skip.byte_size()
            + self.w_intent.byte_size()
            + self.w_multi.byte_size()
            + self.w_act.byte_size()
            + self.centroids.byte_size()
            + (self.b1.len() + self.b2.len() + self.b_intent.len() + self.b_multi.len() + self.b_act.len()) * 4
    }

    pub fn provenance_manifest(&self) -> ModelProvenanceManifest {
        ModelProvenanceManifest {
            architecture: "ClauseAwareMicroSubwordResMLP-V5.1 (Multi-Task Intent+DialogueAct+EnergyOOD)".into(),
            tier: format!("{} ({} params)", self.tier_name, self.param_count),
            param_count: self.param_count,
            int8_weight_bytes: self.weight_bytes(),
            quantization: "INT8 symmetric per-row + FNV-1a verified".into(),
            teacher_provenance: self.teacher_tag.clone(),
            teacher_license: "Apache-2.0 (Qwen2.5-1.5B) + MIT (multilingual-e5-small)".into(),
            artifact_checksum: self.checksum,
        }
    }

    fn pool_ids_quant(&self, ids: &[usize]) -> Vec<f32> {
        let mut out = vec![0.0f32; self.d_emb];
        let inv = 1.0 / (ids.len().max(1) as f32).sqrt();
        for &id in ids {
            self.emb.row_dequant_add(id % self.buckets, inv, &mut out);
        }
        out
    }

    pub fn infer_frame(&self, frame: &SemanticFrame) -> NeuralInference {
        let inp = featurize_semantic_frame_buckets(frame, self.buckets);
        self.infer_input(&inp)
    }

    pub fn infer_input(&self, inp: &FrameNeuralInput) -> NeuralInference {
        let p_full = self.pool_ids_quant(&inp.full_ids);
        let p_aff = self.pool_ids_quant(&inp.aff_ids);
        let mut x = Vec::with_capacity(self.d_emb * 2 + STRUCT_DIM);
        x.extend_from_slice(&p_full);
        x.extend_from_slice(&p_aff);
        x.extend_from_slice(&inp.struct_feats);

        let mut h = self.b1.clone();
        self.w1.matvec_add(&x, &mut h);
        for v in &mut h {
            if *v < 0.0 {
                *v = 0.0;
            }
        }
        let mut repr = self.b2.clone();
        self.w2.matvec_add(&h, &mut repr);
        self.w_skip.matvec_add(&x, &mut repr);
        l2_normalize(&mut repr);

        let mut logits = self.b_intent.clone();
        self.w_intent.matvec_add(&repr, &mut logits);
        let probs = softmax_temp(&logits, self.temperature);
        let ood_energy = compute_in_domain_energy(&logits, self.temperature);

        let mut m_logits = self.b_multi.clone();
        self.w_multi.matvec_add(&repr, &mut m_logits);

        let mut a_logits = self.b_act.clone();
        self.w_act.matvec_add(&repr, &mut a_logits);
        let a_probs = softmax_temp(&a_logits, self.temperature.max(0.8));

        let mut ranked: Vec<(CognitiveIntent, f32)> = probs
            .iter()
            .enumerate()
            .map(|(i, &p)| (CognitiveIntent::from_index(i), p))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));

        let mut ranked_acts: Vec<(DialogueAct, f32)> = a_probs
            .iter()
            .enumerate()
            .map(|(i, &p)| (DialogueAct::from_index(i), p))
            .collect();
        ranked_acts.sort_by(|a, b| b.1.total_cmp(&a.1));

        let multi_intents: Vec<(CognitiveIntent, f32)> = m_logits
            .iter()
            .enumerate()
            .filter_map(|(i, &l)| {
                let p = sigmoid(l);
                if p >= 0.42 {
                    Some((CognitiveIntent::from_index(i), p))
                } else {
                    None
                }
            })
            .collect();

        let mut proto_scores = vec![0.0f32; NUM_COG_INTENTS];
        self.centroids.matvec_add(&repr, &mut proto_scores);
        let mut max_proto_cos = -1.0f32;
        let mut best_proto_intent = CognitiveIntent::OutOfDomain;
        for (i, &cos) in proto_scores.iter().enumerate() {
            let c = CognitiveIntent::from_index(i);
            if c == CognitiveIntent::OutOfDomain {
                continue;
            }
            if cos > max_proto_cos {
                max_proto_cos = cos;
                best_proto_intent = c;
            }
        }

        let mut entropy = 0.0f32;
        for &p in &probs {
            if p > 1e-6 {
                entropy -= p * p.ln();
            }
        }
        // Combined multi-signal OOD detection (Explicit OOD head + Prototype Cosine + Free Energy)
        let is_ood_neural = ranked[0].0 == CognitiveIntent::OutOfDomain
            || (max_proto_cos < self.ood_cos_threshold && ood_energy > self.ood_energy_threshold)
            || max_proto_cos < (self.ood_cos_threshold - 0.12);

        NeuralInference {
            primary_intent: ranked[0].0,
            primary_prob: ranked[0].1,
            ranked_intents: ranked,
            multi_intents,
            dialogue_act: ranked_acts[0].0,
            dialogue_act_prob: ranked_acts[0].1,
            ranked_acts,
            predicted_facets: Vec::new(),
            semantic_vec: repr,
            max_proto_cos,
            best_proto_intent,
            ood_energy,
            entropy,
            is_ood_neural,
        }
    }
}

fn read_f32_vec(cur: &mut &[u8], len: usize) -> Result<Vec<f32>, &'static str> {
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        out.push(read_f32(cur)?);
    }
    Ok(out)
}

fn linear_fwd(x: &[f32], w: &[f32], b: &[f32], rows: usize, cols: usize, out: &mut [f32]) {
    for r in 0..rows {
        let row = &w[r * cols..(r + 1) * cols];
        let mut s = b[r];
        for c in 0..cols {
            s += row[c] * x[c];
        }
        out[r] = s;
    }
}

#[allow(clippy::too_many_arguments)]
fn linear_bwd(
    x: &[f32],
    d_out: &[f32],
    w: &[f32],
    rows: usize,
    cols: usize,
    d_x: &mut [f32],
    d_w: &mut [f32],
    d_b: &mut [f32],
) {
    for r in 0..rows {
        let dr = d_out[r];
        d_b[r] += dr;
        let off = r * cols;
        for c in 0..cols {
            d_w[off + c] += dr * x[c];
            d_x[c] += dr * w[off + c];
        }
    }
}

pub fn shuffle_indices(n: usize, rng: &mut Rng) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = rng.gen_range(i + 1);
        idx.swap(i, j);
    }
    idx
}

pub fn verify_checksum_roundtrip_helper(bytes: &[u8]) -> Result<u64, &'static str> {
    let m = QuantMicroClauseEncoder::from_verified_bytes(bytes)?;
    let _ = read_u64(&mut &m.checksum.to_le_bytes()[..])?;
    Ok(m.checksum)
}
