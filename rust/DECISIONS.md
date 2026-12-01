# AETHER AI V3 Rust Migration Architecture Decision Records (ADRs)

## ADR-001: Hybrid Rust/WASM Core with React UI Shell
Status: accepted (2026-12-01)
Context: AETHER AI V3 is a standalone browser-first web application (React + TypeScript + Vite) designed for GitHub Pages compatibility and on-device execution without a Python or native server backend. `rust-anything analyze` marks `src/components/`, `src/App.tsx`, and `src/main.tsx` as `keep` (UI code).
Decision: Adopt a Hybrid Rust + React architecture. Port all core domain logic, deterministic analytics, synthetic datasets, deterministic fallback insights, and prompt construction to Rust, while keeping the React UI components (`src/components/`, `src/App.tsx`, `src/main.tsx`) in TypeScript/TSX.
Consequences: Preserves full browser compatibility, zero backend requirement, and GitHub Pages static deployment while giving the core engine Rust memory safety, deterministic execution, and native/WASM performance.

## ADR-002: Research Rust Replacements for @mlc-ai/web-llm Before Porting src/llm/
Status: accepted (2026-12-01)
Context: `src/llm/engine.ts` depends on `@mlc-ai/web-llm` (fit: `unknown`), which executes WebGPU LLM inference inside the browser. Replacing it prematurely without verified primary-source data risks breaking browser WebGPU inference or introducing unsupported crates.
Decision: Research primary-source Rust alternatives (`candle`, `burn` / `burn-wgpu`, `ort-web`, `llama-cpp-2`, `wllama`) in `rust/research/@mlc-ai-web-llm.md` before porting `src/llm/`. Decide whether to keep `@mlc-ai/web-llm` as an interop shell or adopt a Rust WebGPU crate based on the research findings.
Consequences: Avoids hand-rolling or adopting non-WebGPU crates silently; unblocks independent porting of `src/analytics/` and pure logic units first.

## ADR-003: Start with napi-rs Bridge on Node.js Before Adding WASM Toolchain
Status: accepted (2026-12-01)
Context: `rustc 1.99.1`, `cargo 1.99.1` (`x86_64-pc-windows-msvc`), and `node v24.21.0` are installed and verified locally, whereas `wasm32-unknown-unknown` and `wasm-bindgen-cli` are not installed yet. `rust-anything` supports `--kind napi` immediately on the current toolchain for `record`, `build`, `diff`, `bench`, `shadow`, and `gate`.
Decision: Scaffold and prove Unit #1 (`src/analytics/`) first using `--kind napi` without installing the WASM toolchain yet. Once core units are proven in Rust (`port.rs` is target-agnostic), add `wasm32-unknown-unknown` and `wasm-bindgen` for browser integration in a later wave when approved.
Consequences: Zero upfront toolchain installation friction; enables immediate end-to-end verification (`diff`, `bench`, `shadow`, `gate`) on `src/analytics/` using real Node execution and Vitest call recording.

## ADR-004: In-Repo Isolation under AETHER-AI-V3/rust/ with Strict Verification Bar
Status: accepted (2026-12-01)
Context: The project must remain isolated from Journaling Trade and legacy desktop prototypes, use only synthetic data, and never push or deploy automatically without explicit user approval.
Decision: Keep all Rust migration artifacts, crates, research, and plans inside `AETHER-AI-V3/rust/`. Require 100% pass on `rust-anything diff` and `rust-anything gate` for each unit before reporting completion. Do not modify original TypeScript source files (`rust-anything enable`) or run `git push` without explicit go-ahead.
Consequences: Original TypeScript implementation remains intact and runnable as ground-truth reference throughout the migration.

## ADR-005: Split src/llm/ Between Pure Rust Deterministic Logic and Thin JS WebGPU Shell
Status: accepted (2026-12-01)
Context: Primary-source research in `rust/research/@mlc-ai-web-llm.md` established that official Hugging Face Candle WASM is CPU-only, `llama-cpp-2` is native C++ FFI only, and Burn `burn-wgpu` lacks turnkey quantized Qwen2.5/Llama3.2 browser model bundles. Meanwhile, `generateDeterministicInsight` in `src/llm/fallback.ts` is pure deterministic logic with zero external ML dependencies.
Decision: Port `generateDeterministicInsight` into `rust/llm-rs` via `rust-anything bridge --kind napi`, while keeping `detectWebGPU` (browser `navigator.gpu` API) and `AetherLLMEngine` (`@mlc-ai/web-llm` WebGPU runtime) in JS via `--keep`.
Consequences: Preserves full browser WebGPU inference and GitHub Pages compatibility while moving deterministic insight generation to Rust with 100% verified parity.
