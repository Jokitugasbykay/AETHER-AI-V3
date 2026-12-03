#![forbid(unsafe_code)]

pub mod attention_model;
pub mod decoder;
pub mod genesis;
pub mod model;
pub mod tensor;
pub mod train_corpus;

use std::collections::HashMap;
use aether_core::{ALL_QUERY_FACETS, CognitiveIntent, DialogueAct, QueryFacet, UserStyle};
use aether_linguistics::parse_semantic_frame;
use serde::Deserialize;

use crate::attention_model::{
    AttentionConfig, CompactRoleAttentionEncoder, ContextResAdam, ContextResConfig,
    ContextResMlpV53, QuantContextResMlpV53, QuantRoleAttentionEncoder, RoleAttentionAdam,
    featurize_attention_seq, featurize_context_res,
};
use crate::decoder::{CompactGruDecoder, DecoderSample, QuantCompactGruDecoder};
use crate::model::{
    EncoderAdamOpt, MicroClauseEncoder, QuantMicroClauseEncoder, StudentConfig, TEACHER_E5_DIM,
    shuffle_indices,
};
use crate::tensor::{Rng, featurize_semantic_frame_buckets};
use crate::train_corpus::{build_v5_train_corpus, build_v5_validation_corpus};

#[derive(Debug, Clone, Deserialize)]
pub struct JsonlTrainRow {
    pub text: String,
    pub intent: String,
    pub dialogue_act: String,
    #[serde(default)]
    pub secondary: Vec<String>,
    #[serde(default)]
    pub facets: Vec<String>,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JsonlDecoderRow {
    pub dialogue_act: String,
    pub intent: String,
    pub style: String,
    pub reply: String,
    #[serde(default)]
    pub source: String,
}

pub fn parse_intent_label(s: &str) -> CognitiveIntent {
    if s == "academic_consultation" {
        return CognitiveIntent::AcademicConsultation;
    }
    if s == "educational_concept" {
        return CognitiveIntent::EducationalConcept;
    }
    for c in aether_core::ALL_COG_INTENTS {
        if c.label() == s {
            return c;
        }
    }
    CognitiveIntent::OutOfDomain
}

pub fn parse_act_label(s: &str) -> DialogueAct {
    for a in aether_core::ALL_DIALOGUE_ACTS {
        if a.label() == s {
            return a;
        }
    }
    DialogueAct::InformationRequest
}

pub fn parse_style_label(s: &str) -> UserStyle {
    match s {
        "casual" => UserStyle::Casual,
        "formal" => UserStyle::Formal,
        _ => UserStyle::Neutral,
    }
}

pub fn parse_facet_label(s: &str) -> Option<QueryFacet> {
    ALL_QUERY_FACETS.into_iter().find(|q| q.label() == s)
}

/// Parses raw float32 `[N * 384]` offline E5 teacher distillation blob if present.
pub fn parse_teacher_bin(bytes: &[u8], expected_rows: usize) -> Option<Vec<Vec<f32>>> {
    let expected_bytes = expected_rows * TEACHER_E5_DIM * 4;
    if bytes.len() != expected_bytes {
        return None;
    }
    let mut rows = Vec::with_capacity(expected_rows);
    for r in 0..expected_rows {
        let mut vec = Vec::with_capacity(TEACHER_E5_DIM);
        let base = r * TEACHER_E5_DIM * 4;
        for c in 0..TEACHER_E5_DIM {
            let off = base + c * 4;
            vec.push(f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]));
        }
        rows.push(vec);
    }
    Some(rows)
}

/// Parses indexed sparse E5 anchor blob (`u32 count`, then `count * (u32 row_idx + 384 * f32)`).
pub fn parse_sparse_e5_anchors(bytes: &[u8]) -> HashMap<usize, Vec<f32>> {
    let mut map = HashMap::new();
    if bytes.len() < 4 {
        return map;
    }
    let count = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let rec_size = 4 + TEACHER_E5_DIM * 4;
    if bytes.len() < 4 + count * rec_size {
        return map;
    }
    for i in 0..count {
        let base = 4 + i * rec_size;
        let row_idx = u32::from_le_bytes([bytes[base], bytes[base + 1], bytes[base + 2], bytes[base + 3]]) as usize;
        let mut vec = Vec::with_capacity(TEACHER_E5_DIM);
        for c in 0..TEACHER_E5_DIM {
            let off = base + 4 + c * 4;
            vec.push(f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]));
        }
        map.insert(row_idx, vec);
    }
    map
}

