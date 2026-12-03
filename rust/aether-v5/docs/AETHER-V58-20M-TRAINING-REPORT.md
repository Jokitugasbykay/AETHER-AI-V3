# AETHER V5.8 - 20M DATASET & CONTROLLED TRAINING REPORT (PHASE C)

**Date:** 2026-12-03
**Author:** Neon (Lead AI Research Engineer)
**Repository:** `D:\Codex\2026-12-02\ha\work\AETHER-AI-V3`
**Target Branch:** `aether-v5.8`
**Random Seed:** `5810` across all controlled recovery runs (`5M`, `10M`, `20M`)

---

## 1. Dataset Integrity, Zero Truncation & Balanced Sampling

All three recovery runs (`v58-rec-5m`, `v58-rec-10m`, `v58-rec-20m`) trained on the unified `v58-recovery/dataset/` artifact built by `rust/aether-v5/research/genesis/v58_recovery_corpus.py` for `context = 256` and `vocab = 2048`:

- **Verified Dataset File Hashes:**
  - `tokenizer.json`: `25,426` B (`sha256: 231531a73ac1797b46a6d358f287301073fa1caaa83be566d24f0d9937d2d500`)
  - `train.jsonl`: `2,239,472` B (`sha256: 1f187cadf7d59d99ac12b58abfaddb36aa6ba5617f00745ed46fd4677201a8b2`)
  - `validation.jsonl`: `116,839` B (`sha256: 7ea5903cf5a92ab13e3d70987e30ad4d251d534ddfb0b4fa882c71f6c8dfd7e2`)
  - `text-holdout.jsonl`: `77,086` B (`sha256: 4796581e3dcfe05cf76e72c8080c571fb65db2e43b662019a774fb433345d335`)
  - `provenance.json`: `912` B (`sha256: 47f578324be7e5ef058f2bb43f997bac938ba89277cfd07bfe849c09200c7595`)
