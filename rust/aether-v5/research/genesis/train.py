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
CONTEXT = 128
VOCAB = 1536
CONFIGS = {"5m": (320, 4, 832), "10m": (384, 5, 1024), "20m": (512, 6, 1344)}


class Tokenizer:
    def __init__(self, pieces):
        self.pieces = pieces
        self.ids = {piece: i for i, piece in enumerate(pieces) if piece}
        self.max_piece = max(map(len, pieces))

    @classmethod
    def train(cls, records):
        counts = Counter()
        for row in records:
            for word in re.findall(r"[ ]?[^\W\d_]+", row["prompt"] + row["target"]):
                raw = word.encode()
                for n in range(2, min(len(raw), 10) + 1):
                    counts.update(raw[i:i+n] for i in range(len(raw) - n + 1))
        ranked = sorted(counts, key=lambda w: (-counts[w] * (len(w) - 1), w))
        return cls([b""] * 3 + [bytes([i]) for i in range(256)] + ranked[:VOCAB-259])

    def encode(self, text):
        remaining = text.encode()
        out = []
        offset = 0
        while offset < len(remaining):
            for width in range(min(self.max_piece, len(remaining) - offset), 0, -1):
                token = self.ids.get(remaining[offset:offset+width])
                if token is not None:
                    out.append(token)
                    offset += width
                    break
        return out


def rotate(x, angles):
    a, b = x[..., ::2], x[..., 1::2]
    c, s = angles
    return torch.stack((a*c - b*s, a*s + b*c), dim=-1).flatten(-2)


