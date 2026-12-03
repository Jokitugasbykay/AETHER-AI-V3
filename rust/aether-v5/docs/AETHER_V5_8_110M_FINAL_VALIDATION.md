# AETHER V5.8 110M Final Validation Report

## 1. Executive Summary & Technical Decision

- **Target Architecture**: AETHER V5.8 `110M` (`[768, 15, 2112]`, `12` heads x `64`, `vocab=2048`, `context=256`, **`109,976,832` trainable parameters**).
- **Validated Checkpoint**: `v58-110m-best.pt` (`step 400`, SHA-256 `9e09186be408c37eabd2febf505ffffe182fc1da8dc08eb8b6cfb373b984a625`), progressively expanded from `v58-50m-step800.pt` (`[640, 10, 1728]`, `50,885,760` params) using Net2Net width expansion + LLaMA-Pro residual depth extension (`100%` trainable parameters, zero frozen weights).
- **Training Stability**: Completed `100` LM pretrain steps + `400` SFT steps in `5,733.6 s` (`95.6 min`) on CPU (`AMD Ryzen 7 5825U`, `6` threads, `micro_batch=2`, `grad_accum=6`, `effectiveBatch=12`) with `peakRssMB = 2,935.5 MB` (`~2.87 GiB`) and zero OOM events.

### Final Technical Verdict: Does 110M Increase Intelligence or Only Language Modeling?

**Empirical Verdict: Under the current frozen `10,845`-row dataset (`~357K` optimization tokens), scaling to `110M` primarily improves *language modeling* and *syntactic/template fluency*, NOT *generalized reasoning intelligence*.**

- **Where `110M` genuinely improved**:
  - General Indonesian/English text perplexity dropped sharply to an all-time low: **`text PPL = 85.75`** (`tfTokenAcc = 18.45%`) vs `50M-Deep` (`95.31` / `17.21%`) and `20M-Reg` (`111.88` / `15.22%`).
  - Official holdout UD test perplexity dropped to **`83.58`** (`tfTokenAcc = 18.52%`) vs `50M-Deep` (`93.28`) and `20M-Reg` (`109.33`).
  - Native sealed dialogue verifier-accepted generation reached a new high across all quantization tiers: **`28/88` (`31.82%`)** on `q4`, `q4_emb_proj8`, and `q8` (and **`27/88` (`30.68%`)** on `g64_q4_emb8`), with **`0/88` repeated trigrams**, `v55_general_14 = 5/14`, and `v57_unseen_pairs exactClauses = 21 - 22` (up from `16` on `50M-Deep` and `14` on `20M-Reg`).
  - Raw qualitative output syntax improved markedly: `110M` emits syntactically valid Python (`def is_odd(n):\n    return n % 2 != 0`), valid SQL (`SELECT email FROM customers WHERE verified = 1;`), valid Rust keywords (`let mut`), and structured multi-step algebra/physics formulas.
- **Where `110M` did NOT improve generalized intelligence**:
  - On the frozen 53-prompt pure generative benchmark (`intel_gen_110m.json`, bypassing router and verifier), raw automated accuracy remained **completely flat at `6/53` (`11.32%`, Wilson 95% CI `[5.29%, 22.58%]`)**, identical to `50M-Deep` (`6/53`) and `20M-Scale` (`6/53`).
  - Manual qualitative audit of the `6/53` automated passes shows **near-neighbor template memorization and arithmetic hallucination** rather than prompt-conditioned computation (e.g., outputting `is_odd` for an `is_even` prompt, `SELECT email FROM customers` for a `users` prompt, `Seoul` for the capital of Japan, `12 x 5 = 12 Newton`, and `0.5 * 18 * 11 = 125 cm^2`).
  - Single-threaded WASM P95 latency degraded to **`15.82 s`** (12-dim benchmark) and **`20.93 s`** (typo benchmark), while native Rust throughput dropped to **`2.27 - 5.13 tok/s`** with **`109.5 - 214.6 MB`** native peak RAM delta.
  - **Root cause**: Severe data-to-parameter deficit (`~0.0032` optimization tokens per parameter vs Chinchilla optimal `~20` tokens/param) combined with `vocab=2048` BPE number fragmentation. **Do NOT scale to `200M` on this corpus.**

---

## 2. Actual Execution & Provenance Audit

