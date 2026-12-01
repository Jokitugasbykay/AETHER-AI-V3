# AETHER AI V3 Rust Migration Map

## Goal
Migrate core logic of AETHER AI V3 from TypeScript to Rust in a Hybrid Rust + React architecture (see [DECISIONS.md](DECISIONS.md)), starting with `napi-rs` verification on Node.js and progressing unit-by-unit with `rust-anything gate` as the definition of done.

## ADR Index
- ADR-001: Hybrid Rust/WASM Core with React UI Shell
- ADR-002: Research Rust Replacements for `@mlc-ai/web-llm` Before Porting `src/llm/`
- ADR-003: Start with `napi-rs` Bridge on Node.js Before Adding WASM Toolchain
- ADR-004: In-Repo Isolation under `AETHER-AI-V3/rust/` with Strict Verification Bar
- ADR-005: Split `src/llm/` Between Pure Rust Deterministic Logic and Thin JS WebGPU Shell

## Unit Plan & State

| Wave | Unit | Target Role | Bridge Phase 1 | State | Crate | Verification |
| ---: | --- | --- | --- | --- | --- | --- |
| 0 | `src/types/` | Shared domain schemas | inline / crate types | open | TBD | Types represented on wire/JSON boundary |
| 1 | `src/analytics/` | Deterministic analytics engine | napi-rs | **done** (2026-12-01) | [analytics-rs](analytics-rs/src/port.rs) | `gate` PASS (12/12), `diff` 218/218, shadow generated, `bench` 0.10x geomean |
| 1 | `src/llm/` | Deterministic fallback insights (Rust) + WebGPU/WebLLM shell (JS) | napi-rs + `--keep` | **done** (2026-12-01) | [llm-rs](llm-rs/src/port.rs) | `gate` PASS (12/12), `diff` 240/240, 30/30 random-question parity, shadow generated (ADR-005) |
| 1 | `src/data/` | Synthetic trade fixtures (0 function exports; constant data) | keep / shared crate | open | TBD | 20 fictional trades (`SYNTHETIC_TRADES`) |
| 2 | `src/storage/` | Local storage persistence (`localStorage` browser API) | keep / wasm web-sys | open | TBD | 7 functions wrapping `window.localStorage` |
| 1 | `src/components/` | React UI components | keep-in-js | out-of-scope (ADR-001) | - | Stays in React/TSX |
| 3 | `src/App.tsx` | React root orchestrator | keep-in-js | out-of-scope (ADR-001) | - | Stays in React/TSX |
| 4 | `src/main.tsx` | React DOM entrypoint | keep-in-js | out-of-scope (ADR-001) | - | Stays in React/TSX |

## Measured State
See generated [PORT_MAP.md](PORT_MAP.md) from `rust-anything map . --write`.

## Out of Scope
- Modifying Journaling Trade or legacy AETHER desktop Phase 2 repositories.
- Connecting real trading data, broker APIs, or automated order execution.
- Automatic `git push`, GitHub Pages activation, or public deployment.
- Editing original TS files via `rust-anything enable` before explicit user approval.

## Open Questions
- Both core computational/deterministic units (`src/analytics/` and `src/llm/` pure core) now pass `gate` (438/438 recorded cases total).
- Remaining non-UI units are `src/storage/` (browser `localStorage` wrapper) and constant fixtures (`src/data/`, `src/types/`).
- Next high-value milestone: install `wasm32-unknown-unknown` + `wasm-bindgen-cli` and compile a unified browser WASM crate (`aether-core-wasm` or `wasm-bindgen` bridges) so the Vite React web app runs the proven Rust analytics + deterministic insight engine directly in the browser!
