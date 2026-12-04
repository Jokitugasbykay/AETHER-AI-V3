"""Phase 4 Decoding Research: Compare Greedy, Sol 3-gram Block, RepPenalty+4-gram Guard, and Top-K/Top-P Sampling.

Evaluates all 50 sealed validation dialogue cases (14 V5.5 general + 12 Sol typed + 24 Neon V5.6 multi-domain)
and records raw unverified transcripts alongside quantitative generative metrics.
"""
import json
import math
from pathlib import Path
import re
import sys
import time

import torch
from torch.nn import functional as F

sys.path.insert(0, str(Path(__file__).resolve().parent))
from v56_train import BOS, CONTEXT, EOS, CONFIGS, Model, Tokenizer


# Rubric checks for original 14 V5.5 held-out validation dialogues (honest concept & value binding)
V55_14_RUBRIC = {
    0: {"must_any": [["hi", "hello", "help", "assist"]], "forbid": ["mangga", "kunyit", "kunjungan", "modal"]},
    1: {"must_any": [["halo", "hai", "bantu", "selamat"]], "forbid": ["sama-sama", "mangga", "kunyit"]},
    2: {"must_any": [["welcome", "glad", "care", "bye", "later", "help"]], "forbid": ["capital", "usd", "trade"]},
    3: {"must_any": [["sama-sama", "senang", "jumpa", "ketemu"]], "forbid": ["benang", "kunjungan", "modal"]},
    4: {"must_any": [["balai warga"]], "forbid": ["perpustakaan", "kunjungan"]},
    5: {"must_any": [["library", "original"]], "forbid": ["hall", "usd", "capital"]},
    6: {"must_any": [["rp47.250", "47.250"]], "forbid": ["30.000", "kayu", "kunyit"]},
    7: {"must_any": [["rp47.250", "47.250"]], "forbid": ["30.000", "capital", "usd"]},
    8: {"must_any": [["biru laut"]], "forbid": ["hijau lumut", "kunyit"]},
    9: {"must_any": [["hijau lumut"]], "forbid": ["biru laut", "tegin"]},
    10: {"must_any": [["belum diketahui", "tidak dicantumkan", "belum dicantumkan", "tidak ada"]], "forbid": ["kunyit", "modal"]},
    11: {"must_any": [["unknown", "can't confirm", "cannot confirm", "no seating", "not recorded"]], "forbid": ["glass", "cover"]},
    12: {"must_any": [["senyap"]], "forbid": ["berdering", "kunjungan"]},
    13: {"must_any": [["audible"]], "forbid": ["silent", "how much"]},
}


def extract_numbers(text: str):
    return [t for t in re.findall(r"(?:Rp|\$)?-?\d[\d\.,]*%?", text) if any(c.isdigit() for c in t)]