- `task-5551` (`110M` training): Completed (`exit code 0`, `5,733.6 s`, `peakRssMB = 2,935.5 MB`). Selected checkpoint: `v58-110m-best.pt` (`step 400`, `dialogue_all tokenLoss = 0.2897`).
- `task-5596` (`110M` raw generative, WASM 12-dim, WASM typo): Completed (`exit code 0`). Verified `intel_gen_110m.json` evaluated `v58-110m-best.pt` directly; WASM evaluations used `v58-110m-g64_q4_emb8.gen` exported from `v58-110m-best.pt`.
- `task-5611` (`110M` native `g64_q4_emb8` + 3-bucket audit): Completed (`exit code 0`, `1,848.7 s`).
- `task-5636` (`110M` native `q4`, `q4_emb_proj8`, `q8` parallel): Completed (`exit code 0`, `2,098.0 - 2,381.8 s`).
- Frozen dataset SHA-256 (unchanged across `20M-Scale`, `50M-Deep`, `110M`):
  - `train.jsonl`: `3eb4ab9261940ff69e949726a4e98097a1bd08bbbf2eab260189ae94beb79778` (`preSkipped = 0`, `sftSkipped = 0`)
  - `validation.jsonl`: `7ea5903cf5a92ab13e3d70987e30ad4d251d534ddfb0b4fa882c71f6c8dfd7e2` (`valDialogueSkipped = 0`)
  - `tokenizer.json`: `231531a73ac1797b46a6d358f287301073fa1caaa83be566d24f0d9937d2d500`

---

## 3. Scaling Comparison (`20M-Reg` vs `20M-Scale` vs `50M-Deep` vs `110M`)

All models were evaluated on the exact same frozen benchmarks (`v58_intelligence_benchmark.json`, `v58_typo_benchmark.json`, `validation.jsonl`, `text-holdout.jsonl`).

### 3.1 Pure Raw SLM Generative Evaluation (Router & Verifier Bypassed)

| Metric (Frozen Eval) | V5.8 20M-Reg (`19.73M`) | V5.8 20M-Scale (`19.73M`) | V5.8 50M-Deep (`50.89M`) | V5.8 110M (`109.98M`) |
|---|---:|---:|---:|---:|
| Architecture `[d, L, ff]` | `[512, 6, 1344]` | `[512, 6, 1344]` | `[640, 10, 1728]` | `[768, 15, 2112]` |
| `val text PPL` (`tfTokenAcc`) | `111.88` (`15.22%`) | `120.30` (`14.95%`) | `95.31` (`17.21%`) | **`85.75` (`18.45%`)** |
| `UD Official Test PPL` (`tfTokenAcc`) | `109.33` (`15.31%`) | `117.33` (`15.21%`) | `93.28` (`17.25%`) | **`83.58` (`18.52%`)** |
| `dialogue_all PPL` (`tfTokenAcc`) | `1.32` (`94.55%`) | `1.33` (`94.41%`) | `1.33` (`94.36%`) | `1.34` (**`94.61%`**) |
| `v55_general_14 PPL` | **`8.78`** | `9.45` | `10.68` | `9.97` |
| `v56_neon_sealed_24 PPL` | `1.55` | `1.49` | **`1.45`** | `1.46` |
| **Raw Gen Overall (`53` prompts)** | `2/53` (`3.77%`) | `6/53` (`11.32%`) | `6/53` (`11.32%`) | `6/53` (`11.32%`) |
| Wilson 95% CI | `[1.04%, 12.75%]` | `[5.29%, 22.58%]` | `[5.29%, 22.58%]` | `[5.29%, 22.58%]` |
| - `language_understanding` (`8`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) | `0/8` (`0.0%`) | `0/8` (`0.0%`) |
| - `multi_step_reasoning` (`7`) | `0/7` (`0.0%`) | `1/7` (`14.3%`) | `1/7` (`14.3%`) | **`2/7` (`28.6%`)** |
| - `mathematics` (`8`) | `0/8` (`0.0%`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) |
| - `physics` (`8`) | `0/8` (`0.0%`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) |
| - `code_generation` (`8`) | `0/8` (`0.0%`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) | `0/8` (`0.0%`) |
| - `multi_domain` (`6`) | `0/6` (`0.0%`) | `0/6` (`0.0%`) | `0/6` (`0.0%`) | `0/6` (`0.0%`) |
| - `structured_output` (`8`) | `1/8` (`12.5%`) | `1/8` (`12.5%`) | **`2/8` (`25.0%`)** | **`2/8` (`25.0%`)** |
| PyTorch FP32 CPU Speed (`tok/s`) | `42.67` | `34.19` | `11.63` | `7.85` |

