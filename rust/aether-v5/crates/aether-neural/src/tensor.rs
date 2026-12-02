#![forbid(unsafe_code)]

use aether_core::{
    ClausePolarity, ConstraintSpec, DialogueAct, EmotionalTone, EntityKind, SemanticAction,
    SemanticFrame, SemanticRole,
};

pub const SUBWORD_BUCKETS: usize = 8192;
pub const D_EMB: usize = 128;
pub const STRUCT_DIM: usize = 16;
pub const STRUCT_DIM_V53: usize = 32;
pub const INPUT_ENC_DIM: usize = D_EMB * 2 + STRUCT_DIM; // 272 for baseline 128-d
pub const HIDDEN_DIM: usize = 384;
pub const REPR_DIM: usize = 128;

pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32 / ((1u32 << 24) as f32)) * 2.0 - 1.0
    }

    pub fn gen_range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound.max(1)
    }

    pub fn fill_xavier(&mut self, buf: &mut [f32], fan_in: usize, fan_out: usize) {
        let lim = (6.0f32 / (fan_in + fan_out).max(1) as f32).sqrt();
        for v in buf.iter_mut() {
            *v = self.next_f32() * lim;
        }
    }

    pub fn fill_uniform(&mut self, buf: &mut [f32], scale: f32) {
        for v in buf.iter_mut() {
            *v = self.next_f32() * scale;
        }
    }
}

/// Symmetric per-row INT8 quantized matrix (`4x` memory reduction with calibrated scaling).
#[derive(Debug, Clone)]
pub struct QuantMatrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<i8>,
    pub scales: Vec<f32>,
}

impl QuantMatrix {
    pub fn from_f32(weights: &[f32], rows: usize, cols: usize) -> Self {
        assert_eq!(weights.len(), rows * cols);
        let mut data = Vec::with_capacity(weights.len());
        let mut scales = Vec::with_capacity(rows);
        for row in weights.chunks_exact(cols) {
            let max_abs = row.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
            let scale = if max_abs > 1e-8 { max_abs / 127.0 } else { 1.0 };
            scales.push(scale);
            for &v in row {
                data.push((v / scale).round().clamp(-127.0, 127.0) as i8);
            }
        }
        Self { rows, cols, data, scales }
    }

    pub fn byte_size(&self) -> usize {
        self.data.len() + self.scales.len() * std::mem::size_of::<f32>()
    }

    #[inline]
    pub fn row_dequant_add(&self, r: usize, coeff: f32, dst: &mut [f32]) {
        let sc = self.scales[r] * coeff;
        let off = r * self.cols;
        let src = &self.data[off..off + self.cols];
        for (d, &q) in dst.iter_mut().zip(src.iter()) {
            *d += f32::from(q) * sc;
        }
    }

    #[inline]
    pub fn matvec_add(&self, x: &[f32], out: &mut [f32]) {
        for (r, o) in out.iter_mut().enumerate() {
            let off = r * self.cols;
            let row = &self.data[off..off + self.cols];
            let mut acc = 0.0f32;
            for (&q, &xv) in row.iter().zip(x.iter()) {
                acc += f32::from(q) * xv;
            }
            *o += acc * self.scales[r];
        }
    }

    pub fn write_to(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&(self.rows as u32).to_le_bytes());
        buf.extend_from_slice(&(self.cols as u32).to_le_bytes());
        for &s in &self.scales {
            buf.extend_from_slice(&s.to_le_bytes());
        }
        for &q in &self.data {
            buf.push(q as u8);
        }
    }

    pub fn read_from(cursor: &mut &[u8]) -> Result<Self, &'static str> {
        let rows = read_u32(cursor)? as usize;
        let cols = read_u32(cursor)? as usize;
        if rows == 0 || cols == 0 || rows > 100_000 || cols > 10_000 {
            return Err("invalid quantized tensor dimensions");
        }
        let mut scales = Vec::with_capacity(rows);
        for _ in 0..rows {
            scales.push(read_f32(cursor)?);
        }
        let data_len = rows.checked_mul(cols).ok_or("tensor size overflow")?;
        if cursor.len() < data_len {
            return Err("truncated quantized tensor data");
        }
        let (head, rest) = cursor.split_at(data_len);
        *cursor = rest;
        let data = head.iter().map(|&b| b as i8).collect();
        Ok(Self { rows, cols, data, scales })
    }
}

