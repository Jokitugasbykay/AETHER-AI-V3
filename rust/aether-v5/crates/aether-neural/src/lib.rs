#![forbid(unsafe_code)]

pub mod model;
pub mod tensor;
pub mod train_corpus;

use aether_linguistics::parse_semantic_frame;
use crate::model::{EncoderAdamOpt, MicroClauseEncoder, QuantMicroClauseEncoder, TEACHER_E5_DIM, shuffle_indices};
use crate::tensor::{Rng, featurize_semantic_frame};
use crate::train_corpus::{build_v5_train_corpus, build_v5_validation_corpus};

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

/// Trains and quantizes the `MicroClauseEncoder` cleanly on train + validation splits (NEVER test).
pub fn train_and_quantize_v5(teacher_vectors: Option<&[Vec<f32>]>, epochs: usize) -> (QuantMicroClauseEncoder, f32, f32) {
    let raw_train = build_v5_train_corpus();
    let raw_val = build_v5_validation_corpus();

    let feat_train: Vec<_> = raw_train
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let f = parse_semantic_frame(s.text);
            let inp = featurize_semantic_frame(&f);
            let sec: Vec<usize> = s.secondary.iter().map(|x| x.index()).collect();
            let tvec = teacher_vectors.and_then(|tv| tv.get(i).map(Vec::as_slice));
            (inp, s.primary.index(), sec, tvec)
        })
        .collect();

    let cent_train: Vec<_> = feat_train
        .iter()
        .map(|(inp, y, _, _)| (inp.clone(), *y))
        .collect();

    let feat_val: Vec<_> = raw_val
        .iter()
        .map(|s| {
            let f = parse_semantic_frame(s.text);
            (featurize_semantic_frame(&f), s.primary.index())
        })
        .collect();

    let mut enc = MicroClauseEncoder::new(202605);
    let mut opt = EncoderAdamOpt::new(&enc);
    let mut rng = Rng::new(98765);
    let mut step = 0;
    let mut last_loss = 0.0;

    for ep in 0..epochs {
        let lr = 2.6e-3 * 0.5 * (1.0 + (std::f32::consts::PI * (ep as f32) / (epochs as f32)).cos());
        let order = shuffle_indices(feat_train.len(), &mut rng);
        let shuffled: Vec<_> = order.into_iter().map(|i| feat_train[i].clone()).collect();
        last_loss = enc.train_epoch(&shuffled, &mut opt, lr.max(2e-4), &mut step);
    }

    enc.recompute_centroids(&cent_train);
    enc.calibrate_on_validation(&feat_val);

    let val_ok = feat_val
        .iter()
        .filter(|(inp, y)| {
            let (logits, _, _) = enc.forward_f32(inp);
            let pred = logits
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i)
                .unwrap_or(0);
            pred == *y
        })
        .count();
    let val_acc = (val_ok as f32 / feat_val.len().max(1) as f32) * 100.0;

    (enc.quantize(), last_loss, val_acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::QuantMicroClauseEncoder;

    #[test]
    fn trains_quantizes_and_detects_tampered_checksum() {
        let (q, loss, _val_acc) = train_and_quantize_v5(None, 24);
        assert!(loss < 0.2, "unexpected high train loss {loss}");
        let bytes = q.to_bytes();
        let loaded = QuantMicroClauseEncoder::from_verified_bytes(&bytes).expect("valid checksum");
        assert_eq!(loaded.checksum, q.checksum);

        // Corrupt a single payload byte and verify integrity guard rejects it
        let mut corrupt = bytes.clone();
        corrupt[32] ^= 0xFF;
        assert!(QuantMicroClauseEncoder::from_verified_bytes(&corrupt).is_err());
    }
}