fn default_act_for_intent(it: CognitiveIntent) -> DialogueAct {
    match it {
        CognitiveIntent::JokiGreeting => DialogueAct::Greeting,
        CognitiveIntent::TopicSwitch => DialogueAct::TopicTransition,
        CognitiveIntent::CasualSmalltalk => DialogueAct::SmallTalk,
        CognitiveIntent::ClarifyAmbiguous => DialogueAct::Clarification,
        CognitiveIntent::JokiPaymentIssue => DialogueAct::Complaint,
        CognitiveIntent::JokiHumanAdmin | CognitiveIntent::TradeSessionCompare => DialogueAct::ActionRequest,
        _ => DialogueAct::InformationRequest,
    }
}

/// Legacy V5 small-corpus trainer (kept intact for unit test & baseline regression).
pub fn train_and_quantize_v5(
    teacher_vectors: Option<&[Vec<f32>]>,
    epochs: usize,
) -> (QuantMicroClauseEncoder, f32, f32) {
    let cfg = StudentConfig::micro_v50();
    let raw_train = build_v5_train_corpus();
    let raw_val = build_v5_validation_corpus();

    let feat_train: Vec<_> = raw_train
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let f = parse_semantic_frame(s.text);
            let inp = featurize_semantic_frame_buckets(&f, cfg.buckets);
            let act = f.discourse.hint_dialogue_act.unwrap_or_else(|| default_act_for_intent(s.primary));
            let sec: Vec<usize> = s.secondary.iter().map(|x| x.index()).collect();
            let tvec = teacher_vectors.and_then(|tv| tv.get(i).map(Vec::as_slice));
            (inp, s.primary.index(), act.index(), sec, tvec)
        })
        .collect();

    let cent_train: Vec<_> = feat_train.iter().map(|(inp, y, _, _, _)| (inp.clone(), *y)).collect();
    let feat_val: Vec<_> = raw_val
        .iter()
        .map(|s| {
            let f = parse_semantic_frame(s.text);
            (featurize_semantic_frame_buckets(&f, cfg.buckets), s.primary.index())
        })
        .collect();

    let mut enc = MicroClauseEncoder::with_config(cfg, 202605, "Offline MIT E5-small (V5 baseline corpus)");
    let mut opt = EncoderAdamOpt::new(&enc);
    let mut rng = Rng::new(98765);
    let mut step = 0;
    let mut last_loss = 0.0;

    for ep in 0..epochs {
        let lr = 2.6e-3 * 0.5 * (1.0 + (std::f32::consts::PI * (ep as f32) / (epochs.max(1) as f32)).cos());
        let order = shuffle_indices(feat_train.len(), &mut rng);
        let shuffled: Vec<_> = order.into_iter().map(|i| feat_train[i].clone()).collect();
        last_loss = enc.train_epoch(&shuffled, &mut opt, lr.max(2e-4), &mut step);
    }

    enc.recompute_centroids(&cent_train);
    enc.calibrate_on_validation(&feat_val);

    let val_ok = feat_val
        .iter()
        .filter(|(inp, y)| {
            let (logits, _, _, _) = enc.forward_f32(inp);
            logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0) == *y
        })
        .count();
    let val_acc = (val_ok as f32 / feat_val.len().max(1) as f32) * 100.0;
    (enc.quantize(), last_loss, val_acc)
}

