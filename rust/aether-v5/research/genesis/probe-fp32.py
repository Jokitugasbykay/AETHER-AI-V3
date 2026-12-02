"""Matched FP32 generation for quantization and decoding ablations."""
import json
import math
from pathlib import Path
import sys
import time

import torch
from torch.nn import functional as F

from train import BOS, CONTEXT, EOS, CONFIGS, Model, Tokenizer


def main():
    checkpoint, tokenizer, dataset, out = map(Path, sys.argv[1:5])
    modes = sys.argv[5:] or ["greedy", "block"]
    torch.set_num_threads(4)
    torch.set_num_interop_threads(1)
    tokenizer = Tokenizer([bytes.fromhex(piece) for piece in json.loads(tokenizer.read_bytes())])
    model = Model(*CONFIGS["5m"], len(tokenizer.pieces))
    model.load_state_dict(torch.load(checkpoint, weights_only=True))
    model.eval()
    rows = [json.loads(line) for line in dataset.read_text(encoding="utf8").splitlines()]
    results = {mode: [] for mode in modes}
    with torch.inference_mode():
        for row in rows:
            if not row["prompt"]:
                continue
            prompt = tokenizer.encode(row["prompt"])
            answer = tokenizer.encode(row["target"]) + [EOS]
            values = [BOS] + prompt + answer[:-1]
            if len(values) > CONTEXT:
                continue
            logits = model(torch.tensor([values]))[0, len(prompt):]
            loss = F.cross_entropy(logits, torch.tensor(answer), reduction="sum").item()
            for mode in modes:
                generated = []
                started = time.perf_counter()
                first = None
                prefix = [BOS] + prompt[-(CONTEXT - 41):]
                for step in range(40):
                    probs = model(torch.tensor([[*prefix, *generated]]))[0, -1].clone()
                    probs[:EOS] = float("-inf")
                    if mode == "block" and len(generated) >= 2:
                        for i in range(len(generated) - 2):
                            if generated[i:i+2] == generated[-2:]:
                                probs[generated[i+2]] = float("-inf")
                    token = int(probs.argmax())
                    if token == EOS:
                        break
                    generated.append(token)
                    if first is None:
                        first = (time.perf_counter() - started) * 1000
                text = b"".join(tokenizer.pieces[token] for token in generated).decode("utf8", errors="replace")
                results[mode].append({**row, "raw": text, "tokens": len(generated), "ttftMs": first,
                                      "seconds": time.perf_counter() - started, "loss": loss, "scoredTokens": len(answer)})
    sections = {
        mode: {"cases": entries, "perplexity": math.exp(sum(x["loss"] for x in entries) / sum(x["scoredTokens"] for x in entries))}
        for mode, entries in results.items()
    }
    out.write_text(json.dumps(sections, ensure_ascii=False, indent=2), encoding="utf8")


if __name__ == "__main__":
    main()
