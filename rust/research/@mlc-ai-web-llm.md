# Research: Rust Replacements for `@mlc-ai/web-llm`

Date: 2026-12-01
Scope: Evaluate primary-source Rust crates capable of replacing `@mlc-ai/web-llm` for on-device browser WebGPU LLM inference inside AETHER AI V3 (ADR-001, ADR-002).

## What `@mlc-ai/web-llm` Currently Provides
In `src/llm/engine.ts` and `src/llm/models.ts`, `@mlc-ai/web-llm` v0.2.89 provides:
1. Pre-compiled MLC/TVM WebGPU compute shaders for 173 quantized chat models (including `Qwen2.5-0.5B-Instruct-q4f16_1-MLC`, `Qwen2.5-1.5B-Instruct-q4f16_1-MLC`, `SmolLM2-360M-Instruct-q4f16_1-MLC`, `Llama-3.2-1B-Instruct-q4f16_1-MLC`).
2. Asynchronous Cache API weight downloading with granular `InitProgressReport` callbacks.
3. OpenAI-compatible `chat.completions.create({ stream: true })` streaming iterator.
4. Mid-generation cancellation (`interruptGenerate()`).
5. Built-in tokenizer, chat template formatting, and KV-cache management inside the browser WebGPU context.

## Evaluated Rust Alternatives (Primary Sources)

### 1. Hugging Face Candle (`candle-core`, `candle-nn`, `candle-transformers`)
- **Primary Sources:**
  - Repository: https://github.com/huggingface/candle
  - Docs: https://docs.rs/candle-core and https://docs.rs/candle-nn
- **Architecture & WASM Status:**
  - Pure Rust minimalist ML framework supporting CPU, CUDA, and Apple Metal backends.
  - Compiles to `wasm32-unknown-unknown` (demonstrated in `candle-wasm-examples` for Llama, Phi, Whisper).
- **Critical Finding / Semantic Trap:**
  - Official mainline `huggingface/candle` **does NOT have an official WebGPU (`wgpu`) backend merged**. Official WASM builds execute strictly on **WASM CPU**, which is orders of magnitude slower than WebGPU for 0.5B to 1.5B LLMs and easily hits single-threaded browser freezes without SharedArrayBuffer/COOP/COEP headers (which GitHub Pages does not allow setting via custom HTTP headers).
  - Community `wgpu` forks exist (experimental), but they are unofficial and lack production parity for all Qwen2.5/Llama3.2 quantized ops.
- **Fit for Browser WebGPU Replacement:** Partial / CPU-only in official WASM (Not a drop-in replacement for WebGPU LLM inference today).

### 2. Burn (`burn-core`, `burn-wgpu`, CubeCL)
- **Primary Sources:**
  - Repository: https://github.com/tracel-ai/burn
  - Docs: https://docs.rs/burn-wgpu and https://docs.rs/burn-core
- **Architecture & WASM Status:**
  - Pure Rust deep learning framework with a first-class JIT compute stack (`burn-wgpu` / CubeCL) that compiles directly to `wasm32-unknown-unknown` targeting browser **WebGPU** and WebGL2.
  - Supports browser async GPU readbacks (`into_data_async().await`) and WASM memory constraints (`exclusive-memory-only`).
- **Critical Finding / Semantic Trap:**
  - Unlike `@mlc-ai/web-llm`, Burn is a tensor/DL framework rather than a turnkey pre-packaged chat-model runtime with 173 hosted quantized WebGPU model bundles.
  - Running Qwen2.5-1.5B or Llama-3.2-1B requires maintaining custom model definitions, converting and hosting quantized weights (sharded under 2GB/4GB WASM linear memory ceilings), wiring tokenizers (`tokenizers` crate WASM compatibility issues with `onig`/C regex), implementing chat templates, KV-cache, sampling, and Cache API persistence manually.
- **Fit for Browser WebGPU Replacement:** Viable pure-Rust WebGPU backend, but high engineering and weight-hosting complexity compared to `@mlc-ai/web-llm`.

### 3. `llama-cpp-2` (Rust bindings to `llama.cpp`) & `wllama`
- **Primary Sources:**
  - `ggml-org/llama.cpp`: https://github.com/ggml-org/llama.cpp
  - `ngxson/wllama`: https://github.com/ngxson/wllama
- **Architecture & WASM Status:**
  - `llama-cpp-2` is a Rust FFI crate wrapping C/C++ `llama.cpp`. It targets **native OS binaries** (Windows/Linux/macOS with a C++ toolchain), NOT browser `wasm32-unknown-unknown`.
  - Browser execution of `llama.cpp` uses Emscripten via `ngxson/wllama` (a TypeScript/JS SDK), with multi-threading requiring COOP/COEP headers (not configurable on standard GitHub Pages).
- **Fit for Browser WebGPU Replacement:** Not suitable for browser Rust/WASM (only viable if switching AETHER AI to a Native Desktop/CLI/Tauri app).

### 4. `ort` / `ort-web` (Rust bindings to ONNX Runtime)
- **Primary Sources:**
  - Docs: https://docs.rs/ort
  - ONNX Runtime Web: https://onnxruntime.ai
- **Architecture & WASM Status:**
  - `ort-web` bridges Rust/WASM to `onnxruntime-web` and its WebGPU Execution Provider.
- **Critical Finding / Semantic Trap:**
  - Still depends on the JavaScript `onnxruntime-web` runtime in the browser and requires ONNX-exported generative models plus custom autoregressive decode loops and KV-cache management.
- **Fit for Browser WebGPU Replacement:** Indirect wrapper; does not eliminate JS browser runtime dependency and adds complexity over `@mlc-ai/web-llm`.

## Semantic Traps Found Across All Browser Rust LLM Options
1. **WASM 32-bit Memory Ceiling (2GB / 4GB):** Loading unsharded model weights into WASM linear memory crashes browser tabs; weights must be streamed/sharded directly into GPU buffers.
2. **GitHub Pages COOP/COEP Header Limitation:** Standard GitHub Pages cannot serve `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` headers needed for WASM `SharedArrayBuffer` CPU multi-threading. WebGPU compute shaders avoid this bottleneck.
3. **Tokenizer Crate Portability:** Hugging Face `tokenizers` crate defaults to `onig` (C library); WASM builds must disable default features and use `unstable_wasm` / pure-Rust regex or JS tokenization.
4. **Main Thread Blocking:** Any synchronous Rust inference loop freezes the React DOM unless isolated inside a Web Worker with async message passing.

## Recommendation for `src/llm/` Split
When porting `src/llm/`, split it cleanly into two layers:
1. **Port to Rust (100% portable, deterministic, zero external ML runtime risk):**
   - `src/llm/fallback.ts` (`generateDeterministicInsight`)
   - `src/llm/models.ts` (model catalog & validation)
   - `buildSystemPrompt(metrics)` from `src/llm/engine.ts` (strict anti-hallucination prompt construction & privacy guardrails)
2. **Keep as Thin Browser Interop Shell (unless migrating to Native Desktop/Tauri):**
   - `@mlc-ai/web-llm` WebGPU execution (`CreateMLCEngine`, streaming chunks, `interruptGenerate`) and `navigator.gpu` detection (`src/llm/webgpu.ts`).
   - If a pure-Rust LLM inference runtime is desired later, **Burn (`burn-wgpu`)** is the primary browser-WebGPU candidate, while **Candle / llama-cpp-2** are primary candidates only for a **native desktop (Tauri/CLI)** build.