/// V5.1 Multi-Teacher Student Trainer (`MICRO` or `NANO`, with or without Qwen Teacher A).
pub fn train_and_quantize_v51(
    cfg: StudentConfig,
    train_rows: &[JsonlTrainRow],
    val_rows: &[JsonlTrainRow],
    e5_anchors: &HashMap<usize, Vec<f32>>,
    include_qwen: bool,
    epochs: usize,
    seed: u64,
) -> (QuantMicroClauseEncoder, f32, f32, f32) {
    let mut feat_train = Vec::with_capacity(train_rows.len());
    for (idx, row) in train_rows.iter().enumerate() {
        if !include_qwen && (row.source == "qwen_teacher" || row.source == "qwen_selective") {
            continue;
        }
        let f = parse_semantic_frame(&row.text);
        let inp = featurize_semantic_frame_buckets(&f, cfg.buckets);
        let y_pri = parse_intent_label(&row.intent).index();
        let y_act = parse_act_label(&row.dialogue_act).index();
        let y_sec: Vec<usize> = row.secondary.iter().map(|s| parse_intent_label(s).index()).collect();
        let tvec = e5_anchors.get(&idx).map(Vec::as_slice);
        feat_train.push((inp, y_pri, y_act, y_sec, tvec));
    }

    let cent_train: Vec<_> = feat_train
        .iter()
        .step_by((feat_train.len() / 2400).max(1))
        .map(|(inp, y, _, _, _)| (inp.clone(), *y))
        .collect();

    let feat_val_full: Vec<_> = val_rows
        .iter()
        .map(|row| {
            let f = parse_semantic_frame(&row.text);
            (
                featurize_semantic_frame_buckets(&f, cfg.buckets),
                parse_intent_label(&row.intent).index(),
                parse_act_label(&row.dialogue_act).index(),
            )
        })
        .collect();
    let feat_val_intent: Vec<_> = feat_val_full.iter().map(|(inp, y, _)| (inp.clone(), *y)).collect();

    let teacher_tag = if include_qwen {
        "Multi-Teacher: Qwen2.5-1.5B-Instruct (Apache-2.0, validated) + multilingual-e5-small (MIT) + Symbolic"
    } else {
        "Ablation (No-Qwen): multilingual-e5-small (MIT) + Symbolic only"
    };

    let mut enc = MicroClauseEncoder::with_config(cfg, seed, teacher_tag);
    let mut opt = EncoderAdamOpt::new(&enc);
    let mut rng = Rng::new(seed ^ 0x55aa_1337);
    let mut step = 0usize;
    let mut last_loss = 0.0f32;

    for ep in 0..epochs {
        let lr = 3.2e-3 * 0.5 * (1.0 + (std::f32::consts::PI * (ep as f32) / (epochs.max(1) as f32)).cos());
        let order = shuffle_indices(feat_train.len(), &mut rng);
        let shuffled: Vec<_> = order.into_iter().map(|i| feat_train[i].clone()).collect();
        last_loss = enc.train_epoch(&shuffled, &mut opt, lr.max(2e-4), &mut step);
    }

    enc.recompute_centroids(&cent_train);
    enc.calibrate_on_validation(&feat_val_intent);

    let mut val_int_ok = 0usize;
    let mut val_act_ok = 0usize;
    for (inp, y_i, y_a) in &feat_val_full {
        let (logits, _, a_logits, _) = enc.forward_f32(inp);
        let pi = logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
        let pa = a_logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
        if pi == *y_i { val_int_ok += 1; }
        if pa == *y_a { val_act_ok += 1; }
    }
    let val_int_acc = (val_int_ok as f32 / feat_val_full.len().max(1) as f32) * 100.0;
    let val_act_acc = (val_act_ok as f32 / feat_val_full.len().max(1) as f32) * 100.0;
    (enc.quantize(), last_loss, val_int_acc, val_act_acc)
}