class Block(nn.Module):
    def __init__(self, dim, hidden):
        super().__init__()
        self.att_norm = nn.RMSNorm(dim, eps=1e-5)
        self.qkv = nn.Linear(dim, dim * 3, bias=False)
        self.proj = nn.Linear(dim, dim, bias=False)
        self.ff_norm = nn.RMSNorm(dim, eps=1e-5)
        self.gate = nn.Linear(dim, hidden, bias=False)
        self.up = nn.Linear(dim, hidden, bias=False)
        self.down = nn.Linear(hidden, dim, bias=False)

    def forward(self, x, angles):
        b, t, d = x.shape
        q, k, v = self.qkv(self.att_norm(x)).reshape(b, t, 3, d//64, 64).permute(2, 0, 3, 1, 4)
        y = F.scaled_dot_product_attention(rotate(q, angles), rotate(k, angles), v, is_causal=True)
        x = x + self.proj(y.transpose(1, 2).reshape(b, t, d))
        f = self.ff_norm(x)
        return x + self.down(F.silu(self.gate(f)) * self.up(f))


class Model(nn.Module):
    def __init__(self, dim, layers, hidden, vocab):
        super().__init__()
        self.emb = nn.Embedding(vocab, dim)
        self.blocks = nn.ModuleList(Block(dim, hidden) for _ in range(layers))
        self.norm = nn.RMSNorm(dim, eps=1e-5)
        angles = torch.arange(CONTEXT)[:, None] / (10000 ** (torch.arange(0, 64, 2) / 64))[None, :]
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


def artifact(model, tokenizer, config, bits, path, alignment=False):
    magic = b"GENESIS2" if alignment else b"GENESIS1"
    out = bytearray(magic + struct.pack("<6I", bits, *config, CONTEXT, len(tokenizer.pieces)))
    for piece in tokenizer.pieces:
        out += bytes([len(piece)]) + piece
    limit = 127 if bits == 8 else 7
    signed = torch.int8
    for _, value in model.named_parameters():
        data = value.detach().contiguous().float()
        if data.ndim == 1:
            out += data.numpy().astype("<f4").tobytes()
            continue
        scale = data.abs().amax(dim=1).clamp(min=1e-10) / limit
        q = (data / scale.unsqueeze(1)).round().clamp(-limit, limit).to(signed)
        out += scale.numpy().astype("<f4").tobytes()
        if bits == 4:
            q = (q[:, 0::2] & 15) | ((q[:, 1::2] & 15) << 4)
        out += q.numpy().tobytes()
    checksum = 0xcbf29ce484222325
    for byte in out:
        checksum = ((checksum ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    path.write_bytes(out + struct.pack("<Q", checksum))


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument("work", type=Path)
    cli.add_argument("model", choices=CONFIGS)
    cli.add_argument("--pre", type=int, default=230)
    cli.add_argument("--sft", type=int, default=100)
    cli.add_argument("--threads", type=int, default=4)
    cli.add_argument("--without-teacher", action="store_true")
    cli.add_argument("--pack-existing", action="store_true")
    cli.add_argument("--resume-from", type=Path)
    cli.add_argument("--evaluate", nargs=2, type=Path, metavar=("WEIGHTS", "TEXT_JSONL"))
    cli.add_argument("--alignment", action="store_true")
    args = cli.parse_args()
    torch.manual_seed(5501)
    torch.set_num_threads(args.threads)
    torch.set_num_interop_threads(1)
    rand = random.Random(5501)
    load = lambda name: [json.loads(line) for line in (args.work / f"{name}.jsonl").read_text(encoding="utf8").splitlines()]
    train, validation = load("train"), load("validation")
    name = args.model + ("-alignment" if args.alignment else "-replay" if args.resume_from else "-no-teacher" if args.without_teacher else "")
    tokenizer = (Tokenizer([bytes.fromhex(piece) for piece in json.loads((args.work / "tokenizer.json").read_text())])
                 if args.resume_from else Tokenizer.train(train))
    config = CONFIGS[args.model]
    model = Model(*config, len(tokenizer.pieces))
    if args.resume_from:
        model.load_state_dict(torch.load(args.resume_from, weights_only=True))
    stats = {"parameters": sum(p.numel() for p in model.parameters()), "config": config, "steps": [args.pre, args.sft]}
    (args.work / "tokenizer.json").write_text(json.dumps([piece.hex() for piece in tokenizer.pieces]), encoding="utf8")
    packed_path = args.work / f"{name}.pt"
    if args.pack_existing:
        model.load_state_dict(torch.load(packed_path, weights_only=True))
        for bits in (8, 4):
            artifact(model, tokenizer, config, bits, args.work / f"{name}-q{bits}.gen", args.alignment)
        return

    def prepare(rows):
        for row in rows:
            prompt, answer = tokenizer.encode(row["prompt"]), tokenizer.encode(row["target"])
            tokens = [BOS] + prompt + answer + [EOS]
            if len(tokens) <= CONTEXT:
                yield tokens, len(prompt), len(row["target"].encode())

    def batch(rows, masked):
        width = max(len(seq) for seq, _, _ in rows) - 1
        inputs = [[*seq[:-1], *([PAD] * (width+1-len(seq)))] for seq, _, _ in rows]
        labels = []
        for seq, prompt, _ in rows:
            prefix = prompt if masked else 0
            labels.append([-100] * prefix + seq[1+prefix:] + [-100] * (width+1-len(seq)))
        return torch.tensor(inputs), torch.tensor(labels)

    @torch.inference_mode()
    def evaluate(rows, masked):
        model.eval()
        loss, count, num_bytes = 0.0, 0, 0
        for i in range(0, len(rows), 8):
            selected = rows[i:i+8]
            x, y = batch(selected, masked)
            loss += F.cross_entropy(model(x).flatten(0, 1), y.flatten(), reduction="sum").item()
            count += y.ne(-100).sum().item()
            num_bytes += sum(n for _, _, n in selected)
        return {"rows": len(rows), "tokenLoss": loss/count, "perplexity": math.exp(loss/count),
                "bitsPerByte": loss/(num_bytes*math.log(2))}

    pre = list(prepare(row for row in train if not row["prompt"]))
    instruction = [row for row in train if row["prompt"] and (not args.without_teacher or "qwen" not in row["source"])]
    tuned = list(prepare(instruction))
    val_text = list(prepare(row for row in validation if not row["prompt"]))
    val_dialogue = list(prepare(row for row in validation if row["prompt"]))
    if args.evaluate:
        weights, data = args.evaluate
        model.load_state_dict(torch.load(weights, weights_only=True))
        heldout = list(prepare(json.loads(line) for line in data.read_text(encoding="utf8").splitlines()))
        print(json.dumps(evaluate(heldout, False)), flush=True)
        return
    print(json.dumps({**stats, "preRows": len(pre), "sftRows": len(tuned), "vocab": len(tokenizer.pieces)}), flush=True)
    for stage, rows, steps, lr, masked in (("lm", pre, args.pre, 0.001, False), ("sft", tuned, args.sft, 0.00035, True)):
        if steps == 0:
            continue
        started = time.perf_counter()
        optimizer = torch.optim.AdamW(model.parameters(), lr=lr, fused=True)
        model.train()
        for step in range(steps):
            replay = args.resume_from and masked and step % 4 == 0
            x, y = batch(rand.choices(pre if replay else rows, k=8), masked and not replay)
            optimizer.zero_grad(set_to_none=True)
            loss = F.cross_entropy(model(x).flatten(0, 1), y.flatten())
            if not torch.isfinite(loss):
                raise ValueError(f"non-finite loss at {stage} step {step}")
            loss.backward()
            nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            optimizer.step()
            if step == 0 or (step+1) % 25 == 0:
                print(json.dumps(dict(stage=stage, step=step+1, loss=float(loss.detach()),
                                      seconds=time.perf_counter()-started)), flush=True)
        stats[stage] = {"text": evaluate(val_text, False), "dialogue": evaluate(val_dialogue, True)}
        print(json.dumps(stats[stage]), flush=True)
    torch.save(model.state_dict(), packed_path)
    (args.work / f"{name}-metrics.json").write_text(json.dumps(stats, indent=2), encoding="utf8")
    for bits in (8, 4):
        artifact(model, tokenizer, config, bits, args.work / f"{name}-q{bits}.gen", args.alignment)


if __name__ == "__main__":
    main()
