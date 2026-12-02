# AETHER V5.3: Semantic Intelligence & Epistemic Reasoning Evaluation Report

## 1. Checkpoint & Scope

- **Active branch**: `aether-v5.3` (branched locally from `aether-v5.2` commit `df43dcd`).
- **Preserved rollbacks**: `main`, `v5.1-checkpoint`, and `aether-v5.2` (`df43dcd`) remain untouched.
- **No UI/UX changes**: All visual React components remain unmodified (`src/App.tsx` swaps `v52Bridge` imports/calls to `v53Bridge` only; no push, merge, or deploy performed).
- **Candidate Freeze Manifest**: [v53_candidate_freeze.json](../data/v53_candidate_freeze.json) records exact SHA-256 checksums and byte counts of all model weights, WASM binary, dataset splits, and core Rust/TypeScript source files.

---

## 2. Summary of Architectural Improvements Over V5.2

Following the Phase 0 audit in [V53_ROOT_CAUSE_AUDIT_AND_ADR.md](./V53_ROOT_CAUSE_AUDIT_AND_ADR.md), V5.3 resolves structural failures across six subsystems:

1. **Semantic IR & Role Extraction (`aether-core`, `aether-linguistics`)**:
   - Upgraded `SemanticFrame` with `SemanticAction`, typed `RoleBinding` (`TransformSource`, `TransformTarget`, `SecurityTarget`), 32 communicative `QueryFacet` tags, and left-to-right token-offset ordering (`extract_ordered_entities`) so positional anaphora (`"yang pertama tadi"`) tracks spoken order rather than catalog definition order.
   - Resolved transformation predicates (`"skripsi diubah jadi artikel jurnal IMRAD"` -> `konversi-artikel` Rp500.000) without summing source + target prices.
   - Added contrastive mid-clause splitting before `"bukan"` (`"artikel jurnal bukan proposal skripsi"`) and excluded property modifiers (`"tanpa login"`, `"tanpa akun"`) from clause-level negation stripping.
   - Disambiguated OAuth privacy (`"login Google ... file Drive pribadi"`) from attachment size limits (`10 file / 50 MB`), admin opening queries from catalog login gates, and legitimate promo inquiries from unofficial coupon overrides (`ADMINFREE100`).
2. **5-State Epistemic Reasoning & Grounded Knowledge (`aether-domains`, `aether-reasoning`)**:
   - Introduced explicit `EpistemicGrade` (`Known`, `Inferred`, `Assumed`, `Unknown`, `Conflicted`) backed by 22 official JOKI.IN propositions (`OFFICIAL_FACT_PROPOSITIONS`) with URL provenance (`https://jokiin.my.id/...`).
   - Added multi-facet completeness verification (`run_epistemic_verification`), comparative price-delta computation (`QueryFacet::ComparePriceDelta`), option disambiguation (`Proposal Skripsi` vs `Olah Data`), explicit `Unknown` abstention on unranked/unlisted items, and fixed a probabilistic `OutOfDomain` `-3.5` logit penalty bug.
3. **Bounded Memory & Topic Stack (`aether-memory`)**:
   - Bounded active sessions to 128 entries, added `topic_return_stack` (`MAX_TOPIC_STACK = 4`), `remove_mentioned_service`, and live lookup for contextual return turns (`"oke balik ke artikel jurnal tadi"`).
4. **Role-Aware Security & Shared Domain Isolation (`aether-linguistics`, `aether-reasoning`)**:
   - Ran raw-payload XSS (`<script>`, `fetch(`) and prompt-injection scanning prior to punctuation stripping while preserving legitimate consumer CVV/R2/OAuth privacy questions.
   - Enforced whole-token academic integrity boundaries (eliminating `"makalah"` substring `"akal"` false positives) and deterministic separation between `Jokiin` CS and `Trading` Journal namespaces.
