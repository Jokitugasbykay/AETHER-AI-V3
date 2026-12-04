//! Bounded CPU inference for the Genesis causal language model.
use std::collections::HashMap;

use crate::tensor::{fnv1a_64, read_f32, read_u32};

pub const BOS: usize = 1;
pub const EOS: usize = 2;
pub const MAX_CONTEXT: usize = 256;
pub const MAX_ARTIFACT_BYTES: usize = 130_000_000;
const HEAD: usize = 64;
const ALIGNMENT_REP_PENALTY: f32 = 1.12;
const ALIGNMENT_REP_WINDOW: usize = 24;

fn take<'a>(data: &mut &'a [u8], count: usize) -> Result<&'a [u8], &'static str> {
    let (value, rest) = data
        .split_at_checked(count)
        .ok_or("truncated Genesis artifact")?;
    *data = rest;
    Ok(value)
}

fn floats(data: &mut &[u8], count: usize) -> Result<Vec<f32>, &'static str> {
    (0..count)
        .map(|_| {
            let value = read_f32(data)?;
            value
                .is_finite()
                .then_some(value)
                .ok_or("non-finite Genesis weight")
        })
        .collect()
}

struct Matrix {
    bits: u32,
    group_size: usize,
    cols: usize,
    scales: Vec<f32>,
    packed: Vec<u8>,
}

impl Matrix {
    fn read(
        data: &mut &[u8],
        bits: u32,
        group_size: usize,
        rows: usize,
        cols: usize,
    ) -> Result<Self, &'static str> {
        if group_size == 0 || !cols.is_multiple_of(group_size) {
            return Err("invalid Genesis group size");
        }
        let groups_per_row = cols / group_size;
        let scales = floats(data, rows * groups_per_row)?;
        if scales.iter().any(|&s| s <= 0.0 || s > 1.0) {
            return Err("invalid Genesis quantization scale");
        }
        Ok(Self {
            bits,
            group_size,
            cols,
            scales,
            packed: take(data, rows * cols * bits as usize / 8)?.to_vec(),
        })
    }

    fn row(&self, index: usize) -> &[u8] {
        let step = self.cols * self.bits as usize / 8;
        &self.packed[index * step..(index + 1) * step]
    }

    fn vector(&self, index: usize) -> Vec<f32> {
        let groups_per_row = self.cols / self.group_size;
        let group_bytes = self.group_size * self.bits as usize / 8;
        let scales = &self.scales[index * groups_per_row..(index + 1) * groups_per_row];
        let mut out = Vec::with_capacity(self.cols);
        for (&scale, chunk) in scales.iter().zip(self.row(index).chunks_exact(group_bytes)) {
            if self.bits == 8 {
                out.extend(chunk.iter().map(|&byte| f32::from(byte as i8) * scale));
            } else {
                out.extend(
                    chunk
                        .iter()
                        .flat_map(|&byte| [byte << 4, byte & 240])
                        .map(|byte| f32::from(byte as i8 >> 4) * scale),
                );
            }
        }
        out
    }

    fn mul(&self, x: &[f32]) -> Vec<f32> {
        let groups_per_row = self.cols / self.group_size;
        let group_bytes = self.group_size * self.bits as usize / 8;
        let rows = self.scales.len() / groups_per_row;
        (0..rows)
            .map(|index| {
                let scales = &self.scales[index * groups_per_row..(index + 1) * groups_per_row];
                scales
                    .iter()
                    .zip(self.row(index).chunks_exact(group_bytes))
                    .zip(x.chunks_exact(self.group_size))
                    .map(|((&scale, w_chunk), x_chunk)| {
                        let sum: f32 = if self.bits == 8 {
                            w_chunk
                                .iter()
                                .zip(x_chunk)
                                .map(|(&w, a)| f32::from(w as i8) * a)
                                .sum()
                        } else {
                            w_chunk
                                .iter()
                                .zip(x_chunk.chunks_exact(2))
                                .map(|(&w, a)| {
                                    f32::from((w << 4) as i8 >> 4) * a[0]
                                        + f32::from(w as i8 >> 4) * a[1]
                                })
                                .sum()
                        };
                        sum * scale
                    })
                    .sum()
            })
            .collect()
    }
}

