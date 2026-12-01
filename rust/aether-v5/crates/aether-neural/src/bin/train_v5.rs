use std::fs;
use std::path::Path;
use aether_neural::{parse_teacher_bin, train_and_quantize_v5};
use aether_neural::train_corpus::build_v5_train_corpus;

fn main() {
    let corpus = build_v5_train_corpus();
    let distill_path = Path::new("assets/e5_train_distill.bin");
    let teacher_vecs = fs::read(distill_path)
        .ok()
        .and_then(|b| parse_teacher_bin(&b, corpus.len()));

    println!(
        "Training ClauseAwareMicroSubwordResMLP on {} samples (E5-small MIT teacher vectors={})...",
        corpus.len(),
        teacher_vecs.is_some()
    );
    let (quant, loss, val_acc) = train_and_quantize_v5(teacher_vecs.as_deref(), 48);
    let bytes = quant.to_bytes();
    let out_path = Path::new("assets/aether_v5_micro_int8.aeth");
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).expect("create assets dir");
    }
    fs::write(out_path, &bytes).expect("write .aeth artifact");
    let manifest = quant.provenance_manifest();
    println!(
        "Wrote {} ({} bytes / {:.2} MB) | params={} | loss={:.4} | val_acc={:.2}% | temp={:.2} | ood_cos_thr={:.3} | checksum=0x{:016x}",
        out_path.display(),
        bytes.len(),
        bytes.len() as f64 / 1_048_576.0,
        manifest.param_count,
        loss,
        val_acc,
        quant.temperature,
        quant.ood_cos_threshold,
        manifest.artifact_checksum
    );
}
