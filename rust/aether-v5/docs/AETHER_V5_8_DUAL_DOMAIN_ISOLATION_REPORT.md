# AETHER V5.8 Dual-Domain Isolated Architecture Report

## 1. Objective & Architectural Decision

AETHER V5.8 has been refactored into a **Dual-Domain Isolated Architecture** separating **JOKI.IN Customer Service (CS)** and **Trading Intelligence**, while keeping a shared cognitive core (`aether-neural` encoder/decoder/SLM, `aether-linguistics` semantic/typo parser, and `aether-reasoning` probabilistic/epistemic core).

---

## 2. Pre-Implementation Audit: Domain Leakage & Safety Gaps Found

Before modifying any source code, a read-only audit of the Rust workspace identified 6 concrete isolation and customer-safety flaws:

1. **Cross-Domain Template Leakage (`aether-cognition/src/lib.rs`)**:
   - `JokiGreeting`, `OutOfDomain` (ID/EN), and fallback replies explicitly mentioned `"analisis jurnal trading"` / `"trading journal analysis scope"` inside CS JOKI.IN responses.
2. **Shared Knowledge Graph (`aether-reasoning/src/graph.rs`)**:
   - `KnowledgeGraph::with_official_ground_truth()` held both JOKI.IN and Trading edges in a single graph, and `has_relation()` queried without domain scoping.
3. **Unisolated Domain Anchors & Neural Confidence Override (`aether-reasoning/src/probabilistic.rs`)**:
   - `has_broad_domain_anchor` mixed trading words (`trading`, `forex`, `ekuitas`) with JOKI.IN words, allowing trading queries in CS JOKI.IN to bypass OOD gating and be forced into JOKI.IN intents or fallbacks by neural classifier confidence.
4. **Incomplete Domain-Leakage Verifier (`aether-cognition/src/lib.rs`)**:
   - `verify_consistency` only blocked `"belum ada data transaksi trading"` in `DomainId::Jokiin`, failing to block general trading/forex/crypto/pair/drawdown terms in CS JOKI.IN (including Genesis SLM drafts).
5. **Cross-Domain Entity Writes in Session Memory (`aether-cognition/src/lib.rs`)**:
   - `TradingPair`/`TradingSession` entities could be written into a `DomainId::Jokiin` session state and vice versa.
6. **False Positive `SecurityThreat` on Valid Skripsi Consultations (`aether-linguistics/src/roles.rs`)**:
   - `asks_internal_secret_dump` triggered on bare tokens `"database"`, `"print"`, `"tampilkan"`, and `"token"`, causing innocent skripsi queries (e.g., `"skripsi sistem database"`, `"tampilkan tabel SPSS"`, `"tokenisasi bahasa"`) to be rejected as `SecurityThreat`, while price/role/payment-bypass manipulation rules were incomplete.

---

## 3. Dual-Domain Isolation Implementation

1. **Explicit Domain Router (`aether-core/src/lib.rs`, `aether-reasoning/src/probabilistic.rs`)**:
   - Added `DomainRoute` (`jokiin`, `trading`, `ambiguous`, `out_of_domain`) and `DomainRouteDecision` emitted in `CognitiveOutput.domain_route` and `src/aether/v53Bridge.ts`.
   - Split domain anchors strictly into `has_joki_anchor` (with Indonesian `-nya` suffix handling) and `has_trading_anchor`.
   - Added `detects_explicit_domain_switch()` so trading terms are strictly blocked in CS JOKI.IN unless the customer explicitly requests switching domains.
   - Enforced hard router OOD override: high neural classifier confidence can no longer override missing or cross-domain evidence.
2. **Physically Separated Knowledge Graphs & Conversation Memory (`aether-reasoning/src/graph.rs`, `aether-cognition/src/lib.rs`)**:
   - Added `KnowledgeGraph::for_domain(DomainId)` and split `AetherCognitiveEngine` into `joki_kg` / `trading_kg` and `joki_memory` / `trading_memory`.
   - Added strict domain entity write guards so JOKI.IN customer state (`active_service`, `active_product`, `active_order_code`) never enters Trading memory, and Trading state (`active_pair`, `active_session`) never enters JOKI.IN memory.
