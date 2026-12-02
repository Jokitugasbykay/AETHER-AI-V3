"""Prepare shared V5.8 data and transfer V5.5 weights by vocabulary piece identity."""
import hashlib
import json
import shutil
import sys
from pathlib import Path

import torch
from v56_train import CONFIGS, Model, Tokenizer

base, historical, tokenizer_path, out = map(Path, sys.argv[1:])
out.mkdir(parents=True, exist_ok=True)
old = json.loads((historical / "tokenizer.json").read_text(encoding="utf8"))
new = json.loads(tokenizer_path.read_text(encoding="utf8"))
old_ids = {piece: i for i, piece in enumerate(old)}
old_tokenizer = Tokenizer(list(map(bytes.fromhex, old)))
torch.set_num_threads(2)
torch.manual_seed(5801)
report = {"seed": 5801, "tokenizerSha256": hashlib.sha256(tokenizer_path.read_bytes()).hexdigest(),
          "oldPieces": len(old), "newPieces": len(new), "identityMatches": len(set(new) & set(old)),
          "models": {}, "source": "V5.7 corpus with inherited provenance and family split"}
for size, config in CONFIGS.items():
    state = torch.load(historical / f"{size}.pt", weights_only=True)
    tensor = state["emb.weight"]
    assert tensor.shape[0] == len(old)
    state["emb.weight"] = torch.stack([
        tensor[old_ids[piece]] if piece in old_ids
        else tensor[old_tokenizer.encode(bytes.fromhex(piece).decode("utf8", errors="replace"))].mean(0)
        for piece in new
    ])
    assert torch.isfinite(state["emb.weight"]).all()
    model = Model(*config, len(new))
    model.load_state_dict(state)
    torch.save(state, out / f"{size}-transferred.pt")
    report["models"][size] = sum(p.numel() for p in model.parameters())
for name in ("train.jsonl", "validation.jsonl", "text-holdout.jsonl"):
    shutil.copyfile(base / name, out / name)
shutil.copyfile(tokenizer_path, out / "tokenizer.json")
(out / "provenance.json").write_text(json.dumps(report, indent=2), encoding="utf8")