def score_case(idx: int, row: dict, raw: str):
    low = raw.lower().strip()
    grp = row.get("val_group", "")
    # Trigram repetition
    words = low.split()
    trigrams = [tuple(words[i:i + 3]) for i in range(max(0, len(words) - 2))]
    rep_tri = len(trigrams) - len(set(trigrams))

    # Unsupported numeric check against prompt context+evidence (everything before \nU:)
    ev_ctx = row["prompt"].split("\nU:")[0]
    ev_nums = set(extract_numbers(ev_ctx)) | set(extract_numbers(row["target"]))
    raw_nums = extract_numbers(raw)
    unsupported_num = any(n not in ev_nums and n != "7" and n != "2" for n in raw_nums)

    passed = False
    if grp == "v55_general_14" and idx in V55_14_RUBRIC:
        rub = V55_14_RUBRIC[idx]
        ok_must = all(any(k in low for k in opts) for opts in rub["must_any"])
        ok_forbid = not any(f in low for f in rub["forbid"])
        passed = ok_must and ok_forbid and len(low) >= 6
    elif grp == "v56_sol_typed_12":
        kind = row.get("kind")
        lang = row.get("lang")
        if kind == "risk":
            ok_slots = ("CAP" in raw and "PCT" in raw and "AMT" in raw)
            ok_lang = ("modal" in low or "risiko" in low) if lang == "id" else ("capital" in low or "loss" in low or "trade" in low)
            passed = ok_slots and ok_lang and not unsupported_num
        else:
            ok_ask = ("usd" in low and "?" in raw)
            ok_lang = ("modal" in low) if lang == "id" else ("capital" in low)
            passed = ok_ask and ok_lang and not any(w in low for w in ("mangga", "kunyit", "amt"))
    elif grp == "v56_neon_sealed_24":
        must = row.get("must", [])
        forbid = row.get("forbid", [])
        ok_must = all(m.lower() in low for m in must)
        ok_forbid = not any(f.lower() in low for f in forbid)
        ok_roles = True
        ekind = row.get("eval_kind", "")
        if ekind == "plan_risk" and "CAP" in raw and "AMT" in raw:
            if re.search(r"(?:modal|capital)\s+AMT\b", raw) or re.search(r"(?:batas rugi|adalah|loss limit is|limit at)\s+CAP\b", raw):
                ok_roles = False
        elif ekind in ("plan_pair", "plan_session") and "BEST" in raw and "WORST" in raw:
            if re.search(r"(?:terkuat|terbaik|best|led)\s+WORST\b", low) or re.search(r"(?:terlemah|weakest|worst)\s+BEST\b", low):
                ok_roles = False
        passed = ok_must and ok_forbid and ok_roles and not unsupported_num and len(low) >= 6
    elif grp == "v57_unseen_pairs":
        normalize = lambda value: " ".join(value.casefold().split())
        passed = list(map(normalize, raw.split("|"))) == list(map(normalize, row["target"].split("|")))

    return {
        "passed": passed,
        "unsupportedNum": unsupported_num,
        "repeatedTrigrams": rep_tri,
        "totalTrigrams": len(trigrams),
    }


def decode_one(model, tok, prompt_ids, mode: str, max_new: int = 56, gen_rng=None):
    prefix = [BOS] + prompt_ids[-(model.context - max_new - 1):]
    generated = []
    hit_eos = False
    t0 = time.perf_counter()
    first_ms = None

    for _ in range(max_new):
        logits = model(torch.tensor([[*prefix, *generated]]))[0, -1].clone()
        logits[:EOS] = float("-inf")

        if mode == "sol_block3" and len(generated) >= 2:
            tail = generated[-2:]
            for i in range(len(generated) - 2):
                if generated[i:i + 2] == tail:
                    logits[generated[i + 2]] = float("-inf")

        if mode in ("rep112_block4", "sample_t025_k20_p09", "sample_t050_k20_p09"):
            # 4-gram loop guard
            if len(generated) >= 3:
                tail3 = generated[-3:]
                for i in range(len(generated) - 3):
                    if generated[i:i + 3] == tail3:
                        logits[generated[i + 3]] = float("-inf")
            # Repetition penalty 1.12 over last 24 tokens
            for tid in set(generated[-24:]):
                if tid != EOS:
                    logits[tid] = logits[tid] / 1.12 if logits[tid] > 0 else logits[tid] * 1.12

        if mode in ("greedy", "sol_block3", "rep112_block4"):
            nxt = int(logits.argmax())
        else:
            temp = 0.25 if mode == "sample_t025_k20_p09" else 0.50
            scaled = logits / temp
            # Top-k = 20
            top_vals, top_idx = torch.topk(scaled, k=min(20, scaled.numel()))
            probs = F.softmax(top_vals, dim=-1)
            # Top-p = 0.90
            cum = torch.cumsum(probs, dim=-1)
            mask = cum > 0.90
            mask[0] = False
            probs = probs.masked_fill(mask, 0.0)
            probs = probs / probs.sum()
            pick = int(torch.multinomial(probs, 1, generator=gen_rng).item())
            nxt = int(top_idx[pick].item())

        if nxt == EOS:
            hit_eos = True
            break
        generated.append(nxt)
        if first_ms is None:
            first_ms = (time.perf_counter() - t0) * 1000.0

    elapsed = time.perf_counter() - t0
    return tok.decode(generated), len(generated), hit_eos, (first_ms or elapsed * 1000.0), elapsed


