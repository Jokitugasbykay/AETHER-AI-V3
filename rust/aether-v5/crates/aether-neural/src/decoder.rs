#![forbid(unsafe_code)]

use std::collections::HashMap;
use aether_core::{CognitiveIntent, DialogueAct, NUM_COG_INTENTS, NUM_DIALOGUE_ACTS, UserStyle};
use crate::tensor::{QuantMatrix, Rng, fnv1a_64, read_f32, read_u32, read_u64, sigmoid, softmax_temp};

pub const MAGIC_DEC_V51: &[u8; 8] = b"AETHDEC1";
pub const DEC_EMB_DIM: usize = 48;
pub const DEC_HID_DIM: usize = 128;
pub const DEC_COND_DIM: usize = NUM_DIALOGUE_ACTS + NUM_COG_INTENTS + 3; // 16 + 24 + 3 = 43
pub const DEC_IN_DIM: usize = DEC_EMB_DIM + DEC_COND_DIM; // 91

pub const BOS_ID: usize = 0;
pub const EOS_ID: usize = 1;
pub const UNK_ID: usize = 2;

#[derive(Debug, Clone)]
pub struct DecoderSample {
    pub act: DialogueAct,
    pub intent: CognitiveIntent,
    pub style: UserStyle,
    pub target_text: String,
}

pub fn build_cond_vec(act: DialogueAct, intent: CognitiveIntent, style: UserStyle) -> [f32; DEC_COND_DIM] {
    let mut c = [0.0f32; DEC_COND_DIM];
    c[act.index().min(NUM_DIALOGUE_ACTS - 1)] = 1.0;
    c[NUM_DIALOGUE_ACTS + intent.index().min(NUM_COG_INTENTS - 1)] = 1.0;
    let s_off = match style {
        UserStyle::Casual => 0,
        UserStyle::Neutral => 1,
        UserStyle::Formal => 2,
    };
    c[NUM_DIALOGUE_ACTS + NUM_COG_INTENTS + s_off] = 1.0;
    c
}

pub fn tokenize_reply(text: &str) -> Vec<String> {
    let mut toks = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !cur.is_empty() {
                toks.push(std::mem::take(&mut cur));
            }
        } else if matches!(ch, ',' | '.' | '!' | '?' | ':' | ';') {
            if !cur.is_empty() {
                toks.push(std::mem::take(&mut cur));
            }
            toks.push(ch.to_string());
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        toks.push(cur);
    }
    toks
}

pub fn detokenize_reply(tokens: &[String]) -> String {
    let mut out = String::new();
    for (i, tok) in tokens.iter().enumerate() {
        let is_punct = matches!(tok.as_str(), "," | "." | "!" | "?" | ":" | ";");
        if i > 0 && !is_punct {
            out.push(' ');
        }
        out.push_str(tok);
    }
    out
}

/// Pure-Rust Compact Conditioned GRU Neural Language Decoder (Phase 6 Approach B & C).
/// Trained via teacher-forcing cross-entropy on validated Qwen + Indonesian conversational replies.
pub struct CompactGruDecoder {
    pub vocab: Vec<String>,
    pub tok_to_id: HashMap<String, usize>,
    pub emb: Vec<f32>,    // [V x 48]
    pub w_z: Vec<f32>,    // [128 x (91 + 128)] update gate
    pub b_z: Vec<f32>,    // [128]
    pub w_r: Vec<f32>,    // [128 x (91 + 128)] reset gate
    pub b_r: Vec<f32>,    // [128]
    pub w_h: Vec<f32>,    // [128 x (91 + 128)] candidate state
    pub b_h: Vec<f32>,    // [128]
    pub w_out: Vec<f32>,  // [V x 128] output logits
    pub b_out: Vec<f32>,  // [V]
}

const GRU_CONCAT: usize = DEC_IN_DIM + DEC_HID_DIM; // 219

impl CompactGruDecoder {
    pub fn build_vocab(samples: &[DecoderSample], max_vocab: usize) -> Vec<String> {
        let mut freq: HashMap<String, usize> = HashMap::new();
        for s in samples {
            for t in tokenize_reply(&s.target_text) {
                *freq.entry(t).or_insert(0) += 1;
            }
        }
        let mut pairs: Vec<(String, usize)> = freq.into_iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut vocab = vec!["<BOS>".into(), "<EOS>".into(), "<UNK>".into()];
        for (tok, _) in pairs.into_iter().take(max_vocab.saturating_sub(3)) {
            vocab.push(tok);
        }
        vocab
    }