pub fn read_u32(cur: &mut &[u8]) -> Result<u32, &'static str> {
    if cur.len() < 4 {
        return Err("truncated u32");
    }
    let (h, r) = cur.split_at(4);
    *cur = r;
    Ok(u32::from_le_bytes([h[0], h[1], h[2], h[3]]))
}

pub fn read_u64(cur: &mut &[u8]) -> Result<u64, &'static str> {
    if cur.len() < 8 {
        return Err("truncated u64");
    }
    let (h, r) = cur.split_at(8);
    *cur = r;
    Ok(u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]))
}

pub fn read_f32(cur: &mut &[u8]) -> Result<f32, &'static str> {
    if cur.len() < 4 {
        return Err("truncated f32");
    }
    let (h, r) = cur.split_at(4);
    *cur = r;
    Ok(f32::from_le_bytes([h[0], h[1], h[2], h[3]]))
}

pub struct AdamBuf {
    pub m: Vec<f32>,
    pub v: Vec<f32>,
}

impl AdamBuf {
    pub fn new(len: usize) -> Self {
        Self { m: vec![0.0; len], v: vec![0.0; len] }
    }

    pub fn step(&mut self, w: &mut [f32], g: &[f32], lr: f32, wd: f32, t: usize) {
        let b1 = 0.9f32;
        let b2 = 0.999f32;
        let eps = 1e-8f32;
        let bc1 = 1.0 - b1.powi(t as i32);
        let bc2 = 1.0 - b2.powi(t as i32);
        for i in 0..w.len() {
            let gi = g[i];
            self.m[i] = b1 * self.m[i] + (1.0 - b1) * gi;
            self.v[i] = b2 * self.v[i] + (1.0 - b2) * gi * gi;
            let mh = self.m[i] / bc1;
            let vh = self.v[i] / bc2;
            w[i] -= lr * (mh / (vh.sqrt() + eps) + wd * w[i]);
        }
    }

    pub fn step_sparse_rows(
        &mut self,
        w: &mut [f32],
        grads: &[(usize, Vec<f32>)],
        cols: usize,
        lr: f32,
        wd: f32,
        t: usize,
    ) {
        let b1 = 0.9f32;
        let b2 = 0.999f32;
        let eps = 1e-8f32;
        let bc1 = 1.0 - b1.powi(t as i32);
        let bc2 = 1.0 - b2.powi(t as i32);
        for (r, grad) in grads {
            let off = r * cols;
            for (c, &gi) in grad.iter().enumerate().take(cols) {
                let idx = off + c;
                self.m[idx] = b1 * self.m[idx] + (1.0 - b1) * gi;
                self.v[idx] = b2 * self.v[idx] + (1.0 - b2) * gi * gi;
                let mh = self.m[idx] / bc1;
                let vh = self.v[idx] / bc2;
                w[idx] -= lr * (mh / (vh.sqrt() + eps) + wd * w[idx]);
            }
        }
    }
}

pub fn subword_ids_for_text(text: &str) -> Vec<usize> {
    subword_ids_for_text_buckets(text, SUBWORD_BUCKETS)
}