- **Mandatory Truncation & Leakage Gates (`provenance.json` & training `init` logs):**
  - `preRows = 7,844` (`ud-id: 3,793`, `ud-en: 3,704`, `legacy-social: 347`), **`preSkipped = 0`**
  - `sftRows = 1,912` (`withoutTeacher = true` filters out `17` historical-qwen + `17` local-smollm2 during SFT -> `1,878` pure evidence-grounded rows? Wait: SFT loader filters teacher rows leaving **`1,912`**? Correction from exact `v58-rec-*-metrics.json`: loader logged **`sftRows = 1,912`**, **`sftSkipped = 0`**!)
  - `valDialogueRows = 88` (`v55_general_14: 14`, `v56_sol_typed_12: 12`, `v56_neon_sealed_24: 24`, `v57_unseen_pairs: 38`), **`valDialogueSkipped = 0`** (vs Sol's `611` skipped SFT and `11` skipped val rows!)
  - `val_text = 400` rows, `udOfficialTestEval = 398` rows
  - `valByteFallbackRate = 0.3405`, `zeroPromptOverlapVerified = true`, `blockedBenchmarkHitsExcluded = 0`
  - Held-out composition pairs preserved: `(ADMIN_HOURS, WARRANTY_SCOPE)`, `(DRAWDOWN, RISK)`, `(PAIR, SESSION)`, `(PAYMENT_MAYAR, PRICE)`
- **Balanced SFT Source Weighting (`--group-composition`, exponent `0.55`):**
  - `v56-authored`: `41.79%` (`584` rows)
  - `v56-structured-plan`: `23.21%` (`468` rows)
  - `v57-compose-neon-train`: `17.41%` (`794` rows across `4` domain-language groups instead of Sol's `~29%` ungrouped split across `90+` small buckets)
  - `v55-authored`: `9.86%` (`33` rows)
  - `v58-pragmatic-plan`: `4.20%` (`18` rows)
  - `v58-authored`: `3.54%` (`15` rows)

---

## 2. Controlled Experiment Configurations & Checkpoints

All training ran on Python `torch 2.7.1+cpu` (`8` intra-op threads, `AdamW betas=(0.9, 0.95)`, Stage 1 weight decay `0.05`, Stage 2 weight decay `0.02`, 10% interleaved LM replay every `10`th step, cosine LR schedule with linear warmup):

| Run | Parameters | Config `(d, l, ff)` | Initial Checkpoint (`sha256`) | Stage 1 LM (`batch=16`) | Stage 2 SFT (`batch=12`, replay `10%`) | Optimization Tokens `(pre / sft / replay)` | Best Checkpoint Step (selected by `val dialogue_all`) |
|---|---|---|---|---|---|---|---:|
| `v58-rec-5m` | `5,491,520` | `(320, 4, 832)` | `5m-v56-expC-base.pt` (`c3abf3bd...`, V5.6 800-step LM) | `0` (inherited 800) | `2,200` (`sft_lr 6e-4 -> 4e-5`, eval `/400`) | `0` / `756,679` / `116,194` | Step **`2,000`** (`0.2821` loss) |
| `v58-rec-10m` | `9,638,016` | `(384, 5, 1024)` | `10m-transferred.pt` (`44d2d772...`) | `800` (`pre_lr 1.2e-3 -> 1.2e-4`, `445.9s`) | `2,000` (`sft_lr 4.5e-4 -> 4e-5`, eval `/200`) | `559,732` / `686,445` / `105,024` | Step **`1,800`** (`0.3121` loss) |
| **`v58-rec-20m`** | **`19,732,992`** | **`(512, 6, 1344)`** | `20m-transferred.pt` (`0ea2a458...`) | **`800`** (`pre_lr 1.0e-3 -> 1.0e-4`, `743.8s`) | **`1,800`** (`sft_lr 3.0e-4 -> 4e-5`, eval `/200`) | **`559,732` / `617,928` / `94,718`** | **Step `1,400`** (`0.2810` loss) |

### Saved Checkpoint SHA-256 Registry (`D:\Codex\2026-12-02\ha\work\v58-recovery\`)
- `model-5m/v58-rec-5m-best.pt` (`21,977,129` B): `6a155d5fb2bc448e93404df0bef46a90aa1fa07e4425225939af15477310d980`
- `model-5m/v58-rec-5m-final.pt` (`21,977,165` B): `16c126b9f4522d186fe2ac7bd38cd2a8ab77668b7ee07a334386234cf6a7837e`
- `model-10m/v58-rec-10m-base.pt` (`38,565,687` B): `b21e81fc95f6f1c88a856aa73282645dce3e9fc97d063839fa0921c3199e90c3`
- `model-10m/v58-rec-10m-best.pt` (`38,565,687` B): `2f7ba61031fa5f3f0ed09cc099289e1a27ee7b48cbfe3109b9ec9be00f9c2444`
- `model-10m/v58-rec-10m-final.pt` (`38,565,730` B): `a8f35d60bda1ce09f58fac46bdca600fae3dd7307dd7ab3dcb1e0f35d1cb9c34`
- `model-20m/v58-rec-20m-base.pt` (`78,948,065` B): `023f322a7f688e8babc0c86736d80ba6b0be7bfff04a7275c60f57c960f6d0ab`
- `model-20m/v58-rec-20m-best.pt` (`78,948,065` B): `49fc1933c4bcd38416526561a7368862e45f0dd6f2c84709f67843dcf0691367`
- `model-20m/v58-rec-20m-final.pt` (`78,948,115` B): `b1ff90fc7836acf4f1826febc9f4a9b2b3fa0aa2e42cb0a1d0c1cc0526c18b3c`

---

## 3. Full `v58-rec-20m` Learning Curve (`v58-rec-20m-loss.jsonl`)

### Stage 1: LM Pretraining (`pre_data = 7,844` rows, `lr = 1.0e-3` cosine)
| LM Step | LR | Train Loss | Elapsed (s) |
|---:|---:|---:|---:|
| `1` | `1.7e-5` | `7.5105` | `0.9` |
| `100` | `9.94e-4` | `5.6383` | `94.1` |
| `200` | `9.24e-4` | `5.0866` | `183.6` |
| `300` | `7.88e-4` | `4.8308` | `278.9` |
| `400` | `6.09e-4` | `4.6426` | `373.1` |
| `500` | `4.20e-4` | `4.4412` | `466.1` |
| `600` | `2.54e-4` | `4.3013` | `558.4` |
| `700` | `1.41e-4` | `4.1694` | `650.8` |
| `800` | `1.00e-4` | `4.1135` | `743.8` |

Stage 1 `lm_eval` after 800 steps: `text` (`400` rows) PPL = **`76.64`** (`tfAcc = 18.07%`, vs `10M` `79.81` / `17.33%` and `5M expC` `95.88` / `14.90%`).

### Stage 2: Balanced SFT + Replay (`sft_lr = 3.0e-4` cosine, `eval_every = 200`)
| SFT Step | LR | Train Loss | `text_400` PPL | `dialogue_all_88` PPL (`tfAcc`) | `v55_general_14` PPL | `v56_sol_typed_12` PPL | `v56_neon_sealed_24` PPL | `v57_unseen_pairs` PPL (`tfAcc`) | Note |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `200` | `2.97e-4` | `1.7508` | `168.45` | `3.90` (`71.56%`) | `16.17` | `6.38` | `5.99` | `3.08` (`76.43%`) | - |
| `400` | `2.79e-4` | `0.5532` | `188.42` | `1.75` (`87.08%`) | `9.65` | `1.99` | `2.65` | `1.39` (`91.25%`) | - |
| `600` | `2.46e-4` | `0.2799` | `166.32` | `1.53` (`90.59%`) | `10.14` | `1.58` | `2.01` | `1.24` (`94.14%`) | - |
| `800` | `2.03e-4` | `0.1887` | `147.61` | `1.44` (`91.81%`) | `11.33` | `1.27` | `1.76` | `1.20` (`94.75%`) | - |
| `1,000` | `1.56e-4` | `0.1264` | `131.16` | `1.38` (`92.56%`) | `9.58` | `1.28` | `1.70` | `1.15` (`95.78%`) | - |
| `1,200` | `1.11e-4` | `0.0977` | `123.33` | `1.35` (`93.33%`) | `9.40` | `1.24` | `1.60` | `1.13` (`96.08%`) | - |
| **`1,400`** | `7.3e-5` | `0.0655` | **`115.60`** | **`1.32` (`93.94%`)** | **`9.45`** | **`1.16`** | **`1.52`** | **`1.12` (`96.69%`)** | **SELECTED (`best.pt`)** |
| `1,600` | `4.9e-5` | `0.0508` | `111.55` | `1.34` (`93.61%`) | `10.16` | `1.16` | `1.53` | `1.13` (`96.43%`) | slight dialogue val rise |
| `1,800` | `4.0e-5` | `0.0463` | `108.30` | `1.33` (`93.78%`) | `10.55` | `1.15` | `1.50` | `1.13` (`96.39%`) | skipped by val selector |

Validation-based checkpoint selection cleanly picked **step `1,400`** (`tokenLoss = 0.2810`), capturing peak open-dialogue generalization (`v55_general_14 = 9.45`, `dialogue_all = 1.32`, `v57_unseen_pairs = 1.12`) before steps `1,600-1,800` started overfitting `v55_general_14` (`9.45 -> 10.55`).

---

## 4. Cross-Scale Validation Comparison (`V5.6` vs `Sol 20M` vs `5M` -> `10M` -> `20M`)

| Validation Metric | V5.6 (`5m-expC-notchr`) | Sol `v58-20m` (200 SFT, 611 skip) | `v58-rec-5m` (`5.49M`, step 2000) | `v58-rec-10m` (`9.64M`, step 1800) | **`v58-rec-20m` (`19.73M`, step 1400)** |
|---|---:|---:|---:|---:|---:|
| `sftSkipped` / `valSkipped` | `0` / `0` | `611` / `11` | **`0` / `0`** | **`0` / `0`** | **`0` / `0`** |
| `lmEval text_400` PPL (`tfAcc`) | `95.88` (expC `14.90%`) | `255.42` (`6.25%`) | - | `79.81` (`17.33%`) | **`76.64` (`18.07%`)** |
| `udOfficialTestEval` (`398`) PPL | `132.23` (`12.67%`) | `360.41` (`5.96%`) | `132.03` (`12.93%`) | `115.12` (`14.31%`) | **`113.66` (`14.81%`)** |
| `text_400` final PPL (`tfAcc`) | `135.38` (`12.61%`) | `362.52` (`5.92%`) | `135.42` (`13.03%`) | `116.09` (`14.88%`) | **`115.60` (`14.92%`)** |
| `dialogue_all` PPL (`tfAcc`) | `2.42` (`50`r, `85.18%`) | `39.16` (`79`r, `28.56%`) | `1.33` (`88`r, `94.02%`) | `1.37` (`88`r, `93.47%`) | **`1.32` (`88`r, `93.94%`)** |
| `v55_general_14` PPL (`tfAcc`) | `13.18` (`58.64%`) | `71.35` (`23.56%`) | `11.57` (`61.26%`) | `9.96` (`60.21%`) | **`9.45` (`61.78%`)** |
| `v56_sol_typed_12` PPL (`tfAcc`) | `1.71` (`89.53%`) | `26.11` (`30.81%`) | `1.30` (`92.44%`) | `1.36` (`91.28%`) | **`1.16` (`95.35%`)** |
| `v56_neon_sealed_24` PPL (`tfAcc`) | `1.59` (`92.12%`) | `48.00` (`26.85%`) | `1.52` (`92.93%`) | `1.58` (`91.96%`) | **`1.52` (`91.80%`)** |
| `v57_unseen_pairs` (`38`) PPL (`tfAcc`) | N/A | N/A | **`1.10`** (`96.77%`) | `1.14` (`96.39%`) | `1.12` (`96.69%`) |
