# AETHER V5.6 - NEON RESEARCH TAKEOVER & HANDOVER REPORT

- **Branch**: `aether-v5.6`
- **Sol Recovery Checkpoint**: `f02d9b0` (`checkpoint(v5.6-sol): preserve Sol V5.6 alignment handover state before Neon continuation`)
- **Prior Checkpoints Preserved**: `a75c117` (`aether-v5.5` Genesis), `2a20190` (`aether-v5.4` Phase 2), `c0a97bc` (`aether-v5.3`), `df43dcd` (`aether-v5.2`), `8d4aaaa` (`main` V5)
- **Candidate Frozen Models**:
  - Primary accuracy candidate: `5m-v56-expC-notchr-q8.gen` (5,491,520 params, INT8, active payload `8.533 MB`, linear memory delta `+10.75 MB`, native PPL `2.425`)
  - Compact payload candidate: `5m-v56-expC-notchr-q4.gen` (5,491,520 params, INT4, active payload `5.916 MB`, linear memory delta `+6.75 MB`, native PPL `2.427`)
  - With-teacher controlled comparison: `5m-v56-expC-q4.gen` (5,491,520 params, INT4, active payload `5.916 MB`, linear memory delta `+6.375 MB`, native PPL `2.525`)
- **Blind Hydrogen Evaluation Status**: **NOT YET RUN** (`blindHydrogenEvalRun: false`). All V5.6 scores below are development/sealed-validation evaluations.
- **Readiness Verdict**: **CONDITIONAL RESEARCH CHECKPOINT (NOT FINAL PRODUCTION RELEASE)**. Safe to run in WASM via strict verifier (`0.00%` FAR) with deterministic cognitive fallback, but raw SLM acceptance on broad multi-clause JOKI.IN turns (`Dev-60` / `Hydrogen-100/200`) remains `0-2` turns per set because `StructuredPlan` only covers single-claim plans and 5.49M open-vocabulary copying on `v55_general_14` is `5/14` (`35.7%`).

---

## 1. Sol-to-Neon Takeover & Checkpoint Preservation

1. Located authoritative V5.6 workspace at `D:\Codex\2026-12-02\ha\work\AETHER-AI-V3` on branch `aether-v5.6` (distinct from older `aether-v5.3` clone).
2. Verified toolchain: `rustc 1.99.1`, `cargo 1.99.1`, `wasm32-unknown-unknown`, Python `torch 2.7.1+cpu`, local open-weight teacher `SmolLM2-135M-Instruct Q3_K_M` (Apache-2.0, `93.5 MB`, `sha256: 61c69fc5ce91982e26c625d43be5c3c7f0f774da22f4fa4e45c37a80a22ddad4`).
3. Preserved Sol's uncommitted handover edits in local commit `f02d9b0` without altering `a75c117` or `D:\Codex\2026-12-02\ha\work\alignment\`.

---

## 2. Generative Failure Root Cause Analysis (`phase1_diagnosis.json`)

Measured Teacher-Forced vs Free-Running baselines on Sol V5.6 (`5m-alignment`) and V5.5 (`5m-replay`):
- **V5.5 `5m-replay`**: `general_14` PPL `107.19` (TF token acc `19.6%`, free EOS `85.7%`, `0/14` raw pass); `typed_12` PPL `256.89` (TF acc `6.7%`, free EOS `33.3%`).
- **Sol V5.6 `5m-alignment`**: `typed_12` PPL `1.17` (TF acc `95.0%`, `7/11` WASM accepted), **but** `general_14` PPL `82.65` (TF acc `29.9%`, `0/14` raw pass) and `0/95` accepted on Dev-60 / Hydrogen JOKI.IN.

Four root causes identified:
1. **Severe LM Undertraining**: `160` pretrain steps (`~0.16` epoch) yielded text PPL `172.19` (Sol) and `249.80` (V5.5).
2. **SFT Class Imbalance & Synthetic Artifact Leakage**: `576/871` (`66.1%`) of Sol's SFT was narrow `RISK/ASK` + 12 hardcoded fruits (`mangga`, `kunyit`, `kayu`), causing `"yang dipakai sekarang adalah kunyit"` hallucinations on unseen prompts.
3. **Tokenizer Byte-Fallback (`46.0%`) & Multi-Digit Merging Bug (discovered in Exp B)**: Merging multi-digit currency strings in Exp B (`Rp83.500`, `$22000`) created memorized multi-digit tokens (`535`, `60`, `225`) that broke digit-level induction heads (`Rp83.500` -> `Rp652.750`, `$22000` -> `$53500`), limiting Exp B raw pass to `11/50` (`22.0%`) despite PPL `3.05`.
4. **Missing Explicit Language Conditioning (`LANG=ID/EN`)**: Caused code-switching drift (`"Across 65 trades, pair terbaik..."`).