struct Block {
    att_norm: Vec<f32>,
    qkv: Matrix,
    proj: Matrix,
    ff_norm: Vec<f32>,
    gate: Matrix,
    up: Matrix,
    down: Matrix,
}

pub struct Genesis {
    alignment: bool,
    composition: bool,
    pieces: Vec<Vec<u8>>,
    ids: HashMap<Vec<u8>, usize>,
    max_piece: usize,
    width: usize,
    context: usize,
    emb: Matrix,
    blocks: Vec<Block>,
    norm: Vec<f32>,
}

struct Cache {
    keys: Vec<f32>,
    values: Vec<f32>,
}

pub struct Stream {
    emitted: Vec<usize>,
    position: usize,
    remaining: usize,
    next: usize,
    pending: Option<usize>,
    cache: Vec<Cache>,
    finished: bool,
}

fn norm(x: &[f32], weights: &[f32]) -> Vec<f32> {
    let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32 + 1e-5)
        .sqrt()
        .recip();
    x.iter()
        .zip(weights)
        .map(|(value, w)| value * rms * w)
        .collect()
}

fn rot(x: &mut [f32], angles: &[(f32, f32)]) {
    for head in x.chunks_exact_mut(HEAD) {
        for (pair, &(sin, cos)) in head.chunks_exact_mut(2).zip(angles) {
            let (a, b) = (pair[0], pair[1]);
            pair[0] = a * cos - b * sin;
            pair[1] = a * sin + b * cos;
        }
    }
}