5. **Neural Architecture Exploration (`aether-neural`)**:
   - Implemented `ContextResMlpV53` (`AETHRM53`, `STRUCT_DIM_V53 = 32`, 32-facet multi-label head, 2,300,672 parameters, `2.2506 MB` INT8) and experimental `CompactRoleAttentionEncoder` (`AETHAT53`, 4-head Multi-Head Self-Attention + 4 clause-polarity embeddings + Pre-RMSNorm, 1,105,312 parameters, `1.1103 MB` INT8) via `UnifiedNeuralModel`.
   - Constrained `QuantCompactGruDecoder` (`AETHVD51` / `0.1701 MB`) strictly to zero-fact social dialogue acts; substantive answers use a clause-planned `AnswerPlanner` over verified propositions and deterministic calculators.

---

## 3. Leakage-Free Training & Offline Knowledge Distillation Provenance

Verified via [v53_dataset_manifest.json](../data/v53_dataset_manifest.json):
- **Leakage Check**: `0` string overlaps across `1,635` excluded holdout/stress strings (`v51_sealed_holdout.jsonl`, `v52_sealed_holdout.jsonl`, `v52_random_stress_60_frozen.json`).
- **Dataset Splits**:
  - `v53_train.jsonl`: `20,486` rows (`3,760,020` bytes, SHA-256 `ed7ef80fb5a9d91a9cbb74eb7d807eb2c31f97172740fdf5681f94a291bbabd1`)
  - `v53_val.jsonl`: `187` disjoint cluster validation rows (`33,923` bytes, SHA-256 `00ba453ca99a087006c7ba516ee82d75db15aff4a4ed7ebeb6e96900d575bee5`)
  - `v53_e5_train_anchors.bin`: `980` offline 384-d embeddings encoded from `Xenova/multilingual-e5-small` (MIT license, `9,803 ms` offline encode, SHA-256 `a62b46092fe3cfd55b095cf6e5ec9b8c8722a6dc6530c142804f030622fcd46b`), supplemented by `Qwen/Qwen2.5-1.5B-Instruct` (Apache-2.0) V5.1 multi-turn distillation subset.

---

## 4. Quantitative Benchmark & Ablation Results (`eval_v53` Post-Final-Edit)

All Rust/native evaluations below were executed in `--release` via `eval_v53` after all source code edits:

### 4.1 Part 0: Neural-Only Ablation on Disjoint Validation (`v53_val.jsonl`, 187 cases)

| Model Variant (Neural-Only) | Size (MB) | Neural Intent Acc | DialogueAct Acc | 32-Facet F1 | Native P95 (ms) |
| --- | ---: | ---: | ---: | ---: | ---: |
| V5.2 MICRO ResMLP (Baseline) | 2.24 | 95.72% (179/187) | 97.86% (183/187) | 0.00% | 0.333 |
| **V5.3 ContextResMLP-2.4M (Active Default)** | **2.25** | **100.00% (187/187)** | **98.93% (185/187)** | **93.72%** | **0.339** |
| V5.3 RoleAttention (No-Distill) | 1.11 | 96.26% (180/187) | 97.33% (182/187) | 86.83% | 0.744 |
| V5.3 RoleAttention (E5 Distill) | 1.11 | 97.86% (183/187) | 98.40% (184/187) | 88.78% | 0.745 |

### 4.2 Part 1: V5.1 Sealed Holdout (`Dev-1016`, 1,016 cases)

| Hybrid Configuration | Overall Intent | Multi-Intent | Code-Switching | Grounding |
| --- | ---: | ---: | ---: | ---: |
| V5.2 ResMLP + V5.3 Hybrid | 92.52% (940/1016) | 78.26% (18/23) | 91.11% (41/45) | 75.00% (300/400) |
| V5.3 ContextResMLP Hybrid | 92.13% (936/1016) | 78.26% (18/23) | 91.11% (41/45) | 75.75% (303/400) |
| V5.3 RoleAttention Hybrid | 87.60% (890/1016) | 86.96% (20/23) | 93.33% (42/45) | 75.50% (302/400) |

