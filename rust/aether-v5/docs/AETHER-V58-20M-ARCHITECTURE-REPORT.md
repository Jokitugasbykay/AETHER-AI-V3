# AETHER V5.8 - 20M ARCHITECTURE ENGINEERING REPORT (PHASE B)

**Date:** 2026-12-03
**Author:** Neon (Lead AI Research Engineer)
**Repository:** `D:\Codex\2026-12-02\ha\work\AETHER-AI-V3`
**Target Branch:** `aether-v5.8`
**Architectural Target:** AETHER Genesis Causal SLM - **19,732,992 Trainable Parameters (~20M Scale)**

---

## 1. Objective & Metric Separation Discipline

Per Phase B engineering requirements, all structural quantities for AETHER V5.8 are reported cleanly as distinct, non-conflated quantities:

1. **Trainable Parameter Count:** Unique learned scalar weights in `torch.nn.Module` (`emb.weight`, `qkv`, `proj`, `gate`, `up`, `down`, `RMSNorm`). Weight-tied LM output projection reuses `emb.weight` (`0` duplicate parameters).
2. **Hidden & Neuron Counts:** Model width `d_model`, number of attention heads (`n_heads = d_model / 64`, `head_dim = 64`), SwiGLU FFN intermediate width `d_ff`, and total transformer blocks `n_layers`.
3. **Serialized Artifact File Size (`.pt` / `.gen`):** On-disk/wire payload including binary header, 2048-piece BPE vocabulary table, per-row (or per-group) `f32` quantization scales, quantized weights, `RMSNorm` `f32` vectors, and FNV-1a 64-bit checksum.
4. **Total Active WASM Payload:** `aether.wasm` (`856,933` B) + `encoder.aeth` (`2,359,944` B) + `aether_v53_decoder_int8.aethd` (`178,371` B) + `genesis.gen`. Static runtime overhead equals **`3,395,248` B (`3.395 MB` decimal / `3.238 MiB` binary)**.
5. **Runtime Heap & KV Cache Memory:** Packed `Matrix` buffers kept quantized in Rust (`Vec<u8>` + `Vec<f32>` scales, never unpacked to FP32 in RAM!) plus `Stream` KV cache (`2 * layers * context * dim * 4` B FP32).
6. **WASM Linear Memory:** Total 64 KiB WebAssembly memory pages allocated by the WASM allocator (`wasm_linear_bytes` delta relative to baseline non-Genesis instance `6,619,136` B).

---

## 2. Reproducible 5M vs 10M vs 20M Architecture Specification

Measured directly from `rust/aether-v5/research/genesis/v56_train.py` (`Model` & `CONFIGS`) and verified against `rust/aether-v5/crates/aether-neural/src/genesis.rs` (`MAX_CONTEXT = 256`, `HEAD = 64`, `vocab = 2048`):

| Property | `5m` Candidate | `10m` Candidate | `20m` Final Target |
|---|---:|---:|---:|
| Config Tuple `(dim, layers, d_ff)` | `(320, 4, 832)` | `(384, 5, 1024)` | **`(512, 6, 1344)`** |
| Attention Heads (`head_dim = 64`) | `5` | `6` | **`8`** |
| FFN Expansion Ratio (`d_ff / dim`) | `2.60x` (SwiGLU) | `2.67x` (SwiGLU) | **`2.625x` (SwiGLU)** |
| Vocabulary Size (tied input & head) | `2,048` | `2,048` | **`2,048`** |
| Context Window (RoPE, `base=10000`) | `256` | `256` | **`256`** |
| RoPE Buffers (`cos`, `sin`, non-persistent) | `[256, 32]` | `[256, 32]` | **`[256, 32]`** |
| Exact Trainable Parameters | **`5,491,520`** (`5.49M`) | **`9,638,016`** (`9.64M`) | **`19,732,992`** (**`19.73M`**) |
| Embedding Parameters (`[2048, dim]`, tied) | `655,360` (`11.93%`) | `786,432` (`8.16%`) | **`1,048,576`** (`5.31%`) |
| Attention Params (`qkv + proj`, all layers) | `1,638,400` (`29.84%`) | `2,949,120` (`30.60%`) | **`6,291,456`** (`31.88%`) |
| SwiGLU FFN Params (`gate+up+down`, all) | `3,194,880` (`58.18%`) | `5,898,240` (`61.20%`) | **`12,386,304`** (`62.77%`) |
| `RMSNorm` Params (`f32`) | `2,880` (`0.05%`) | `4,224` (`0.04%`) | **`6,656`** (`0.03%`) |
| Compute per Token at `ctx=256` | `12.29 MFLOPs` | `21.23 MFLOPs` | **`42.60 MFLOPs`** |
| Max FP32 KV Cache (`ctx=256`) | `2,621,440` B (`2.50 MiB`) | `3,932,160` B (`3.75 MiB`) | **`6,291,456` B (`6.00 MiB`)** |

### 2.1 Exact 20M (`512, 6, 1344`) Layer-by-Layer Tensor Inventory