    pub fn new(vocab: Vec<String>, seed: u64) -> Self {
        let v = vocab.len();
        let mut tok_to_id = HashMap::with_capacity(v);
        for (i, w) in vocab.iter().enumerate() {
            tok_to_id.insert(w.clone(), i);
        }
        let mut rng = Rng::new(seed);
        let mut emb = vec![0.0; v * DEC_EMB_DIM];
        let mut w_z = vec![0.0; DEC_HID_DIM * GRU_CONCAT];
        let mut w_r = vec![0.0; DEC_HID_DIM * GRU_CONCAT];
        let mut w_h = vec![0.0; DEC_HID_DIM * GRU_CONCAT];
        let mut w_out = vec![0.0; v * DEC_HID_DIM];
        rng.fill_uniform(&mut emb, 0.12);
        rng.fill_xavier(&mut w_z, GRU_CONCAT, DEC_HID_DIM);
        rng.fill_xavier(&mut w_r, GRU_CONCAT, DEC_HID_DIM);
        rng.fill_xavier(&mut w_h, GRU_CONCAT, DEC_HID_DIM);
        rng.fill_xavier(&mut w_out, DEC_HID_DIM, v);
        Self {
            vocab,
            tok_to_id,
            emb,
            w_z,
            b_z: vec![0.0; DEC_HID_DIM],
            w_r,
            b_r: vec![0.0; DEC_HID_DIM],
            w_h,
            b_h: vec![0.0; DEC_HID_DIM],
            w_out,
            b_out: vec![0.0; v],
        }
    }

    pub fn param_count(&self) -> usize {
        self.emb.len()
            + self.w_z.len()
            + self.b_z.len()
            + self.w_r.len()
            + self.b_r.len()
            + self.w_h.len()
            + self.b_h.len()
            + self.w_out.len()
            + self.b_out.len()
    }

    pub fn encode_target(&self, text: &str) -> Vec<usize> {
        let mut ids: Vec<usize> = tokenize_reply(text)
            .into_iter()
            .map(|t| *self.tok_to_id.get(&t).unwrap_or(&UNK_ID))
            .collect();
        ids.push(EOS_ID);
        ids
    }

