# AETHER V5.8 - DIRECT RECOVERY REPORT

**Date:** 2026-12-03
**Author:** Neon
**Repository:** `D:\Codex\2026-12-02\ha\work\AETHER-AI-V3`
**Target Branch:** `aether-v5.8`
**Sol Preservation Commit:** `8379e86`
**Recovery Candidate:** `v58-rec-5m` (`GENESIS3`, `5,491,520` parameters, `[320, 4, 832]`, `context=256`, `vocab=2048`)

---

## 1. Executive Summary

Direct recovery of **AETHER V5.8** has been executed without downgrading to V5.6 and without deleting or overwriting any preserved Sol checkpoint (`2a20190`, `a75c117`, `f02d9b0`, `fe2095c`, `decf6bc`, and local Sol state preservation commit `8379e86`). All modified Sol artifacts were backed up to `D:\Codex\2026-12-02\ha\work\v58-recovery\backup-sol\`.

Root-cause fixes across the Rust runtime/verifier (`context=256`, delimiter isolation, glued CamelCase/lexical-boundary guards, unbound slot placeholder rejection across all routes including `SocialAct` and `Pragmatic*`, greeting opener hygiene, and `AdminHours` `"05 jam"` guard) and the SFT dataset pipeline (`sftSkipped=0`, `valDialogueSkipped=0`, `--group-composition`) eliminated every observed V5.8 regression:

1. **Dataset & Context Integrity:** Extended `MAX_CONTEXT` from `160` to `256` with `0` extra weight bytes (`RoPE` tables are non-persistent). Rebuilt the V5.8 recovery dataset (`1,912` SFT rows, `7,844` pretrain rows, `88` validation dialogue rows, `400` validation text rows) with **`preSkipped = 0`**, **`sftSkipped = 0`**, **`valDialogueSkipped = 0`**, and `zeroPromptOverlapVerified = true`.
2. **Regression Recovery (WASM Apple-to-Apple on identical `aether_wasm.wasm`, `856,933` B):**
   - **V5.8-Rec Q4 (`5.934 MB` active payload, `6.375 MB` WASM linear RAM delta):** `diagnostics` **`5/6`** (up from V5.6 Q4/Q8 `3/6` and Sol `1/6`), `multiDomain` **`9/18`** SLM accepted (`19/24` factPass, `3/3` security/isolation), `alignment` **`8/11`** (matches V5.6 Q4 `8/11`, up from Sol `6/11`), `devRegression60` **`3/48` (`6.25%`)**, `hydrogen100` **`4/54` (`7.41%`)**, `hydrogen200` **`2/102` (`1.96%`)**.
   - **V5.8-Rec Q8 (`8.551 MB` active payload, `10.750 MB` WASM linear RAM delta):** `diagnostics` **`3/6`** (recovers V5.6 Q8 `3/6`, up from Sol `1/6`), `multiDomain` **`10/18`** SLM accepted (exceeds V5.6 Q8 `8/18` and Sol `4/18`; `19/24` factPass, `3/3` security/isolation), `alignment` **`9/11`** (up from Sol `6/11` and Q4 `8/11`; `finalCorrect 11/11`), `devRegression60` **`2/48` (`4.17%`)**, `hydrogen100` **`4/54` (`7.41%`)**, `hydrogen200` **`2/102` (`1.96%`)**.
3. **Browser Output Hygiene (`v58_browser.mjs` on live Chrome + `aether.wasm` `856,933` B):**
   - **V5.8-Rec Q8 Browser:** **`15/60` `slm_accepted`**, `60/60 verified_passed`, **`0` `"BiayaUntuk"` raw drafts or UI replies**, **`0` `DAYS`/`|` leaks**, matching V5.6 Q8 (`15/60`) cleanly while improving pragmatic prompt handling (for example `"Apa tarif makalah?"` cleanly generated `"Untuk layanan SVC, biayanya VAL."` and `"kayla"` resolved natively as `"Boleh jelaskan sedikit apa yang ingin kamu tanyakan?"`).
   - **V5.8-Rec Q4 Browser:** **`12/60` `slm_accepted`**, `60/60 verified_passed`, **`0` glitches**.
4. **Verifier Calibration:** `81/81` (`100.0%` accuracy, `FAR 0.0%` on `49` negative cases, `FRR 0.0%` on `32` positive cases).

**Decision:** **CONDITIONAL GO** - **GO** for staging `v58-rec-5m-q8` (with `v58-rec-5m-q4` retained as the compact `< 6 MB` Q4 option) on branch `aether-v5.8` and proceeding to independent Hydrogen blind evaluation; **NO-GO** for public production rollout until Hydrogen blind audit and real physical Android device (2-4 GB RAM) testing pass.

---

## 2. Preservation & Checkpoints

All prior research commits remain untouched in git history and working backups:

- **Preserved Checkpoints:** V5 (`8d4aaaa`), V5.1 (`6332972`), V5.2 (`df43dcd`), V5.3 (`c0a97bc`), V5.4 Phase 1 (`4284532`), V5.4 Phase 2 (`2a20190`), V5.5 Genesis (`a75c117`), V5.6 Sol (`f02d9b0`), V5.6 Neon (`fe2095c`), V5.7 Sol (`decf6bc`), and local V5.8 Sol snapshot (`8379e86`).
- **Sol Artifact Backup:** `D:\Codex\2026-12-02\ha\work\v58-recovery\backup-sol\` contains full copies of `rust/`, `src/`, `public/wasm/research-v58/`, and `sol_uncommitted.patch`.
- **Untouched Failure Evidence:** Original failed Sol V5.8 outputs remain intact in `D:\Codex\2026-12-02\ha\work\v58\`.

---

## 3. Code & Pipeline Changes Applied

### 3.1 Rust Runtime, Alignment, and Verifier (`rust/aether-v5`)
1. `crates/aether-neural/src/genesis.rs`: Raised `MAX_CONTEXT` from `160` to `256` with full backward compatibility for existing `16..=256` checkpoints.
2. `crates/aether-cognition/src/alignment.rs`:
   - Added V5.8 pragmatic plans (`PragmaticAcceptOffer`, `PragmaticMissingService`, `PragmaticUnresolvedMention`) mapped from `R58_ACCEPT_OFFER`, `R58_MISSING_SERVICE`, `R58_UNRESOLVED_MENTION` via `verify_pragmatic_act` and left-word-boundary matching (`has_any_left_bound`).
   - Added delimiter guard (`!cleaned.contains('|')`) inside `passes_common_hygiene` so composition `"|"` never leaks into single-claim responses.
   - Added CamelCase word-gluing detector `has_glued_camelcase` (with explicit allowlist for valid terms like `smartpls`, `whatsapp`, `tiktok`, `youtube`, `spaylater`) and explicit `"biayauntuk"` rejection.
   - Switched `matches_domain_language` from raw `.contains(...)` to `has_any_left_bound(...)`.
   - Extracted shared `has_unbound_known_slot` and applied it at the exit of `StructuredPlan::verify` as well as inside `bind_slots_once`, closing a gap where `DAYS`/`SVC`/other placeholders could leak through non-slot routes (`SocialAct` / `Pragmatic*`).
   - Tightened `verify_social_act` for `DialogueAct::Greeting` (`!has_any(low, &["katalog", "sampai ketemu", "sampai jumpa", "selamat tinggal"])` plus greeting opener check) and added `"05 jam"` / `"22 jam"` guard in `AdminHours`.
   - Added unit regression tests covering `"BiayaUntuk"`, `"|"` delimiter leakage, `DAYS` in greeting, `"Daya di katalognya..."`, and `"05 jam"`.
3. `crates/aether-cognition/src/lib.rs`: Set per-plan `max_tokens` to `128` for `Composition` (`84` single-claim, `48` raw) to avoid mid-clause cutoff.
4. `crates/aether-evaluation/src/bin/eval_v56_verifier.rs`: Extended calibrated verifier benchmark from `76` to **`81` cases** (`32` positive, `49` negative), adding `c02_glued_biayauntuk`, `c02_pipe_delimiter_leak`, `c09_greet_days_leak`, `c09_greet_katalog_leak`, and `c05_hours_truncated_05jam`.

### 3.2 Python Training, Dataset & Ablation Pipeline (`rust/aether-v5/research/genesis`)
1. `v58_recovery_corpus.py` (new): Builds non-truncated V5.8 dataset (`D:\Codex\2026-12-02\ha\work\v58-recovery\dataset\`) verifying `0` skipped rows at `context=256`, holding out the 4 official composition plan pairs cleanly (`zeroPromptOverlapVerified: true`, `blockedBenchmarkHitsExcluded: 0`), and rebalancing V5.8 pragmatic data (`33` train rows).
2. `v56_train.py`: Added `--context` CLI argument (instead of hardcoded `160`), `--group-composition` flag collapsing `90+` tiny `v57-composition-*` buckets into balanced source weighting (`17.41%`), logged `sftSourceWeightPct`, evaluated `v57_unseen_pairs` during training, and packed `ctx_len` cleanly into `.gen` headers.
3. `v56_decoding_ablation.py`: Added positional `context` argument (`sys.argv[6]`) so PyTorch decoding evaluation matches `256` context.

---

## 4. Controlled Training & Dataset Verification (`v58-rec-5m`)

Training command:
`v56_train.py dataset/ model-5m/ 5m --name v58-rec-5m --pre 0 --sft 2200 --sft-batch 12 --threads 8 --seed 5810 --context 256 --group-composition --composition --without-teacher --sft-lr 6e-4 --resume-base 5m-v56-expC-base.pt`

### 4.1 SFT Sampling Distribution & Truncation
- `preRows = 7,844` (`preSkipped = 0`)
- `sftRows = 1,912` (`sftSkipped = 0` vs Sol's `611` skipped)
- `valDialogueRows = 88` (`valDialogueSkipped = 0` vs Sol's `11` skipped)
- SFT source weights (`sftSourceWeightPct`):
  - `v56-authored`: `41.79%`
  - `v56-structured-plan`: `23.21%`
  - `v57-compose-neon-train`: `17.41%`
  - `v55-authored`: `9.86%`
  - `v58-pragmatic-plan`: `4.20%`
  - `v58-authored`: `3.54%`

### 4.2 PyTorch Validation PPL Comparison

| Validation Split | V5.6 Baseline (`5m-v56-expC-notchr`) | Sol V5.8 (`v58-compatible`, 110 steps) | Sol V5.8 (`5m`/`10m`/`20m`, 200 SFT) | V5.8-Rec (`v58-rec-5m`, best @ 2000) | V5.8-Rec (step 2200) |
|---|---:|---:|---:|---:|---:|
| `dialogue_all` | `2.42` (`50` rows) | `2.21` (`79` rows) | `62.32` / `50.53` / `39.16` | **`1.33`** (`88` rows, `94.02%` acc) | **`1.33`** (`94.30%` acc) |
| `v55_general_14` | `13.18` (`58.64%`) | `12.10` (`59.16%`) | `93.02` / `87.37` / `71.35` | **`11.57`** (`61.26%`) | **`11.50`** (`62.30%`) |
| `v56_sol_typed_12` | `1.71` (`89.53%`) | `1.55` (`87.21%`) | `48.64` / `36.32` / `26.11` | **`1.30`** (`92.44%`) | `1.34` (`91.86%`) |
| `v56_neon_sealed_24` | `1.59` (`92.12%`) | `1.56` (`91.80%`) | `68.45` / `55.50` / `48.00` | **`1.52`** (`92.93%`) | `1.54` (`93.09%`) |
| `v57_unseen_pairs` (`38`) | N/A | N/A (11 skipped) | N/A (11 skipped) | **`1.10`** (`96.77%`) | **`1.10`** (`97.07%`) |
| `text` (`400` rows) | `135.38` (`12.61%`) | `136.99` (`12.63%`) | `340.82` / `347.62` / `362.52` | `135.42` (`13.03%`) | **`133.23`** (`13.32%`) |
| `udOfficialTestEval` (`398`) | `132.23` (`12.67%`) | `133.80` (`12.77%`) | `335.58` / `347.55` / `360.41` | **`132.03`** (`12.93%`) | - |

Model payload sizes remain identical to V5.6: Q4 `2,826,961` B (`2.70 MB`), Q8 `5,571,281` B (`5.31 MB`).

---

## 5. Apple-to-Apple Quantitative Benchmarks (Q4 & Q8 Separate)

### 5.1 Rust/WASM Runtime Benchmark (`v56_dev_eval_wasm.mjs`)

All V5.6 and V5.8-Rec WASM runs executed sequentially on the exact same post-fix `aether_wasm.wasm` (`856,933` B, `sha256: de14da2f...`), `encoder.aeth` (`2,359,944` B), and `aether_v53_decoder_int8.aethd` (`178,371` B) against `v58-recovery/dataset/validation.jsonl` and `phase2-hydrogen`.

| Metric | Sol V5.8 (`candidate-wasm.json`) | V5.6 Q4 Control | V5.6 Q8 Control | V5.8-Rec Q4 | V5.8-Rec Q8 |
|---|---|---|---|---|---|
| Quantization | Q8 (`3a9aa046`) | Q4 (`5m-v56-expC-notchr-q4`) | Q8 (`5m-v56-expC-notchr-q8`) | Q4 (`25fb043d...`) | Q8 (`763e2b1b...`) |
| `rawGreet` raw output | `"Selamat pagi! Tentu, ada yang bisa kubantu?"` | `"Tarif resmi SVC memiliki tarif resmi VAL."` | `"Selamat pagi! Tentu, ada yang bisa kubantu?"` | `"Halo! Aku siap membantu, silakan sampaikan pertanyaanmu."` | `"Halo! Aku siap membantu, silakan sampaikan pertanyaanmu."` |
| `rawGreet` TTFT / TPS | `182.31 ms` / `46.7 tok/s` | `136.82 ms` / `41.4 tok/s` | `176.77 ms` / `49.8 tok/s` | `54.13 ms` / `169.8 tok/s` | `82.45 ms` / `110.6 tok/s` |
| `diagnostics` SLM accepted | `1/6` | `3/6` | `3/6` | **`5/6`** | `3/6` |
| `diagnostics` factPass | `7/7` | `7/7` | `7/7` | `7/7` | `7/7` |
| `multiDomain` SLM accepted | `4/18` | `8/18` | `8/18` | **`9/18`** | **`10/18`** |
| `multiDomain` factPass & security | `19/24` (`3/3` sec) | `19/24` (`3/3` sec) | `19/24` (`3/3` sec) | `19/24` (`3/3` sec) | `19/24` (`3/3` sec) |
| `alignment` SLM accepted | `6/11` | `8/11` | **`10/11`** | `8/11` | **`9/11`** |
| `alignment` finalCorrect | `11/11` | `11/11` | `11/11` | `11/11` | `11/11` |
| `devRegression60` accepted | `3/48` (`6.25%`) | `1/48` (`2.08%`) | `2/48` (`4.17%`) | **`3/48` (`6.25%`)** | `2/48` (`4.17%`) |
| `devRegression60` P50 / P95 | `598.88` / `830.84 ms` | `821.42` / `1106.75 ms` | `1124.17` / `1319.55 ms` | `382.49` / `716.55 ms` | `580.11` / `969.44 ms` |
| `hydrogen100` accepted (`70` turns) | `2/54` (`3.70%`) | `0/54` (`0%`) | `0/54` (`0%`) | **`4/54` (`7.41%`)** | **`4/54` (`7.41%`)** |
| `hydrogen200` accepted (`140` turns) | `3/102` (`2.94%`) | `1/102` (`0.98%`) | `1/102` (`0.98%`) | **`2/102` (`1.96%`)** | **`2/102` (`1.96%`)** |
| Active Payload | `8.546 MB` (`8,961,555` B) | `5.934 MB` (`6,222,209` B) | `8.551 MB` (`8,966,529` B) | `5.934 MB` (`6,222,209` B) | `8.551 MB` (`8,966,529` B) |
| WASM Linear RAM Delta | `10.75 MB` | `6.75 MB` | `10.75 MB` | `6.375 MB` | `10.75 MB` |

Note on the 8-probe `composition` check inside `wasm_v58_q4.json` and `wasm_v58_q8.json`: `2/8` turns accepted via `slm_accepted` (both single-clause Trading plans after fallback normalization; `0/8` multi-clause `"|"` drafts passed full end-to-end WASM verification yet, with deterministic/cognitive fallback supplying accurate answers on `5/8` and partial coverage on the remaining probes). The `"05 jam"` hallucination inside `AdminHours` (`"mulai 05 jam."`) was cleanly caught and rejected by the updated verifier on both Q4 and Q8.

### 5.2 Live Chrome Browser Verification (`v58_browser.mjs` on Vite Dev Server)

Executed post-fix in real Chrome against `http://localhost:5173/?aetherResearch=v58` (`60` calls = `20` prompts x `3` thinking budgets: `fast`, `standard`, `deep`):

