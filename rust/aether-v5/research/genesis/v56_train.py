"""AETHER V5.6 Generative SLM Trainer (5.33M & 9.44M).

Upgrades over V5.5/Sol train.py:
- 2,048-token byte-fallback subword tokenizer covering words, currency/digits, and structured plan markers (ABI-compatible with genesis.rs)
- Context window 160 tokens (zero truncation on multi-turn C:/E:/U:/A: prompts)
- Linear warmup + cosine learning rate decay with AdamW weight decay
- Temperature-balanced bucket sampling across SFT semantic families (fixes 50%-skew collapse)
- Periodic checkpointing + full JSONL loss curve + per-group sealed validation metrics (v55_general_14, v56_sol_typed_12, v56_neon_sealed_24)
- Exports verified GENESIS2 INT8 and INT4 artifacts for Rust/WASM CPU inference
"""
import argparse
from collections import Counter
import json
import math
from pathlib import Path
import random
import re
import struct
import time

import torch
from torch import nn
from torch.nn import functional as F


PAD, BOS, EOS = range(3)
CONTEXT = 160
VOCAB = 2048
CONFIGS = {
    "5m": (320, 4, 832),
    "10m": (384, 5, 1024),
    "20m": (512, 6, 1344),
    "50m": (640, 10, 1728),
    "50m_wide": (768, 7, 2048),
    "110m": (768, 15, 2112),
}


class Tokenizer:
    def __init__(self, pieces):
        self.pieces = pieces
        self.ids = {piece: i for i, piece in enumerate(pieces) if piece}
        self.max_piece = max(map(len, pieces))

    @classmethod
    def train(cls, records, vocab_size=VOCAB):
        counts = Counter()
        # Keep digits 0..9 strictly atomic (single-byte tokens) so attention induction heads
        # can copy arbitrary unseen multi-digit prices, percentages, and counts without merged-digit bias.
        pattern = re.compile(r"PLAN=[A-Z_]+|C:|E:|U:|A:|LANG=(?:ID|EN)|[ ]?[^\W\d_]+")
        for row in records:
            text = row["prompt"] + row["target"]
            weight = 3 if row["prompt"] else 1
            for tok in pattern.findall(text):
                raw = tok.encode("utf8")
                if any(48 <= b <= 57 for b in raw):
                    continue
                if 2 <= len(raw) <= 10:
                    counts[raw] += weight * 2
                for n in range(2, min(len(raw), 10) + 1):
                    for i in range(len(raw) - n + 1):
                        sub = raw[i:i + n]
                        if not any(48 <= b <= 57 for b in sub):
                            counts[sub] += weight
        # Seed high-value non-digit structural/domain chunks so prompt & plan conditioning is crisp
        seeds = [
            b"C:", b"E:", b"U:", b"A:", b"\nE:", b"\nU:", b"\nA:",
            b"PLAN=", b"CAP=", b"PCT=", b"AMT=", b"SVC=", b"VAL=",
            b"TERM=", b"DAYS=", b"ACT=", b"LANG=ID", b"LANG=EN", b"BEST=", b"WORST=",
            b" Rp", b"Rp", b" USD", b"USD", b" $", b" (", b") ", b", ", b". ",
        ]
        for s in seeds:
            if 2 <= len(s) <= 10 and not any(48 <= b <= 57 for b in s):
                counts[s] += 50000
        ranked = sorted(counts, key=lambda w: (-counts[w] * (len(w) - 1), w))
        # Deduplicate while preserving byte pieces 0..258
        existing = {bytes([i]) for i in range(256)}
        merges = []
        for piece in ranked:
            if 2 <= len(piece) <= 10 and piece not in existing and not any(48 <= b <= 57 for b in piece):
                existing.add(piece)
                merges.append(piece)
                if len(merges) >= vocab_size - 259:
                    break
        return cls([b""] * 3 + [bytes([i]) for i in range(256)] + merges)

    def encode(self, text):
        remaining = text.encode("utf8")
        out = []
        offset = 0
        while offset < len(remaining):
            for width in range(min(self.max_piece, len(remaining) - offset), 0, -1):
                token = self.ids.get(remaining[offset:offset + width])
                if token is not None:
                    out.append(token)
                    offset += width
                    break
        return out

    def decode(self, ids):
        return b"".join(self.pieces[t] for t in ids if 0 <= t < len(self.pieces)).decode("utf8", errors="replace")


