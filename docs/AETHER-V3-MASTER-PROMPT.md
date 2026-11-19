# AETHER AI V3 — Standalone Web Project (Antigravity)

Act as a Senior Frontend Engineer, Local AI Engineer and Quantitative Analytics Engineer.

## Objective
Develop a **NEW, INDEPENDENT** AETHER AI V3 project in the current empty `AETHER-AI-V3` workspace. It is intended to become a personal trading-journal intelligence agent **in the future**, but it must have **zero integration** with Journaling Trade today.

## Scope and guardrails
1. Do not inspect, access, modify, migrate or deploy Journaling Trade. Do not change AETHER desktop Phase 2.
2. Make all changes only inside the new workspace. Never run an attached historical generator unless the user separately authorizes it.
3. Never ingest real trades or user secrets. Use an obviously fictional synthetic trade dataset.
4. No real trading advice, automated order execution, broker connections, paid inference, third-party LLM API or API keys.
5. No Git push or deployment without approval; explain that public GitHub Pages hosting does not restrict access to a website.
6. Avoid destructive operations; propose a plan before installing or downloading substantial dependencies/assets.

## Stack
- React + TypeScript + Vite; modular, clean, responsive interface.
- WebLLM + WebGPU for on-device/browser-local inference, with a compatible lightweight chat model **verified against the installed WebLLM version**.
- No Python, PyQt6, Ollama backend or cloud inference in this web app.
- Deterministic trading calculations in TypeScript; browser-local mock data.
- GitHub Pages-ready static build, including correct base path handling.

## MVP features
- Modern AETHER chat UI in Indonesian/English with empty, loading, ready, generating, error and unsupported states.
- Explain user consent, model storage/download size and browser requirements before downloading model weights; do not load without affirmative consent.
- Streamed response display and functional cancellation, with lifecycle and error-handling tests.
- Clearly distinguish real AI responses from scripted fallback; if WebGPU is not supported, offer **analytics-only mode** without pretending it is LLM inference.
- Deterministic analytics for synthetic trades: trade count, win rate, gross profit/loss, profit factor and expectancy. Drawdown requires an explicit consistent equity-series definition; do not calculate metrics if inputs are insufficient.
- Ask the AI to explain only precomputed analytics; have tests ensuring figures come from computation, not LLM inventions.
- Context limited to permitted in-memory/synthetic data. Optional browser-only conversation persistence, with clear reset controls; no sensitive data in repository.
- Accessible keyboard support, responsive desktop/mobile layout, readable progress and helpful empty/error states.

## Architecture
Keep separate modules for UI, WebLLM engine, analytics, synthetic-data fixtures and tests. Use typed interfaces so a **future** read-only journal-data adapter could be written, but do not implement that adapter now.

## Execution
1. Confirm workspace is new/isolated and explain plan.
2. Initialize independent Vite project.
3. Implement chat, model loading with opt-in and analytics using only mock data.
4. Write focused unit tests for analytics, privacy boundaries and cancellation; run typecheck/build and browser smoke tests if available.
5. Record exact executed commands, results as PASS/FAIL/BLOCKED, and any remaining browser/device requirements.
6. Stop before git push/deploy; request permission if publishing is later needed.

Do not claim production-ready or AI inference PASS until WebGPU model inference has actually been tested.

BEGIN GREENFIELD DEVELOPMENT.
