use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    time::Instant,
};

use aether_neural::{
    JsonlTrainRow,
    attention_model::{AttentionConfig, ContextResConfig},
    parse_sparse_e5_anchors, train_and_quantize_v53_attention, train_and_quantize_v53_context_res,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FamilyRow {
    family_id: String,
    #[serde(flatten)]
    row: JsonlTrainRow,
}

fn read(path: &Path) -> Vec<FamilyRow> {
    fs::read_to_string(path)
        .expect("dataset")
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid dataset row"))
        .collect()
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(
        matches!(args.len(), 6 | 7),
        "train_v54 <data-dir> <output-dir> <resmlp|role|role5|role10> <epochs> <seed> [v53-data-dir]"
    );
    let data = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    let model = &args[3];
    let epochs: usize = args[4].parse().expect("epochs");
    let seed: u64 = args[5].parse().expect("seed");
    let mut selected = HashSet::new();
    let train: Vec<_> = read(&data.join("train.jsonl"))
        .into_iter()
        .filter(|r| !matches!(r.row.source.as_str(), "qwen_selective" | "qwen_teacher"))
        .filter(|r| selected.insert(r.family_id.clone()) || r.row.source == "phase2_authored")
        .map(|r| r.row)
        .collect();
    let val: Vec<_> = read(&data.join("validation.jsonl"))
        .into_iter()
        .map(|r| r.row)
        .collect();
    println!(
        "model={model} train={} families={} validation={} epochs={epochs} seed={seed}",
        train.len(),
        selected.len(),
        val.len()
    );
    let start = Instant::now();
    let mut anchors = HashMap::new();
    if let Some(v53) = args.get(6).map(Path::new) {
        let raw = fs::read(v53.join("v53_e5_train_anchors.bin")).expect("frozen E5 anchors");
        let original =
            fs::read_to_string(v53.join("v53_train.jsonl")).expect("original E5 index rows");
        let vectors = parse_sparse_e5_anchors(&raw);
        let by_text: HashMap<_, _> = original
            .lines()
            .enumerate()
            .filter_map(|(i, line)| {
                let vector = vectors.get(&i)?;
                let original_row: JsonlTrainRow =
                    serde_json::from_str(line).expect("source label row");
                Some((original_row.text, vector))
            })
            .collect();
        for (i, row) in train.iter().enumerate() {
            if let Some(vector) = by_text.get(&row.text) {
                anchors.insert(i, (*vector).clone());
            }
        }
        assert!(
            !anchors.is_empty(),
            "no training rows could be remapped to E5 anchors"
        );
    }
    let distill = !anchors.is_empty();
    println!("teacher_anchors_matched={}", anchors.len());
    let (weights, count, loss, intent, act) = match model.as_str() {
        "resmlp" => {
            let (q, loss, intent, act) = train_and_quantize_v53_context_res(
                ContextResConfig::micro_v53(),
                &train,
                &val,
                &anchors,
                distill,
                epochs,
                seed,
            );
            (q.to_bytes(), q.param_count, loss, intent, act)
        }
        "role" | "role5" | "role10" => {
            let cfg = AttentionConfig {
                buckets: match model.as_str() {
                    "role5" => 36864,
                    "role10" => 76800,
                    _ => 15360,
                },
                d_model: 128,
                ff_dim: 256,
                max_seq: 32,
                ..AttentionConfig::compact_v53()
            };
            let (q, loss, intent, act) = train_and_quantize_v53_attention(
                cfg, &train, &val, &anchors, distill, epochs, seed,
            );
            (q.to_bytes(), q.param_count, loss, intent, act)
        }
        _ => panic!("unknown architecture {model}"),
    };
    assert!(loss.is_finite());
    fs::create_dir_all(out).expect("output directory");
    let suffix = if distill { "-e5" } else { "" };
    fs::write(out.join(format!("{model}{suffix}.aeth")), &weights).expect("write weights");
    println!(
        "model={model} params={count} bytes={} loss={loss:.6} validation_float_intent={intent:.2} validation_float_act={act:.2} seconds={:.3}",
        weights.len(),
        start.elapsed().as_secs_f64()
    );
}
