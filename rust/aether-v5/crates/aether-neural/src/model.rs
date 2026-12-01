#![forbid(unsafe_code)]

use aether_core::{CognitiveIntent, ModelProvenanceManifest, NUM_COG_INTENTS, SemanticFrame};
use crate::tensor::{
    AdamBuf, D_EMB, FrameNeuralInput, HIDDEN_DIM, INPUT_ENC_DIM, QuantMatrix, REPR_DIM, Rng,
    SUBWORD_BUCKETS, featurize_semantic_frame, fnv1a_64, l2_normalize, read_f32, read_u32, read_u64,
    sigmoid, softmax_temp,
};

pub const MAGIC_V5: &[u8; 8] = b"AETHV501";
pub const TEACHER_E5_DIM: usize = 384;

pub type TrainBatchItem<'a> = (FrameNeuralInput, usize, Vec<usize>, Option<&'a [f32]>);

#[derive(Debug, Clone)]
pub struct NeuralInference {
    pub primary_intent: CognitiveIntent,
    pub primary_prob: f32,
    pub ranked_intents: Vec<(CognitiveIntent, f32)>,
    pub multi_intents: Vec<(CognitiveIntent, f32)>,
    pub semantic_vec: [f32; REPR_DIM],
    pub max_proto_cos: f32,
    pub best_proto_intent: CognitiveIntent,
    pub entropy: f32,
    pub is_ood_neural: bool,
}

/// Clause-Aware `MicroSubwordResMLP` (~1.24M float32 parameters, trains offline with MIT E5-small
/// 384-d distillation + multi-intent BCE + calibrated softmax + semantic prototype centroids).
pub struct MicroClauseEncoder {
    pub emb: Vec<f32>,      // [8192 x 128]
    pub w1: Vec<f32>,       // [384 x 268]
    pub b1: Vec<f32>,       // [384]
    pub w2: Vec<f32>,       // [128 x 384]
    pub b2: Vec<f32>,       // [128]
    pub w_skip: Vec<f32>,   // [128 x 268]
    pub w_intent: Vec<f32>, // [24 x 128]
    pub b_intent: Vec<f32>, // [24]
    pub w_multi: Vec<f32>,  // [24 x 128]
    pub b_multi: Vec<f32>,  // [24]
    pub w_e5: Vec<f32>,     // [384 x 128] training-only distillation projector (dropped in INT8 export)
    pub centroids: Vec<f32>, // [24 x 128]
    pub temperature: f32,
    pub ood_cos_threshold: f32,
}

impl MicroClauseEncoder {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut emb = vec![0.0; SUBWORD_BUCKETS * D_EMB];
        let mut w1 = vec![0.0; HIDDEN_DIM * INPUT_ENC_DIM];
        let mut w2 = vec![0.0; REPR_DIM * HIDDEN_DIM];
        let mut w_skip = vec![0.0; REPR_DIM * INPUT_ENC_DIM];
        let mut w_intent = vec![0.0; NUM_COG_INTENTS * REPR_DIM];
        let mut w_multi = vec![0.0; NUM_COG_INTENTS * REPR_DIM];
        let mut w_e5 = vec![0.0; TEACHER_E5_DIM * REPR_DIM];
        rng.fill_uniform(&mut emb, 0.06);
        rng.fill_xavier(&mut w1, INPUT_ENC_DIM, HIDDEN_DIM);
        rng.fill_xavier(&mut w2, HIDDEN_DIM, REPR_DIM);
        rng.fill_xavier(&mut w_skip, INPUT_ENC_DIM, REPR_DIM);
        rng.fill_xavier(&mut w_intent, REPR_DIM, NUM_COG_INTENTS);
        rng.fill_xavier(&mut w_multi, REPR_DIM, NUM_COG_INTENTS);
        rng.fill_xavier(&mut w_e5, REPR_DIM, TEACHER_E5_DIM);