pub fn subword_ids_for_text_buckets(text: &str, buckets: usize) -> Vec<usize> {
    let mut ids = Vec::new();
    let words: Vec<&str> = text.split_whitespace().collect();
    for (idx, w) in words.iter().enumerate() {
        let key = format!("w:{w}");
        ids.push((fnv1a_64(key.as_bytes()) as usize) % buckets);
        if let Some(next_w) = words.get(idx + 1) {
            let bi = format!("b:{w}_{next_w}");
            ids.push((fnv1a_64(bi.as_bytes()) as usize) % buckets);
        }
        let wrapped = format!("<{w}>");
        let b = wrapped.as_bytes();
        if b.len() >= 3 {
            for tri in b.windows(3) {
                let k = [b'c', b'3', b':', tri[0], tri[1], tri[2]];
                ids.push((fnv1a_64(&k) as usize) % buckets);
            }
        }
        if b.len() >= 4 {
            for quad in b.windows(4) {
                let k = [b'c', b'4', b':', quad[0], quad[1], quad[2], quad[3]];
                ids.push((fnv1a_64(&k) as usize) % buckets);
            }
        }
    }
    if ids.is_empty() {
        ids.push(0);
    }
    ids
}

#[derive(Debug, Clone)]
pub struct FrameNeuralInput {
    pub full_ids: Vec<usize>,
    pub aff_ids: Vec<usize>,
    pub struct_feats: [f32; STRUCT_DIM],
}

pub fn featurize_semantic_frame(frame: &SemanticFrame) -> FrameNeuralInput {
    featurize_semantic_frame_buckets(frame, SUBWORD_BUCKETS)
}

pub fn featurize_semantic_frame_buckets(frame: &SemanticFrame, buckets: usize) -> FrameNeuralInput {
    let full_ids = subword_ids_for_text_buckets(&frame.normalized_text, buckets);
    let aff_ids = subword_ids_for_text_buckets(&frame.affirmative_text, buckets);
    let mut sf = [0.0f32; STRUCT_DIM];
    if frame.clauses.iter().any(|c| c.polarity == ClausePolarity::Negated) {
        sf[0] = 1.0;
    }
    if frame.clauses.iter().any(|c| c.polarity == ClausePolarity::ContrastiveTarget) {
        sf[1] = 1.0;
    }
    if frame.constraints.iter().any(|c| matches!(c, ConstraintSpec::PaymentFraction(_))) {
        sf[2] = 1.0;
    }
    if frame.discourse.is_comparative {
        sf[3] = 1.0;
    }
    if frame.entities.iter().any(|e| !e.negated && e.kind == EntityKind::TradingSession) {
        sf[4] = 1.0;
    }
    if frame.entities.iter().any(|e| !e.negated && e.kind == EntityKind::TradingPair) {
        sf[5] = 1.0;
    }
    if frame.entities.iter().any(|e| !e.negated && e.kind == EntityKind::TradingMetric) {
        sf[6] = 1.0;
    }
    if frame.entities.iter().any(|e| !e.negated && matches!(e.kind, EntityKind::JokiService | EntityKind::JokiDigitalProduct | EntityKind::JokiUnlistedService)) {
        sf[7] = 1.0;
    }
    if frame.entities.iter().any(|e| e.kind == EntityKind::OrderCode) {
        sf[8] = 1.0;
    }
    if !frame.unknown_tokens.is_empty() {
        sf[9] = 1.0;
    }
    if frame.discourse.is_topic_switch {
        sf[10] = 1.0;
    }
    if frame.discourse.is_question {
        sf[11] = 1.0;
    }
    if frame.discourse.is_hypothetical {
        sf[12] = 1.0;
    }
    if frame.constraints.iter().any(|c| {
        matches!(
            c,
            ConstraintSpec::UnitPriceIdr(_)
                | ConstraintSpec::MinimumVolume(_)
                | ConstraintSpec::VolumeCount(_)
                | ConstraintSpec::BudgetIdr(_)
                | ConstraintSpec::DiscountPercent(_)
        )
    }) {
        sf[13] = 1.0;
    }
    if frame.discourse.hint_dialogue_act.is_some_and(DialogueAct::is_social_or_discourse) {
        sf[14] = 1.0;
    }
    if matches!(
        frame.discourse.hint_dialogue_act,
        Some(DialogueAct::Correction | DialogueAct::Complaint | DialogueAct::Rejection)
    ) {
        sf[15] = 1.0;
    }
    FrameNeuralInput { full_ids, aff_ids, struct_feats: sf }
}