    /// Trains with BPTT over token sequences using AdamW-style updates.
    #[allow(clippy::needless_range_loop)]
    pub fn train(&mut self, samples: &[DecoderSample], epochs: usize, lr_init: f32, seed: u64) -> f32 {
        use crate::tensor::AdamBuf;
        let mut opt_emb = AdamBuf::new(self.emb.len());
        let mut opt_wz = AdamBuf::new(self.w_z.len());
        let mut opt_bz = AdamBuf::new(self.b_z.len());
        let mut opt_wr = AdamBuf::new(self.w_r.len());
        let mut opt_br = AdamBuf::new(self.b_r.len());
        let mut opt_wh = AdamBuf::new(self.w_h.len());
        let mut opt_bh = AdamBuf::new(self.b_h.len());
        let mut opt_wo = AdamBuf::new(self.w_out.len());
        let mut opt_bo = AdamBuf::new(self.b_out.len());

        let v = self.vocab.len();
        let mut rng = Rng::new(seed);
        let mut step = 0usize;
        let mut last_loss = 0.0f32;

        let encoded: Vec<([f32; DEC_COND_DIM], Vec<usize>)> = samples
            .iter()
            .map(|s| (build_cond_vec(s.act, s.intent, s.style), self.encode_target(&s.target_text)))
            .collect();

        for ep in 0..epochs {
            let lr = lr_init * (0.5 * (1.0 + (std::f32::consts::PI * (ep as f32) / (epochs.max(1) as f32)).cos())).max(0.08);
            let order = crate::model::shuffle_indices(encoded.len(), &mut rng);
            let mut ep_loss = 0.0f32;
            let mut ep_toks = 0usize;

            for chunk in order.chunks(8) {
                step += 1;
                let mut g_emb = vec![0.0f32; self.emb.len()];
                let mut g_wz = vec![0.0f32; self.w_z.len()];
                let mut g_bz = vec![0.0f32; self.b_z.len()];
                let mut g_wr = vec![0.0f32; self.w_r.len()];
                let mut g_br = vec![0.0f32; self.b_r.len()];
                let mut g_wh = vec![0.0f32; self.w_h.len()];
                let mut g_bh = vec![0.0f32; self.b_h.len()];
                let mut g_wo = vec![0.0f32; self.w_out.len()];
                let mut g_bo = vec![0.0f32; self.b_out.len()];
                let inv_bs = 1.0 / (chunk.len().max(1) as f32);

                for &idx in chunk {
                    let (cond, tgt) = &encoded[idx];
                    let seq_len = tgt.len().min(32);
                    let mut h_hist = Vec::with_capacity(seq_len + 1);
                    let mut z_hist = Vec::with_capacity(seq_len);
                    let mut r_hist = Vec::with_capacity(seq_len);
                    let mut htilde_hist = Vec::with_capacity(seq_len);
                    let mut cat_hist = Vec::with_capacity(seq_len);
                    let mut rcat_hist = Vec::with_capacity(seq_len);
                    let mut inp_hist = Vec::with_capacity(seq_len);
                    let mut prob_hist = Vec::with_capacity(seq_len);

                    let mut h = vec![0.0f32; DEC_HID_DIM];
                    h_hist.push(h.clone());

                    // Forward pass
                    for t in 0..seq_len {
                        let prev_tok = if t == 0 { BOS_ID } else { tgt[t - 1] };
                        inp_hist.push(prev_tok);
                        let mut cat = vec![0.0f32; GRU_CONCAT];
                        let e_off = prev_tok * DEC_EMB_DIM;
                        cat[..DEC_EMB_DIM].copy_from_slice(&self.emb[e_off..e_off + DEC_EMB_DIM]);
                        cat[DEC_EMB_DIM..DEC_IN_DIM].copy_from_slice(cond);
                        cat[DEC_IN_DIM..].copy_from_slice(&h);

                        let mut z = vec![0.0f32; DEC_HID_DIM];
                        let mut r = vec![0.0f32; DEC_HID_DIM];
                        for j in 0..DEC_HID_DIM {
                            let off = j * GRU_CONCAT;
                            let mut sz = self.b_z[j];
                            let mut sr = self.b_r[j];
                            for k in 0..GRU_CONCAT {
                                sz += self.w_z[off + k] * cat[k];
                                sr += self.w_r[off + k] * cat[k];
                            }
                            z[j] = sigmoid(sz);
                            r[j] = sigmoid(sr);
                        }

                        let mut rcat = cat.clone();
                        for j in 0..DEC_HID_DIM {
                            rcat[DEC_IN_DIM + j] = r[j] * h[j];
                        }
                        let mut ht = vec![0.0f32; DEC_HID_DIM];
                        let mut h_next = vec![0.0f32; DEC_HID_DIM];
                        for j in 0..DEC_HID_DIM {
                            let off = j * GRU_CONCAT;
                            let mut sh = self.b_h[j];
                            for k in 0..GRU_CONCAT {
                                sh += self.w_h[off + k] * rcat[k];
                            }
                            let th = sh.tanh();
                            ht[j] = th;
                            h_next[j] = (1.0 - z[j]) * h[j] + z[j] * th;
                        }

                        let mut logits = self.b_out.clone();
                        for row in 0..v {
                            let off = row * DEC_HID_DIM;
                            let mut s = logits[row];
                            for j in 0..DEC_HID_DIM {
                                s += self.w_out[off + j] * h_next[j];
                            }
                            logits[row] = s;
                        }
                        let probs = softmax_temp(&logits, 1.0);
                        ep_loss += -(probs[tgt[t]].max(1e-7)).ln();
                        ep_toks += 1;

                        h = h_next;
                        h_hist.push(h.clone());
                        z_hist.push(z);
                        r_hist.push(r);
                        htilde_hist.push(ht);
                        cat_hist.push(cat);
                        rcat_hist.push(rcat);
                        prob_hist.push(probs);
                    }

                    // Backward pass (BPTT)
                    let mut dh_next = vec![0.0f32; DEC_HID_DIM];
                    for t in (0..seq_len).rev() {
                        let y = tgt[t];
                        let h_cur = &h_hist[t + 1];
                        let h_prev = &h_hist[t];
                        let probs = &prob_hist[t];

                        let mut dh = dh_next.clone();
                        for row in 0..v {
                            let dl = (probs[row] - if row == y { 1.0 } else { 0.0 }) * inv_bs;
                            g_bo[row] += dl;
                            let off = row * DEC_HID_DIM;
                            for j in 0..DEC_HID_DIM {
                                g_wo[off + j] += dl * h_cur[j];
                                dh[j] += dl * self.w_out[off + j];
                            }
                        }

                        let z = &z_hist[t];
                        let r = &r_hist[t];
                        let ht = &htilde_hist[t];
                        let cat = &cat_hist[t];
                        let rcat = &rcat_hist[t];

                        let mut dh_prev = vec![0.0f32; DEC_HID_DIM];
                        let mut d_rcat = vec![0.0f32; GRU_CONCAT];
                        let mut d_cat = vec![0.0f32; GRU_CONCAT];

                        for j in 0..DEC_HID_DIM {
                            dh_prev[j] += dh[j] * (1.0 - z[j]);
                            let dz_pre = dh[j] * (ht[j] - h_prev[j]) * z[j] * (1.0 - z[j]);
                            let dht_pre = dh[j] * z[j] * (1.0 - ht[j] * ht[j]);
                            g_bz[j] += dz_pre;
                            g_bh[j] += dht_pre;
                            let off = j * GRU_CONCAT;
                            for k in 0..GRU_CONCAT {
                                g_wz[off + k] += dz_pre * cat[k];
                                d_cat[k] += dz_pre * self.w_z[off + k];
                                g_wh[off + k] += dht_pre * rcat[k];
                                d_rcat[k] += dht_pre * self.w_h[off + k];
                            }
                        }

                        for j in 0..DEC_HID_DIM {
                            let d_rh = d_rcat[DEC_IN_DIM + j];
                            dh_prev[j] += d_rh * r[j] + d_cat[DEC_IN_DIM + j];
                            let dr_pre = d_rh * h_prev[j] * r[j] * (1.0 - r[j]);
                            g_br[j] += dr_pre;
                            let off = j * GRU_CONCAT;
                            for k in 0..GRU_CONCAT {
                                g_wr[off + k] += dr_pre * cat[k];
                                d_cat[k] += dr_pre * self.w_r[off + k];
                            }
                        }

                        for j in 0..DEC_HID_DIM {
                            dh_prev[j] += d_cat[DEC_IN_DIM + j];
                        }
                        let tok_off = inp_hist[t] * DEC_EMB_DIM;
                        for k in 0..DEC_EMB_DIM {
                            g_emb[tok_off + k] += d_cat[k] + d_rcat[k];
                        }
                        // Gradient clip for stability
                        for v_g in &mut dh_prev {
                            *v_g = v_g.clamp(-5.0, 5.0);
                        }
                        dh_next = dh_prev;
                    }
                }

                opt_emb.step(&mut self.emb, &g_emb, lr, 1e-4, step);
                opt_wz.step(&mut self.w_z, &g_wz, lr, 1e-4, step);
                opt_bz.step(&mut self.b_z, &g_bz, lr, 0.0, step);
                opt_wr.step(&mut self.w_r, &g_wr, lr, 1e-4, step);
                opt_br.step(&mut self.b_r, &g_br, lr, 0.0, step);
                opt_wh.step(&mut self.w_h, &g_wh, lr, 1e-4, step);
                opt_bh.step(&mut self.b_h, &g_bh, lr, 0.0, step);
                opt_wo.step(&mut self.w_out, &g_wo, lr, 1e-4, step);
                opt_bo.step(&mut self.b_out, &g_bo, lr, 0.0, step);
            }
            last_loss = ep_loss / (ep_toks.max(1) as f32);
        }
        last_loss
    }

