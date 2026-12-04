"""AETHER V5.8 Frozen 12-Dimension Generative Model Benchmark Evaluator.

Evaluates ANY Genesis checkpoint (.pt) under identical frozen conditions:
1. Exact parameter count, FP32/FP16 size, CPU inference tokens/sec
2. Language modeling perplexity & bits-per-byte (`text` 400 + `udOfficialTestEval` 398)
3. Dialogue validation loss & PPL across V5.5, V5.6 Sol, V5.6 Neon, V5.7 Unseen Pairs
4. Greedy generative accuracy with 95% Wilson CI across pure-LM reasoning dimensions:
   language_understanding, multi_step_reasoning, mathematics, physics,
   code_generation, multi_domain, structured_output
"""
import argparse
import json
import math
from pathlib import Path
import sys
import time

import torch
from torch.nn import functional as F

GEN_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(GEN_DIR))
import v56_train  # noqa: E402


def wilson_ci(ok: int, n: int, z: float = 1.96) -> list[float]:
    if n == 0:
        return [0.0, 0.0]
    p = ok / n
    denom = 1.0 + (z * z) / n
    center = (p + (z * z) / (2.0 * n)) / denom
    half = (z * math.sqrt((p * (1.0 - p) + (z * z) / (4.0 * n)) / n)) / denom
    return [round(max(0.0, center - half) * 100.0, 2), round(min(1.0, center + half) * 100.0, 2)]


def infer_config_from_state(state: dict, explicit_cfg: str | None) -> tuple[str, tuple[int, int, int], int, int]:
    emb = state["emb.weight"]
    vocab, d = int(emb.shape[0]), int(emb.shape[1])
    layers = 0
    while f"blocks.{layers}.qkv.weight" in state:
        layers += 1
    ff = int(state["blocks.0.gate.weight"].shape[0])
    ctx = 256
    name = explicit_cfg or f"custom_{d}x{layers}x{ff}"
    return name, (d, layers, ff), ctx, vocab


@torch.no_grad()
def eval_split(model: v56_train.Model, tok: v56_train.Tokenizer, rows: list[dict], context: int, answer_only: bool) -> dict:
    total_loss, total_tok, total_bytes, total_ok, used = 0.0, 0, 0, 0, 0
    for row in rows:
        prompt_ids = [v56_train.BOS] + tok.encode(row.get("prompt", ""))
        target_ids = tok.encode(row["target"]) + [v56_train.EOS]
        seq = prompt_ids + target_ids
        if len(seq) < 2 or len(seq) > context:
            continue
        x = torch.tensor([seq[:-1]], dtype=torch.long)
        y = torch.tensor([seq[1:]], dtype=torch.long)
        logits = model(x)
        start = max(0, len(prompt_ids) - 1) if answer_only else 0
        pred = logits[0, start:, :]
        gold = y[0, start:]
        if gold.numel() == 0:
            continue
        loss = F.cross_entropy(pred, gold, reduction="sum").item()
        ok = int((pred.argmax(dim=-1) == gold).sum().item())
        total_loss += loss
        total_tok += int(gold.numel())
        total_ok += ok
        text_slice = row["target"] if answer_only else (row.get("prompt", "") + row["target"])
        total_bytes += max(1, len(text_slice.encode("utf8")))
        used += 1
    avg_loss = total_loss / max(1, total_tok)
    ppl = math.exp(min(20.0, avg_loss))
    bpb = total_loss / (max(1, total_bytes) * math.log(2.0))
    return {
        "rows": used,
        "tokenLoss": round(avg_loss, 4),
        "perplexity": round(ppl, 2),
        "bitsPerByte": round(bpb, 4),
        "tfTokenAcc": round(total_ok / max(1, total_tok), 4),
    }


@torch.no_grad()
def greedy_generate(model: v56_train.Model, tok: v56_train.Tokenizer, prompt: str, ctx: int, max_new: int = 56) -> tuple[str, int, float]:
    ids = [v56_train.BOS] + tok.encode(prompt)
    if len(ids) >= ctx - max_new:
        ids = ids[-(ctx - max_new):]
    gen = list(ids)
    gen_count = 0
    t0 = time.perf_counter()
    for _ in range(max_new):
        x = torch.tensor([gen[-ctx:]], dtype=torch.long)
        logits = model(x)
        nxt = int(torch.argmax(logits[0, -1, :]).item())
        if nxt == v56_train.EOS:
            break
        gen.append(nxt)
        gen_count += 1
        if len(gen) >= ctx:
            break
    elapsed = time.perf_counter() - t0
    out_text = tok.decode(gen[len(ids):])
    return out_text.strip(), gen_count, elapsed


