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
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("all");

    let train_rows: Vec<JsonlTrainRow> = read_jsonl(Path::new("data/v51_train.jsonl"));
    let val_rows: Vec<JsonlTrainRow> = read_jsonl(Path::new("data/v51_val.jsonl"));
    let dec_rows: Vec<JsonlDecoderRow> = read_jsonl(Path::new("data/v51_decoder_corpus.jsonl"));
    let e5_bytes = fs::read("data/v51_e5_train_anchors.bin").unwrap_or_default();
    let e5_anchors = parse_sparse_e5_anchors(&e5_bytes);

    println!(
        "Loaded V5.1 datasets: train={} | val={} | e5_anchors={} | decoder_pairs={}",
        train_rows.len(),
        val_rows.len(),
        e5_anchors.len(),
        dec_rows.len()
    );
    fs::create_dir_all("assets").expect("create assets");

    if mode == "all" || mode == "micro_noqwen" {
        let t0 = Instant::now();
        let (q, loss, vi, va) = train_and_quantize_v51(
            StudentConfig::micro_v51(),
            &train_rows,
            &val_rows,
            &e5_anchors,
            false,
            7,
            20260511,
        );
        let bytes = q.to_bytes();
        fs::write("assets/aether_v51_micro_noqwen.aeth", &bytes).expect("write micro_noqwen");
        println!(
            "[MICRO-2.4M NO-QWEN] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | T={:.2} | cos_thr={:.3} | e_thr={:.3} | sum=0x{:016x}",
            t0.elapsed().as_secs_f64(),
            bytes.len() as f64 / 1_048_576.0,
            q.param_count,
            loss,
            vi,
            va,
            q.temperature,
            q.ood_cos_threshold,
            q.ood_energy_threshold,
            q.checksum
        );
    }

    if mode == "all" || mode == "micro" {
        let t0 = Instant::now();
        let (q, loss, vi, va) = train_and_quantize_v51(
            StudentConfig::micro_v51(),
            &train_rows,
            &val_rows,
            &e5_anchors,
            true,
            7,
            20260511,
        );
        let bytes = q.to_bytes();
        fs::write("assets/aether_v51_micro_int8.aeth", &bytes).expect("write micro");
        println!(
            "[MICRO-2.4M MULTI-TEACHER] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | T={:.2} | cos_thr={:.3} | e_thr={:.3} | sum=0x{:016x}",
            t0.elapsed().as_secs_f64(),
            bytes.len() as f64 / 1_048_576.0,
            q.param_count,
            loss,
            vi,
            va,
            q.temperature,
            q.ood_cos_threshold,
            q.ood_energy_threshold,
            q.checksum
        );
    }

    if mode == "all" || mode == "nano" {
        let t0 = Instant::now();
        let (q, loss, vi, va) = train_and_quantize_v51(
            StudentConfig::nano_v51(),
            &train_rows,
            &val_rows,
            &e5_anchors,
            true,
            5,
            20260511,
        );
        let bytes = q.to_bytes();
        fs::write("assets/aether_v51_nano_int8.aeth", &bytes).expect("write nano");
        println!(
            "[NANO-9.7M MULTI-TEACHER] {:.1}s | {:.2} MB | params={} | loss={:.4} | val_int={:.2}% | val_act={:.2}% | T={:.2} | cos_thr={:.3} | e_thr={:.3} | sum=0x{:016x}",
            t0.elapsed().as_secs_f64(),
            bytes.len() as f64 / 1_048_576.0,
            q.param_count,
            loss,
            vi,
            va,
            q.temperature,
            q.ood_cos_threshold,
            q.ood_energy_threshold,
            q.checksum
        );
    }

    if mode == "all" || mode == "decoder" {
        let t0 = Instant::now();
        let (dec, loss) = train_and_quantize_decoder(&dec_rows, 55, 20260519);
        let bytes = dec.to_bytes();
        fs::write("assets/aether_v51_decoder_int8.aethd", &bytes).expect("write decoder");
        println!(
            "[GRU-DECODER INT8] {:.1}s | {:.2} KB | params={} | vocab={} | loss={:.4} | sum=0x{:016x}",
            t0.elapsed().as_secs_f64(),
            bytes.len() as f64 / 1024.0,
            dec.param_count,
            dec.vocab.len(),
            loss,
            dec.checksum
        );
    }
}