def rotate(x, angles):
    a, b = x[..., ::2], x[..., 1::2]
    c, s = angles
    return torch.stack((a * c - b * s, a * s + b * c), dim=-1).flatten(-2)


class Block(nn.Module):
    def __init__(self, dim, hidden, dropout=0.0):
        super().__init__()
        self.att_norm = nn.RMSNorm(dim, eps=1e-5)
        self.qkv = nn.Linear(dim, dim * 3, bias=False)
        self.proj = nn.Linear(dim, dim, bias=False)
        self.ff_norm = nn.RMSNorm(dim, eps=1e-5)
        self.gate = nn.Linear(dim, hidden, bias=False)
        self.up = nn.Linear(dim, hidden, bias=False)
        self.down = nn.Linear(hidden, dim, bias=False)
        self.drop = nn.Dropout(dropout)

    def forward(self, x, angles):
        b, t, d = x.shape
        q, k, v = self.qkv(self.att_norm(x)).reshape(b, t, 3, d // 64, 64).permute(2, 0, 3, 1, 4)
        y = F.scaled_dot_product_attention(rotate(q, angles), rotate(k, angles), v, is_causal=True)
        x = x + self.drop(self.proj(y.transpose(1, 2).reshape(b, t, d)))
        f = self.ff_norm(x)
        return x + self.drop(self.down(F.silu(self.gate(f)) * self.up(f)))


class Model(nn.Module):
    def __init__(self, dim, layers, hidden, vocab, context=CONTEXT, dropout=0.0):
        super().__init__()
        self.context = context
        self.emb = nn.Embedding(vocab, dim)
        self.blocks = nn.ModuleList(Block(dim, hidden, dropout=dropout) for _ in range(layers))
        self.norm = nn.RMSNorm(dim, eps=1e-5)
        angles = torch.arange(context)[:, None] / (10000 ** (torch.arange(0, 64, 2) / 64))[None, :]
        self.register_buffer("cos", angles.cos(), persistent=False)
        self.register_buffer("sin", angles.sin(), persistent=False)
        for mod in self.modules():
            if isinstance(mod, (nn.Embedding, nn.Linear)):
                nn.init.normal_(mod.weight, std=0.02)

    def forward(self, ids):
        x = self.emb(ids)
        angles = self.cos[:x.size(1)], self.sin[:x.size(1)]
        for layer in self.blocks:
            x = layer(x, angles)
        return F.linear(self.norm(x), self.emb.weight)


def pack_artifact(model, tokenizer, config, bits, path, context=CONTEXT, magic=b"GENESIS2"):
    out = bytearray(magic + struct.pack("<6I", bits, *config, context, len(tokenizer.pieces)))
    for piece in tokenizer.pieces:
        out += bytes([len(piece)]) + piece
    limit = 127 if bits == 8 else 7
    for _, value in model.named_parameters():
        data = value.detach().contiguous().float()
        if data.ndim == 1:
            out += data.numpy().astype("<f4").tobytes()
            continue
        scale = data.abs().amax(dim=1).clamp(min=1e-10) / limit
        q = (data / scale.unsqueeze(1)).round().clamp(-limit, limit).to(torch.int8)
        out += scale.numpy().astype("<f4").tobytes()
        if bits == 4:
            q = (q[:, 0::2] & 15) | ((q[:, 1::2] & 15) << 4)
        out += q.numpy().tobytes()
    checksum = 0xcbf29ce484222325
    for byte in out:
        checksum = ((checksum ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    path.write_bytes(out + struct.pack("<Q", checksum))


def cosine_lr(step, total_steps, max_lr, min_lr, warmup_steps):
    if step < warmup_steps:
        return max_lr * (step + 1) / max(1, warmup_steps)
    progress = (step - warmup_steps) / max(1, total_steps - warmup_steps)
    return min_lr + 0.5 * (max_lr - min_lr) * (1.0 + math.cos(math.pi * min(1.0, progress)))


def bucket_key(row, group_composition=False):
    fam = row.get("family", "")
    if group_composition and fam.startswith("v57-composition-"):
        lang = row.get("lang", "id")
        prompt = row.get("prompt", "")
        trading = any(
            k in prompt
            for k in (
                "PLAN=RISK", "PLAN=ASK_CAP", "PLAN=DRAWDOWN",
                "PLAN=SUMMARY", "PLAN=SESSION", "PLAN=PAIR", "PLAN=EMPTY_TRADE",
            )
        )
        return f"v57-composition-{lang}-{'trading' if trading else 'jokiin'}"
    parts = fam.split("-")
    if len(parts) >= 3 and parts[0] == "v56":
        return "-".join(parts[:3])
    if len(parts) >= 2 and parts[0] == "v56":
        return "-".join(parts[:2])
    return fam or row.get("source", "other")


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument("data_dir", type=Path)
    cli.add_argument("out_dir", type=Path)
    cli.add_argument("model", choices=CONFIGS)
    cli.add_argument("--name", default="5m-v56")
    cli.add_argument("--pre", type=int, default=800)
    cli.add_argument("--sft", type=int, default=1600)
    cli.add_argument("--pre-batch", type=int, default=16)
    cli.add_argument("--sft-batch", type=int, default=12)
    cli.add_argument("--threads", type=int, default=8)
    cli.add_argument("--seed", type=int, default=5609)
    cli.add_argument("--context", type=int, default=CONTEXT)
    cli.add_argument("--without-teacher", action="store_true")
    cli.add_argument("--group-composition", action="store_true")
    cli.add_argument("--resume-base", type=Path)
    cli.add_argument("--tokenizer", type=Path)
    cli.add_argument("--composition", action="store_true")
    cli.add_argument("--sft-lr", type=float, default=6e-4)
    cli.add_argument("--pre-lr", type=float, default=1.5e-3)
    cli.add_argument("--eval-every", type=int, default=400)
    cli.add_argument("--dropout", type=float, default=0.0)
    cli.add_argument("--sft-wd", type=float, default=0.02)
    cli.add_argument("--label-smoothing", type=float, default=0.0)
    cli.add_argument("--u-drop", type=float, default=0.0)
    cli.add_argument("--replay-every", type=int, default=10)
    args = cli.parse_args()
    ctx_len = args.context
    if args.resume_base and not args.resume_base.is_file():
        cli.error("--resume-base does not exist")
    if args.tokenizer and not args.tokenizer.is_file():
        cli.error("--tokenizer does not exist")
    if args.resume_base and not (args.tokenizer or (args.out_dir / "tokenizer.json").is_file()):
        cli.error("resuming requires the checkpoint tokenizer")

    args.out_dir.mkdir(parents=True, exist_ok=True)
    torch.manual_seed(args.seed)
    torch.set_num_threads(args.threads)
    torch.set_num_interop_threads(1)
    rand = random.Random(args.seed)

    load = lambda fn: [json.loads(l) for l in (args.data_dir / fn).read_text(encoding="utf8").splitlines()]
    train_rows = load("train.jsonl")
    val_rows = load("validation.jsonl")
    test_rows = load("text-holdout.jsonl")

    tok_path = args.out_dir / "tokenizer.json"
    if args.tokenizer and args.tokenizer.exists():
        tokenizer = Tokenizer([bytes.fromhex(p) for p in json.loads(args.tokenizer.read_text(encoding="utf8"))])
    elif tok_path.exists() and args.resume_base:
        tokenizer = Tokenizer([bytes.fromhex(p) for p in json.loads(tok_path.read_text(encoding="utf8"))])
    else:
        tokenizer = Tokenizer.train(train_rows, VOCAB)
    tok_path.write_text(json.dumps([p.hex() for p in tokenizer.pieces]), encoding="utf8")

    # Measure tokenizer byte-fallback rate on validation dialogues
    val_d_raw = [r for r in val_rows if r["prompt"]]
    total_toks = sum(len(tokenizer.encode(r["prompt"] + r["target"])) for r in val_d_raw)
    byte_toks = sum(sum(1 for t in tokenizer.encode(r["prompt"] + r["target"]) if 3 <= t <= 258) for r in val_d_raw)

    config = CONFIGS[args.model]
    model = Model(*config, len(tokenizer.pieces), ctx_len, dropout=args.dropout)
    if args.resume_base and args.resume_base.exists():
        model.load_state_dict(torch.load(args.resume_base, weights_only=True))

    def prepare(rows):
        out = []
        skipped = 0
        for row in rows:
            prompt_ids = tokenizer.encode(row["prompt"])
            answer_ids = tokenizer.encode(row["target"])
            tokens = [BOS] + prompt_ids + answer_ids + [EOS]
            if len(tokens) <= ctx_len:
                out.append((tokens, len(prompt_ids), len(row["target"].encode("utf8")), row))
            else:
                skipped += 1
        return out, skipped

    pre_data, pre_skip = prepare([r for r in train_rows if not r["prompt"]])
    sft_raw = [
        r for r in train_rows
        if r["prompt"] and (not args.without_teacher or r.get("source") not in {"local-smollm2", "historical-qwen"})
    ]
    sft_data, sft_skip = prepare(sft_raw)
    val_text, _ = prepare([r for r in val_rows if not r["prompt"]])
    val_dialogue, val_d_skip = prepare(val_d_raw)
    test_text, _ = prepare(test_rows)

    # Build temperature-balanced bucket sampling weights for SFT (w_row = 1 / count(bucket)^0.55)
    bucket_counts = Counter(bucket_key(item[3], args.group_composition) for item in sft_data)
    sft_weights = [1.0 / (bucket_counts[bucket_key(item[3], args.group_composition)] ** 0.55) for item in sft_data]
    source_weight_pct = {}
    tot_w = sum(sft_weights) or 1.0
    for item, w in zip(sft_data, sft_weights):
        src = item[3].get("source", "other")
        source_weight_pct[src] = source_weight_pct.get(src, 0.0) + (100.0 * w / tot_w)
    source_weight_pct = {k: round(v, 2) for k, v in sorted(source_weight_pct.items())}

    def maybe_drop_u(item):
        if args.u_drop <= 0.0 or rand.random() >= 0.5:
            return item
        row = item[3]
        prompt = row.get("prompt", "")
        if "\nU:" not in prompt or ("PLAN=" not in prompt and "\nE:RISK " not in prompt and "\nE:ASK_CAP " not in prompt):
            return item
        head, u_tail = prompt.split("\nU:", 1)
        u_text, end = (u_tail[:-3], "\nA:") if u_tail.endswith("\nA:") else (u_tail, "")
        words = u_text.split()
        if len(words) <= 3:
            return item
        kept = [w for w in words if rand.random() >= args.u_drop]
        if len(kept) < 2:
            kept = words[:2]
        p_ids = tokenizer.encode(f"{head}\nU:{' '.join(kept)}{end}")
        a_ids = tokenizer.encode(row["target"])
        tokens = [BOS] + p_ids + a_ids + [EOS]
        return (tokens, len(p_ids), item[2], row) if len(tokens) <= ctx_len else item

    def make_batch(items, masked, train_u_drop=False):
        if train_u_drop and args.u_drop > 0.0:
            items = [maybe_drop_u(it) for it in items]
        width = max(len(seq) for seq, _, _, _ in items) - 1
        inputs, labels = [], []
        for seq, p_len, _, _ in items:
            pad_n = width + 1 - len(seq)
            inputs.append(seq[:-1] + [PAD] * pad_n)
            prefix = p_len if masked else 0
            labels.append([-100] * prefix + seq[1 + prefix:] + [-100] * pad_n)
        return torch.tensor(inputs), torch.tensor(labels)

    @torch.inference_mode()
    def evaluate_split(items, masked):
        model.eval()
        loss_sum, tok_cnt, byte_cnt, tf_correct = 0.0, 0, 0, 0
        for i in range(0, len(items), 12):
            chunk = items[i:i + 12]
            x, y = make_batch(chunk, masked)
            logits = model(x)
            loss_sum += F.cross_entropy(logits.flatten(0, 1), y.flatten(), reduction="sum").item()
            valid = y.ne(-100)
            tok_cnt += int(valid.sum().item())
            tf_correct += int((logits.argmax(dim=-1)[valid] == y[valid]).sum().item())
            byte_cnt += sum(b for _, _, b, _ in chunk)
        avg_loss = loss_sum / max(1, tok_cnt)
        return {
            "rows": len(items),
            "tokenLoss": round(avg_loss, 4),
            "perplexity": round(math.exp(min(20.0, avg_loss)), 2),
            "bitsPerByte": round(loss_sum / max(1e-9, byte_cnt * math.log(2)), 4),
            "tfTokenAcc": round(tf_correct / max(1, tok_cnt), 4),
        }

    def evaluate_all():
        res = {
            "text": evaluate_split(val_text, False),
            "dialogue_all": evaluate_split(val_dialogue, True),
        }
        for grp in ("v55_general_14", "v56_sol_typed_12", "v56_neon_sealed_24", "v57_unseen_pairs"):
            sub = [x for x in val_dialogue if x[3].get("val_group") == grp]
            if sub:
                res[grp] = evaluate_split(sub, True)
        return res

    log_path = args.out_dir / f"{args.name}-loss.jsonl"
    log_entries = []

    def log(entry):
        log_entries.append(entry)
        with log_path.open("a", encoding="utf8") as f:
            f.write(json.dumps(entry, ensure_ascii=False) + "\n")
        print(json.dumps(entry, ensure_ascii=False), flush=True)

    meta = {
        "name": args.name,
        "parameters": sum(p.numel() for p in model.parameters()),
        "config": config,
        "context": ctx_len,
        "vocab": len(tokenizer.pieces),
        "valByteFallbackRate": round(byte_toks / max(1, total_toks), 4),
        "preRows": len(pre_data),
        "preSkipped": pre_skip,
        "sftRows": len(sft_data),
        "sftSkipped": sft_skip,
        "valDialogueRows": len(val_dialogue),
        "valDialogueSkipped": val_d_skip,
        "steps": [args.pre, args.sft],
        "seed": args.seed,
        "preLr": args.pre_lr,
        "sftLr": args.sft_lr,
        "dropout": args.dropout,
        "sftWeightDecay": args.sft_wd,
        "labelSmoothing": args.label_smoothing,
        "uDrop": args.u_drop,
        "replayEvery": args.replay_every,
        "resumeBase": str(args.resume_base) if args.resume_base else None,
        "withoutTeacher": args.without_teacher,
        "groupComposition": args.group_composition,
        "sftSourceWeightPct": source_weight_pct,
    }
    log({"event": "init", **meta})

    # Stage 1: LM Pretraining
    pre_tokens = sft_tokens = replay_tokens = 0
    lm_metrics = None
    if args.pre > 0:
        opt = torch.optim.AdamW(model.parameters(), lr=args.pre_lr, betas=(0.9, 0.95), weight_decay=0.05)
        t0 = time.perf_counter()
        running = 0.0
        for step in range(args.pre):
            model.train()
            lr = cosine_lr(step, args.pre, args.pre_lr, args.pre_lr * 0.1, warmup_steps=min(60, args.pre // 10))
            for pg in opt.param_groups:
                pg["lr"] = lr
            x, y = make_batch(rand.choices(pre_data, k=args.pre_batch), False)
            pre_tokens += int(y.ne(-100).sum())
            opt.zero_grad(set_to_none=True)
            loss = F.cross_entropy(model(x).flatten(0, 1), y.flatten())
            if not torch.isfinite(loss):
                raise RuntimeError(f"Non-finite LM loss at step {step}")
            loss.backward()
            nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            opt.step()
            running += float(loss.detach())
            if step == 0 or (step + 1) % 100 == 0 or step + 1 == args.pre:
                avg_r = running / (1 if step == 0 else (100 if (step + 1) % 100 == 0 else (step + 1) % 100))
                running = 0.0
                log({"stage": "lm", "step": step + 1, "lr": round(lr, 6), "loss": round(avg_r, 4), "sec": round(time.perf_counter() - t0, 1)})
        lm_metrics = evaluate_all()
        log({"stage": "lm_eval", **lm_metrics})
        torch.save(model.state_dict(), args.out_dir / f"{args.name}-base.pt")

    # Stage 2: Balanced Evidence-Conditioned SFT + Interleaved LM Replay
    best_val_loss = float("inf")
    sft_metrics = None
    if args.sft > 0:
        opt = torch.optim.AdamW(model.parameters(), lr=args.sft_lr, betas=(0.9, 0.95), weight_decay=args.sft_wd)
        t0 = time.perf_counter()
        running = 0.0
        run_cnt = 0
        for step in range(args.sft):
            model.train()
            lr = cosine_lr(step, args.sft, args.sft_lr, min(args.sft_lr, 4e-5), warmup_steps=min(80, args.sft // 10))
            for pg in opt.param_groups:
                pg["lr"] = lr
            is_replay = (step > 0 and args.replay_every > 0 and step % args.replay_every == 0)
            if is_replay:
                x, y = make_batch(rand.choices(pre_data, k=args.sft_batch), False)
                replay_tokens += int(y.ne(-100).sum())
            else:
                x, y = make_batch(rand.choices(sft_data, weights=sft_weights, k=args.sft_batch), True, train_u_drop=True)
                sft_tokens += int(y.ne(-100).sum())
            opt.zero_grad(set_to_none=True)
            ls = 0.0 if is_replay else args.label_smoothing
            loss = F.cross_entropy(model(x).flatten(0, 1), y.flatten(), label_smoothing=ls)
            if not torch.isfinite(loss):
                raise RuntimeError(f"Non-finite SFT loss at step {step}")
            loss.backward()
            nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            opt.step()
            if not is_replay:
                running += float(loss.detach())
                run_cnt += 1
            if step == 0 or (step + 1) % 100 == 0 or step + 1 == args.sft:
                log({"stage": "sft", "step": step + 1, "lr": round(lr, 6), "loss": round(running / max(1, run_cnt), 4), "sec": round(time.perf_counter() - t0, 1)})
                running, run_cnt = 0.0, 0
            if (step + 1) % args.eval_every == 0 or step + 1 == args.sft:
                ev = evaluate_all()
                log({"stage": "sft_eval", "step": step + 1, **ev})
                torch.save(model.state_dict(), args.out_dir / f"{args.name}-step{step+1}.pt")
                if ev["dialogue_all"]["tokenLoss"] < best_val_loss:
                    best_val_loss = ev["dialogue_all"]["tokenLoss"]
                    torch.save(model.state_dict(), args.out_dir / f"{args.name}-best.pt")
                sft_metrics = ev

    # Load best SFT checkpoint for final packing & UD official test evaluation
    best_path = args.out_dir / f"{args.name}-best.pt"
    if best_path.exists():
        model.load_state_dict(torch.load(best_path, weights_only=True))
    final_eval = evaluate_all()
    ud_test_eval = evaluate_split(test_text, False)
    torch.save(model.state_dict(), args.out_dir / f"{args.name}-final.pt")

    for bits in (8, 4):
        magic = b"GENESIS3" if args.composition else b"GENESIS2"
        pack_artifact(model, tokenizer, config, bits, args.out_dir / f"{args.name}-q{bits}.gen", ctx_len, magic)

    summary = {
        **meta,
        "optimizationTokens": {"pretrain": pre_tokens, "instruction": sft_tokens, "replay": replay_tokens},
        "lmEval": lm_metrics,
        "finalSftEval": final_eval,
        "udOfficialTestEval": ud_test_eval,
        "q8Bytes": (args.out_dir / f"{args.name}-q8.gen").stat().st_size,
        "q4Bytes": (args.out_dir / f"{args.name}-q4.gen").stat().st_size,
    }
    (args.out_dir / f"{args.name}-metrics.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf8")
    log({"event": "done", "finalSftEval": final_eval, "udOfficialTestEval": ud_test_eval, "q4Bytes": summary["q4Bytes"], "q8Bytes": summary["q8Bytes"]})


if __name__ == "__main__":
    main()
