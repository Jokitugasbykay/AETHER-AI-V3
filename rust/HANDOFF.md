# AETHER AI V3 Rust Migration Handoff

## Current Checkpoint (2026-12-01, Session 2)
- Completed Wave 1 Unit #1: `src/analytics/` -> `rust/analytics-rs` (`napi-rs`), `gate` 12/12 PASS, `diff` 218/218.
- Completed Wave 1 Unit #2: `src/llm/` -> `rust/llm-rs` (`napi-rs`, `--keep detectWebGPU`, `--keep AetherLLMEngine` per ADR-005), `gate` 12/12 PASS, `diff` 220/220.
- Combined verified cases across Rust crates: **438/438 (100%)**.
- Shadow drop-ins generated at:
  - `rust/analytics-rs/shadow/analytics.shadow.ts`
  - `rust/llm-rs/shadow/llm.shadow.ts`
- Original TypeScript source files remain untouched; `npm run typecheck` PASS and `npm run test` 8/8 PASS.
- No `git commit` or `git push` performed yet for `rust/` files.

## Benchmark Note (Honest Verdict)
- `analytics-rs`: `calculateTradeMetrics` 0.18x (17.4 us TS vs 95.0 us Rust incl. bridge), `createEmptyMetrics` 0.05x (1.2 us TS vs 22.6 us Rust incl. bridge).
- `llm-rs`: `generateDeterministicInsight` 0.33x (10.1 us TS vs 30.3 us Rust incl. bridge).
- Bridge crossing cost dominates tiny single-call payloads; combining analytics + deterministic insight + prompt builder into one Rust/WASM core crate avoids repeated crossings and brings the Rust core into the browser Vite app.

## Key Links
- Plan: `rust/plan.md`
- Map & claims: `rust/MAP.md` and `rust/PORT_MAP.md`
- Decisions: `rust/DECISIONS.md` (ADR-001 through ADR-005)
- Glossary: `rust/GLOSSARY.md`
- WebLLM Research: `rust/research/@mlc-ai-web-llm.md`
- Completed Crates: `rust/analytics-rs/`, `rust/llm-rs/`

## Next Step
Wait for user go-ahead on:
1. Installing WASM toolchain (`rustup target add wasm32-unknown-unknown` + `wasm-bindgen-cli`) and compiling the verified Rust core (`analytics` + `llm` fallback/prompt builder) to browser WebAssembly for Vite + React integration, OR
2. Porting `src/storage/` next (note: `src/storage/` is a thin wrapper around browser `window.localStorage`), OR
3. Making a local git commit of all verified Phase 1 `rust/` artifacts first.
4. Load skill `rust-anything` when resuming.
