"""Pack trained AETHER Genesis PyTorch checkpoints into GENESIS3 (q8/q4) and GENESIS4 (mixed/g64) binaries."""

import json
import struct
import sys
from pathlib import Path

import torch

from v56_train import CONFIGS, CONTEXT, Model, Tokenizer


def quantize_tensor(data: torch.Tensor, bits: int, group_size: int) -> bytes:
    limit = 127 if bits == 8 else 7
    tensor = data.detach().contiguous().float()
    if tensor.ndim == 1:
        return tensor.numpy().astype("<f4").tobytes()
    rows, cols = tensor.shape
    if group_size == 0 or cols % group_size != 0:
        raise ValueError(f"cols={cols} is not divisible by group_size={group_size}")
    grouped = tensor.view(rows, cols // group_size, group_size)
    scale = grouped.abs().amax(dim=2).clamp(min=1e-10) / limit
    q = (grouped / scale.unsqueeze(2)).round().clamp(-limit, limit).to(torch.int8).view(rows, cols)
    out = bytearray(scale.reshape(-1).numpy().astype("<f4").tobytes())
    if bits == 4:
        q = (q[:, 0::2] & 15) | ((q[:, 1::2] & 15) << 4)
    out += q.numpy().tobytes()
    return bytes(out)


def pack_variant(model: Model, tokenizer: Tokenizer, config: tuple[int, int, int], mode: str, path: Path, context: int = 256) -> int:
    dim, layers, hidden = config
    if mode in ("q4", "q8"):
        magic = b"GENESIS3"
        mode_id = 8 if mode == "q8" else 4
    elif mode == "q4_emb8":
        magic = b"GENESIS4"
        mode_id = 48
    elif mode == "q4_emb_proj8":
        magic = b"GENESIS4"
        mode_id = 49
    elif mode == "g64_q4_emb8":
        magic = b"GENESIS4"
        mode_id = 64
    else:
        raise ValueError(f"Unsupported mode: {mode}")

    out = bytearray(magic + struct.pack("<6I", mode_id, dim, layers, hidden, context, len(tokenizer.pieces)))
    for piece in tokenizer.pieces:
        out += bytes([len(piece)]) + piece

    for name, value in model.named_parameters():
        if value.ndim == 1:
            out += quantize_tensor(value, 32, 1)
            continue
        cols = value.shape[1]
        if mode == "q8":
            bits, gs = 8, cols
        elif mode == "q4":
            bits, gs = 4, cols
        elif mode == "q4_emb8":
            bits, gs = (8, cols) if name == "emb.weight" else (4, cols)
        elif mode == "q4_emb_proj8":
            bits, gs = (8, cols) if (name == "emb.weight" or ".proj." in name) else (4, cols)
        elif mode == "g64_q4_emb8":
            bits, gs = (8, cols) if name == "emb.weight" else (4, 64)
        out += quantize_tensor(value, bits, gs)

    checksum = 0xcbf29ce484222325
    for byte in out:
        checksum = ((checksum ^ byte) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    payload = bytes(out) + struct.pack("<Q", checksum)
    path.write_bytes(payload)
    return len(payload)


def main() -> None:
    if len(sys.argv) < 6:
        raise SystemExit("Usage: v58_quantize.py <ckpt.pt> <tokenizer.json> <size:5m|10m|20m> <out_prefix> <modes_csv> [context]")
    ckpt_path = Path(sys.argv[1])
    tok_path = Path(sys.argv[2])
    size = sys.argv[3]
    out_prefix = Path(sys.argv[4])
    modes = [m.strip() for m in sys.argv[5].split(",") if m.strip()]
    context = int(sys.argv[6]) if len(sys.argv) > 6 else 256

    cfg = CONFIGS[size]
    tok = Tokenizer([bytes.fromhex(p) for p in json.loads(tok_path.read_text(encoding="utf8"))])
    model = Model(*cfg, len(tok.pieces), context)
    model.load_state_dict(torch.load(ckpt_path, weights_only=True))
    out_prefix.parent.mkdir(parents=True, exist_ok=True)
    report = {}
    for mode in modes:
        dst = Path(f"{out_prefix}-{mode}.gen")
        nbytes = pack_variant(model, tok, cfg, mode, dst, context)
        report[mode] = {"path": str(dst), "bytes": nbytes}
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