        Self {
            emb,
            w1,
            b1: vec![0.0; HIDDEN_DIM],
            w2,
            b2: vec![0.0; REPR_DIM],
            w_skip,
            w_intent,
            b_intent: vec![0.0; NUM_COG_INTENTS],
            w_multi,
            b_multi: vec![-1.5; NUM_COG_INTENTS],
            w_e5,
            centroids: vec![0.0; NUM_COG_INTENTS * REPR_DIM],
            temperature: 1.0,
            ood_cos_threshold: 0.45,
        }
    }

    /// Inference parameter count (excluding training-only `w_e5`).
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
            + self.centroids.len()
    }

    fn pool_ids_f32(&self, ids: &[usize]) -> Vec<f32> {
        let mut out = vec![0.0f32; D_EMB];
        let inv = 1.0 / (ids.len().max(1) as f32).sqrt();
        for &id in ids {
            let off = id * D_EMB;
            for (dst, &val) in out.iter_mut().zip(self.emb[off..off + D_EMB].iter()) {
                *dst += val * inv;
            }
        }
        out
    }

    fn encode_input_f32(&self, inp: &FrameNeuralInput) -> Vec<f32> {
        let p_full = self.pool_ids_f32(&inp.full_ids);
        let p_aff = self.pool_ids_f32(&inp.aff_ids);
        let mut x = Vec::with_capacity(INPUT_ENC_DIM);
        x.extend_from_slice(&p_full);
        x.extend_from_slice(&p_aff);
        x.extend_from_slice(&inp.struct_feats);
        x
    }

    pub fn forward_f32(&self, inp: &FrameNeuralInput) -> (Vec<f32>, Vec<f32>, [f32; REPR_DIM]) {
        let x = self.encode_input_f32(inp);
        let mut h = vec![0.0f32; HIDDEN_DIM];
        linear_fwd(&x, &self.w1, &self.b1, HIDDEN_DIM, INPUT_ENC_DIM, &mut h);
        for v in &mut h {
            if *v < 0.0 {
                *v = 0.0;
            }
        }
        let mut repr_raw = vec![0.0f32; REPR_DIM];
        linear_fwd(&h, &self.w2, &self.b2, REPR_DIM, HIDDEN_DIM, &mut repr_raw);
        let zero_b = [0.0f32; REPR_DIM];
        let mut skip_out = vec![0.0f32; REPR_DIM];
        linear_fwd(&x, &self.w_skip, &zero_b, REPR_DIM, INPUT_ENC_DIM, &mut skip_out);
        for c in 0..REPR_DIM {
            repr_raw[c] += skip_out[c];
        }
        l2_normalize(&mut repr_raw);
        let mut repr_arr = [0.0f32; REPR_DIM];
        repr_arr.copy_from_slice(&repr_raw);

        let mut logits = vec![0.0f32; NUM_COG_INTENTS];
        linear_fwd(&repr_arr, &self.w_intent, &self.b_intent, NUM_COG_INTENTS, REPR_DIM, &mut logits);
        let mut multi_logits = vec![0.0f32; NUM_COG_INTENTS];
        linear_fwd(&repr_arr, &self.w_multi, &self.b_multi, NUM_COG_INTENTS, REPR_DIM, &mut multi_logits);
        (logits, multi_logits, repr_arr)
    }

    pub fn train_epoch(
        &mut self,
        batch: &[TrainBatchItem<'_>],
        opt: &mut EncoderAdamOpt,
        lr: f32,
        step: &mut usize,
    ) -> f32 {
        let mut loss_sum = 0.0;
        let ls = 0.08f32;
        for (inp, y_pri, y_sec, teacher_opt) in batch {
            *step += 1;
            let x = self.encode_input_f32(inp);
            let mut h_pre = vec![0.0f32; HIDDEN_DIM];
            linear_fwd(&x, &self.w1, &self.b1, HIDDEN_DIM, INPUT_ENC_DIM, &mut h_pre);
            let h: Vec<f32> = h_pre.iter().map(|&v| if v > 0.0 { v } else { 0.0 }).collect();

            let mut pre_norm = vec![0.0f32; REPR_DIM];
            linear_fwd(&h, &self.w2, &self.b2, REPR_DIM, HIDDEN_DIM, &mut pre_norm);
            let zero_b = [0.0f32; REPR_DIM];
            let mut skip_v = vec![0.0f32; REPR_DIM];
            linear_fwd(&x, &self.w_skip, &zero_b, REPR_DIM, INPUT_ENC_DIM, &mut skip_v);
            for c in 0..REPR_DIM {
                pre_norm[c] += skip_v[c];
            }

            let sq: f32 = pre_norm.iter().map(|v| v * v).sum();
            let norm = sq.sqrt().max(1e-6);
            let repr: Vec<f32> = pre_norm.iter().map(|v| v / norm).collect();

            let mut logits = vec![0.0f32; NUM_COG_INTENTS];
            linear_fwd(&repr, &self.w_intent, &self.b_intent, NUM_COG_INTENTS, REPR_DIM, &mut logits);
            let probs = softmax_temp(&logits, 1.0);
            loss_sum += -(probs[*y_pri].max(1e-7)).ln();

            let mut d_logits = vec![0.0f32; NUM_COG_INTENTS];
            let smooth_other = ls / (NUM_COG_INTENTS as f32);
            for c in 0..NUM_COG_INTENTS {
                let target = if c == *y_pri { 1.0 - ls + smooth_other } else { smooth_other };
                d_logits[c] = probs[c] - target;
            }

            let mut m_logits = vec![0.0f32; NUM_COG_INTENTS];
            linear_fwd(&repr, &self.w_multi, &self.b_multi, NUM_COG_INTENTS, REPR_DIM, &mut m_logits);
            let mut d_m_logits = vec![0.0f32; NUM_COG_INTENTS];
            for c in 0..NUM_COG_INTENTS {
                let is_pos = c == *y_pri || y_sec.contains(&c);
                let p = sigmoid(m_logits[c]);
                let tgt = if is_pos { 1.0 } else { 0.0 };
                d_m_logits[c] = (p - tgt) * 0.25;
            }

            let mut d_repr = vec![0.0f32; REPR_DIM];
            let mut d_w_int = vec![0.0f32; self.w_intent.len()];
            let mut d_b_int = vec![0.0f32; self.b_intent.len()];
            linear_bwd(&repr, &d_logits, &self.w_intent, NUM_COG_INTENTS, REPR_DIM, &mut d_repr, &mut d_w_int, &mut d_b_int);

            let mut d_w_m = vec![0.0f32; self.w_multi.len()];
            let mut d_b_m = vec![0.0f32; self.b_multi.len()];
            linear_bwd(&repr, &d_m_logits, &self.w_multi, NUM_COG_INTENTS, REPR_DIM, &mut d_repr, &mut d_w_m, &mut d_b_m);

            // Offline E5-small (MIT) cosine+MSE alignment projection when teacher vector is supplied
            let mut d_w_e5 = vec![0.0f32; self.w_e5.len()];
            if let Some(tvec) = teacher_opt {
                let z_e5 = [0.0f32; TEACHER_E5_DIM];
                let mut proj = vec![0.0f32; TEACHER_E5_DIM];
                linear_fwd(&repr, &self.w_e5, &z_e5, TEACHER_E5_DIM, REPR_DIM, &mut proj);
                let p_norm = proj.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
                let mut cos = 0.0f32;
                let mut d_proj = vec![0.0f32; TEACHER_E5_DIM];
                for i in 0..TEACHER_E5_DIM {
                    let pn = proj[i] / p_norm;
                    cos += pn * tvec[i];
                }
                let weight_distill = 0.45f32;
                for i in 0..TEACHER_E5_DIM {
                    let pn = proj[i] / p_norm;
                    d_proj[i] = weight_distill * (cos * pn - tvec[i]) / p_norm;
                }
                let mut d_b_unused = [0.0f32; TEACHER_E5_DIM];
                linear_bwd(&repr, &d_proj, &self.w_e5, TEACHER_E5_DIM, REPR_DIM, &mut d_repr, &mut d_w_e5, &mut d_b_unused);
            }

            // Backprop through L2 normalize
            let dot_dr_r: f32 = d_repr.iter().zip(repr.iter()).map(|(&a, &b)| a * b).sum();
            let mut d_pre = vec![0.0f32; REPR_DIM];
            for c in 0..REPR_DIM {
                d_pre[c] = (d_repr[c] - repr[c] * dot_dr_r) / norm;
            }

            let mut d_h = vec![0.0f32; HIDDEN_DIM];
            let mut d_w2 = vec![0.0f32; self.w2.len()];
            let mut d_b2 = vec![0.0f32; self.b2.len()];
            linear_bwd(&h, &d_pre, &self.w2, REPR_DIM, HIDDEN_DIM, &mut d_h, &mut d_w2, &mut d_b2);
            for i in 0..HIDDEN_DIM {
                if h_pre[i] <= 0.0 {
                    d_h[i] = 0.0;
                }
            }

            let mut d_x = vec![0.0f32; INPUT_ENC_DIM];
            let mut d_w_skip = vec![0.0f32; self.w_skip.len()];
            let mut d_b_skip_unused = [0.0f32; REPR_DIM];
            linear_bwd(&x, &d_pre, &self.w_skip, REPR_DIM, INPUT_ENC_DIM, &mut d_x, &mut d_w_skip, &mut d_b_skip_unused);

            let mut d_w1 = vec![0.0f32; self.w1.len()];
            let mut d_b1 = vec![0.0f32; self.b1.len()];
            linear_bwd(&x, &d_h, &self.w1, HIDDEN_DIM, INPUT_ENC_DIM, &mut d_x, &mut d_w1, &mut d_b1);

            // Sparse embedding updates from full span + affirmative span
            use std::collections::HashMap;
            let mut gmap: HashMap<usize, Vec<f32>> = HashMap::new();
            let inv_full = 1.0 / (inp.full_ids.len().max(1) as f32).sqrt();
            for &id in &inp.full_ids {
                let row = gmap.entry(id).or_insert_with(|| vec![0.0; D_EMB]);
                for c in 0..D_EMB {
                    row[c] += d_x[c] * inv_full;
                }
            }
            let inv_aff = 1.0 / (inp.aff_ids.len().max(1) as f32).sqrt();
            for &id in &inp.aff_ids {
                let row = gmap.entry(id).or_insert_with(|| vec![0.0; D_EMB]);
                for c in 0..D_EMB {
                    row[c] += d_x[D_EMB + c] * inv_aff;
                }
            }
            let sparse: Vec<(usize, Vec<f32>)> = gmap.into_iter().collect();

            opt.emb.step_sparse_rows(&mut self.emb, &sparse, D_EMB, lr, 2e-4, *step);
            opt.w1.step(&mut self.w1, &d_w1, lr, 2e-4, *step);
            opt.b1.step(&mut self.b1, &d_b1, lr, 0.0, *step);
            opt.w2.step(&mut self.w2, &d_w2, lr, 2e-4, *step);
            opt.b2.step(&mut self.b2, &d_b2, lr, 0.0, *step);
            opt.w_skip.step(&mut self.w_skip, &d_w_skip, lr, 2e-4, *step);
            opt.w_intent.step(&mut self.w_intent, &d_w_int, lr, 2e-4, *step);
            opt.b_intent.step(&mut self.b_intent, &d_b_int, lr, 0.0, *step);
            opt.w_multi.step(&mut self.w_multi, &d_w_m, lr, 2e-4, *step);
            opt.b_multi.step(&mut self.b_multi, &d_b_m, lr, 0.0, *step);
            if teacher_opt.is_some() {
                opt.w_e5.step(&mut self.w_e5, &d_w_e5, lr, 1e-4, *step);
            }
        }
        loss_sum / (batch.len().max(1) as f32)
    }

    pub fn recompute_centroids(&mut self, train: &[(FrameNeuralInput, usize)]) {
        self.centroids.fill(0.0);
        let mut counts = [0usize; NUM_COG_INTENTS];
        for (inp, y) in train {
            let (_, _, repr) = self.forward_f32(inp);
            let off = y * REPR_DIM;
            for (dst, &val) in self.centroids[off..off + REPR_DIM].iter_mut().zip(repr.iter()) {
                *dst += val;
            }
            counts[*y] += 1;
        }
        for (idx, &cnt) in counts.iter().enumerate() {
            if cnt > 0 {
                let off = idx * REPR_DIM;
                l2_normalize(&mut self.centroids[off..off + REPR_DIM]);
            }
        }
    }

    /// Calibrates temperature `T` & OOD cosine threshold strictly on the validation set.
    pub fn calibrate_on_validation(&mut self, val: &[(FrameNeuralInput, usize)]) {
        let cached: Vec<(Vec<f32>, usize, f32)> = val
            .iter()
            .map(|(inp, y)| {
                let (logits, _, repr) = self.forward_f32(inp);
                let max_cos = self.max_centroid_cos(&repr);
                (logits, *y, max_cos)
            })
            .collect();

        let mut best_t = 1.0f32;
        let mut best_nll = f32::INFINITY;
        for step in 4..=25 {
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

        // Set OOD threshold midway between lowest in-domain validation cosine and OOD validation cosine
        let mut in_domain_min = 1.0f32;
        let mut ood_max = 0.0f32;
        for (_, y, cos) in &cached {
            if *y == CognitiveIntent::OutOfDomain.index() {
                ood_max = ood_max.max(*cos);
            } else {
                in_domain_min = in_domain_min.min(*cos);
            }
        }
        if ood_max > 0.0 {
            self.ood_cos_threshold = ((in_domain_min + ood_max) * 0.5).clamp(0.32, 0.72);
        }
    }

    fn max_centroid_cos(&self, repr: &[f32; REPR_DIM]) -> f32 {
        let mut best = -1.0f32;
        for idx in 0..NUM_COG_INTENTS {
            let c = CognitiveIntent::from_index(idx);
            if c == CognitiveIntent::OutOfDomain {
                continue;
            }
            let off = idx * REPR_DIM;
            let dot: f32 = repr.iter().zip(self.centroids[off..off + REPR_DIM].iter()).map(|(&a, &b)| a * b).sum();
            if dot > best {
                best = dot;
            }
        }
        best
    }

    pub fn quantize(&self) -> QuantMicroClauseEncoder {
        QuantMicroClauseEncoder {
            param_count: self.param_count(),
            emb: QuantMatrix::from_f32(&self.emb, SUBWORD_BUCKETS, D_EMB),
            w1: QuantMatrix::from_f32(&self.w1, HIDDEN_DIM, INPUT_ENC_DIM),
            b1: self.b1.clone(),
            w2: QuantMatrix::from_f32(&self.w2, REPR_DIM, HIDDEN_DIM),
            b2: self.b2.clone(),
            w_skip: QuantMatrix::from_f32(&self.w_skip, REPR_DIM, INPUT_ENC_DIM),
            w_intent: QuantMatrix::from_f32(&self.w_intent, NUM_COG_INTENTS, REPR_DIM),
            b_intent: self.b_intent.clone(),
            w_multi: QuantMatrix::from_f32(&self.w_multi, NUM_COG_INTENTS, REPR_DIM),
            b_multi: self.b_multi.clone(),
            centroids: QuantMatrix::from_f32(&self.centroids, NUM_COG_INTENTS, REPR_DIM),
            temperature: self.temperature,
            ood_cos_threshold: self.ood_cos_threshold,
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
            w_e5: AdamBuf::new(m.w_e5.len()),
        }
    }
}

/// INT8 Quantized Inference Engine deployed into WASM / CPU runtimes.
#[derive(Debug, Clone)]
pub struct QuantMicroClauseEncoder {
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
    pub centroids: QuantMatrix,
    pub temperature: f32,
    pub ood_cos_threshold: f32,
    pub checksum: u64,
}

impl QuantMicroClauseEncoder {
    fn compute_payload_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.weight_bytes() + 256);
        buf.extend_from_slice(MAGIC_V5);
        buf.extend_from_slice(&(self.param_count as u32).to_le_bytes());
        buf.extend_from_slice(&self.temperature.to_le_bytes());
        buf.extend_from_slice(&self.ood_cos_threshold.to_le_bytes());
        self.emb.write_to(&mut buf);
        self.w1.write_to(&mut buf);
        for &v in &self.b1 {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        self.w2.write_to(&mut buf);
        for &v in &self.b2 {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        self.w_skip.write_to(&mut buf);
        self.w_intent.write_to(&mut buf);
        for &v in &self.b_intent {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        self.w_multi.write_to(&mut buf);
        for &v in &self.b_multi {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        self.centroids.write_to(&mut buf);
        buf
    }

    pub fn with_checksum(mut self) -> Self {
        let payload = self.compute_payload_bytes();
        self.checksum = fnv1a_64(&payload);
        self
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = self.compute_payload_bytes();
        let sum = fnv1a_64(&buf);
        buf.extend_from_slice(&sum.to_le_bytes());
        buf
    }

    /// Loads serialized INT8 artifact and strictly verifies integrity via 64-bit FNV-1a checksum.
    pub fn from_verified_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 24 || &bytes[..8] != MAGIC_V5 {
            return Err("invalid AETHER V5 artifact magic");
        }
        let payload_len = bytes.len() - 8;
        let expected_sum = u64::from_le_bytes(bytes[payload_len..].try_into().map_err(|_| "bad checksum")?);
        let actual_sum = fnv1a_64(&bytes[..payload_len]);
        if expected_sum != actual_sum {
            return Err("checksum mismatch: model artifact corrupted or tampered");
        }

        let mut cur = &bytes[8..payload_len];
        let param_count = read_u32(&mut cur)? as usize;
        let temperature = read_f32(&mut cur)?;
        let ood_cos_threshold = read_f32(&mut cur)?;

        let emb = QuantMatrix::read_from(&mut cur)?;
        let w1 = QuantMatrix::read_from(&mut cur)?;
        let b1 = read_f32_vec(&mut cur, HIDDEN_DIM)?;
        let w2 = QuantMatrix::read_from(&mut cur)?;
        let b2 = read_f32_vec(&mut cur, REPR_DIM)?;
        let w_skip = QuantMatrix::read_from(&mut cur)?;
        let w_intent = QuantMatrix::read_from(&mut cur)?;
        let b_intent = read_f32_vec(&mut cur, NUM_COG_INTENTS)?;
        let w_multi = QuantMatrix::read_from(&mut cur)?;
        let b_multi = read_f32_vec(&mut cur, NUM_COG_INTENTS)?;
        let centroids = QuantMatrix::read_from(&mut cur)?;
        if !cur.is_empty() {
            return Err("unexpected trailing bytes in artifact");
        }
        Ok(Self {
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
            centroids,
            temperature,
            ood_cos_threshold,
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
            + self.centroids.byte_size()
            + (self.b1.len() + self.b2.len() + self.b_intent.len() + self.b_multi.len()) * 4
    }

    pub fn provenance_manifest(&self) -> ModelProvenanceManifest {
        ModelProvenanceManifest {
            architecture: "ClauseAwareMicroSubwordResMLP".into(),
            tier: "MICRO (1.24M params)".into(),
            param_count: self.param_count,
            int8_weight_bytes: self.weight_bytes(),
            quantization: "INT8 symmetric per-row + FNV-1a verified".into(),
            teacher_provenance: "Offline 384-d semantic distillation from intfloat/multilingual-e5-small (train split only)".into(),
            teacher_license: "MIT".into(),
            artifact_checksum: self.checksum,
        }
    }

    fn pool_ids_quant(&self, ids: &[usize]) -> Vec<f32> {
        let mut out = vec![0.0f32; D_EMB];
        let inv = 1.0 / (ids.len().max(1) as f32).sqrt();
        for &id in ids {
            self.emb.row_dequant_add(id, inv, &mut out);
        }
        out
    }

    pub fn infer_frame(&self, frame: &SemanticFrame) -> NeuralInference {
        let inp = featurize_semantic_frame(frame);
        self.infer_input(&inp)
    }

    pub fn infer_input(&self, inp: &FrameNeuralInput) -> NeuralInference {
        let p_full = self.pool_ids_quant(&inp.full_ids);
        let p_aff = self.pool_ids_quant(&inp.aff_ids);
        let mut x = Vec::with_capacity(INPUT_ENC_DIM);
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
        let mut repr_raw = self.b2.clone();
        self.w2.matvec_add(&h, &mut repr_raw);
        self.w_skip.matvec_add(&x, &mut repr_raw);
        l2_normalize(&mut repr_raw);
        let mut repr = [0.0f32; REPR_DIM];
        repr.copy_from_slice(&repr_raw);

        let mut logits = self.b_intent.clone();
        self.w_intent.matvec_add(&repr, &mut logits);
        let probs = softmax_temp(&logits, self.temperature);

        let mut m_logits = self.b_multi.clone();
        self.w_multi.matvec_add(&repr, &mut m_logits);

        let mut ranked: Vec<(CognitiveIntent, f32)> = probs
            .iter()
            .enumerate()
            .map(|(i, &p)| (CognitiveIntent::from_index(i), p))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));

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
        let is_ood_neural = ranked[0].0 == CognitiveIntent::OutOfDomain || max_proto_cos < self.ood_cos_threshold;

        NeuralInference {
            primary_intent: ranked[0].0,
            primary_prob: ranked[0].1,
            ranked_intents: ranked,
            multi_intents,
            semantic_vec: repr,
            max_proto_cos,
            best_proto_intent,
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