def match_answer(pred: str, item: dict) -> bool:
    low = pred.lower()
    ans = item.get("answer_any", [])
    forb = item.get("forbidden", [])
    ok_ans = (not ans) or any(a.lower() in low for a in ans)
    ok_forb = all(f.lower() not in low for f in forb)
    return ok_ans and ok_forb


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ckpt", help="Path to .pt checkpoint")
    ap.add_argument("tokenizer", help="Path to tokenizer.json")
    ap.add_argument("validation", help="Path to validation.jsonl")
    ap.add_argument("text_holdout", help="Path to text-holdout.jsonl")
    ap.add_argument("benchmark", help="Path to v58_intelligence_benchmark.json")
    ap.add_argument("out", help="Path to output JSON report")
    ap.add_argument("--size-name", default=None)
    ap.add_argument("--threads", type=int, default=8)
    args = ap.parse_args()

    torch.set_num_threads(args.threads)
    tok_raw = json.loads(Path(args.tokenizer).read_text(encoding="utf8"))
    tok_hex = tok_raw["piecesHex"] if isinstance(tok_raw, dict) else tok_raw
    tok = v56_train.Tokenizer([bytes.fromhex(h) for h in tok_hex])

    raw_ckpt = torch.load(args.ckpt, map_location="cpu", weights_only=False)
    state = raw_ckpt["model"] if isinstance(raw_ckpt, dict) and "model" in raw_ckpt else raw_ckpt
    name, (d, layers, ff), ctx, vocab = infer_config_from_state(state, args.size_name)

    model = v56_train.Model(d, layers, ff, vocab, context=ctx, dropout=0.0)
    model_sd = model.state_dict()
    for k in ("cos", "sin"):
        if k in state and state[k].shape != model_sd[k].shape:
            state[k] = model_sd[k]
    model.load_state_dict(state, strict=True)
    model.eval()

    params = sum(p.numel() for p in model.parameters())
    fp32_bytes = params * 4
    fp16_bytes = params * 2

    val_rows = [json.loads(line) for line in Path(args.validation).read_text(encoding="utf8").splitlines() if line.strip()]
    ud_rows = [json.loads(line) for line in Path(args.text_holdout).read_text(encoding="utf8").splitlines() if line.strip()]

    t_eval0 = time.perf_counter()
    val_eval = {}
    groups = {
        "text": ([r for r in val_rows if not r.get("prompt")], False),
        "dialogue_all": ([r for r in val_rows if r.get("prompt")], True),
        "v55_general_14": ([r for r in val_rows if r.get("val_group") == "v55_general_14"], True),
        "v56_sol_typed_12": ([r for r in val_rows if r.get("val_group") == "v56_sol_typed_12"], True),
        "v56_neon_sealed_24": ([r for r in val_rows if r.get("val_group") == "v56_neon_sealed_24"], True),
        "v57_unseen_pairs": ([r for r in val_rows if r.get("val_group") == "v57_unseen_pairs"], True),
    }
    for gname, (grows, ans_only) in groups.items():
        if grows:
            val_eval[gname] = eval_split(model, tok, grows, ctx, ans_only)
    ud_eval = eval_split(model, tok, ud_rows, ctx, False)

    bench = json.loads(Path(args.benchmark).read_text(encoding="utf8"))
    gen_dims = [
        "language_understanding",
        "multi_step_reasoning",
        "mathematics",
        "physics",
        "code_generation",
        "multi_domain",
        "structured_output",
    ]
    dim_results = {}
    tot_ok = 0
    tot_n = 0
    tot_gen_tokens = 0
    tot_gen_sec = 0.0
    samples = {}

    for dim in gen_dims:
        items = [it for it in bench["dimensions"].get(dim, []) if it.get("prompt")]
        ok = 0
        dim_samples = []
        for it in items:
            pred, gtok, gsec = greedy_generate(model, tok, it["prompt"], ctx, max_new=56)
            tot_gen_tokens += gtok
            tot_gen_sec += gsec
            passed = match_answer(pred, it)
            ok += int(passed)
            dim_samples.append({"id": it["id"], "passed": passed, "prediction": pred})
        tot_ok += ok
        tot_n += len(items)
        acc = round((ok / len(items) * 100.0) if items else 0.0, 2)
        dim_results[dim] = {
            "passed": ok,
            "total": len(items),
            "accuracyPct": acc,
            "wilson95CiPct": wilson_ci(ok, len(items)),
        }
        samples[dim] = dim_samples

    report = {
        "modelName": name,
        "checkpoint": str(args.ckpt),
        "architecture": {"d": d, "layers": layers, "ff": ff, "context": ctx, "vocab": vocab},
        "parameters": params,
        "fp32Bytes": fp32_bytes,
        "fp16Bytes": fp16_bytes,
        "valEval": val_eval,
        "udOfficialTestEval": ud_eval,
        "generativeBenchmark": {
            "overallPassed": tot_ok,
            "overallTotal": tot_n,
            "overallAccuracyPct": round((tot_ok / tot_n * 100.0) if tot_n else 0.0, 2),
            "overallWilson95CiPct": wilson_ci(tot_ok, tot_n),
            "tokensGenerated": tot_gen_tokens,
            "generationSec": round(tot_gen_sec, 3),
            "cpuTokensPerSec": round(tot_gen_tokens / max(tot_gen_sec, 1e-6), 2),
            "byDimension": dim_results,
        },
        "evalSec": round(time.perf_counter() - t_eval0, 2),
        "samples": samples,
    }
    Path(args.out).write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf8")
    summary = {k: v for k, v in report.items() if k != "samples"}
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