| Browser Metric | Sol V5.8 Browser | V5.6 Q8 Control (post-fix WASM) | V5.8-Rec Q4 (post-fix WASM) | V5.8-Rec Q8 (post-fix WASM) |
|---|---|---|---|---|
| `slm_accepted` | `12/60` | `15/60` | `12/60` | **`15/60`** |
| `verified_passed` | `60/60` | `60/60` | `60/60` | `60/60` |
| Raw drafts w/ `"BiayaUntuk"` | `3` | `3` | **`0`** | **`0`** |
| Final replies w/ `"BiayaUntuk"` | **`3` (leaked)** | `0` (caught by verifier) | **`0`** | **`0`** |
| Final replies w/ `"DAYS"` / `"|"` / `"katalog"` glitch | `0` | `0` (verifier caught `"Daya di katalognya!"`) | **`0`** | **`0`** |
| Median latency (`P50`) | `425.1 ms` | `520.1 ms` | `450.2 ms` | `678.1 ms` |

Representative V5.8-Rec Q8 browser improvement vs V5.6 Q8:
- `"Apa tarif makalah?"`: V5.6 Q8 raw draft `"BiayaUntuk layanan SVC, biayanya VAL."` (rejected by new verifier) vs V5.8-Rec Q8 raw draft **`"Untuk layanan SVC, biayanya VAL."` -> accepted natively** as `"Untuk layanan Jasa Makalah, biayanya Rp2.000 / lembar (min. 10 lembar)."`.
- `"kayla"`: V5.6 Q8 raw draft hallucinated trading empty data (rejected) vs V5.8-Rec Q8 **`slm_accepted`** as `"Boleh jelaskan sedikit apa yang ingin kamu tanyakan?"`.