**Exp C Architectural Fix**:
- Strictly atomic digits (`0..9` remain 1-byte tokens, never merged) + `vocab=2048` (`30.73%` val byte-fallback).
- Unified `StructuredPlan` (`LANG=ID/EN` + semantic role slots `CAP/PCT/AMT/CNT/WR/NET/PF/EXP/DD/BEST/BNET/BWR/WORST/WNET/WWR/SVC/VAL/DAYS/TERM`) with strict anti-swap, anti-inversion, anti-extra-number, and cross-domain isolation verification in `alignment.rs`.

---

## 3. Dataset Provenance & Zero-Leakage Audit (`dataset-expC/dataset-manifest.json`)

- **Pretrain (`7,844` rows)**: `ud-id` (`3,793`), `ud-en` (`3,704`), `legacy-social` (`347`).
- **Balanced SFT (`1,204` rows)**: `v56-authored` open-vocab copy/social/abstain (`584`), `v56-structured-plan` (`553`), `v55-authored` (`33`), `historical-qwen` (`17`), `local-smollm2` (`17`, Apache-2.0 via `llama-completion.exe` in `teacher_distill_v56.json`).
- **Validation (`400` text + `50` sealed dialogues)** & **UD Official Test (`398` rows)**:
  - `360` benchmark prompts explicitly excluded (Dev-60, Hydrogen-100/200, sealed validation).
  - `trainValFamilyOverlap: 0` (verified across `v55_general_14`, `v56_sol_typed_12`, `v56_neon_sealed_24`).

---

## 4. Controlled Experiments & Ablation Results

### 4.1 Model Progression (5.49M Params `[320, 4, 832]`, `context=160`)

| Run | LM / SFT Steps | Val Dialogue PPL | `v55_general_14` Raw | `v56_sol_typed_12` Raw | `v56_neon_sealed_24` Raw | Total Raw (`rep112_block4`) |
| --- | --- | --- | --- | --- | --- | --- |
| V5.5 `5m-replay` | 180 / 600 | 107.19 (gen14) | 0/14 | 0/12 | - | - |
| Sol V5.6 `5m-alignment` | 160 / 550 | 82.65 (gen14) / 1.17 (typed12) | 0/14 | - | - | - |
| Exp B (`5m-v56`, merged digits) | 800 / 1600 | 3.05 | 3/14 | 5/12 | 3/24 | 11/50 (22.0%) |
| Exp C (`5m-v56-expC`, atomic + teacher) | 800 / 2200 | 2.46 | 3/14 | 8/12 | 13/24 | 24/50 (48.0%) |
| **Exp C No-Teacher (`5m-v56-expC-notchr`)** | **800 / 2200** | **2.42** | **5/14** | **9/12** | **14/24** | **28/50 (56.0%)** |

**Key Ablation Finding (With-Teacher vs No-Teacher)**:
Removing the 34 small-teacher rows (`SmolLM2-135M Q3_K_M` + historical Qwen) from the identical `5m-v56-expC-base.pt` checkpoint improved sealed raw pass from `24/50` (`48.0%`) to `28/50` (`56.0%`), improved alignment WASM acceptance from `6/11` to `8/11` (INT4) and `10/11` (INT8), and lowered dialogue PPL from `2.46` to `2.42`. Small-model synthetic teacher paraphrases introduced stylistic noise at 5.49M scale compared to clean, balanced curriculum targets.

### 4.2 Decoding Strategy Ablation (`decoding_ablation_expC_notchr.json`, 50 Sealed Cases)

| Decoding Mode | Raw Pass | EOS Hit | Unsupported Numbers | Repeated Trigrams | Median TTFT | Median Speed |
| --- | --- | --- | --- | --- | --- | --- |
| `greedy` | 28/50 (56.0%) | 96.0% | 5 | 4/357 | 10.60 ms | 85.0 tok/s |
| `sol_block3` | 27/50 (54.0%) | 100.0% | 4 | 0/345 | 10.60 ms | 85.1 tok/s |
| **`rep112_block4` (Rust Runtime)** | **28/50 (56.0%)** | **98.0%** | **4** | **0/346** | **10.40 ms** | **83.5 tok/s** |
| `sample_t025_k20_p09` | 28/50 (56.0%) | 98.0% | 4 | 0/346 | 10.69 ms | 80.7 tok/s |
| `sample_t050_k20_p09` | 26/50 (52.0%) | 98.0% | 4 | 0/370 | 11.19 ms | 78.2 tok/s |

### 4.3 Quantization Parity & Native `eval_genesis` Profiling

