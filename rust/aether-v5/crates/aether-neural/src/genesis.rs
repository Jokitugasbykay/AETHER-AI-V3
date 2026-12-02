//! Bounded CPU inference for the Genesis causal language model.
use std::collections::HashMap;

use crate::tensor::{fnv1a_64, read_f32, read_u32};

pub const BOS: usize = 1;
pub const EOS: usize = 2;
pub const MAX_CONTEXT: usize = 160;
pub const MAX_ARTIFACT_BYTES: usize = 22_000_000;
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
    cols: usize,
    scales: Vec<f32>,
    packed: Vec<u8>,
}

impl Matrix {
    fn read(data: &mut &[u8], bits: u32, rows: usize, cols: usize) -> Result<Self, &'static str> {
        let scales = floats(data, rows)?;
        if scales.iter().any(|&s| s <= 0.0 || s > 1.0) {
            return Err("invalid Genesis quantization scale");
        }
        Ok(Self {
            bits,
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
        let scale = self.scales[index];
        if self.bits == 8 {
            self.row(index)
                .iter()
                .map(|&byte| f32::from(byte as i8) * scale)
                .collect()
        } else {
            self.row(index)
                .iter()
                .flat_map(|&byte| [byte << 4, byte & 240])
                .map(|byte| f32::from(byte as i8 >> 4) * scale)
                .collect()
        }
    }

    fn mul(&self, x: &[f32]) -> Vec<f32> {
        self.scales
            .iter()
            .enumerate()
            .map(|(index, &scale)| {
                let row = self.row(index);
                let sum: f32 = if self.bits == 8 {
                    row.iter()
                        .zip(x)
                        .map(|(&w, a)| f32::from(w as i8) * a)
                        .sum()
                } else {
                    row.iter()
                        .zip(x.chunks_exact(2))
                        .map(|(&w, a)| {
                            f32::from((w << 4) as i8 >> 4) * a[0] + f32::from(w as i8 >> 4) * a[1]
                        })
                        .sum()
                };
                sum * scale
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
        let (alignment, composition) = match take(&mut data, 8)? {
            b"GENESIS1" => (false, false),
            b"GENESIS2" => (true, false),
            b"GENESIS3" => (true, true),
            _ => return Err("invalid Genesis checksum or magic"),
        };
        let bits = read_u32(&mut data)?;
        let width = read_u32(&mut data)? as usize;
        let layers = read_u32(&mut data)? as usize;
        let hidden = read_u32(&mut data)? as usize;
        let context = read_u32(&mut data)? as usize;
        let vocab = read_u32(&mut data)? as usize;
        if !matches!(bits, 4 | 8)
            || !matches!(
                (width, layers, hidden),
                (320, 4, 832) | (384, 5, 1024) | (512, 6, 1344)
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
        let emb = Matrix::read(&mut data, bits, vocab, width)?;
        let mut blocks = Vec::with_capacity(layers);
        for _ in 0..layers {
            blocks.push(Block {
                att_norm: floats(&mut data, width)?,
                qkv: Matrix::read(&mut data, bits, 3 * width, width)?,
                proj: Matrix::read(&mut data, bits, width, width)?,
                ff_norm: floats(&mut data, width)?,
                gate: Matrix::read(&mut data, bits, hidden, width)?,
                up: Matrix::read(&mut data, bits, hidden, width)?,
                down: Matrix::read(&mut data, bits, width, hidden)?,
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