Every trainable tensor in `Model(512, 6, 1344, 2048, 256)`:

| Tensor Name | Shape | Count | Parameters | Share | Notes |
|---|---|---:|---:|---:|---|
| `emb.weight` | `[2048, 512]` | `1` | `1,048,576` | `5.31%` | Weight-tied for token lookup and final LM logits |
| `blocks.L.att_norm.weight` | `[512]` | `6` | `3,072` | `0.02%` | Pre-attention RMSNorm (`eps=1e-5`), stored FP32 |
| `blocks.L.qkv.weight` | `[1536, 512]` | `6` | `4,718,592` | `23.91%` | Fused Query/Key/Value projection (`3 * 512 = 1536`) |
| `blocks.L.proj.weight` | `[512, 512]` | `6` | `1,572,864` | `7.97%` | Multi-head attention output projection |
| `blocks.L.ff_norm.weight` | `[512]` | `6` | `3,072` | `0.02%` | Pre-FFN RMSNorm (`eps=1e-5`), stored FP32 |
| `blocks.L.gate.weight` | `[1344, 512]` | `6` | `4,128,768` | `20.92%` | SwiGLU gate projection (`SiLU`) |
| `blocks.L.up.weight` | `[1344, 512]` | `6` | `4,128,768` | `20.92%` | SwiGLU value projection |
| `blocks.L.down.weight` | `[512, 1344]` | `6` | `4,128,768` | `20.92%` | SwiGLU down projection back to residual stream |
| `norm.weight` | `[512]` | `1` | `512` | `0.00%` | Final RMSNorm before tied LM output linear |
| **Total** | - | **45** | **`19,732,992`** | **`100.00%`** | `3,113,984` params per transformer block |

Note: Historically in V5.5 (`D:\Codex\2026-12-02\ha\work\genesis\20m-metrics.json`), `vocab` was `1536`, giving `19,470,848` parameters; upgrading `vocab` to `2048` in V5.6/V5.8 (to reduce byte-fallback rate from >`38%` to `34.05%`) added `512 * 512 = 262,144` embedding parameters, yielding **`19,732,992`** (`+1.35%`). No dummy or padded parameters exist anywhere in the graph.

---

## 3. Structural Findings & Payload / Memory Physics

### 3.1 Why Sol's Previous 20M Exceeded 15 MB AND Underperformed
Inspection of Sol's `v58-20m` artifacts (`D:\Codex\2026-12-02\ha\work\v58\20m\`) reveals two independent failure modes:
1. **Severe Under-training + Data Truncation:** `v58-20m` ran only `60` LM steps + `200` SFT steps (`20,617` pretrain tokens and `48,537` SFT tokens) from `20m-transferred.pt` on a `611`-row-truncated corpus (`context=160`). That left `udOfficialTestEval` PPL at **`360.41`** and `dialogue_all` PPL at **`39.16`** (`tfTokenAcc = 28.56%`). Even historical V5.5 `genesis/20m.pt` only ran `180` pretrain + `85` SFT steps (`text PPL 971.7`). A `19.73M` model has `3.59x` the capacity of `5.49M` and requires proper pretraining + SFT convergence with validation-based checkpointing.
2. **Dense INT8/Q8 Storage Limit:** In dense per-row INT8/Q8 (`1` byte/weight + per-row `f32` scale), `19,732,992` parameters serialize to **`19,897,809` B** (`19.90 MB` decimal / `18.98 MiB` binary). Combined with the static AETHER runtime assets (`3,395,248` B = `3.40 MB` / `3.24 MiB`), total active WASM payload reaches **`23,293,057` B (`23.29 MB` / `22.21 MiB`)**, violating the `< 15 MB` active WASM payload limit by `> 8 MB`.

### 3.2 Exact Serialization & Active Payload Matrix for 20M (`context=256`, `vocab=2048`)

Calculated directly over all 45 tensors + `25,426` B tokenizer table + headers + FNV-1a checksum + `3,395,248` B runtime (`wasm + encoder + gru`):

| Format / Mode | `.gen` File Size | Total Active Payload (`+runtime`) | Decimal `<= 15.00 MB` | Binary `<= 15.00 MiB` |
|---|---:|---:|:---:|:---:|
| `FP32` reference | `78,942,673` B (`75.29 MiB`) | `82,337,921` B (`78.52 MiB`) | No | No |
| `FP16` half precision | `39,490,001` B (`37.66 MiB`) | `42,885,249` B (`40.90 MiB`) | No | No |
| `Q8` (Dense per-row 8-bit) | `19,897,809` B (`18.98 MiB`) | `23,293,057` B (`22.21 MiB`) | No | No |
| `Q4_EMB_PROJ8` (`emb` & `proj` Q8, rest Q4) | `11,345,361` B (`10.82 MiB`) | `14,740,609` B (`14.06 MiB`) | **Yes (`14.74 MB`)** | **Yes (`14.06 MiB`)** |
| **`G64_Q4_EMB8`** (`emb` Q8 + Group-64 Q4 blocks) | **`11,600,337` B (`11.06 MiB`)** | **`14,995,585` B (`14.30 MiB`)** | **Yes (`15.00 MB`, `<15M B`)** | **Yes (`14.30 MiB`)** |
| `Q4_EMB8` (`emb` Q8, row-wise Q4 blocks) | `10,558,929` B (`10.07 MiB`) | `13,954,177` B (`13.31 MiB`) | **Yes (`13.95 MB`)** | **Yes (`13.31 MiB`)** |
| `Q4` (Dense row-wise 4-bit) | `10,034,641` B (`9.57 MiB`) | `13,429,889` B (`12.81 MiB`) | **Yes (`13.43 MB`)** | **Yes (`12.81 MiB`)** |

