use std::fs;
use std::path::Path;
use std::time::Instant;
use aether_neural::model::StudentConfig;
use aether_neural::{
    JsonlDecoderRow, JsonlTrainRow, parse_sparse_e5_anchors, train_and_quantize_decoder,
    train_and_quantize_v51,
};

fn read_jsonl<T: serde::de::DeserializeOwned>(path: &Path) -> Vec<T> {
    let content = fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<T>(l).expect("valid jsonl row"))
        .collect()
}

fn main() {
    let train_rows: Vec<JsonlTrainRow> = read_jsonl(Path::new("data/v52_train.jsonl"));
    let val_rows: Vec<JsonlTrainRow> = read_jsonl(Path::new("data/v52_val.jsonl"));
    let dec_rows: Vec<JsonlDecoderRow> = read_jsonl(Path::new("data/v52_decoder_corpus.jsonl"));
    let e5_bytes = fs::read("data/v52_e5_train_anchors.bin").unwrap_or_default();
    let e5_anchors = parse_sparse_e5_anchors(&e5_bytes);

    println!(
        "Loaded V5.2 datasets: train={} | val={} | e5_anchors={} | decoder_pairs={}",
        train_rows.len(),
        val_rows.len(),
        e5_anchors.len(),
        dec_rows.len()
    );
    fs::create_dir_all("assets").expect("create assets");

    let t0 = Instant::now();
    let (q_noqwen, loss0, vi0, va0) = train_and_quantize_v51(
        StudentConfig::micro_v51(),
        &train_rows,
        &val_rows,
        &e5_anchors,
        false,
        7,
        20260522,
    );
    let b0 = q_noqwen.to_bytes();
    fs::write("assets/aether_v52_micro_noqwen.aeth", &b0).expect("write v52 micro_noqwen");
    println!(
        "[V5.2 MICRO-2.4M NO-QWEN] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | sum=0x{:016x}",
        t0.elapsed().as_secs_f64(),
        b0.len() as f64 / 1_048_576.0,
        q_noqwen.param_count,
        loss0,
        vi0,
        va0,
        q_noqwen.checksum
    );

    let t1 = Instant::now();
    let (q_sel, loss1, vi1, va1) = train_and_quantize_v51(
        StudentConfig::micro_v51(),
        &train_rows,
        &val_rows,
        &e5_anchors,
        true,
        7,
        20260522,
    );
    let b1 = q_sel.to_bytes();
    fs::write("assets/aether_v52_micro_int8.aeth", &b1).expect("write v52 micro_int8");
    println!(
        "[V5.2 MICRO-2.4M SELECTIVE-QWEN] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | sum=0x{:016x}",
        t1.elapsed().as_secs_f64(),
        b1.len() as f64 / 1_048_576.0,
        q_sel.param_count,
        loss1,
        vi1,
        va1,
        q_sel.checksum
    );

    // Train Compact GRU Decoder on the expanded 1,087 strict-Indonesian conversational pairs
    let t2 = Instant::now();
    let (dec, dloss) = train_and_quantize_decoder(&dec_rows, 18, 20260529);
    let bd = dec.to_bytes();
    fs::write("assets/aether_v52_decoder_int8.aethd", &bd).expect("write v52 decoder");
    println!(
        "[V5.2 GRU-DECODER INT8] {:.1}s | {:.2} KB | params={} | vocab={} | loss={:.4} | sum=0x{:016x}",
        t2.elapsed().as_secs_f64(),
        bd.len() as f64 / 1024.0,
        dec.param_count,
        dec.vocab.len(),
        dloss,
        dec.checksum
    );
}
