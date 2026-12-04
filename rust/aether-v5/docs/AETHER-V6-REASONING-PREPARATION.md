# AETHER V6 - THINKING ENGINE & `aether-reasoning` PREPARATION (PHASE F)

**Status:** Research & Architectural Blueprint Only (NOT mixed into AETHER V5.8 release candidate)
**Prerequisite Gate:** Validated V5.8 20M baseline (`GENESIS4` + `alignment.rs` + `v58-recovery` corpus)
**Inspected Crates:**
- `rust/aether-v5/crates/aether-core/src/lib.rs`
- `rust/aether-v5/crates/aether-reasoning/src/{lib.rs,graph.rs,symbolic.rs,constraint_solver.rs,qualitative_planner.rs,epistemic.rs,probabilistic.rs}`
- `rust/aether-v5/crates/aether-cognition/src/{lib.rs,alignment.rs,contextual.rs}`

---

## 1. Current `aether-reasoning` Architecture Audit (V5.3 - V5.8)

Direct inspection of `aether-reasoning` and `aether-cognition` reveals an already capable symbolic foundation, paired with concrete structural ceilings that explain why composition and complex multi-step turns remain partially brittle in V5.8:

1. **Monolithic Rule Engine (`symbolic.rs`, 973 lines):** `evaluate_symbolic` combines rule-based intent scoring, security boundaries, cross-domain isolation, `constraint_solver::solve_constraints`, `qualitative_planner::plan_qualitative_reasoning`, and `epistemic::run_epistemic_verification` in a single synchronous pass.
2. **Underutilized `KnowledgeGraph` (`graph.rs`, 149 lines):** `KnowledgeGraph` defines 9 semantic relations (`IsA`, `PartOf`, `Requires`, `DependsOn`, `Allows`, `Prohibits`, `RelatedTo`, `Contradicts`, `Supersedes`), yet `evaluate_symbolic` mostly checks isolated hardcoded predicates (`has_relation("academic_integrity", RelationType::Prohibits, ...)`) instead of general multi-hop BFS/DFS transitive traversal or conflict resolution over `Contradicts` / `Supersedes`.
3. **One-Shot Budget Escalation (`cognition/src/lib.rs`, lines 206-220):** `requires_deeper_budget` triggers at most one re-invocation of `evaluate_symbolic` at `ThinkingBudget::Deep`/`Extended`. There is no iterative Thought -> Plan -> Tool -> Observe -> Verify loop across subgoals.
4. **Implicit Tool Coupling:** `evaluate_symbolic` consumes a precomputed `Option<&DeterministicTradeReport>` rather than dispatching modular domain tools through a typed tool contract with preconditions and epistemic result tagging (`tool_calls` is manually incremented).
5. **String-Parsed Symbolic-to-Neural Seam (`alignment.rs`, lines 258-304):** `StructuredPlan::from_turn` and `StructuredPlan::compose` reconstruct NLG plans by prefix-parsing human-readable conclusion sentences (`"Dengan modal..."`, `"Tarif resmi..."`) and requiring `statements.join(" ") == reply.trim()`. When a multi-clause turn mixes facets not yet aligned cleanly or adds contextual caveats, `compose()` returns `None` and the SLM loses structured composition planning (`2/8` WASM composition acceptance observed in V5.8 Phase A).

---

## 2. Thinking Engine V6 Design Architecture (`aether-reasoning` Evolution)

### 2.1 Typed `SymbolicPlanIR` Bridge (Structured Reasoning Interface)
Instead of reverse-parsing strings in `aether-cognition/src/alignment.rs`, `aether-reasoning` should attach an optional `StructuredPlanIR` payload directly inside `DerivedConclusion` (or `SymbolicEvaluation`):
- Each derived fact/calculation emits `(PlanOp, OrderedSlots, EpistemicGrade, ConstraintDependencies)` alongside its provenance edge IDs.
- Multi-clause composition combines verified IR nodes first, validates cross-clause domain consistency (for example never merging `DomainId::Trading` + `DomainId::Jokiin` IR nodes), and hands the exact typed plan tokens (`PLAN=... + PLAN=...`) to Genesis without string-prefix heuristics.