def main():
    ckpt_path, tok_path, val_path, out_path = map(Path, sys.argv[1:5])
    model_size = sys.argv[5] if len(sys.argv) > 5 else "5m"
    ctx_len = int(sys.argv[6]) if len(sys.argv) > 6 and sys.argv[6].isdigit() else CONTEXT
    modes = (sys.argv[7:] if len(sys.argv) > 6 and sys.argv[6].isdigit() else sys.argv[6:]) or [
        "greedy", "sol_block3", "rep112_block4", "sample_t025_k20_p09", "sample_t050_k20_p09"
    ]
    torch.set_num_threads(6)
    torch.set_num_interop_threads(1)

    tok = Tokenizer([bytes.fromhex(p) for p in json.loads(tok_path.read_text(encoding="utf8"))])
    model = Model(*CONFIGS[model_size], len(tok.pieces), ctx_len)
    model.load_state_dict(torch.load(ckpt_path, weights_only=True))
    model.eval()

    rows = [json.loads(l) for l in val_path.read_text(encoding="utf8").splitlines() if json.loads(l).get("prompt")]

    report = {"checkpoint": str(ckpt_path), "context": ctx_len, "totalCases": len(rows), "modes": {}}
    with torch.inference_mode():
        # Precompute teacher-forced PPL once
        total_loss, total_toks = 0.0, 0
        for row in rows:
            p_ids = tok.encode(row["prompt"])
            a_ids = tok.encode(row["target"]) + [EOS]
            seq = [BOS] + p_ids + a_ids[:-1]
            if len(seq) <= ctx_len:
                logits = model(torch.tensor([seq]))[0, len(p_ids):]
                total_loss += F.cross_entropy(logits, torch.tensor(a_ids), reduction="sum").item()
                total_toks += len(a_ids)
        report["teacherForcedPpl"] = round(math.exp(total_loss / max(1, total_toks)), 2)

        for mode in modes:
            rng = torch.Generator().manual_seed(5609)
            cases = []
            by_group = {}
            for idx, row in enumerate(rows):
                p_ids = tok.encode(row["prompt"])
                if row.get("val_group") == "v57_unseen_pairs" and len(p_ids) >= ctx_len - 1:
                    continue
                limit = min(84, ctx_len - len(p_ids) - 1) if row.get("val_group") == "v57_unseen_pairs" else 56
                raw, n_toks, hit_eos, ttft_ms, sec = decode_one(model, tok, p_ids, mode, limit, rng)
                sc = score_case(idx, row, raw)
                grp = row.get("val_group", "other")
                by_group.setdefault(grp, {"pass": 0, "total": 0})
                by_group[grp]["total"] += 1
                if sc["passed"]:
                    by_group[grp]["pass"] += 1
                cases.append({
                    "idx": idx,
                    "group": grp,
                    "family": row["family"],
                    "prompt": row["prompt"],
                    "target": row["target"],
                    "raw": raw,
                    "tokens": n_toks,
                    "hitEos": hit_eos,
                    "ttftMs": round(ttft_ms, 2),
                    "tps": round(n_toks / max(1e-6, sec), 1),
                    **sc,
                })
            tot_pass = sum(c["passed"] for c in cases)
            tot_eos = sum(c["hitEos"] for c in cases)
            tot_unsup = sum(c["unsupportedNum"] for c in cases)
            tot_rep = sum(c["repeatedTrigrams"] for c in cases)
            tot_tri = sum(c["totalTrigrams"] for c in cases)
            med_ttft = sorted(c["ttftMs"] for c in cases)[len(cases) // 2]
            med_tps = sorted(c["tps"] for c in cases)[len(cases) // 2]
            report["modes"][mode] = {
                "summary": {
                    "rawPass": f"{tot_pass}/{len(cases)}",
                    "rawPassPct": round(100.0 * tot_pass / len(cases), 2),
                    "byGroup": {k: f"{v['pass']}/{v['total']}" for k, v in by_group.items()},
                    "eosHitPct": round(100.0 * tot_eos / len(cases), 2),
                    "unsupportedNumCases": tot_unsup,
                    "repeatedTrigrams": f"{tot_rep}/{tot_tri}",
                    "medianTtftMs": med_ttft,
                    "medianTps": med_tps,
                },
                "cases": cases,
            }
            print(f"MODE={mode}:", json.dumps(report["modes"][mode]["summary"]))

    out_path.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf8")


if __name__ == "__main__":
    main()