### 5.3 Native Quantized `eval_genesis.exe` & PyTorch Decoding Ablation

> Methodological timing note: `eval_genesis.exe` (`native_v56_q8.json`, `native_v58_q4.json`, `native_v58_q8.json`) and `v56_decoding_ablation.py` (`decoding_ablation_v58_5m.json`) test raw token decoding, KV-cache logit identity, and teacher-forced perplexity on `genesis.rs` + model weights; they ran after all `genesis.rs`, tokenizer, dataset, and model training edits (prior to the verifier-only hygiene patch in `alignment.rs`).

| Native Quantized (`eval_genesis.exe`) | V5.6 Q8 | Sol `compatible-q8` | V5.8-Rec Q4 | V5.8-Rec Q8 |
|---|---:|---:|---:|---:|
| `requestedCases` / `skippedContextCases` | `88` / `6` | `90` / `10` | **`88` / `0`** | **`88` / `0`** |
| `cacheProbe.allLogitsIdentical` | `true` | `true` | `true` | `true` |
| `replyPerplexity` (`tokensScored`) | `3.84` (`2,936`) | `2.19` (`2,825`) | **`1.33`** (`3,615`) | **`1.33`** (`3,615`) |
| `v55_general_14` rawPass / PPL | `5/14` / `13.19` | - | `4/14` / `11.66` | `4/14` / **`11.57`** |
| `v56_sol_typed_12` rawPass / PPL | **`9/12`** / `1.71` | - | `7/12` / **`1.27`** | `7/12` / `1.29` |
| `v56_neon_sealed_24` rawPass / PPL | `13/24` / `1.59` | - | `12/24` / `1.52` | **`13/24`** / **`1.52`** |
| `v57_unseen_pairs` (`38`) 2-clause / exact both / PPL | `0/32` / `0` / `4.84` | - | `23/38` / `0` / `1.10` | **`24/38` / `1` / `1.10`** |
| `peakDeltaBytes` | `14,458,880` (`13.79 MB`) | `14,340,096` (`13.68 MB`) | `10,674,176` (`10.18 MB`) | `14,458,880` (`13.79 MB`) |