/// Trains & quantizes V5.3 Candidate A: `ContextualResMlpV53` (`STRUCT_DIM_V53 = 32` + 32-Facet Head).
#[allow(clippy::too_many_arguments)]
pub fn train_and_quantize_v53_context_res(
    cfg: ContextResConfig,
    train_rows: &[JsonlTrainRow],
    val_rows: &[JsonlTrainRow],
    e5_anchors: &HashMap<usize, Vec<f32>>,
    use_distillation: bool,
    epochs: usize,
    seed: u64,
) -> (QuantContextResMlpV53, f32, f32, f32) {
    let mut feat_train = Vec::with_capacity(train_rows.len());
    for (idx, row) in train_rows.iter().enumerate() {
        if !use_distillation && (row.source == "qwen_teacher" || row.source == "qwen_selective") {
            continue;
        }
        let f = parse_semantic_frame(&row.text);
        let inp = featurize_context_res(&f, cfg.buckets);
        let y_pri = parse_intent_label(&row.intent).index();
        let y_act = parse_act_label(&row.dialogue_act).index();
        let y_sec: Vec<usize> = row.secondary.iter().map(|s| parse_intent_label(s).index()).collect();
        let mut y_fac: Vec<usize> = row
            .facets
            .iter()
            .filter_map(|s| parse_facet_label(s).map(|q| q.index()))
            .collect();
        if y_fac.is_empty() {
            for &qf in &f.facets {
                y_fac.push(qf.index());
            }
        }
        let tvec = if use_distillation {
            e5_anchors.get(&idx).map(Vec::as_slice)
        } else {
            None
        };
        feat_train.push((inp, y_pri, y_act, y_sec, y_fac, tvec));
    }

    let cent_train: Vec<_> = feat_train
        .iter()
        .step_by((feat_train.len() / 2400).max(1))
        .map(|(inp, y, _, _, _, _)| (inp.clone(), *y))
        .collect();

    let feat_val: Vec<_> = val_rows
        .iter()
        .map(|row| {
            let f = parse_semantic_frame(&row.text);
            (
                featurize_context_res(&f, cfg.buckets),
                parse_intent_label(&row.intent).index(),
                parse_act_label(&row.dialogue_act).index(),
            )
        })
        .collect();
    let val_int_only: Vec<_> = feat_val.iter().map(|(i, y, _)| (i.clone(), *y)).collect();

    let tag = if use_distillation {
        "V5.3 Multi-Teacher: Qwen2.5-1.5B + multilingual-e5-small (MIT) + Symbolic"
    } else {
        "Ablation No-Distill (Supervised Labels Only)"
    };
    let mut enc = ContextResMlpV53::new(cfg, seed, tag);
    let mut opt = ContextResAdam::new(&enc);
    let mut rng = Rng::new(seed ^ 0x53a0_0001);
    let mut step = 0usize;
    let mut last_loss = 0.0f32;

    for ep in 0..epochs {
        let lr = 3.0e-3 * 0.5 * (1.0 + (std::f32::consts::PI * (ep as f32) / (epochs.max(1) as f32)).cos());
        let order = shuffle_indices(feat_train.len(), &mut rng);
        let shuffled: Vec<_> = order.into_iter().map(|i| feat_train[i].clone()).collect();
        last_loss = enc.train_epoch(&shuffled, &mut opt, lr.max(2e-4), &mut step);
    }
    enc.recompute_centroids(&cent_train);
    enc.calibrate(&val_int_only);

    let mut int_ok = 0usize;
    let mut act_ok = 0usize;
    for (inp, yi, ya) in &feat_val {
        let (logits, _, a_logits, _, _) = enc.forward_f32(inp);
        let pi = logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
        let pa = a_logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
        if pi == *yi { int_ok += 1; }
        if pa == *ya { act_ok += 1; }
    }
    let acc_i = int_ok as f32 / feat_val.len().max(1) as f32 * 100.0;
    let acc_a = act_ok as f32 / feat_val.len().max(1) as f32 * 100.0;
    (enc.quantize(), last_loss, acc_i, acc_a)
}