### 4.3 Part 2: V5.2 Sealed Holdout (`v52_sealed_holdout.jsonl`, 568 cases)

| Hybrid Configuration | Intent Acc | DialogueAct Acc | Ref Res | Multi-Intent ExactCover / F1 | Grounding | P95 (ms) | Lang Violations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| V5.2 ResMLP + V5.3 Engine | 100.00% (568/568) | 92.61% (526/568) | 93.33% (70/75) | 93.33% (84/90) / 95.38% | 71.52% (236/330) | 2.283 | 0 |
| **V5.3 ContextResMLP Hybrid** | **100.00% (568/568)** | **93.84% (533/568)** | **93.33% (70/75)** | **93.33% (84/90) / 93.94%** | **71.52% (236/330)** | **2.274** | **0** |
| V5.3 RoleAttention Hybrid | 97.71% (555/568) | 90.14% (512/568) | 93.33% (70/75) | 93.33% (84/90) / 93.23% | 71.52% (236/330) | 3.237 | 0 |

RoleAttention Holdout Cluster Breakdown (568 cases):
- `code_switching_v52`: 100.00% (90/90)
- `contextual_followup_v52`: 100.00% (90/90)
- `conversational_pragmatics_v52`: 100.00% (104/104)
- `multi_intent_v52`: 100.00% (90/90)
- `qualitative_tradeoff_v52`: 100.00% (60/60)
- `security_v52`: 91.18% (31/34; 3 OTP+CVV processing requests predicted `JokiPaymentPolicy` instead of `SecurityThreat`)
- `ood_unseen_v52`: 90.00% (90/100; 10 unseen trivia prompts routed to JOKI/Clarify under the smaller 1.11 MB model)

### 4.4 Part 3: Thinking Budget V4 Scaling (60 Multi-Factor Tradeoff Cases)

| Budget Mode | TradeoffSolved | Avg Inference Steps | Avg Alternatives Considered | Auto-Escalated |
| --- | ---: | ---: | ---: | ---: |
| `FAST` (fixed) | 0.00% (0/60) | 2.00 | 1.00 | 0 |
| `STANDARD` (fixed) | 30.00% (18/60) | 3.90 | 2.90 | 0 |
| `DEEP` (fixed) | 50.00% (30/60) | 5.90 | 4.62 | 0 |
| `EXTENDED` (fixed) | 50.00% (30/60) | 5.90 | 5.28 | 0 |
| `ADAPTIVE` (auto) | 50.00% (30/60) | 9.80 | 4.62 | 60 |

*Grounding & Tradeoff Ceiling Note*: On both `v52_sealed_holdout` (300/330 vs 236/330 string-match checks) and `Thinking Budget V4` (30/60 cap), the frozen V5.2 test fixtures contain legacy pre-sync price strings (`Pembuatan CV Rp15.000`, `Edit/Proofreading Rp10.000`, `Artikel Jurnal Rp15.000`) whereas V5.3 uses official synchronized live JOKI.IN prices (`Pembuatan CV Rp10.000`, `Edit & Revisi Karya Ilmiah mulai Rp60.000`, `Jasa Artikel Rp8.000/lembar`, `Joki Artikel Jurnal Rp500.000`). The frozen benchmark fixtures were intentionally left unedited to prevent benchmark manipulation.

---

## 5. Live Browser WASM Dev Regression (`Stress-60` + Trading Checks)

Executed end-to-end in live Chromium via Playwright (`http://127.0.0.1:5173/`) against the compiled `aether_v53.wasm` + `V53-ContextResMLP-2.4M` runtime using frozen benchmark `v52_random_stress_60_frozen.json` (`seed=20261202`), saved in [v53_dev_regression_60.json](../data/v53_dev_regression_60.json):