| Artifact | Weights Bytes | Dialogue PPL | Bits/Target Byte | Peak RAM Delta | KV-Cache Logit Parity |
| --- | --- | --- | --- | --- | --- |
| `5m-v56-expC-notchr-final.pt` (FP32) | - | 2.42 | 0.4198 | - | - |
| `5m-v56-expC-notchr-q8.gen` (INT8) | 5,571,281 | 2.425 | 0.4199 | +13.78 MB | `allLogitsIdentical: true` |
| `5m-v56-expC-notchr-q4.gen` (INT4) | 2,826,961 | 2.427 | 0.4203 | +9.74 MB | `allLogitsIdentical: true` |
| `5m-v56-expC-q8.gen` (INT8) | 5,571,281 | 2.464 | 0.4275 | +13.78 MB | `allLogitsIdentical: true` |
| `5m-v56-expC-q4.gen` (INT4) | 2,826,961 | 2.525 | 0.4390 | +9.38 MB | `allLogitsIdentical: true` |

---

## 5. Rust/WASM Integration, Verifier Calibration & Resource Profile

- **Workspace Tests**: `cargo test --workspace` -> `25 passed; 0 failed` (30 suites).
- **Verifier Calibration (`eval_v56_verifier.rs`, `verifier_calibration_v56.json`)**:
  - `68` test cases across all 11 categories (`30` positive, `38` adversarial negative including swapped numeric roles, swapped `BEST/WORST` entities, inverted warranty states, extra numbers, cross-domain leaks, language mismatches, duplicate slots, repetition loops).
  - **False Acceptance Rate (FAR)**: `0.00%` (`0/38`).
  - **False Rejection Rate (FRR)**: `0.00%` (`0/30`).
- **End-to-End WASM Runtime (`aether_wasm.wasm`, `838,246` bytes)**:
  - **INT8 Active Payload**: `8.533 MB` (`8,947,842` B = WASM `838,246` + encoder `2,359,944` + GRU `178,371` + Genesis Q8 `5,571,281`), linear memory delta `+10.75 MB`.
  - **INT4 Active Payload**: `5.916 MB` (`6,203,522` B), linear memory delta `+6.375 - 6.75 MB`.
  - Both strictly satisfy `< 15 MB` active payload and `< 100 MB` RAM delta budgets.
  - **WASM Dev Eval (`5m-v56-expC-notchr-q8.gen`)**:
    - Raw Greeting: `"Selamat pagi! Tentu, ada yang bisa kubantu?"` (`17` tokens, TTFT `179.62 ms`, `50.4 tok/s`).
    - Phase 1/V5.4 Diagnostics: `7/7` fact pass, `3/6` SLM accepted.
    - Sol Alignment 12: `10/11` SLM accepted (`11/11` final correct).
    - Multi-Domain 24-Probe Suite: `19/24` fact pass, `8/18` SLM accepted (`t_drawdown`, `t_empty`, `t_risk_id`, `j_price_tesis`, `j_price_cv`, `j_war_active`, `j_payment_mayar`, `j_greet_id`), `3/3` security & isolation pass. (`5m-v56-expC-q4.gen` achieved `9/18` SLM accepted including `j_war_expired`).
    - Dev-60 / Hydrogen-100 / Hydrogen-200 JOKI.IN Dev Replay: `60/60`, `70/70`, `140/140` verified safe; SLM accepted `2/48` (Dev-60), `0/54` (H100), `1/102` (H200), with latency P50 `1,030 - 1,151 ms` when Genesis runs and falls back safely.

---

## 6. Deliverable Index & Rollback Instructions

All 42 frozen artifacts and their SHA-256 checksums are recorded in:
- `rust/aether-v5/data/v56_candidate_manifest.json`
- `D:\Codex\2026-12-02\ha\work\v56-neon\AETHER-V56-frozen-manifest.json`

Key code & script deliverables:
- `rust/aether-v5/crates/aether-neural/src/genesis.rs` (context 160, `GENESIS2` rep penalty `1.12` + 4-gram guard)
- `rust/aether-v5/crates/aether-cognition/src/alignment.rs` (`StructuredPlan`, role-slot binding, 11-category verifier)
- `rust/aether-v5/crates/aether-cognition/src/lib.rs` (`response_source`, `genesis_raw_draft`, `max_tokens = 84`)
- `rust/aether-v5/crates/aether-evaluation/src/bin/eval_v56_verifier.rs`
- `rust/aether-v5/research/genesis/{v56_corpus.py,v56_train.py,v56_decoding_ablation.py,v56_dev_eval_wasm.mjs}`

**Rollback Instructions (Non-Destructive)**:
- Return to Sol's V5.6 handover checkpoint: `git switch --detach f02d9b0`
- Return to V5.5 Genesis baseline: `git switch --detach a75c117`
- Return to V5.4 Phase 2 baseline: `git switch --detach 2a20190`