/// Trains & quantizes V5.3 Candidate B: `CompactRoleAttentionEncoder` (Clause-Polar 4-Head Self-Attention).
#[allow(clippy::too_many_arguments)]
pub fn train_and_quantize_v53_attention(
    cfg: AttentionConfig,
    train_rows: &[JsonlTrainRow],
    val_rows: &[JsonlTrainRow],
    e5_anchors: &HashMap<usize, Vec<f32>>,
    use_distillation: bool,
    epochs: usize,
    seed: u64,
) -> (QuantRoleAttentionEncoder, f32, f32, f32) {
    let mut feat_train = Vec::with_capacity(train_rows.len());
    for (idx, row) in train_rows.iter().enumerate() {
        if !use_distillation && (row.source == "qwen_teacher" || row.source == "qwen_selective") {
            continue;
        }
        let f = parse_semantic_frame(&row.text);
        let seq = featurize_attention_seq(&f, cfg.buckets, cfg.max_seq);
        let y_pri = parse_intent_label(&row.intent).index();
        let y_act = parse_act_label(&row.dialogue_act).index();
        let y_sec: Vec<usize> = row.secondary.iter().map(|s| parse_intent_label(s).index()).collect();
        let mut y_fac: Vec<usize> = row
            .facets
            .iter()
            .filter_map(|s| parse_facet_label(s).map(|q| q.index()))
            .collect();
        if y_fac.is_empty() {
            for &qf in &f.facets {
                y_fac.push(qf.index());
            }
        }
        let tvec = if use_distillation {
            e5_anchors.get(&idx).map(Vec::as_slice)
        } else {
            None
        };
        feat_train.push((seq, y_pri, y_act, y_sec, y_fac, tvec));
    }

    let cent_train: Vec<_> = feat_train
        .iter()
        .step_by((feat_train.len() / 2400).max(1))
        .map(|(seq, y, _, _, _, _)| (seq.clone(), *y))
        .collect();

    let feat_val: Vec<_> = val_rows
        .iter()
        .map(|row| {
            let f = parse_semantic_frame(&row.text);
            (
                featurize_attention_seq(&f, cfg.buckets, cfg.max_seq),
                parse_intent_label(&row.intent).index(),
                parse_act_label(&row.dialogue_act).index(),
            )
        })
        .collect();
    let val_int_only: Vec<_> = feat_val.iter().map(|(i, y, _)| (i.clone(), *y)).collect();

    let tag = if use_distillation {
        "V5.3 RoleAttention Multi-Teacher: Qwen2.5-1.5B + multilingual-e5-small (MIT) + Symbolic"
    } else {
        "V5.3 RoleAttention Ablation No-Distill (Supervised Labels Only)"
    };
    let mut enc = CompactRoleAttentionEncoder::new(cfg, seed, tag);
    let mut opt = RoleAttentionAdam::new(&enc);
    let mut rng = Rng::new(seed ^ 0x53b0_0002);
    let mut step = 0usize;
    let mut last_loss = 0.0f32;

    for ep in 0..epochs {
        let lr = 2.4e-3 * 0.5 * (1.0 + (std::f32::consts::PI * (ep as f32) / (epochs.max(1) as f32)).cos());
        let order = shuffle_indices(feat_train.len(), &mut rng);
        let shuffled: Vec<_> = order.into_iter().map(|i| feat_train[i].clone()).collect();
        last_loss = enc.train_epoch(&shuffled, &mut opt, lr.max(2e-4), &mut step);
    }
    enc.recompute_centroids(&cent_train);
    enc.calibrate(&val_int_only);

    let mut int_ok = 0usize;
    let mut act_ok = 0usize;
    for (seq, yi, ya) in &feat_val {
        let (logits, _, a_logits, _, _) = enc.forward_f32(seq);
        let pi = logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
        let pa = a_logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
        if pi == *yi { int_ok += 1; }
        if pa == *ya { act_ok += 1; }
    }
    let acc_i = int_ok as f32 / feat_val.len().max(1) as f32 * 100.0;
    let acc_a = act_ok as f32 / feat_val.len().max(1) as f32 * 100.0;
    (enc.quantize(), last_loss, acc_i, acc_a)
}

/// Trains & quantizes the Phase 6 Compact Neural GRU Language Decoder on validated conversational pairs.
pub fn train_and_quantize_decoder(rows: &[JsonlDecoderRow], epochs: usize, seed: u64) -> (QuantCompactGruDecoder, f32) {
    let samples: Vec<DecoderSample> = rows
        .iter()
        .map(|r| DecoderSample {
            act: parse_act_label(&r.dialogue_act),
            intent: parse_intent_label(&r.intent),
            style: parse_style_label(&r.style),
            target_text: r.reply.clone(),
        })
        .collect();
    let vocab = CompactGruDecoder::build_vocab(&samples, 512);
    let mut dec = CompactGruDecoder::new(vocab, seed);
    let loss = dec.train(&samples, epochs, 4.5e-3, seed ^ 0x9999);
    (dec.quantize(), loss)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::QuantMicroClauseEncoder;

    #[test]
    fn trains_quantizes_and_detects_tampered_artifact() {
        let (quant, _loss, val_acc) = train_and_quantize_v5(None, 8);
        assert!(val_acc >= 50.0);
        let bytes = quant.to_bytes();
        assert!(QuantMicroClauseEncoder::from_verified_bytes(&bytes).is_ok());

        let mut corrupted = bytes.clone();
        let mid = corrupted.len() / 2;
        corrupted[mid] ^= 0xff;
        assert!(QuantMicroClauseEncoder::from_verified_bytes(&corrupted).is_err());
    }
}