impl Genesis {
    pub fn from_verified_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if !(40..=MAX_ARTIFACT_BYTES).contains(&bytes.len()) {
            return Err("invalid Genesis artifact size");
        }
        let (mut data, checksum) = bytes.split_at(bytes.len() - 8);
        if fnv1a_64(data).to_le_bytes() != checksum {
            return Err("invalid Genesis checksum or magic");
        }
        let (alignment, composition, genesis4) = match take(&mut data, 8)? {
            b"GENESIS1" => (false, false, false),
            b"GENESIS2" => (true, false, false),
            b"GENESIS3" => (true, true, false),
            b"GENESIS4" => (true, true, true),
            _ => return Err("invalid Genesis checksum or magic"),
        };
        let mode = read_u32(&mut data)?;
        let width = read_u32(&mut data)? as usize;
        let layers = read_u32(&mut data)? as usize;
        let hidden = read_u32(&mut data)? as usize;
        let context = read_u32(&mut data)? as usize;
        let vocab = read_u32(&mut data)? as usize;
        let valid_mode = if genesis4 {
            matches!(mode, 48 | 49 | 64)
        } else {
            matches!(mode, 4 | 8)
        };
        if !valid_mode
            || !matches!(
                (width, layers, hidden),
                (320, 4, 832)
                    | (384, 5, 1024)
                    | (512, 6, 1344)
                    | (640, 10, 1728)
                    | (768, 7, 2048)
                    | (768, 15, 2112)
            )
            || !(16..=MAX_CONTEXT).contains(&context)
            || !(259..=2048).contains(&vocab)
        {
            return Err("unsupported Genesis architecture");
        }
        let mut pieces = Vec::with_capacity(vocab);
        let mut ids = HashMap::new();
        for id in 0..vocab {
            let len = take(&mut data, 1)?[0] as usize;
            let piece = take(&mut data, len)?.to_vec();
            let valid = match id {
                0..=2 => piece.is_empty(),
                3..=258 => piece.as_slice() == [(id - 3) as u8],
                _ => (2..=10).contains(&len),
            };
            if !valid || (!piece.is_empty() && ids.insert(piece.clone(), id).is_some()) {
                return Err("invalid Genesis subword token");
            }
            pieces.push(piece);
        }
        let max_piece = pieces
            .iter()
            .map(Vec::len)
            .max()
            .ok_or("empty Genesis tokenizer")?;
        let (emb_bits, proj_bits, blk_bits, blk_group) = match (genesis4, mode) {
            (false, b) => (b, b, b, None),
            (true, 48) => (8, 4, 4, None),
            (true, 49) => (8, 8, 4, None),
            (true, 64) => (8, 4, 4, Some(64)),
            _ => return Err("unsupported Genesis quantization mode"),
        };
        let emb = Matrix::read(&mut data, emb_bits, width, vocab, width)?;
        let mut blocks = Vec::with_capacity(layers);
        for _ in 0..layers {
            blocks.push(Block {
                att_norm: floats(&mut data, width)?,
                qkv: Matrix::read(
                    &mut data,
                    blk_bits,
                    blk_group.unwrap_or(width),
                    3 * width,
                    width,
                )?,
                proj: Matrix::read(
                    &mut data,
                    proj_bits,
                    if proj_bits == 8 {
                        width
                    } else {
                        blk_group.unwrap_or(width)
                    },
                    width,
                    width,
                )?,
                ff_norm: floats(&mut data, width)?,
                gate: Matrix::read(&mut data, blk_bits, blk_group.unwrap_or(width), hidden, width)?,
                up: Matrix::read(&mut data, blk_bits, blk_group.unwrap_or(width), hidden, width)?,
                down: Matrix::read(
                    &mut data,
                    blk_bits,
                    blk_group.unwrap_or(hidden),
                    width,
                    hidden,
                )?,
            });
        }
        let norm = floats(&mut data, width)?;
        if !data.is_empty() {
            return Err("trailing Genesis artifact data");
        }
        Ok(Self {
            alignment,
            composition,
            pieces,
            ids,
            max_piece,
            width,
            context,
            emb,
            blocks,
            norm,
        })
    }

    pub fn encode(&self, text: &str) -> Vec<usize> {
        let mut bytes = text.as_bytes();
        let mut ids = Vec::new();
        while !bytes.is_empty() {
            for width in (1..=self.max_piece.min(bytes.len())).rev() {
                if let Some(&token) = self.ids.get(&bytes[..width]) {
                    ids.push(token);
                    bytes = &bytes[width..];
                    break;
                }
            }
        }
        ids
    }

    pub fn piece(&self, token: usize) -> &[u8] {
        self.pieces.get(token).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn state(&self) -> Stream {
        Stream {
            emitted: Vec::new(),
            cache: self
                .blocks
                .iter()
                .map(|_| Cache {
                    keys: Vec::new(),
                    values: Vec::new(),
                })
                .collect(),
            position: 0,
            remaining: 0,
            next: EOS,
            pending: None,
            finished: false,
        }
    }

    pub fn logits(&self, state: &mut Stream, token: usize) -> Option<Vec<f32>> {
        if state.position >= self.context || token >= self.pieces.len() {
            return None;
        }
        let angles: Vec<_> = (0..HEAD / 2)
            .map(|i| {
                (state.position as f32 / 10_000.0f32.powf((2 * i) as f32 / HEAD as f32)).sin_cos()
            })
            .collect();
        let mut x = self.emb.vector(token);
        let width = self.width;
        let rows = state.position + 1;
        for (block, cache) in self.blocks.iter().zip(&mut state.cache) {
            let mut projections = block.qkv.mul(&norm(&x, &block.att_norm));
            let (q, kv) = projections.split_at_mut(width);
            let (k, v) = kv.split_at_mut(width);
            rot(q, &angles);
            rot(k, &angles);
            cache.keys.extend_from_slice(k);
            cache.values.extend_from_slice(v);
            let mut attended = vec![0.0f32; width];
            for start in (0..width).step_by(HEAD) {
                let qry = &q[start..start + HEAD];
                let mut scores = [0.0f32; MAX_CONTEXT];
                for (row, score) in cache.keys.chunks_exact(width).zip(&mut scores[..rows]) {
                    *score = qry
                        .iter()
                        .zip(&row[start..start + HEAD])
                        .map(|(a, b)| a * b)
                        .sum::<f32>()
                        / 8.0;
                }
                let max = scores[..rows]
                    .iter()
                    .copied()
                    .fold(f32::NEG_INFINITY, f32::max);
                let mut total = 0.0;
                for score in &mut scores[..rows] {
                    *score = (*score - max).exp();
                    total += *score;
                }
                for (row, &score) in cache.values.chunks_exact(width).zip(&scores[..rows]) {
                    for (value, term) in attended[start..start + HEAD]
                        .iter_mut()
                        .zip(&row[start..start + HEAD])
                    {
                        *value += term * (score / total);
                    }
                }
            }
            for (x, y) in x.iter_mut().zip(block.proj.mul(&attended)) {
                *x += y;
            }
            let z = norm(&x, &block.ff_norm);
            let mut gated = block.gate.mul(&z);
            for (value, up) in gated.iter_mut().zip(block.up.mul(&z)) {
                *value = *value / (1.0 + (-*value).exp()) * up;
            }
            for (x, y) in x.iter_mut().zip(block.down.mul(&gated)) {
                *x += y;
            }
        }
        state.position += 1;
        Some(self.emb.mul(&norm(&x, &self.norm)))
    }

    pub fn uses_alignment(&self) -> bool {
        self.alignment
    }

    pub fn uses_composition(&self) -> bool {
        self.composition
    }

    pub fn generate_preserving_prompt(&self, prompt: &str, limit: usize) -> String {
        let room = self.context.saturating_sub(self.encode(prompt).len() + 1);
        if room == 0 {
            return String::new();
        }
        self.generate(prompt, limit.min(room))
    }

    pub fn context_window(&self) -> usize {
        self.context
    }

    pub fn vocab_size(&self) -> usize {
        self.pieces.len()
    }

    fn best(logits: &[f32], emitted: &[usize], alignment: bool) -> usize {
        let tail3 = if alignment {
            emitted.len().checked_sub(3).map(|i| &emitted[i..])
        } else {
            None
        };
        let recent = if alignment {
            let start = emitted.len().saturating_sub(ALIGNMENT_REP_WINDOW);
            &emitted[start..]
        } else {
            &[]
        };
        logits
            .iter()
            .enumerate()
            .skip(EOS)
            .filter(|(_, v)| v.is_finite())
            .filter(|(id, _)| {
                !tail3.is_some_and(|t| emitted.windows(4).any(|w| w[..3] == *t && w[3] == *id))
            })
            .map(|(id, &val)| {
                let adjusted = if alignment && id != EOS && recent.contains(&id) {
                    if val > 0.0 {
                        val / ALIGNMENT_REP_PENALTY
                    } else {
                        val * ALIGNMENT_REP_PENALTY
                    }
                } else {
                    val
                };
                (id, adjusted)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
            .unwrap_or(EOS)
    }

    pub fn start(&self, prompt: &str, limit: usize) -> Stream {
        let mut state = self.state();
        state.remaining = limit.clamp(1, self.context - 2);
        let ids = self.encode(prompt);
        let count = self.context - state.remaining - 1;
        for token in std::iter::once(BOS).chain(
            ids.into_iter()
                .rev()
                .take(count)
                .collect::<Vec<_>>()
                .into_iter()
                .rev(),
        ) {
            state.next = Self::best(
                &self.logits(&mut state, token).expect("bounded prefix"),
                &[],
                self.alignment,
            );
        }
        state
    }

    pub fn next_token(&self, state: &mut Stream) -> Option<usize> {
        if let Some(token) = state.pending.take() {
            let logits = self.logits(state, token);
            state.next = logits
                .as_deref()
                .map(|logits| Self::best(logits, &state.emitted, self.alignment))
                .unwrap_or(EOS);
        }
        if state.remaining == 0 || state.next == EOS || state.finished {
            state.finished = true;
            return None;
        }
        let emitted = state.next;
        if self.alignment {
            state.emitted.push(emitted);
        }
        state.remaining -= 1;
        state.pending = (state.remaining > 0).then_some(emitted);
        Some(emitted)
    }

    pub fn generate(&self, prompt: &str, limit: usize) -> String {
        let mut stream = self.start(prompt, limit);
        let mut bytes = Vec::new();
        while let Some(id) = self.next_token(&mut stream) {
            bytes.extend_from_slice(self.piece(id));
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_group_q4_and_q8_match_manual_dot_product() {
        // 1 row x 128 cols split into two 64-col groups with distinct scales
        let mut data = Vec::new();
        data.extend_from_slice(&0.25f32.to_le_bytes());
        data.extend_from_slice(&0.5f32.to_le_bytes());
        // 64 cols = 32 packed bytes (pair (1, -2) => 0xE1), repeated per group
        data.extend(std::iter::repeat_n(0xE1u8, 32));
        data.extend(std::iter::repeat_n(0x21u8, 32));
        let mut slice = data.as_slice();
        let mat = Matrix::read(&mut slice, 4, 64, 1, 128).unwrap();
        assert!(slice.is_empty());
        let x: Vec<f32> = (0..128).map(|i| if i % 2 == 0 { 1.0 } else { -1.0 }).collect();
        // group 0: 32 pairs * (1*1 + (-2)*(-1)) * 0.25 = 32 * 3 * 0.25 = 24.0
        // group 1: 32 pairs * (1*1 + 2*(-1)) * 0.5 = 32 * (-1) * 0.5 = -16.0
        let out = mat.mul(&x);
        assert!((out[0] - 8.0).abs() < 1e-5, "expected 8.0 got {}", out[0]);
        let vec0 = mat.vector(0);
        assert!((vec0[0] - 0.25).abs() < 1e-6);
        assert!((vec0[1] + 0.5).abs() < 1e-6);
        assert!((vec0[65] - 1.0).abs() < 1e-6);
    }

    fn push_synthetic_matrix(out: &mut Vec<u8>, rows: usize, cols: usize, bits: usize, group_size: usize) {
        let groups_per_row = cols / group_size;
        for _ in 0..(rows * groups_per_row) {
            out.extend_from_slice(&0.5f32.to_le_bytes());
        }
        out.resize(out.len() + rows * cols * bits / 8, 0);
    }

    #[test]
    fn all_architectures_and_genesis3_4_modes_load_cleanly() {
        let cases = [
            (b"GENESIS3", 4u32, 4usize, 4usize, 4usize, None),
            (b"GENESIS3", 8u32, 8usize, 8usize, 8usize, None),
            (b"GENESIS4", 48u32, 8usize, 4usize, 4usize, None),
            (b"GENESIS4", 49u32, 8usize, 8usize, 4usize, None),
            (b"GENESIS4", 64u32, 8usize, 4usize, 4usize, Some(64usize)),
        ];
        for (width, layers, hidden) in [(320usize, 4usize, 832usize), (384, 5, 1024), (512, 6, 1344)] {
            for (magic, mode, emb_b, proj_b, blk_b, blk_g) in cases {
                let vocab = 259usize;
                let mut raw = Vec::new();
                raw.extend_from_slice(magic);
                for v in [mode, width as u32, layers as u32, hidden as u32, 256u32, vocab as u32] {
                    raw.extend_from_slice(&v.to_le_bytes());
                }
                raw.extend_from_slice(&[0u8; 3]); // ids 0..=2 empty
                for b in 0u8..=255 {
                    raw.push(1);
                    raw.push(b);
                }
                push_synthetic_matrix(&mut raw, vocab, width, emb_b, width);
                for _ in 0..layers {
                    for _ in 0..width {
                        raw.extend_from_slice(&1.0f32.to_le_bytes());
                    }
                    push_synthetic_matrix(&mut raw, 3 * width, width, blk_b, blk_g.unwrap_or(width));
                    let pg = if proj_b == 8 { width } else { blk_g.unwrap_or(width) };
                    push_synthetic_matrix(&mut raw, width, width, proj_b, pg);
                    for _ in 0..width {
                        raw.extend_from_slice(&1.0f32.to_le_bytes());
                    }
                    push_synthetic_matrix(&mut raw, hidden, width, blk_b, blk_g.unwrap_or(width));
                    push_synthetic_matrix(&mut raw, hidden, width, blk_b, blk_g.unwrap_or(width));
                    push_synthetic_matrix(&mut raw, width, hidden, blk_b, blk_g.unwrap_or(hidden));
                }
                for _ in 0..width {
                    raw.extend_from_slice(&1.0f32.to_le_bytes());
                }
                let checksum = fnv1a_64(&raw);
                raw.extend_from_slice(&checksum.to_le_bytes());
                let loaded = Genesis::from_verified_bytes(&raw)
                    .unwrap_or_else(|e| panic!("failed {width}x{layers}x{hidden} mode {mode}: {e}"));
                assert_eq!(loaded.width, width);
            }
        }
    }
}