    pub fn quantize(&self) -> QuantCompactGruDecoder {
        let v = self.vocab.len();
        QuantCompactGruDecoder {
            param_count: self.param_count(),
            vocab: self.vocab.clone(),
            emb: QuantMatrix::from_f32(&self.emb, v, DEC_EMB_DIM),
            w_z: QuantMatrix::from_f32(&self.w_z, DEC_HID_DIM, GRU_CONCAT),
            b_z: self.b_z.clone(),
            w_r: QuantMatrix::from_f32(&self.w_r, DEC_HID_DIM, GRU_CONCAT),
            b_r: self.b_r.clone(),
            w_h: QuantMatrix::from_f32(&self.w_h, DEC_HID_DIM, GRU_CONCAT),
            b_h: self.b_h.clone(),
            w_out: QuantMatrix::from_f32(&self.w_out, v, DEC_HID_DIM),
            b_out: self.b_out.clone(),
            checksum: 0,
        }
        .with_checksum()
    }
}

/// INT8 Quantized Compact GRU Language Decoder deployed inside WASM / CPU runtime.
#[derive(Debug, Clone)]
pub struct QuantCompactGruDecoder {
    pub param_count: usize,
    pub vocab: Vec<String>,
    pub emb: QuantMatrix,
    pub w_z: QuantMatrix,
    pub b_z: Vec<f32>,
    pub w_r: QuantMatrix,
    pub b_r: Vec<f32>,
    pub w_h: QuantMatrix,
    pub b_h: Vec<f32>,
    pub w_out: QuantMatrix,
    pub b_out: Vec<f32>,
    pub checksum: u64,
}

