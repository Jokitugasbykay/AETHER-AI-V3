use std::fs;
use std::path::Path;
use std::time::Instant;
use aether_neural::attention_model::{AttentionConfig, ContextResConfig, UnifiedNeuralModel};
use aether_neural::{
    JsonlTrainRow, parse_facet_label, parse_sparse_e5_anchors, train_and_quantize_v53_attention,
    train_and_quantize_v53_context_res,
};
use aether_linguistics::parse_semantic_frame;

fn read_jsonl<T: serde::de::DeserializeOwned>(path: &Path) -> Vec<T> {
    let content = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<T>(l).expect("valid jsonl row"))
        .collect()
}

fn eval_facet_f1(model: &UnifiedNeuralModel, val_rows: &[JsonlTrainRow]) -> f64 {
    let mut tp = 0usize;
    let mut fp = 0usize;
    let mut fn_cnt = 0usize;
    for r in val_rows {
        let f = parse_semantic_frame(&r.text);
        let gt: std::collections::HashSet<usize> = if !r.facets.is_empty() {
            r.facets
                .iter()
                .filter_map(|s| parse_facet_label(s).map(|q| q.index()))
                .collect()
        } else {
            f.facets.iter().map(|q| q.index()).collect()
        };
        if gt.is_empty() {
            continue;
        }
        let inf = model.infer_frame(&f);
        let pred: std::collections::HashSet<usize> =
            inf.predicted_facets.iter().map(|(q, _)| q.index()).collect();
        for &g in &gt {
            if pred.contains(&g) {
                tp += 1;
            } else {
                fn_cnt += 1;
            }
        }
        for &p in &pred {
            if !gt.contains(&p) {
                fp += 1;
            }
        }
    }
    let prec = if tp + fp > 0 { tp as f64 / (tp + fp) as f64 } else { 0.0 };
    let rec = if tp + fn_cnt > 0 { tp as f64 / (tp + fn_cnt) as f64 } else { 0.0 };
    if prec + rec > 0.0 { 2.0 * prec * rec / (prec + rec) * 100.0 } else { 0.0 }
}

fn main() {
    let train_rows: Vec<JsonlTrainRow> = read_jsonl(Path::new("data/v53_train.jsonl"));
    let val_rows: Vec<JsonlTrainRow> = read_jsonl(Path::new("data/v53_val.jsonl"));
    let e5_bytes = fs::read("data/v53_e5_train_anchors.bin").unwrap_or_default();
    let e5_anchors = parse_sparse_e5_anchors(&e5_bytes);

    println!(
        "Loaded V5.3 datasets: train={} | val={} | e5_anchors={}",
        train_rows.len(),
        val_rows.len(),
        e5_anchors.len()
    );
    fs::create_dir_all("assets").expect("create assets");

    // 1. Candidate A: V5.3 Contextual Subword ResMLP (STRUCT_DIM=32 + 32-Facet + E5+Qwen)
    let t0 = Instant::now();
    let (q_res, l_res, vi_res, va_res) = train_and_quantize_v53_context_res(
        ContextResConfig::micro_v53(),
        &train_rows,
        &val_rows,
        &e5_anchors,
        true,
        6,
        20260531,
    );
    let b_res = q_res.to_bytes();
    let f1_res = eval_facet_f1(&UnifiedNeuralModel::ContextResMlpV53(q_res.clone()), &val_rows);
    fs::write("assets/aether_v53_context_resmlp_int8.aeth", &b_res).expect("write context_resmlp");
    println!(
        "[V5.3 ContextResMLP-2.4M] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | facet_f1={:.2}% | sum=0x{:016x}",
        t0.elapsed().as_secs_f64(),
        b_res.len() as f64 / 1_048_576.0,
        q_res.param_count,
        l_res,
        vi_res,
        va_res,
        f1_res,
        q_res.checksum
    );

    // 2. Candidate B Ablation (No Distillation): Compact Role-Attention
    let t1 = Instant::now();
    let (q_att_nd, l_nd, vi_nd, va_nd) = train_and_quantize_v53_attention(
        AttentionConfig::compact_v53(),
        &train_rows,
        &val_rows,
        &e5_anchors,
        false,
        7,
        20260532,
    );
    let b_nd = q_att_nd.to_bytes();
    let f1_nd = eval_facet_f1(&UnifiedNeuralModel::RoleAttentionV53(q_att_nd.clone()), &val_rows);
    fs::write("assets/aether_v53_role_attention_nodistill.aeth", &b_nd).expect("write att nodistill");
    println!(
        "[V5.3 RoleAttention-1.1M NO-DISTILL] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | facet_f1={:.2}% | sum=0x{:016x}",
        t1.elapsed().as_secs_f64(),
        b_nd.len() as f64 / 1_048_576.0,
        q_att_nd.param_count,
        l_nd,
        vi_nd,
        va_nd,
        f1_nd,
        q_att_nd.checksum
    );

    // 3. Candidate B Main: Compact Role-Attention + Multi-Teacher E5+Qwen Distillation
    let t2 = Instant::now();
    let (q_att, l_att, vi_att, va_att) = train_and_quantize_v53_attention(
        AttentionConfig::compact_v53(),
        &train_rows,
        &val_rows,
        &e5_anchors,
        true,
        7,
        20260533,
    );
    let b_att = q_att.to_bytes();
    let f1_att = eval_facet_f1(&UnifiedNeuralModel::RoleAttentionV53(q_att.clone()), &val_rows);
    fs::write("assets/aether_v53_role_attention_int8.aeth", &b_att).expect("write role_attention");
    println!(
        "[V5.3 RoleAttention-1.1M DISTILL] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | facet_f1={:.2}% | sum=0x{:016x}",
        t2.elapsed().as_secs_f64(),
        b_att.len() as f64 / 1_048_576.0,
        q_att.param_count,
        l_att,
        vi_att,
        va_att,
        f1_att,
        q_att.checksum
    );
}