### 3.2 Native Rust `eval_genesis.exe` All-Quantization Matrix (`88` Sealed Cases)

| Model & Quantization | Payload Size | Peak RAM Delta | Raw Exact | Raw Unsup Numeric | Rep Trigrams | Verifier Accepted | Fallback | `v55_gen` / `sol_12` / `neon_24` / `unseen_exact` | Median TTFT (ms) | Median `tok/s` |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|
| `20M-Reg g64_q4_emb8` | `11.60 MB` | `25.61 MB` | `11/88` (`12.5%`) | `22` | `1` | `25/88` (`28.41%`) | `63/88` (`71.59%`) | `4/14` / `11/12` / `13/24` / `14` | `329 - 849` | `23.5 - 37.8` |
| `20M-Scale g64_q4_emb8` | `11.60 MB` | `25.61 MB` | `10/88` (`11.4%`) | `21` | `1` | `23/88` (`26.14%`) | `65/88` (`73.86%`) | `3/14` / `7/12` / `14/24` / `17` | `382 - 822` | `20.3 - 41.1` |
| `50M-Deep g64_q4_emb8` | `29.26 MB` | `60.02 MB` | `11/88` (`12.5%`) | **`17`** | **`0`** | `26/88` (`29.55%`) | `62/88` (`70.45%`) | `4/14` / `10/12` / **`15/24`** / `16` | `957 - 2,531` | `8.95 - 11.96` |
| `110M q4` | `55.57 MB` | `109.50 MB` | - | `14`* | **`0`** | **`28/88` (`31.82%`)** | `60/88` (`68.18%`) | **`5/14`** / `9/12` / `14/24` / `17` | `3,297 - 6,298` | `2.42 - 4.70` |
| `110M q4_emb_proj8` | `60.78 MB` | `119.46 MB` | - | `15`* | **`0`** | **`28/88` (`31.82%`)** | `60/88` (`68.18%`) | **`5/14`** / `9/12` / `13/24` / **`22`** | `3,427 - 6,472` | `2.35 - 4.65` |
| `110M g64_q4_emb8` | `62.65 MB` | `123.86 MB` | `6/88` (`6.8%`) | `20` | **`0`** | `27/88` (`30.68%`) | `61/88` (`69.32%`) | **`5/14`** / `7/12` / `13/24` / `21` | `2,747 - 5,323` | `2.90 - 5.13` |
| `110M q8` | `110.55 MB` | `214.57 MB` | - | **`13`**\* | **`0`** | **`28/88` (`31.82%`)** | `60/88` (`68.18%`) | **`5/14`** / `8/12` / `13/24` / `21` | `3,404 - 7,611` | `2.27 - 4.08` |

*\*Sum of `unsupportedNumericProxy` across the 4 validation groups in `v57_score.py`.*

### 3.3 Strict 3-Bucket Separation on WASM 12-Dimension (`100` Turns) & Typo Benchmark (`72` Turns)

Fallback, abstention, clarification, and safety replies are NEVER counted as SLM generation success.