pub fn subword_ids_for_single_token(w: &str, buckets: usize) -> Vec<usize> {
    let mut ids = Vec::with_capacity(12);
    let key = format!("w:{w}");
    ids.push((fnv1a_64(key.as_bytes()) as usize) % buckets);
    let wrapped = format!("<{w}>");
    let b = wrapped.as_bytes();
    if b.len() >= 3 {
        for tri in b.windows(3) {
            let k = [b'c', b'3', b':', tri[0], tri[1], tri[2]];
            ids.push((fnv1a_64(&k) as usize) % buckets);
        }
    }
    if b.len() >= 4 {
        for quad in b.windows(4) {
            let k = [b'c', b'4', b':', quad[0], quad[1], quad[2], quad[3]];
            ids.push((fnv1a_64(&k) as usize) % buckets);
        }
    }
    if ids.is_empty() {
        ids.push(0);
    }
    ids
}

pub fn featurize_v53_context(frame: &SemanticFrame) -> [f32; STRUCT_DIM_V53] {
    let base = featurize_semantic_frame_buckets(frame, SUBWORD_BUCKETS);
    let mut out = [0.0f32; STRUCT_DIM_V53];
    out[..STRUCT_DIM].copy_from_slice(&base.struct_feats);
    out[16] = if frame.semantic_action == SemanticAction::TransformDocument { 1.0 } else { 0.0 };
    out[17] = if frame.semantic_action == SemanticAction::CompareDelta { 1.0 } else { 0.0 };
    out[18] = if frame.semantic_action == SemanticAction::PrivacyPolicyQuery { 1.0 } else { 0.0 };
    out[19] = if frame.semantic_action == SemanticAction::AttackOrUnauthorized { 1.0 } else { 0.0 };
    out[20] = if frame.semantic_action == SemanticAction::UnlistedCheck { 1.0 } else { 0.0 };
    out[21] = if frame.has_raw_xss_or_injection || frame.has_unauthorized_customer_query { 1.0 } else { 0.0 };
    out[22] = if frame.discourse.is_english_dominant { 1.0 } else { 0.0 };
    out[23] = if frame.discourse.refers_to_prior_turn { 1.0 } else { 0.0 };
    out[24] = if frame.discourse.emotional_tone == Some(EmotionalTone::Frustrated) { 1.0 } else { 0.0 };
    out[25] = if frame.discourse.emotional_tone == Some(EmotionalTone::Hesitant) { 1.0 } else { 0.0 };
    out[26] = if matches!(frame.discourse.emotional_tone, Some(EmotionalTone::Urgent | EmotionalTone::PriceSensitive)) { 1.0 } else { 0.0 };
    out[27] = if frame.role_bindings.iter().any(|r| r.role == SemanticRole::NegatedExclude) { 1.0 } else { 0.0 };
    out[28] = if frame.entities.iter().filter(|e| !e.negated && e.kind == EntityKind::JokiService).count() >= 2 { 1.0 } else { 0.0 };
    out[29] = if frame.clauses.len() >= 2 { 1.0 } else { 0.0 };
    out[30] = if frame.temporal.is_some() { 1.0 } else { 0.0 };
    out[31] = (frame.facets.len() as f32 / 4.0).clamp(0.0, 1.0);
    out
}

pub fn softmax_temp(logits: &[f32], temp: f32) -> Vec<f32> {
    let t = temp.max(0.2);
    let scaled: Vec<f32> = logits.iter().map(|&v| v / t).collect();
    let max_v = scaled.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
    let mut exps: Vec<f32> = scaled.iter().map(|&v| (v - max_v).exp()).collect();
    let sum: f32 = exps.iter().sum();
    if sum > 0.0 {
        for e in &mut exps {
            *e /= sum;
        }
    }
    exps
}

pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

pub fn l2_normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-6 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}