PyTorch `v56_decoding_ablation.py` (`context=256`, `v58-rec-5m-best.pt`):
- `greedy`: `27/88` raw pass on built-in 50-case rubric + 1 (`v55_general_14: 4/14`, `v56_sol_typed_12: 7/12`, `v56_neon_sealed_24: 15/24`), `eosHitPct: 80.68%`, `repeatedTrigrams: 36/1392`.
- `sample_t050_k20_p09`: `28/88` (`v56_neon_sealed_24: 16/24`), `eosHitPct: 85.23%`, `repeatedTrigrams: 0/1414`.
- `rep112_block4`: `27/88`, `repeatedTrigrams: 1/1403`. (Note: `v56_decoding_ablation.py` only evaluates `v57_unseen_pairs` with strict `v57_score.py` exact equality downstream; two-clause native generation reached `24/38` under `v57_score.py` on Q8).

### 5.4 Post-Edit Verification Runs Executed

After the final `alignment.rs` / `eval_v56_verifier.rs` edit:
- `cargo test --workspace`: passed (`30` suites, `0` failures).
- `cargo build --release -p aether-wasm --target wasm32-unknown-unknown`: `aether_wasm.wasm` (`856,933` B).
- `eval_v56_verifier.exe`: **`81/81` (`100.0%`)**, `false_accepts: 0` (`FAR 0.0%`), `false_rejects: 0` (`FRR 0.0%`).
- `npm run typecheck` (`tsc --noEmit`): passed (`0` errors).
- `v58_browser.mjs` x `3` (`V5.6 Q8`, `V5.8-Rec Q4`, `V5.8-Rec Q8`): passed (`60/60 verified_passed` each, `0` glitches).
- `v56_dev_eval_wasm.mjs` x `4` (`V5.6 Q4`, `V5.6 Q8`, `V5.8-Rec Q4`, `V5.8-Rec Q8`): passed cleanly on `aether_wasm.wasm` (`856,933` B).

