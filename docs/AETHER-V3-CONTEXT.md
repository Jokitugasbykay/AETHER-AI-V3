# AETHER AI V3 — Context Handoff for Antigravity

## What this project is
AETHER AI V3 is a **brand-new, standalone web application**, not an integration into Journaling Trade. It will be developed independently as a private, local-inference AI assistant, with future potential as a trading-journal analyst.

## Background
An earlier AETHER desktop prototype used Python, Qt, SQLite and Ollama / Qwen. That prototype is only historical reference. Do **not** execute its generator, port PyQt6, or overwrite the old desktop project.

## Non-negotiable boundaries
- Start with a **new empty folder** named `AETHER-AI-V3` and work only inside that folder.
- Do **not** open, inspect, modify or connect to the user's Journaling Trade project or repository.
- Do **not** use or import actual trading journal data, credentials, API keys, broker accounts or user secrets.
- Do **not** trade, recommend live orders or execute broker commands.
- Do **not** push code, create repositories, publish a GitHub Pages site or deploy without explicit permission.
- Do not assume GitHub Pages offers private access. Treat anything published there as potentially public.
- No cloud AI inference, hosted LLM API, Python backend or Ollama server required for the web prototype.

## Proposed stack
React + TypeScript + Vite, WebLLM + WebGPU where supported; TypeScript-only deterministic analytics; synthetic trading dataset; GitHub Pages compatible static output. Detect capability before loading AI, and ask before any model-weight download.

## Key acceptance criteria
AETHER should run as a standalone web app with a responsive chat UI, visible model-loading state, streamed output and a working Stop control; only use synthetic trades; clearly label unsupported WebGPU or missing model; never invent analytics numbers; keep data local and never place journal data in the source repository. Separate analytics calculations from LLM explanations.

## Initial task
Inspect **only** the new workspace, plan a modular structure, implement V3 in that workspace, and report actual test results honestly. Do not pretend to have subagents or test capabilities that are unavailable.

Read `AETHER-V3-MASTER-PROMPT.md` for full implementation instructions.