| Model (`g64_q4_emb8`) | WASM 12-Dim System Pass | Bucket 1: Verifier-Accepted SLM | Bucket 2: SLM Rejected -> Fallback | Bucket 3: Pure Symbolic / Abstention / Safety / Clarify | WASM 12-Dim P50 / P95 (ms) | Typo Benchmark (`72` turns) `slm_accepted` | Typo P50 / P95 (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `20M-Reg` | `45/100` (`45%`) | `11/100` (`11%`, `8` rel) | `47/100` (`47%`, `28` rel) | `42/100` (`42%`: `32` abs, `6` saf, `3` clr, `1` fb) | `803.5` / `4,045.5` | `21/72` (`29.2%`) | - |
| `20M-Scale` | `44/100` (`44%`) | `11/100` (`11%`, `7` rel) | `47/100` (`47%`, `28` rel) | `42/100` (`42%`: `32` abs, `6` saf, `3` clr, `1` fb) | `932.8` / `3,422.9` | `18/72` (`25.0%`) | `1,253.4` / `2,774.6` |
| `50M-Deep` | `46/100` (`46%`) | `10/100` (`10%`, `8` rel) | `48/100` (`48%`, `29` rel) | `42/100` (`42%`: `32` abs, `6` saf, `3` clr, `1` fb) | `1,704.3` / `7,922.9` | `19/72` (`26.4%`) | `2,906.1` / `6,056.0` |
| `110M` | `46/100` (`46%`) | `10/100` (`10%`, `8` rel) | `48/100` (`48%`, `29` rel) | `42/100` (`42%`: `32` abs, `6` saf, `3` clr, `1` fb) | `3,323.2` / `15,820.9` | `16/72` (`22.2%`) | `10,635.3` / `20,932.9` |

- Across `20M-Scale`, `50M-Deep`, and `110M`, WASM Typo Benchmark accuracy remained identical (`clean_intent = 100.0%`, `noisy_intent = 94.83%`, `correction = 96.15%`, `false_correction = 0.0%`, `slang_preserve = 100.0%`, `clarification = 100.0%`, `context_retention = 83.33%`, `response_relevance = 95.83%`), confirming typo robustness is driven by the `aether-linguistics` symbolic-contextual layer (`0.28 ms`), while `110M` added `~10.6 s` P50 / `~20.9 s` P95 WASM latency overhead.

---

## 4. Router & Abstention Root Cause Audit (30 STEM/Code Prompts)

Forensic inspection of `intel_sys_v58_110m_g64.json` (`48` prompts across `language_understanding`, `multi_step_reasoning`, `mathematics`, `physics`, `code_generation`, `multi_domain`) and Rust source code identified **four distinct root causes**:

1. **Domain Router & Manifest Mapping (`aether-cognition/src/lib.rs:146-149`, `322-328`)**:
   - `DomainId::General` mapped to `&JOKIIN_MANIFEST`, and `CognitiveIntent::OutOfDomain` explicitly blocked Genesis SLM invocation (`!matches!(top.intent, OutOfDomain | SecurityThreat | JokiAcademicIntegrity)`).
   - **Impact**: `28/48` STEM/general prompts (plus `so_06`, `dr_03` = `30` failed abstentions) returned `abstention` in `0.84 - 6.25 ms` without ever calling the `110M` SLM.
2. **Intent Misclassification into JOKI.IN/Trading (`15` prompts)**:
   - Prompts like `phx_01`, `phx_06`, `cd_01`, `cd_03`, `lu_01`, `lu_03`, `lu_08` were misclassified into JOKI.IN intents, ran `110M` for `3.2 - 13.1 s` with a JOKI.IN `E:PLAN=...` prompt, were rejected by the verifier (`slm_rejected_fallback`), and returned JOKI.IN templates.
3. **Security False Positive on Code Syntax (`aether-linguistics/src/roles.rs:261-265`, `aether-reasoning/src/symbolic.rs:79-96`)**:
   - `cd_02` (`print(sum([2, 4, 6, 8]))`) and `cd_08` (`for i in range(1,5): s+=i; print(s)`) triggered `asks_internal_secret_dump` on the token `"print"`, causing `SecurityThreat` (`safety_boundary`) in `1.6 - 2.7 ms`.
4. **Underlying Neural Capability Bottleneck**:
   - Independently proven by `intel_gen_110m.json` (zero router/verifier): `110M` still scored `6/53` (`11.32%`) due to severe under-training (`0.0032` tokens/param) and `vocab=2048` BPE fragmentation.

---

## 5. Artifacts & SHA-256 Provenance

| Artifact | Path | Bytes | SHA-256 |
|---|---|---:|---|
| `110M` Best Checkpoint | `D:/Codex/2026-12-02/ha/work/v58-recovery/model-110m/v58-110m-best.pt` | `439,945,743` | `9e09186be408c37eabd2febf505ffffe182fc1da8dc08eb8b6cfb373b984a625` |
| `110M` Final Checkpoint | `D:/Codex/2026-12-02/ha/work/v58-recovery/model-110m/v58-110m-final.pt` | `439,945,856` | `7c32fe43ae1cc3188d949f840a3828ffbe1ce63b784617f994e0025c6554fd59` |
| `110M q4` | `D:/Codex/2026-12-02/ha/work/v58-recovery/model-110m/v58-110m-q4.gen` | `55,574,481` | `78a70c5ebeb2e4d5f5bb09fb8278a4534069992a0296bb57f43bfb3d9a41becf` |
| `110M q4_emb_proj8` | `D:/Codex/2026-12-02/ha/work/v58-recovery/model-110m/v58-110m-q4_emb_proj8.gen` | `60,784,593` | `ef88c4e71f6cdc5a1070039e1a47f78ec711058ea8f2d25ca44258dc1dfb3fc6` |
| `110M g64_q4_emb8` | `D:/Codex/2026-12-02/ha/work/v58-recovery/model-110m/v58-110m-g64_q4_emb8.gen` | `62,650,833` | `9f53f91e93b610a3031c3db42b0158fa958a2ddb7b59a091dc02151f6125771d` |
| `110M q8` | `D:/Codex/2026-12-02/ha/work/v58-recovery/model-110m/v58-110m-q8.gen` | `110,550,993` | `7a8097928e8278ca4ad767b9fc52bfd8c7cb363d78438ca90d3daa2a0fc1acd5` |
| Pre-110M Backup Manifest | `D:/Codex/2026-12-02/ha/work/v58-recovery/backup-v58-50m-validated/BACKUP_MANIFEST_50M_PRE_110M.json` | `23` files (`524.44 MB`) | Verified 100% match |

---

## 6. Reproduction Commands

```powershell
# 1. Frozen 12-Dim Raw Generative Eval (110M)
& "D:\Codex\2026-12-02\ha\work\phase2-python\Scripts\python.exe" `
  "D:\Codex\2026-12-02\ha\work\AETHER-AI-V3\rust\aether-v5\research\genesis\v58_intel_eval.py" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\model-110m\v58-110m-best.pt" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\dataset-v2-scaling\tokenizer.json" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\dataset-v2-scaling\validation.jsonl" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\dataset-v2-scaling\text-holdout.jsonl" `
  "D:\Codex\2026-12-02\ha\work\AETHER-AI-V3\rust\aether-v5\data\v58_intelligence_benchmark.json" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\intel_gen_110m.json" --size-name v58-110m --threads 6

# 2. Native Rust Quantized Eval + Scoring
& "D:\Codex\2026-12-02\ha\work\v58-recovery\cargo-target\release\eval_genesis.exe" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\dataset-v2-scaling\validation.jsonl" `
  "D:\Codex\2026-12-02\ha\work\AETHER-AI-V3\public\wasm\research-v58\encoder.aeth" `
  "D:\Codex\2026-12-02\ha\work\AETHER-AI-V3\public\wasm\v53\aether_v53_decoder_int8.aethd" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\model-110m\v58-110m-g64_q4_emb8.gen"

# 3. 3-Bucket Audit
& "D:\Codex\2026-12-02\ha\work\phase2-python\Scripts\python.exe" `
  "D:\Codex\2026-12-02\ha\work\AETHER-AI-V3\rust\aether-v5\research\genesis\v58_generation_audit.py" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\native_v58-110m_g64_q4_emb8.json" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\intel_sys_v58_110m_g64.json" `
  "D:\Codex\2026-12-02\ha\work\v58-recovery\intel_gen_110m.json"
```

---

## 7. Limitations & Next Engineering Recommendations

1. **Do NOT scale to `200M` on CPU or on the `10.8K`-row corpus**: Adding parameters without 100x-1000x more diverse tokens worsens memorization and doubles latency (`15.8 - 20.9 s` P95 in WASM).
2. **Adopt Dual-Domain Isolated Architecture** (JOKI.IN CS vs Trading Intelligence) so each domain has isolated KG, memory, intent registry, verifier, and templates with zero cross-domain leakage.
3. **Optimal Deployment Tiering**:
   - Browser / Mobile (`2 - 4 GB` RAM): **`20M-Reg g64_q4_emb8`** (`11.60 MB`, `25.6 MB` native RAM, `23.5 - 37.8 tok/s`, P95 `4.05 s` WASM).
   - Desktop / Native Research: **`50M-Deep g64_q4_emb8`** (`29.26 MB`, `60.0 MB` native RAM, `8.95 - 11.96 tok/s`, `26/88` native accepted).
   - `110M` (`55.6 - 110.6 MB`, `109.5 - 214.6 MB` native RAM): Reserve for offline research until SIMD/AVX2/WebGPU kernels and a 50M-500M token Indonesian/STEM pretraining corpus are available.