### 2.2 Graph-Driven Multi-Step Inference Engine (`V6 Planner`)
Upgrade `KnowledgeGraph` + `evaluate_symbolic` into a bounded agenda-based forward/backward solver capped cleanly by `ThinkingBudget`:
- **Step Budget Calibration:**
  - `Fast`: max `2` graph hops, `0` backtracking retries, `0` external tool dispatches beyond cached state.
  - `Standard`: max `4` graph hops, constraint propagation (`solve_constraints`), single tool invocation.
  - `Deep` / `Extended`: up to `8` agenda steps with subgoal decomposition DAG, contradiction elimination via `Contradicts` / `Supersedes`, and multi-tool aggregation.
- **Explicit Contradiction & Supersession Resolution:** When retrieved facts link via `RelationType::Supersedes`, older edges are pruned automatically; when `RelationType::Contradicts` fires (such as insufficient budget, `< min` sheet volume, or conflicting capital inputs), the planner emits a typed `ConflictNode` instructing Genesis to ask targeted clarification or explain the exact binding constraint.

### 2.3 Modular Tool Orchestration Layer (`ToolRegistry`)
Extract ad-hoc analytics/lookup calls into a pure-Rust `#![forbid(unsafe_code)]` trait safe for `wasm32-unknown-unknown`:
- **Determinism & Isolation Boundary:** Each domain registers its own read-only tools (`CatalogPriceTool`, `WarrantyWindowTool`, `TradePortfolioStatsTool`, `PositionRiskTool`) bound strictly to `DomainId`.
- **Call Gating:** A Trading session can never invoke a `Jokiin` tool descriptor; every `ToolCall` records `(tool_name, args_hash, epistemic_status, latency_us)` in `SymbolicEvaluation` for auditability and browser inspector telemetry.

### 2.4 Stateful Episodic & Working Memory Contraction
Upgrade `CognitiveSessionState` interaction so multi-turn pragmatic context (`R58_ACCEPT_OFFER`, `R58_METHOD_SCOPE`, `R58_UNRESOLVED_MENTION`, budget/volume overrides) feeds directly into `WorkingMemorySlot` hypotheses with explicit turn decay and invalidation counters (`contradictions_resolved`, `superseded_premises`) rather than ad-hoc string rules inside `contextual.rs`.

### 2.5 Dual-Stage Reasoning Verification & Runtime Efficiency
1. **Pre-NLG Symbolic Gate:** Verify all required `QueryFacet` items are either `Known`/`Inferred` from `KnowledgeGraph`/`ToolResult` OR explicitly marked `Unknown`/`Conflicted` before invoking Genesis SLM (zero unverified synthesis).
2. **Post-NLG Alignment Gate (Retaining V5.8 Hygiene):** Continue running `has_unbound_known_slot`, `has_glued_camelcase`, `only_allowed_numbers`, role-slot binding, and domain language locks over the Genesis draft, falling back cleanly to verified deterministic composition on rejection.
3. **WASM Efficiency Constraint:** Keep the graph agenda stack zero-heap-churn (bounded `SmallVec`/pre-sized scratch vectors in `AetherCognitiveEngine`), targeting `< 1 ms` symbolic overhead (`< 0.5 MB` extra static code in `aether.wasm`) so `>= 99%` of turn latency stays inside neural inference while lifting composition reliability from V5.8's `2/8` toward `>= 7/8`.

---

## 3. Strict Isolation From V5.8 Release Candidate

- None of the V6 interfaces above are enabled or mixed into AETHER V5.8 crates.
- All V5.8 code remains cleanly reproducible on branch `aether-v5.8` with zero unvalidated V6 dependencies.
