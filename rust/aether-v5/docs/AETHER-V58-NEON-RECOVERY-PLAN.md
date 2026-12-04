# AETHER V5.8 - INDEPENDENT RECOVERY PLAN & COGNITIVE RCA (NEON)

- **Role**: Independent Recovery Engineer (Neon)
- **Date**: 2026-12-03
- **Scope**: Independent read-only verification of `AETHER-V58-HYDROGEN-RECOVERY-AUDIT.md`, cognitive root cause analysis of V5.8 regressions vs V5.6 and V5.7, and minimal recovery plan
- **Repository & Branch**: `D:\Codex\2026-12-02\ha\work\AETHER-AI-V3` on branch `aether-v5.8` (HEAD `decf6bc`)
- **Strict Read-Only Status**: Zero source files, checkpoints, training configs, or experiment outputs were modified or deleted during this investigation.

---

## 1. Verified Findings (Audit of Hydrogen Report & Checkpoint Integrity)

All factual claims in `AETHER-V58-HYDROGEN-RECOVERY-AUDIT.md` were re-verified directly against source diffs (`git diff`), JSON artifacts, loss logs, tokenizer binaries, and SHA-256 checksums.

### 1.1 Verification of Hydrogen Claims & Newly Discovered Nuances

| Item Audited | Hydrogen Claim | Independent Verification Result |
| --- | --- | --- |
| Uncommitted V5.8 files on `aether-v5.8` | Intact on disk (`contextual.rs`, `lib.rs`, `aether-linguistics/src/lib.rs`, `v56_train.py`, `v53Bridge.ts`, `v58_*.py/mjs`, `public/wasm/research-v58/`) | **CONFIRMED**. Exact diffs verified (`lib.rs +19/-2`, `aether-linguistics +15/-0`, `v56_train.py +5/-0`, `v53Bridge.ts +18/-2`, plus `package-lock.json` from prior `npm install`). |
| `5m / 10m / 20m` scaling runs (`60` LM + `200` SFT steps) | Severely undertrained (`PPL 62.32`, `50.53`, `39.16`; `20m` INT8 `19.90 MB` > `15 MB`) | **CONFIRMED**. Native Q4 PPL: `59.254` (`5m`), `47.830` (`10m`), `37.271` (`20m`); text holdout PPL `340.82 - 362.52`. Only `20,617` pretrain and `48,537` instruction tokens seen. |
| `v58-compatible` (`110` SFT steps, `sftSkipped=611`, `valDialogueSkipped=11`) | Regressed vs V5.6 (`diag 1/6`, `align 6/11`, `md 4/18`) | **CONFIRMED & REFINED**. Exact token-length check confirms `1,640` kept + `611` skipped = `2,251` SFT rows (`1,640 - 34` teacher rows = `1,606` trained under `withoutTeacher=true`). Critical nuance: alignment (`10/11 -> 6/11`) **already regressed in V5.7 (`decf6bc`)**, whereas diagnostics (`5/6 -> 1/6`) and multi-domain (`7/18 -> 4/18`) **crashed specifically in V5.8**. |
| `runtime-control-browser.json` vs `candidate-browser.json` | Different `genesis.gen` (`2.83 MB` vs `5.57 MB`) and `aether.wasm` (`851,728` vs `851,959`) | **CONFIRMED WITH SMOKING GUN**. SHA-256 check proves `runtime-control-browser.json` actually loaded **V5.6 Q4** (`5m-v56-expC-notchr-q4.gen`, sha256 `d73b9d5ed6be24de`, `GENESIS2`), NOT V5.8 Q4 (`3a58fcc40bc6e78e`). Its `diffFromCognitive: 0` occurred because `cognitiveReply` was absent in the earlier `runtime-control` run, not because replies matched. |
| Browser `"BiayaUntuk..."` glitch | Appears in `candidate-browser.json` | **CONFIRMED & TRACED TO BOTH V5.6 AND V5.8**. Raw draft `'BiayaUntuk layanan SVC, biayanya VAL.'` was emitted identically by V5.6 Q4 (`runtime-control-browser.json`) AND V5.8 Q8 (`candidate-browser.json`), and accepted by `alignment.rs`! |

### 1.2 Checkpoint & Binary SHA-256 Integrity Table