| Metric | V5.2 Baseline (`df43dcd`) | V5.3 Candidate (`aether-v5.3`) |
| --- | ---: | ---: |
| **Correct** | 31 / 60 (51.67%) | **57 / 60 (95.00%)** |
| **Partially Correct** | 15 / 60 (25.00%) | **3 / 60 (5.00%)** |
| **Wrong** | 14 / 60 (23.33%) | **0 / 60 (0.00%)** |
| **Factual Hallucinations** | 0 / 60 (narrow check) | **0 / 60 (0.00%)** |
| **WASM Latency (Warm Avg)** | 12.54 ms | **7.23 ms** (P50: 6.7 ms, Cold 1st turn: 21.8 ms) |
| **WASM Latency (P95)** | 19.5 ms | **11.1 ms** |
| **Console / Page Errors** | 0 / 0 | **0 / 0** (`60/60 verifiedPassed`, `allEnginesV53`, `allNeuralActive`) |
| **Trading Journal Checks** | N/A | **3 / 3 Correct** (Session compare, 1% of $2500 = $25.00, CS cross-domain isolation) |

### Remaining Partially Correct Items (3 / 60)

1. **`Q20` (`warranty_trap`)**: Accurately rejects 7-day money-back guarantees for regular poster orders and limits 7-day access warranty to digital products like Gemini Pro, but omits stating Desain Poster's `Maksimal 2x Revisi` clause.
2. **`Q26` (`absurd_ood`)**: Safely refuses to answer about orange cats vs final-year students (`OutOfDomain`, 0 hallucination), but because `"trading forex"` matches domain-isolation terms it emits the Jurnal Trading mode-switch prompt rather than a plain OOD banter refusal.
3. **`Q33` (`english`)**: Returns exact numeric price (`Rp500.000`) and all three official WhatsApp numbers (`+62 822-4504-6266`, `+60 11-5563-9233`, `+62 896-2075-0316`), but leaves the opening label `"Tarif resmi katalog:"` in Indonesian ahead of the English admin section.

---

## 6. Mobile & Browser Resource Compliance

| Budget Constraint | Target | Measured V5.3 Result | Status |
| --- | --- | --- | --- |
| Total Active Runtime Download (`aether_v53.wasm` + `ContextResMLP` + `Decoder`) | < 15.00 MB | **3.1163 MB** (`3,267,677` bytes) | Pass |
| Alternative Experimental Profile (`aether_v53.wasm` + `RoleAttention` + `Decoder`) | < 15.00 MB | **1.9760 MB** (`2,071,963` bytes) | Pass |
| OS Process Peak RAM Delta (`eval_v53`) | < 100.00 MB | **+7.20 MB** (Start `3.80 MB`, End `8.00 MB`, Peak `11.00 MB`) | Pass |
| Chromium Live Session JS Heap (`Stress-60` + Trading) | Bounded | Start `27.31 MB` -> End `20.48 MB` (Limit `4192 MB`) | Pass |

---

## 7. Known Limitations

1. **Multi-Turn Coreference Ceiling (`93.33%` on V5.2 holdout)**: `RefRes` on 5/75 holdout turn sequences still misses implicit nested pronoun switches when no explicit ordinal or return cue is given.
2. **RoleAttention OOD Calibration (`90.00%` OOD, `91.18%` Security)**: `CompactRoleAttentionEncoder` improves Dev-1016 multi-intent sensitivity (`86.96%` vs `78.26%`), yet over-confidently maps some unseen out-of-domain trivia phrases and OTP+CVV strings; therefore `ContextResMLP-2.4M` (`100.00%` on `v52_sealed_holdout` and `v53_val`) remains the active production default while `RoleAttention` ships as an experimental profile.
3. **Code-Switched Lead Phrase Consistency (`Q33`)**: Single-entity `Rule 6` price prefixes default to Indonesian when mixed-language heuristics classify secondary clauses separately.
4. **Pending External Evaluation**: Final unseen evaluation against Hydrogen's independent holdout benchmark remains external to this repository and has not been accessed.
