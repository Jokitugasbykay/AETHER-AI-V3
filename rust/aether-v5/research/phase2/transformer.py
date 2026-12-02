import argparse
import hashlib
import json
import re
import time
from pathlib import Path

import torch
from torch import nn


LENGTH = 32
BUCKETS = 14_336
WIDTH = 128


def encode(text):
    words = re.findall(r"[\w]+(?:[.,][0-9]+)*|[%$]", text.lower())[:LENGTH]
    ids = [1 + int.from_bytes(hashlib.blake2b(w.encode(), digest_size=4).digest(), "little") % (BUCKETS - 1) for w in words]
    if not ids:
        ids = [1]
    return ids + [0] * (LENGTH - len(ids))


class CompactTransformer(nn.Module):
    def __init__(self, intents, acts, recurrent=False):
        super().__init__()
        self.tokens = nn.Embedding(BUCKETS, WIDTH, padding_idx=0)
        self.positions = nn.Embedding(LENGTH, WIDTH)
        self.recurrent = nn.GRU(WIDTH, WIDTH // 2, batch_first=True, bidirectional=True) if recurrent else None
        self.blocks = nn.ModuleList([
            nn.TransformerEncoderLayer(WIDTH, 4, 2 * WIDTH, dropout=0.1,
                                       batch_first=True, norm_first=True, activation="gelu")
            for _ in range(1 if recurrent else 2)
        ])
        self.norm = nn.LayerNorm(WIDTH)
        self.intent = nn.Linear(WIDTH, intents)
        self.act = nn.Linear(WIDTH, acts)

    def forward(self, ids):
        padding = ids.eq(0)
        x = self.tokens(ids) + self.positions(torch.arange(ids.shape[1]))
        if self.recurrent is not None:
            lengths = (~padding).sum(1)
            packed = nn.utils.rnn.pack_padded_sequence(x, lengths, batch_first=True, enforce_sorted=False)
            x, _ = nn.utils.rnn.pad_packed_sequence(self.recurrent(packed)[0], batch_first=True, total_length=ids.shape[1])
        for block in self.blocks:
            x = block(x, src_key_padding_mask=padding)
        pooled = self.norm(x.masked_fill(padding.unsqueeze(-1), 0).sum(1) / (~padding).sum(1, keepdim=True))
        return self.intent(pooled), self.act(pooled)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("data", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--epochs", type=int, default=8)
    parser.add_argument("--recurrent", action="store_true")
    args = parser.parse_args()
    torch.manual_seed(5402)
    torch.set_num_threads(4)
    args.out.mkdir(exist_ok=True, parents=True)

    def read(split):
        return [json.loads(line) for line in (args.data / f"{split}.jsonl").read_text(encoding="utf-8").splitlines()]

    seen = set()
    train = []
    for row in read("train"):
        if row["source"] in {"qwen_teacher", "qwen_selective"}:
            continue
        if row["familyId"] not in seen or row["source"] == "phase2_authored":
            train.append(row)
        seen.add(row["familyId"])
    intents = sorted({row["intent"] for row in train})
    acts = sorted({row["dialogue_act"] for row in train})

    def tensors(rows):
        return (torch.tensor([encode(row["text"]) for row in rows]),
                torch.tensor([intents.index(row["intent"]) if row["intent"] in intents else -100 for row in rows]),
                torch.tensor([acts.index(row["dialogue_act"]) if row["dialogue_act"] in acts else -100 for row in rows]))

    model = CompactTransformer(len(intents), len(acts), args.recurrent)
    opt = torch.optim.AdamW(model.parameters(), lr=0.002)
    loss_fn = nn.CrossEntropyLoss()
    x, y, a = tensors(train)
    val = tensors(read("validation"))

    @torch.inference_mode()
    def score(tensors, temperature):
        x, y, a = tensors
        model.eval()
        batches = [model(batch) for batch in x.split(64)]
        logits = torch.cat([p for p, _ in batches])
        act = torch.cat([q for _, q in batches])
        conf, pred = (logits / temperature).softmax(1).max(1)
        correct = pred.eq(y)
        ece = 0.0
        for i in range(10):
            mask = (conf > i / 10) & (conf <= (i + 1) / 10)
            if mask.any():
                ece += (mask.float().mean() * (conf[mask].mean() - correct[mask].float().mean()).abs()).item()
        return {"rows": len(y), "intentAccuracy": correct.float().mean().item(),
                "dialogueAccuracy": act.argmax(1).eq(a).float().mean().item(), "ece": ece,
                "nllKnownLabels": loss_fn(logits / temperature, y).item(), "unknownIntentLabels": int((y < 0).sum())}

    history = []
    best_loss = float("inf")
    name = "recurrent-attention" if args.recurrent else "transformer"
    path = args.out / f"{name}.pt"
    for epoch in range(args.epochs):
        started = time.perf_counter()
        total_loss = 0.0
        model.train()
        for idx in torch.randperm(len(y)).split(64):
            opt.zero_grad(set_to_none=True)
            pi, pa = model(x[idx])
            loss = loss_fn(pi, y[idx]) + 0.4 * loss_fn(pa, a[idx])
            loss.backward()
            torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            opt.step()
            total_loss += loss.item() * len(idx)
        metrics = score(val, 1.0)
        metrics.update(epoch=epoch + 1, trainLoss=total_loss / len(y), seconds=time.perf_counter() - started)
        history.append(metrics)
        print(json.dumps(metrics), flush=True)
        if metrics["nllKnownLabels"] < best_loss:
            best_loss = metrics["nllKnownLabels"]
            torch.save(model.state_dict(), path)

    model.load_state_dict(torch.load(path, weights_only=True))
    temperature = min((0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5), key=lambda t: score(val, t)["nllKnownLabels"])
    development_rows = read("development")
    development = tensors(development_rows)
    summary = {"pytorch": torch.__version__, "seed": 5402, "trainRows": len(y),
               "parameters": sum(p.numel() for p in model.parameters()), "floatWeightBytes": path.stat().st_size,
               "intents": intents, "acts": acts, "temperature": temperature, "history": history,
               "development": score(development, temperature)}
    timings = []
    with torch.inference_mode():
        for ids in development[0][:150]:
            start = time.perf_counter_ns()
            model(ids.unsqueeze(0))
            timings.append((time.perf_counter_ns() - start) / 1e6)
    summary["cpuP95MsTorch"] = sorted(timings)[int(0.95 * len(timings)) - 1]
    summary["implicit"] = score(tensors([row for row in development_rows if row.get("skill") == "implicit"]), temperature)
    (args.out / f"{name}-results.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print(json.dumps(summary), flush=True)


if __name__ == "__main__":
    main()