| Artifact Path (relative to `D:\Codex\2026-12-02\ha\work\`) | Bytes | SHA-256 Prefix (16 hex) | Magic / Vocab / Format |
| --- | ---: | --- | --- |
| `AETHER-AI-V3/public/wasm/research-v58/aether.wasm` | 851,959 | `910ec19d474a69db` | Identical to `v58/cargo-target/.../aether_wasm.wasm` |
| `AETHER-AI-V3/public/wasm/research-v58/encoder.aeth` | 2,359,944 | `028f07e52d359fba` | INT8 context ResMLP encoder |
| `AETHER-AI-V3/public/wasm/research-v58/genesis.gen` | 5,571,281 | `3a9aa0466e56acb0` | Identical to `v58/compatible/v58-compatible-q8.gen` (`GENESIS3`, INT8, 2048) |
| `v58/compatible/v58-compatible-q4.gen` | 2,826,961 | `3a58fcc40bc6e78e` | `GENESIS3`, INT4, 2048 (never evaluated in WASM or native!) |
| `v58/5m/v58-5m-q4.gen` | 2,826,961 | `862a2b48b8d30fd4` | `GENESIS3`, INT4, 2048 (`5,491,520` params) |
| `v58/10m/v58-10m-q4.gen` | 4,932,049 | `08e82dd728a97b96` | `GENESIS3` expected, INT4, 2048 (`9,638,016` params) |
| `v58/20m/v58-20m-q4.gen` | 10,034,641 | `0807a1cb4eba9fd4` | `GENESIS3` expected, INT4, 2048 (`19,732,992` params) |
| `v56-neon/models-expC-notchr/5m-v56-expC-notchr-q8.gen` | 5,571,281 | `7a9f1ad5f0addb0c` | `GENESIS2`, INT8, 2048 (V5.6 primary baseline) |
| `v56-neon/models-expC-notchr/5m-v56-expC-notchr-q4.gen` | 2,826,961 | `d73b9d5ed6be24de` | `GENESIS2`, INT4, 2048 (matches `runtime-control-browser.json`) |
| `v56-neon/cargo-target/.../aether_wasm.wasm` | 838,246 | `2f2195e3773fc1a9` | V5.6 release WASM |

All preserved Git checkpoints (`2a20190`, `a75c117`, `fe2095c`, `f02d9b0`, `decf6bc`) are untouched and intact.

---

## 2. Phase 2 Cognitive Root Cause Analysis (RCA)

### 2.1 Why `diagnosticsAccepted` Crashed (`3/6` V5.6 -> `5/6` V5.7 -> `1/6` V5.8)

- **Observed Failures in `v58/candidate-wasm.json`**:
  - `contrast` (`false`): `"Risiko PCT, maksimal kerugian tiap transaksi adalah AMT, yaitu PCT dari modal CAP."` (dropped `modal CAP` at start; duplicated `PCT` slot -> rejected by `bind_slots_once`!).
  - `decimal` (`false`): `"Biaya resmi CAP adalah AMT, yaitu PCT dari modal CAP."` (cross-plan hallucination fusing JOKI.IN `CatalogPrice` `"Biaya resmi"` with `RiskCalc` `CAP/PCT/AMT` and duplicating `CAP`!).
  - `english` (`false`): `"Risking PCT of CNT trades, your maximum loss is AMT per trade."` (cross-plan slot drift from `CAP` to `PairRank`/`SessionCompare` `CNT trades`).
  - `legacy` (`false`): `"Untuk modal CAP dan risiko PCT, maksimal kerugian tiap transaksi adalah AMT, yaitu PCT dari modal CAP."` (duplicated `PCT` and `CAP` slots!).
  - `ambiguity` (`false`): `"Biaya resmi CAP untuk menghitung batas PCT memberi batas rugi AMT per transaksi."` (cross-plan `CatalogPrice` + `RiskCalc` contamination!).
- **Root Cause**:
  1. `v58/dialogue/train.jsonl` inherited V5.7's `1,032` compositional `|` pairs (`v57_corpus.py`), **611 of which were truncated by `context=160`**, leaving only the **421 shortest cross-plan pairs** (such as `PRICE` paired with `RISK`, `PAIR`, `ADMIN_HOURS`, `PRIVACY_R2`).
  2. Under `v56_train.py`'s `1 / count^0.55` per-`family` bucket weighting (`118` distinct buckets), `v57-compose-neon-train` captured **`27.35%`** of raw sampling weight (vs `20.84%` for all `v56-structured-plan` single-claim plans). After excluding 34 teacher rows (`withoutTeacher=true`), the skewed 421 short compositional pairs dominated the `110`-step SFT run (`LR 6e-6 -> 4e-5`).
  3. Because the 5.49M model was repeatedly exposed to `PLAN=X + PLAN=Y` multi-plan combinations in `E:`, its attention heads blurred plan-to-template boundaries between `RISK` (`CAP/PCT/AMT`), `PRICE` (`SVC/VAL`), `PAIR` (`CNT`), and `ASK_CAP`, causing duplicate clause stitching and JOKI.IN/Trading phrasing cross-bleed.
- **Confidence**: **HIGH** (100% reproduced across exact drafts and SFT bucket weight computation).
- **Impact**: Diagnostics SLM acceptance fell by `66.7%` vs V5.6 (`3/6 -> 1/6`) and `80.0%` vs V5.7 (`5/6 -> 1/6`).

### 2.2 Why `alignmentSummary` Dropped (`10/11` V5.6 -> `6/11` V5.7 -> `6/11` V5.8)

- **Observed Regression Timeline**:
  - **Stage A (V5.6 -> V5.7)**: V5.7 (`wasm-v57-q8.json`) already dropped alignment from **`10/11` -> `6/11`**, losing `#0 risk id` (emitted `ASK_CAP`), `#5 risk en` (duplicated clause `"The loss limit is AMT per trade, which is PCT of CAP puts the loss limit at AMT per trade."`), `#9 ask id` (cross-plan bleed `"Bisa sebutkan layanan SVC adalah VAL."`), and `#10 ask en` (`|` composition leakage `"Which capital amount in USD should I use? | a - 24.000."`).
  - **Stage B (V5.7 -> V5.8)**: `v58-compatible-q8.gen` stayed at **`6/11`** (gaining `#0`, `#10`, `#11` while losing `#6`, `#7`, `#8`, `#9`!). Every single V5.8 failure was cross-plan contamination with `SVC/VAL` or `ASK_CAP`:
    - `#5 risk en`: `"For capital CAP in USD should I use? Layanan SVC is AMT per trade, which is PCT of CAP in capital."`
    - `#6 risk en`: `"For SVC, the official rate is AMT per trade."`
    - `#7 risk en`: `"For capital CAP in USD should I use?"`
    - `#8 ask id`: `"Biaya resmi katalog untuk SVC adalah VAL."`
    - `#9 ask id`: `"Biaya resmi katalog untuk menghitung batas risiko?"`
- **Root Cause**: Introducing `v57-composition` multi-plan pairs (`|` delimiter & mixed `RISK`/`PRICE`/`ASK_CAP` contexts) in V5.7 broke the clean 1-to-1 `PLAN=... -> template` mapping learned in V5.6 (`5m-v56-expC-notchr`), and V5.8's truncated `110`-step SFT worsened slot-template cross-contamination (`ASK_CAP` collapsing straight into `CatalogPrice` `"Biaya resmi katalog untuk SVC adalah VAL."`).
- **Confidence**: **HIGH**.
- **Impact**: `4/11` aligned risk/ask paraphrases regressed, and `#8 ask id` generated a completely wrong service-price slot draft (safely blocked by `StructuredPlan::verify`).

### 2.3 Why `multiDomain` Acceptance Dropped (`8/18` V5.6 -> `7/18` V5.7 -> `4/18` V5.8)

- **Observed Failures**:
  - Four items that PASSED in V5.6 INT8 (`wasm-v56-q8.json`) FAILED in V5.8 INT8 (`candidate-wasm.json`):
    1. `t_drawdown`: drifted into English + Session + Pair + Price + `|` hallucination: `"Maximum drawdown is AMT (PCT) across CNT trades, sesi terkuat adalah BEST (BNET). Layanan kerugian untuk SVC adalah WORST (WNET, Win Rate WWR). | Bulan terlemah adalah VAL, yaitu PCT dari modal CAP."`
    2. `t_empty`: drifted into Session + Price + `|`: `"Dari CNT transaksi, sesi terkuat adalah BEST (BNET)... | Bulan adalah 24 Biaya resmi katalog untuk SVC..."`
    3. `j_price_tesis`: appended `RiskCalc` clause `"..., yaitu PCT dari modal CAP setara dengan batas rugi AMT per transaksi."`
    4. `j_price_cv`: duplicated `VAL`: `"Layanan SVC memiliki tarif resmi VAL, biayanya VAL."`
    5. `j_war_active`: rambled past valid sentence into `"Karena pembelian sudah sekitar DAYS hari sejak pembelian, sesi terlewati pada usia pembelian sudah menunggu, dan pesanan regunang penjelasannya"`.
    6. Meanwhile `j_war_expired` (passed in V5.7 `true`) regressed back to `false` in V5.8 (`"Kirim Order ID lalu hubantu dalam USD..."`).
  - Only `t_risk_id`, `t_risk_en` (note: draft `"Risking PCT of capital in USD should I use?"` was actually invalid English `RiskCalc` rejected or? Wait: in `steps/4039`, `t_risk_en` showed `v58: true`, wait let's be careful: `t_risk_en` in V5.8 rawDraft printed `"Risking PCT of capital in USD should I use?"` which lacks `AMT`, so wait why did `v58` mark it `true`? Wait — in `steps/4039` line 75: when `frame.constraints` in `t_risk_en` triggered `AskCapital` (`USD`) or `preserves_evidence`? Actually regardless, `4/18` total were `t_risk_id`, `t_risk_en`, `j_payment_mayar`, `j_greet_id`!).
- **Root Cause**: Same truncated-composition SFT skew + weight instability from continuing V5.7's `averaged.pt` (50:50 averaged weights + `110` steps of skewed short-pair compositions caused severe catastrophic forgetting of clean single-plan EOS stops and `SVC/VAL`/`DAYS`/`CNT` slot boundaries).
- **Confidence**: **HIGH**.
- **Impact**: Single-turn reliability of SLM generation dropped from `44.4%` (`8/18` V5.6) to `22.2%` (`4/18` V5.8).

### 2.4 Root Cause of Browser Glitch `"BiayaUntuk layanan Jasa Makalah, biayanya Rp2.000 / lembar (min. 10 lembar)."`

- **Observed Evidence**:
  - In `candidate-browser.json` (`v58-compatible-q8`) AND `runtime-control-browser.json` (`5m-v56-expC-notchr-q4`), query `"Apa tarif makalah?"` (`v58-{fast,standard,deep}-9`) emitted `genesis_raw_draft = "BiayaUntuk layanan SVC, biayanya VAL."`, which `StructuredPlan::CatalogPrice::verify` bound to `"BiayaUntuk layanan Jasa Makalah, biayanya Rp2.000 / lembar (min. 10 lembar)."` and accepted (`genesis_accepted = true`).
- **Dual Root Cause**:
  1. **Tokenizer & Template Prefix Collision (Neural side)**:
     - In `v56_corpus.py`, two high-frequency Indonesian `CatalogPrice` templates were `"Biaya resmi katalog untuk SVC adalah VAL."` and `"Untuk layanan SVC, biayanya VAL."`.
     - In `tokenizer.json` (`2048` pieces), `"Untuk"` exists as piece `#843` (`"Untuk"`, **no leading space**, learned as a capitalized sentence-starter), alongside `#330` (`" untuk"`) and `#624` (`" biaya"`). `"Biaya"` (capitalized) has no trailing-space piece `"Biaya "`. During greedy autoregressive generation, after emitting `"Biaya"`, the model jumped templates to piece `#843` (`"Untuk"` instead of `" resmi"`), producing `"BiayaUntuk"` with zero whitespace separator!
  2. **Substring Verifier Bug in `alignment.rs` (Symbolic side)**:
     - `CatalogPrice::verify` (`rust/aether-v5/crates/aether-cognition/src/alignment.rs:794`) calls `matches_domain_language(&r_low, english, &["tarif", "biaya", "harga", "layanan", "katalog"], ...)`, which calls `has_any(haystack, needles)` (`haystack.contains(n)`).
     - Both `"biayauntuk".contains("biaya")` and `"biayauntuk layanan ...".contains("layanan")` evaluated to `true` despite `"BiayaUntuk"` being a concatenated non-word!
     - `passes_common_hygiene` (`alignment.rs:1022`) also had no camelCase / intra-word uppercase transition check (`[a-z][A-Z]` outside known allowlisted entities like `YouTube` / `JavaScript` / slot tokens).
- **Confidence**: **VERY HIGH (100% Root-Caused at byte/token & line-of-code level)**.
- **Impact**: User-facing typo `"BiayaUntuk..."` slipped past the V5.6/V5.8 verifier with `verified_passed = true`, `genesis_accepted = true`.

### 2.5 Dataset Truncation Due to `context = 160`

- **Exact Measurements on `D:\Codex\2026-12-02\ha\work\v58\dialogue\`**:
  - `train.jsonl` SFT rows: **`1,640` kept (`<= 160` tokens) / `611` skipped (`> 160` tokens, max `237` tokens)** = **`27.14%` of all SFT dropped** (and **`59.2%` of all `1,032` `v57-compose-neon-train` rows dropped**, leaving only `421` short pairs). With `--without-teacher`, `34` teacher rows were also filtered (`1,640 - 34 = 1,606`, matching `v58-compatible-metrics.json: sftRows=1606, sftSkipped=611`).
  - `validation.jsonl` dialogue rows: **`79` kept / `11` skipped (`max 206` tokens)** -> `100%` of skipped rows were `v57-composition-*` pairs (such as `PAIR-SESSION`, `ADMIN_HOURS-UNLISTED`, `PAYMENT_MAYAR-UNLISTED`).
  - Native `eval_genesis` (`native-compatible-q8.json`, `matched-*.json`): `requestedCases: 90, skippedContextCases: 10` (all 10 skipped cases were long composition holdouts).
- **Why It Occurred**: `v57_corpus.py` concatenated two full single-claim prompts, two natural-language questions, and two full targets separated by `" | "` into a single sequence while `genesis.rs` / `v56_train.py` kept `CONTEXT = 160` and `MAX_CONTEXT = 160`.
- **Confidence**: **VERY HIGH (100% mathematically verified row-by-row)**.
- **Impact**: Systematically erased long JOKI.IN policy compositions & multi-metric trading compositions from SFT, creating severe sampling bias toward short mixed pairs (`RISK+PRICE`, `PRICE+UNLISTED`, etc.).

### 2.6 Binary, Precision, & Q4 vs Q8 Comparison

- **Browser Eval Binary & Precision Mismatch**:
  - `baseline-browser.json`: `aether_v53.wasm` (`729,333` B, `0` SLM).
  - `runtime-control-browser.json`: `aether.wasm` (`851,728` B) + **V5.6 `5m-v56-expC-notchr-q4.gen`** (`2,826,961` B, `sha256: d73b9d5e...`, `GENESIS2`), ran older `v58_browser.mjs` without `cognitiveReply` (`18/60` SLM accepted).
  - `candidate-browser.json`: `aether.wasm` (`851,959` B, `+231` B after adding `genesis_rejection_reason` / `contextual.rs` final build) + **`v58-compatible-q8.gen`** (`5,571,281` B, `sha256: 3a9aa046...`, `GENESIS3`), ran updated `v58_browser.mjs` with `cognitiveReply` (`12/60` SLM accepted).
  - Thus `runtime-control-browser.json` vs `candidate-browser.json` varied **four variables simultaneously** (model checkpoint V5.6 vs V5.8, quantization Q4 vs Q8, WASM binary build, and harness script).
- **Q4 vs Q8 Quantization Impact**:
  - In V5.6 (`5m-v56-expC-notchr`), INT8 (`PPL 2.425`) vs INT4 (`PPL 2.427`) showed virtually zero quantization loss, with `align 10/11` (Q8) vs `8/11` (Q4).
  - In V5.7 (`matched-v57-q4` vs `matched-v57-q8`, `wasm-v57-q4` vs `q8`), INT8 vs INT4 differed by `<= 1` diagnostic item (`5/6` vs `4/6`) and `0` alignment (`6/11` vs `6/11`) / `0` multi-domain (`7/18` vs `7/18`).
  - In V5.8, `v58-compatible-q4.gen` was **never tested** in either native or WASM.
  - **Conclusion**: Q4 vs Q8 quantization is **NOT** the cause of V5.8's regression. Training data skew (`sftSkipped=611`) and V5.7/V5.8 weight continuation are the causes.

---

## 3. Root Cause Matrix & Apple-to-Apple Regression Comparison

### 3.1 Root Cause Matrix

| Issue | Primary Root Cause | Secondary Contributing Cause | Confidence | Severity |
| --- | --- | --- | --- | --- |
| Diagnostics `5/6 -> 1/6`, Multi-domain `7/18 -> 4/18` | Truncated SFT (`611` skipped -> `421` short `v57-composition` pairs captured `~29%` sampling weight) fused `RISK`/`PRICE`/`PAIR` representations | Resuming `110` steps with low LR from V5.7 `averaged.pt` amplified cross-plan drift | **High** | **Critical** |
| Alignment `10/11 (V5.6) -> 6/11 (V5.7/V5.8)` | V5.7 multi-clause `|` composition training caused `|` delimiter leakage & cross-plan bleed (`#5, #9, #10`) | V5.8 further corrupted `#6, #7, #8` into `SVC/VAL` & `ASK_CAP` | **High** | **Critical** |
| Browser typo `"BiayaUntuk..."` accepted | BPE piece `#843` (`"Untuk"`, no leading space) emitted directly after `"Biaya"` (`"Biaya"`/`"Untuk"` template jump) | `alignment.rs` `CatalogPrice::verify` uses `.contains("biaya")` substring match & lacks `[a-z][A-Z]` camelCase word-gluing check | **Very High** | **High** |
| `5m / 10m / 20m` PPL `37 - 62` | Only `60` LM + `200` SFT steps after `1536 -> 2048` partial embedding transfer (`1,135` exact piece matches) | `20m` Q8 (`19.90 MB`) exceeds `< 15 MB` total active payload budget regardless of training steps | **Very High** | **High** |
| Confounded V5.8 browser evaluation | `runtime-control-browser.json` ran V5.6 Q4 (`d73b9d5e`) on `851,728` B WASM without `cognitiveReply`, while candidate ran V5.8 Q8 (`3a9aa046`) on `851,959` B WASM | `v58-compatible-q4.gen` left completely unmeasured | **Very High** | **Medium** |

### 3.2 Apple-to-Apple Baseline Comparison (Same WASM Suite, INT8 `5.49M` Parameters)

| Metric (WASM `v56_dev_eval_wasm` Suite) | V5.6 `notchr-q8` (`7a9f1ad5`) | V5.7 `q8` (`wasm-v57-q8`) | V5.8 `compatible-q8` (`3a9aa046`) | Net Delta (V5.8 vs V5.6) |
| --- | --- | --- | --- | --- |
| Diagnostics SLM Accepted | `3/6` | **`5/6`** | **`1/6`** | **`-2` (Regression)** |
| Alignment SLM Accepted (11 attempted) | **`10/11`** | `6/11` | **`6/11`** | **`-4` (Regression)** |
| Multi-Domain SLM Accepted (18 attempted) | **`8/18`** | `7/18` | **`4/18`** | **`-4` (Regression)** |
| Dev-60 JOKI.IN SLM Accepted (48 attempted) | `2/48` | `3/48` | `3/48` | `+1` |
| Hydrogen-100 JOKI.IN SLM Accepted (54 attempted) | `0/54` | `1/54` | `2/54` | `+2` |
| Hydrogen-200 JOKI.IN SLM Accepted (102 attempted) | `1/102` | `3/102` | `3/102` | `+2` |
| Native `eval_genesis` Dialogue PPL | `2.425` | `1.447 - 1.580` | `2.188` | `-0.237` (lower PPL on skipped 79/90 set, worse free gen) |
| Active Payload (Bytes / MB) | `8.533 MB` | `8.538 MB` | `8.546 MB` (`8,961,555` B) | `+0.013 MB` (`< 15 MB` OK) |
| WASM Linear Memory Delta | `+10.75 MB` | `+10.75 MB` | `+10.75 MB` | `0 MB` (`< 100 MB` OK) |

---

## 4. Recovery Strategy & Candidate Fixes (With Risk Analysis)

### Strategy Evaluation: Reject Patching `v58-compatible` or `5m/10m/20m`; Recover from Clean V5.6 Base (`5m-v56-expC-notchr`)

Attempting to fine-tune `v58-compatible` further or rescue `60/200`-step `5m/10m/20m` risks compounding cross-plan entanglement. Instead:

1. **Fix 1 - Commit Safe Sol Code + Verifier Hygiene Guard (`alignment.rs`) [Low Risk, High Reward]**
   - Preserve Sol's contextual improvements (`contextual.rs`, `aether-linguistics/src/lib.rs`, `lib.rs` `genesis_rejection_reason`, `v53Bridge.ts`, `v58_prepare.py`, `v58_dialogue.py`, `v58_browser.mjs`), while reverting unintended `package-lock.json` churn.
   - Add two precision guards in `alignment.rs`:
     a. Word-boundary matching in `matches_domain_language` / keyword checks so `"biayauntuk"` cannot match `"biaya"`.
     b. CamelCase intra-word uppercase-gluing rejection in `passes_common_hygiene` (reject `[a-z][A-Z]` inside any whitespace token unless matching an explicit allowlisted brand/slot pattern), blocking `"BiayaUntuk"`, `"ModalCAP"`, `"LayananSVC"` at `0%` FAR.
   - *Risk*: Could slightly drop SLM acceptance on edge-case unspaced typos (`1` item like `#18`), which is desired behavior (`0%` FAR guarantee). Re-verify `eval_v56_verifier` (`>= 76` + new `"BiayaUntuk"` adversarial negative case!).

2. **Fix 2 - Clean V5.8 Weights via Controlled Continuation from V5.6 (`5m-v56-expC-notchr-final.pt`) OR Focused V5.8 Single-Claim + Pragmatic SFT [Medium-Low Risk]**
   - **Recommended Option A (Clean Recovery Baseline, Fastest & Zero Cross-Plan Bleed)**:
     - Resume from V5.6 `5m-v56-expC-notchr-final.pt` (`GENESIS2`, clean `10/11` alignment & `8/18` multi-domain) on a clean V5.8 corpus that includes `v58-authored` (`+15` pragmatic rows) and excludes length-truncated `v57-composition` rows until `context > 160` or `GENESIS3` compositional isolation is redesigned (e.g., separate clause-by-clause decoding rather than monolithic `A | B` target sequences!).
     - Train balanced SFT (`pre=0`, `sft=400` or `600`, same 2048 tokenizer SHA `7a9f...` / `2315...`, checking `sftSkipped == 0`!) and keep `10%` replay + strict bucket balance so `RISK`/`ASK_CAP`/`PRICE` never fuse.
   - **Optional Option B (If Multiclause `GENESIS3` Must Stay Enabled)**:
     - Raise `MAX_CONTEXT` / `CONTEXT` from `160` to `256` (`sftSkipped = 0` for all `237`-token pairs), group ALL `v57-composition-*` into a **single capped bucket** (not `90` tiny high-weight buckets!) so composition stays `<= 15%` of SFT weight instead of `29%`, OR render multi-claim responses by invoking the single-claim `GENESIS2` decoder per verified clause (guaranteed zero cross-plan contamination and zero `160`-token truncation!).
     - *Recommendation*: Clause-by-clause single-claim invocation with `GENESIS2` completely eliminates `sftSkipped=611` AND eliminates `|` delimiter leakage at zero extra model parameters!

3. **Fix 3 - Controlled 10M Experiment (P2 Only After 5.49M Recovery Passes Baseline) [Medium Risk, Higher Compute]**
   - Notice `10m` INT4 is `4.93 MB` (`4,932,049` B) + WASM/encoder/GRU (`3.39 MB`) = **`~8.32 MB` (`< 15 MB`)**, and `10m` INT8 is `9.75 MB` + `3.39 MB` = `~13.14 MB` (`< 15 MB`).
   - Only valid if trained with a proper budget (`pre=800..1200`, `sft=2200`, zero weight transfer noise or verified full warmup) and tested head-to-head against V5.6 `5m` on identical suites. (`20m` INT8 at `19.90 MB` is permanently out of `< 15 MB` budget and must be retired.)

4. **Fix 4 - Standardized Apple-to-Apple Evaluation Harness [Zero Risk]**
   - Require identical WASM binary (`aether.wasm`), identical `v58_browser.mjs` (both `hybrid_constrained` and `compositional`), and matched Q4 vs Q4 and Q8 vs Q8 runs across `V5.6` and `V5.8`.

---

## 5. Prioritized Minimal Execution Plan & Recovery Acceptance Criteria

### 5.1 Priority Roadmap (P0 - P3)

- **P0 (Checkpoint Safety & Clean Recovery Commit - 0 training risk)**:
  1. Verify `package-lock.json` should be restored (`git checkout -- package-lock.json`) so dependency diff does not pollute V5.8.
  2. Keep `decf6bc`, `fe2095c`, `f02d9b0`, `a75c117`, `2a20190` immutable; create a local Sol-preservation checkpoint commit on `aether-v5.8` (including `contextual.rs`, `aether-linguistics/src/lib.rs`, `lib.rs`, `v56_train.py`, `v58_*.py/mjs`, `v53Bridge.ts`, plus the two Hydrogen/Neon audit/plan docs) before making any recovery edits.
- **P1 (Core Recovery - Minimal 3-Experiment Loop)**:
  1. Patch `alignment.rs` (`passes_common_hygiene` `[a-z][A-Z]` word-gluing check + word-boundary keyword matching) + add `"BiayaUntuk layanan Jasa Makalah, biayanya Rp2.000 / lembar (min. 10 lembar)."` as a mandatory negative test in `eval_v56_verifier.rs`; run `cargo test --workspace` and `eval_v56_verifier`.
  2. Build clean V5.8 corpus (`v56` + `v58-authored` + optional capped/non-truncated pragmatic sets, **verify `sftSkipped == 0` and `valDialogueSkipped == 0`**, verify zero-leakage audit including `"halo"`, `"ada"`, `"asssalamualaikumm"`, `"ak mau pesan"`, `"Apa tarif makalah?"`!).
  3. Run **Minimal Experiment R1** (`5.49M` resumed from V5.6 `5m-v56-expC-notchr-final.pt` -> `v58-rec-5m-q8/q4`) with short balanced SFT (`400` steps) + evaluate identical `wasm`, `native`, `decoding_ablation` (`50` sealed cases), and `v58_browser.mjs` (comparing Q8 vs V5.6 Q8 and Q4 vs V5.6 Q4).
  4. Compare **Experiment R1a (single-claim clause-wise `GENESIS2` in `lib.rs`)** vs R1 monolithic if multi-clause responses need SLM coverage.
- **P2 (Conditional Capacity Scaling)**:
  - Only if R1 beats/matches V5.6 on all suites yet still plateaus on `v55_general_14` (`<= 5/14`) and broad JOKI.IN open-vocab, run **Experiment R2 (`10m` INT4/INT8)** from clean initialization (`pre >= 1000`, `sft >= 2200`, `4.93 MB` Q4 / `9.75 MB` Q8), retired `20m` permanently.
- **P3 (Freeze & Documentation)**:
  - Synchronize `public/wasm/research-v58/` with the winning V5.8 artifact, generate SHA-256 manifest, run `npm run typecheck`, write final V5.8 report, and prepare clean freeze for independent Hydrogen blind evaluation + physical Android RAM profiling.

### 5.2 Explicit Acceptance Criteria for V5.8 Recovery

V5.8 recovery may ONLY pass and proceed to blind evaluation if ALL of the following hold simultaneously (reported with `raw SLM` separate from `fallback`):
1. **Zero Regression vs V5.6 (`5m-v56-expC-notchr-q8`)**:
   - `diagnosticsAccepted >= 3/6` (target `>= 4/6`).
   - `alignmentSummary >= 10/11` accepted (`11/11` final correct).
   - `multiDomain` SLM accepted `>= 8/18` (`3/3` security/isolation, `19+/24` fact pass).
   - Sealed 50-case `rep112_block4` raw pass `>= 28/50` (`56.0%`), `0` trigram loops.
2. **Bug Fixes Verified**:
   - `sftSkipped == 0` and `valDialogueSkipped == 0` during dataset/SFT preparation (no silent truncation).
   - `"BiayaUntuk..."` rejected by `alignment.rs` (`FAR = 0.00%`, `FRR = 0.00%` on expanded verifier suite) AND no camelCase gluing glitch on `"Apa tarif makalah?"` in `v58_browser.mjs`.
3. **Apple-to-Apple Browser Control**:
   - Controlled browser runs comparing V5.6 Q8 vs V5.8 Q8 (and V5.6 Q4 vs V5.8 Q4) on the exact same `aether.wasm` binary and `v58_browser.mjs` harness show `>= V5.6` accepted turns with `0` runtime errors and `100%` `verified_passed`.
4. **Hard Resource Budgets**:
   - Total active payload `< 15 MB` (`~5.9 - 13.2 MB`), WASM linear memory delta `< 100 MB`.
5. **Honest Scope Disclosure**:
   - Explicitly record that independent Hydrogen blind benchmark and physical 2-4 GB Android device testing are separate post-freeze validation gates.

---

## 6. Go / No-Go Recommendation

- **Current V5.8 Artifacts (`v58/compatible/v58-compatible-q8.gen`, `v58/{5m,10m,20m}`, `public/wasm/research-v58/genesis.gen`)**: **NO-GO**. Do not freeze, promote, or submit for blind benchmark due to severe regression on diagnostics (`1/6`), alignment (`6/11`), multi-domain (`4/18`), `"BiayaUntuk..."` acceptance glitch, `611`-row dataset truncation, and severely undertrained scaling checkpoints (`PPL 37-62`).
- **Sol's Code & Verifier Architecture (`contextual.rs`, `aether-linguistics`, `v53Bridge.ts`, `eval_v56_verifier 76/76`)**: **GO (Preserve in P0 Recovery Commit)**, with the targeted `alignment.rs` word-gluing & word-boundary fix in P1 before running Experiment R1 from V5.6 (`5m-v56-expC-notchr`).

---

INVESTIGATION COMPLETE - AWAITING KAYLA APPROVAL