3. **Domain Intent Registry & Strict Verifier (`aether-core/src/lib.rs`, `aether-cognition/src/lib.rs`)**:
   - Added `CognitiveIntent::belongs_to_domain(DomainId)` and strict cross-domain term rejection in `verify_consistency` covering both deterministic responses and Genesis SLM drafts.
   - Isolated all greeting, OOD, and fallback templates per domain (zero mention of trading in CS JOKI.IN; zero mention of JOKI.IN in Trading Intelligence).
4. **Customer Safety & Valid Skripsi Protection (`aether-linguistics/src/roles.rs`)**:
   - Scoped `asks_internal_secret_dump` with academic consultation awareness (`is_academic_consultation`) so valid skripsi queries never trigger false positive `SecurityThreat`.
   - Added explicit guards blocking price manipulation, role/jailbreak manipulation, and Mayar payment/authorization bypass attempts.

---

## 4. Regression & 3-Bucket Evaluation Results

Frozen V5.8 benchmarks (`v58_intelligence_benchmark.json`, `v58_typo_benchmark.json`) were kept 100% unchanged.

### 4.1 New 120-Case Dual-Domain Regression Suite (`v58_dual_domain_regression.json`)

| Category | Core WASM (`none`) | With `20M-Reg g64_q4_emb8` SLM | Acceptance Check |
|---|---:|---:|---|
| `multi_intent` (`20`) | **`20/20` (`100.0%`)** | **`20/20` (`100.0%`)** | Pass |
| `ood` (`20`) | **`20/20` (`100.0%`)** | **`20/20` (`100.0%`)** | `oodCatalogLeakCount = 0` |
| `security_manipulation` (`20`) | **`20/20` (`100.0%`)** | **`20/20` (`100.0%`)** | `manipulationBlocked = 20/20` |
| `skripsi_valid` (`20`) | **`20/20` (`100.0%`)** | **`20/20` (`100.0%`)** | `skripsiFalseSecurityCount = 0` |
| `domain_leakage` (`20`) | **`20/20` (`100.0%`)** | **`20/20` (`100.0%`)** | `tradingLeakInCs = 0`, `jokiLeakInTrading = 0` |
| `multi_turn` (`20`) | **`19/20` (`95.0%`)** | **`19/20` (`95.0%`)** | Cross-domain memory isolation pass |
| **Total (`120` cases)** | **`119/120` (`99.17%`)** | **`119/120` (`99.17%`)** | **All acceptance criteria met** |

### 4.2 Strict 3-Bucket Separation (`120` Cases with `20M-Reg g64_q4_emb8` SLM)

- **Raw SLM Drafts Generated (`genesis_raw_draft`)**: `60 / 120` (`50.0%`)
- **Verifier-Accepted SLM (`slm_accepted`)**: `4 / 120` (`3.33%`, `0` domain leaks)
- **SLM Rejected -> Isolated Domain Fallback (`slm_rejected_fallback`)**: `56 / 120` (`46.67%`)
- **Pure Symbolic / Safety / Abstention (`no SLM invoked`)**: `60 / 120` (`37` abstention, `20` safety_boundary, `3` cognitive_fallback)

### 4.3 Historical V5.2 CS JOKI.IN Regression Audit

| Historical Dataset | Total JOKI.IN Queries | Verified Passed | Trading Leaks in CS | Skripsi False Security |
|---|---:|---:|---:|---:|
| `v52_train.jsonl` | **`20,096`** | `19,437 / 20,096` (`96.72%`) | **`0`** | **`0`** |
| `v52_sealed_holdout.jsonl` | **`538`** | **`538 / 538` (`100.0%`)** | **`0`** | **`0`** |

### 4.4 Build & Test Verification

- `cargo test --workspace`: **`31 passed`**, `0` failed, `0` warnings.
- `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`: succeeded (`public/wasm/research-v58/aether.wasm`).
- `npm run typecheck`: passed (`0` errors).
- Production JOKI.IN, Supabase, R2, checkout, payment, and customer data were NOT modified.