### 3.3 Why Selective Precision + Group-64 Q4 (`GENESIS4`) Improves Over Row-Wise Q4
In existing `GENESIS2/3`, row-wise Q4 uses a single `f32` scale across every `512`-element (`dim`) or `1344`-element (`d_ff`) weight row (`-7..+7`), so one outlier channel shrinks precision for the entire row and distorts the tied 2048-token LM output projection (`emb.weight`).

Empirical distortion test executed on `v58-rec-5m-best.pt` (`dialogue_all` `88` rows, exact PyTorch simulation):
- `FP32`: `PPL = 1.3259`, `tokenLoss = 0.2821`, `tfAcc = 94.02%`
- `FP16`: `PPL = 1.3259`, `tokenLoss = 0.2821`, `tfAcc = 94.02%`
- `Q8` (dense): `PPL = 1.3256`, `tokenLoss = 0.2819`, `tfAcc = 94.08%`
- **`G64_Q4_EMB8`**: **`PPL = 1.3236`**, `tokenLoss = 0.2803`, **`tfAcc = 94.16%`** (matches/beats FP32 & Q8!)
- `Q4_EMB_PROJ8`: `PPL = 1.3257`, `tokenLoss = 0.2819`, `tfAcc = 93.94%`
- `Q4_EMB8`: `PPL = 1.3249`, `tokenLoss = 0.2813`, `tfAcc = 93.97%`
- Dense row-wise `Q4`: `PPL = 1.3302`, `tokenLoss = 0.2853`, `tfAcc = 94.00%` (highest quantization degradation)

### 3.4 Runtime RAM Efficiency of `genesis.rs`
Inspection of `rust/aether-v5/crates/aether-neural/src/genesis.rs` confirms that `Matrix` holds weights packed (`Vec<u8>` + `Vec<f32>` scales) and performs `Matrix::mul` directly from packed 4-bit nibbles / 8-bit `i8` bytes without expanding tensors to FP32 (`78.9 MB`) in RAM:
- Packed runtime heap for `20M` Q4 / G64_Q4_EMB8 weights: `~10.0 - 11.6 MB`.
- Upper-bound `ctx=256` FP32 KV cache across 6 layers: `6.00 MiB` (`6,291,456` B, dynamically grown per emitted token).
- Expected WASM linear memory delta remains bounded around `~22 - 30 MB`, safely under the `100 MB` RAM ceiling.
- Note that `MAX_ARTIFACT_BYTES` in `genesis.rs` (`22_000_000`) accommodates `20M` Q8 (`19,897,809` B) for offline/control benchmarking alongside the `< 15 MB` quantized variants.

---

## 4. Compatibility-Preserving Engineering Improvements

### Implemented / Enabled for V5.8 20M
1. **Context window `256`** across Rust `MAX_CONTEXT` and Python training (`sftSkipped = 0`, `valDialogueSkipped = 0`).
2. **Staged LM Pretraining (`--pre 800`) + Controlled Balanced SFT (`--eval-every 200`, `--sft-lr 3e-4..4.5e-4`)**: Replaces Sol's undertrained `60+200` run with full LM stabilization before SFT and dense validation-guided checkpointing.
3. **`GENESIS4` Selective & Group-64 Quantization (`g64_q4_emb8`, `q4_emb8`)**: Backwards-compatible addition alongside `GENESIS1/2/3`, keeping full 20M parameter count intact under `15 MB` total active WASM payload while preserving 8-bit embeddings/output logits and 64-element Q4 scaling blocks.

### Structural Recommendations Reserved for Post-V5.8 (`V6` Roadmap - Not Altered in V5.8)
1. **Grouped-Query Attention (`GQA`, 8Q:2KV heads):** Would shrink `20M` `ctx=256` KV-cache from `6.00 MiB` to `1.50 MiB` (`4x`) and reduce KV attention bandwidth, kept out of V5.8 to preserve checkpoint weight compatibility.
2. **SwiGLU Width Tuning & Weight Decay Separation:** Applying zero weight decay to `emb.weight` and `RMSNorm` gains, and decoupling tied embeddings vs asymmetric embedding compression (`emb` `d_emb=256 -> 512` projection), is deferred to post-V5.8 architecture exploration.