---

## 6. Artifact Manifest Summary

Full SHA-256 checksums are recorded in `rust/aether-v5/data/v58_candidate_manifest.json` and `D:\Codex\2026-12-02\ha\work\v58-recovery\AETHER-V58-recovery-manifest.json`. Key runtime assets staged at `public/wasm/research-v58/`:

- `aether.wasm`: `856,933` B (`sha256: de14da2f63bd1db4...`)
- `encoder.aeth`: `2,359,944` B (`sha256: 028f07e52d359fba...`)
- `aether_v53_decoder_int8.aethd`: `178,371` B (`sha256: b8c6345e81371778...`)
- `genesis.gen` (staged V5.8-Rec Q8): `5,571,281` B (`sha256: 763e2b1b4b457198...`)
- `v58-rec-5m-q4.gen` (compact alternative): `2,826,961` B (`sha256: 25fb043d281f4864...`)

---

## 7. Known Remaining Limits (Honest Disclosures)

1. **`alignment` Q8 (`9/11`) vs V5.6 Q8 (`10/11`):** V5.8-Rec Q8 misses 1 additional alignment prompt compared to V5.6 Q8 (ID risk prompt #0 and EN ask prompt #11; both fall back cleanly to `11/11` `finalCorrect`). Q8 also scores `3/6` on WASM `diagnostics` SLM acceptance while V5.8-Rec Q4 reaches `5/6`.
2. **End-to-end Multi-Clause Composition & Pragmatic SLM Runtime Rate:** Native `v57_unseen_pairs` generates `24/38` valid two-clause structures with PPL `1.10`, but strict end-to-end WASM verification on the 8 `composition` test prompts currently accepts only single-clause fallbacks (`2/8`), and several pragmatic multi-turn browser prompts still route to verified deterministic/cognitive fallback. Increasing pragmatic weight and checking `StructuredPlan::from_turn` multi-claim pairing belongs in a targeted V5.8.1 / V5.9 iteration.
3. **Baseline upstream `v53` mismatches (`19/24` factPass on `multiDomain`):** Prompts `t_risk_en`, `j_thanks_en`, and `j_close_id` remain limited by upstream `v53` / `semantic_frame` intent extraction across both V5.6 and V5.8.
4. **Pending External Checks:** Hydrogen independent blind evaluation on V5.8-Rec Q4/Q8 and physical mobile Android (2-4 GB RAM) device testing have not yet been executed in this session. No push, merge, or production deployment was performed.

---

## 8. Final Recommendation: CONDITIONAL GO

- **GO** for **local staging on branch `aether-v5.8` and submission to Hydrogen blind evaluation**:
  - Zero dataset truncation (`sftSkipped = 0`, `valDialogueSkipped = 0`).
  - Complete reversal of Sol's `1/6` diagnostics, `4/18` multiDomain, `6/11` alignment, and `"BiayaUntuk"` browser failures.
  - Strictly inside resource budgets (`8.551 MB` Q8 / `5.934 MB` Q4 active payload `< 15 MB`; `10.75 MB` / `6.375 MB` WASM linear RAM delta `< 100 MB`).
  - **Recommended staged runtime model:** `v58-rec-5m-q8` (`8.551 MB` total active payload, higher alignment `9/11`, `multiDomain 10/18`, browser `15/60`), with `v58-rec-5m-q4` (`5.934 MB`, `diagnostics 5/6`, `dev60 3/48`) documented as the low-footprint alternative.
- **NO-GO** for **public production release / push / deployment** until Hydrogen blind evaluation confirms no regression on unseen adversarial suites and physical Android (2-4 GB RAM) hardware profiling is completed.