impl QuantCompactGruDecoder {
    fn payload_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(MAGIC_DEC_V51);
        buf.extend_from_slice(&(self.param_count as u32).to_le_bytes());
        buf.extend_from_slice(&(self.vocab.len() as u32).to_le_bytes());
        for w in &self.vocab {
            let b = w.as_bytes();
            buf.extend_from_slice(&(b.len() as u32).to_le_bytes());
            buf.extend_from_slice(b);
        }
        self.emb.write_to(&mut buf);
        self.w_z.write_to(&mut buf);
        for &x in &self.b_z { buf.extend_from_slice(&x.to_le_bytes()); }
        self.w_r.write_to(&mut buf);
        for &x in &self.b_r { buf.extend_from_slice(&x.to_le_bytes()); }
        self.w_h.write_to(&mut buf);
        for &x in &self.b_h { buf.extend_from_slice(&x.to_le_bytes()); }
        self.w_out.write_to(&mut buf);
        for &x in &self.b_out { buf.extend_from_slice(&x.to_le_bytes()); }
        buf
    }

    pub fn with_checksum(mut self) -> Self {
        self.checksum = fnv1a_64(&self.payload_bytes());
        self
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut payload = self.payload_bytes();
        let sum = fnv1a_64(&payload);
        payload.extend_from_slice(&sum.to_le_bytes());
        payload
    }

    pub fn from_verified_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 16 {
            return Err("decoder artifact too small");
        }
        let (payload, tail) = bytes.split_at(bytes.len() - 8);
        let expected = u64::from_le_bytes(tail.try_into().map_err(|_| "bad checksum tail")?);
        let actual = fnv1a_64(payload);
        if actual != expected {
            return Err("decoder artifact checksum mismatch");
        }
        let mut cur = payload;
        if cur.len() < 8 || &cur[..8] != MAGIC_DEC_V51 {
            return Err("invalid decoder magic");
        }
        cur = &cur[8..];
        let param_count = read_u32(&mut cur)? as usize;
        let v = read_u32(&mut cur)? as usize;
        let mut vocab = Vec::with_capacity(v);
        for _ in 0..v {
            let len = read_u32(&mut cur)? as usize;
            if cur.len() < len {
                return Err("truncated decoder vocab");
            }
            let (wb, rest) = cur.split_at(len);
            cur = rest;
            vocab.push(String::from_utf8(wb.to_vec()).map_err(|_| "invalid utf8 vocab")?);
        }
        let read_vec = |c: &mut &[u8], n: usize| -> Result<Vec<f32>, &'static str> {
            let mut out = Vec::with_capacity(n);
            for _ in 0..n {
                out.push(read_f32(c)?);
            }
            Ok(out)
        };
        let emb = QuantMatrix::read_from(&mut cur)?;
        let w_z = QuantMatrix::read_from(&mut cur)?;
        let b_z = read_vec(&mut cur, DEC_HID_DIM)?;
        let w_r = QuantMatrix::read_from(&mut cur)?;
        let b_r = read_vec(&mut cur, DEC_HID_DIM)?;
        let w_h = QuantMatrix::read_from(&mut cur)?;
        let b_h = read_vec(&mut cur, DEC_HID_DIM)?;
        let w_out = QuantMatrix::read_from(&mut cur)?;
        let b_out = read_vec(&mut cur, v)?;
        let _ = read_u64(&mut &actual.to_le_bytes()[..])?;
        if !cur.is_empty() {
            return Err("trailing bytes in decoder artifact");
        }
        Ok(Self {
            param_count,
            vocab,
            emb,
            w_z,
            b_z,
            w_r,
            b_r,
            w_h,
            b_h,
            w_out,
            b_out,
            checksum: actual,
        })
    }

    pub fn byte_size(&self) -> usize {
        self.to_bytes().len()
    }

    fn step_logits(&self, prev_tok: usize, cond: &[f32; DEC_COND_DIM], h: &mut [f32]) -> Vec<f32> {
        let mut cat = vec![0.0f32; GRU_CONCAT];
        let mut e_vec = vec![0.0f32; DEC_EMB_DIM];
        self.emb.row_dequant_add(prev_tok, 1.0, &mut e_vec);
        cat[..DEC_EMB_DIM].copy_from_slice(&e_vec);
        cat[DEC_EMB_DIM..DEC_IN_DIM].copy_from_slice(cond);
        cat[DEC_IN_DIM..].copy_from_slice(h);

        let mut z = self.b_z.clone();
        self.w_z.matvec_add(&cat, &mut z);
        for v in &mut z { *v = sigmoid(*v); }

        let mut r = self.b_r.clone();
        self.w_r.matvec_add(&cat, &mut r);
        for v in &mut r { *v = sigmoid(*v); }

        let mut rcat = cat.clone();
        for j in 0..DEC_HID_DIM {
            rcat[DEC_IN_DIM + j] = r[j] * h[j];
        }
        let mut ht = self.b_h.clone();
        self.w_h.matvec_add(&rcat, &mut ht);
        for j in 0..DEC_HID_DIM {
            let th = ht[j].tanh();
            h[j] = (1.0 - z[j]) * h[j] + z[j] * th;
        }

        let mut logits = self.b_out.clone();
        self.w_out.matvec_add(h, &mut logits);
        logits
    }

    /// Teacher-forced reply loss using the legacy word vocabulary.
    pub fn reply_loss(&self, act: DialogueAct, intent: CognitiveIntent, style: UserStyle, reply: &str) -> (f64, usize, usize) {
        let cond = build_cond_vec(act, intent, style);
        let mut state = vec![0.0; DEC_HID_DIM];
        let mut previous = BOS_ID;
        let mut loss = 0.0;
        let mut count = 0;
        let mut unknown = 0;
        let tokens = tokenize_reply(reply);
        for id in tokens.iter().map(|token| self.vocab.iter().position(|v| v == token).unwrap_or(UNK_ID)).chain(std::iter::once(EOS_ID)) {
            let logits = self.step_logits(previous, &cond, &mut state);
            let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let total: f64 = logits.iter().map(|value| f64::from(*value - max).exp()).sum();
            loss += total.ln() + f64::from(max - logits[id]);
            previous = id;
            count += 1;
            unknown += usize::from(id == UNK_ID);
        }
        (loss, count, unknown)
    }

    /// Autoregressively decodes a natural Bahasa Indonesia response conditioned on `(act, intent, style)`.
    /// Uses `variant_idx` (e.g. turn_count % 3) for subtle anti-repetition top-2 branching on step 0.
    pub fn generate(
        &self,
        act: DialogueAct,
        intent: CognitiveIntent,
        style: UserStyle,
        max_tokens: usize,
        variant_idx: usize,
    ) -> String {
        let cond = build_cond_vec(act, intent, style);
        let mut h = vec![0.0f32; DEC_HID_DIM];
        let mut prev_tok = BOS_ID;
        let mut out_tokens: Vec<String> = Vec::new();
        let mut seen_toks: Vec<usize> = Vec::new();

        for step in 0..max_tokens.min(36) {
            let mut logits = self.step_logits(prev_tok, &cond, &mut h);
            logits[BOS_ID] = -1e9;
            logits[UNK_ID] = -1e9;
            // Mild repetition penalty on non-punctuation content words
            for &prev in &seen_toks {
                if self.vocab.get(prev).is_some_and(|w| w.len() > 2) {
                    logits[prev] -= 1.25;
                }
            }

            let next_id = if step == 0 && variant_idx % 2 == 1 {
                // Pick 2nd best token if its probability is close (>= 25% of top-1) for non-repetitive phrasing
                let mut pairs: Vec<(usize, f32)> = logits.iter().copied().enumerate().collect();
                pairs.sort_by(|a, b| b.1.total_cmp(&a.1));
                if pairs.len() >= 2 && pairs[1].0 != EOS_ID && (pairs[0].1 - pairs[1].1) < 1.1 {
                    pairs[1].0
                } else {
                    pairs[0].0
                }
            } else {
                logits
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(i, _)| i)
                    .unwrap_or(EOS_ID)
            };

            if next_id == EOS_ID {
                break;
            }
            if let Some(tok) = self.vocab.get(next_id) {
                out_tokens.push(tok.clone());
            }
            seen_toks.push(next_id);
            prev_tok = next_id;
        }
        detokenize_reply(&out_tokens)
    }
}
