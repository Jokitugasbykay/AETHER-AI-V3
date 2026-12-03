/**
 * AETHER V5.2 Shared Neuro-Symbolic Cognitive Core Bridge (Rust + WebAssembly).
 * Serves ALL domains (`jokiin`, `trading`, and future domains) through ONE shared cognitive brain.
 *
 * Opus/Fable Security & Runtime Transparency Gates:
 * - Explicit WASM & FNV-1a checksum error handling (zero silent fallback to V4.1 or TypeScript stubs).
 * - Mandatory policy verification (`verified_passed === true`), zero reasoning-tag leakage,
 *   and Indonesian language consistency validation.
 * - Strict `(domain, userId, sessionId)` namespace isolation across JOKI.IN & Trading Journal.
 * - Zero simulated trading fallback: when `trades` is empty, engine reports `unknown`.
 */

import type { AetherRuntimeMeta } from '../types/llm';

export type AetherV52Domain = 'jokiin' | 'trading' | 'general';
export type AetherV52Budget = 'fast' | 'standard' | 'deep' | 'extended';
export type AetherV52Profile = 'micro' | 'nano';
export type AetherV52NlgStrategy = 'compositional' | 'neural_decoder' | 'hybrid_constrained';

export interface AetherV52TradeEntry {
  pair: string;
  session: string;
  pnl: number;
  return_r: number;
}

export interface AetherV52Request {
  domain: AetherV52Domain;
  userId: string;
  sessionId: string;
  message: string;
  budget?: AetherV52Budget;
  adaptiveBudget?: boolean;
  nlgStrategy?: AetherV52NlgStrategy;
  trades?: AetherV52TradeEntry[];
  initialCapital?: number;
}

export interface AetherV52Provenance {
  architecture: string;
  tier: string;
  param_count: number;
  int8_weight_bytes: number;
  quantization: string;
  teacher_provenance: string;
  teacher_license: string;
  artifact_checksum: number;
}

export interface AetherV52Response {
  engine_version: string;
  model_checksum: number;
  runtime_profile: string;
  domain: AetherV52Domain;
  intent: string;
  secondary_intents: string[];
  dialogue_act: string;
  dialogue_act_prob: number;
  emotional_tone: string;
  resolved_references: string[];
  epistemic_status: string;
  confidence: number;
  ood_energy: number;
  reply: string;
  nlg_strategy_used: AetherV52NlgStrategy;
  derived_final_cost: number | null;
  derived_budget_sufficient: boolean | null;
  thinking: {
    budget_requested: AetherV52Budget;
    budget_used: AetherV52Budget;
    auto_escalated: boolean;
    goals_decomposed: number;
    constraints_solved: number;
    contradictions_detected: number;
    hypotheses_evaluated: number;
    inference_steps: number;
    retrieval_hits: number;
    tool_calls: number;
    verify_iterations: number;
  };
  escalation_needed: boolean;
  verified_passed: boolean;
  latencyMs: number;
  runtimeMeta: AetherRuntimeMeta;
}

interface V52WasmExports {
  memory: WebAssembly.Memory;
  v5_alloc: (size: number) => number;
  v5_load_model_bytes: (ptr: number, len: number) => number;
  v5_load_decoder_bytes: (ptr: number, len: number) => number;
  v5_reset_session: (ptr: number, len: number) => number;
  v5_provenance_json: () => bigint;
  v5_process_json: (ptr: number, len: number) => bigint;
}

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();
let activeProfile: AetherV52Profile = 'micro';
let v52InstancePromise: Promise<V52WasmExports> | null = null;

async function loadBinaryAsset(relPublicPath: string, relRustFallback: string): Promise<Uint8Array> {
  const g = globalThis as unknown as {
    process?: { versions?: { node?: string }; cwd?: () => string };
  };
  if (typeof window === 'undefined' && g.process?.versions?.node && g.process.cwd) {
    const fsModId = `${'node:'}fs`;
    const pathModId = `${'node:'}path`;
    const fs = (await import(/* @vite-ignore */ fsModId)) as {
      existsSync: (p: string) => boolean;
      readFileSync: (p: string) => Uint8Array;
    };
    const path = (await import(/* @vite-ignore */ pathModId)) as {
      resolve: (...parts: string[]) => string;
    };
    const cwd = g.process.cwd();
    const candidates = [path.resolve(cwd, relPublicPath), path.resolve(cwd, relRustFallback)];
    for (const c of candidates) {
      if (fs.existsSync(c)) {
        return new Uint8Array(fs.readFileSync(c));
      }
    }
    throw new Error(`AETHER V5.2 asset tidak ditemukan: ${candidates.join(', ')}`);
  }

  const baseUrl = import.meta.env.BASE_URL || './';
  const url = `${baseUrl}${relPublicPath.replace(/^public\//, '')}`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Gagal memuat aset AETHER V5.2 (${url}): HTTP ${res.status}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

function readPackedJson<T>(exports: V52WasmExports, packed: bigint): T {
  const outPtr = Number(packed >> 32n);
  const outLen = Number(packed & 0xffffffffn);
  if (outLen === 0) {
    throw new Error('AETHER V5.2 WASM mengembalikan payload kosong.');
  }
  const slice = new Uint8Array(exports.memory.buffer, outPtr, outLen);
  return JSON.parse(textDecoder.decode(slice)) as T;
}

export async function initAetherV52Core(profile: AetherV52Profile = 'micro'): Promise<V52WasmExports> {
  if (!v52InstancePromise || profile !== activeProfile) {
    activeProfile = profile;
    const encoderPub =
      profile === 'nano'
        ? 'public/wasm/v52/aether_v52_nano_int8.aeth'
        : 'public/wasm/v52/aether_v52_micro_int8.aeth';
    const encoderRust =
      profile === 'nano'
        ? 'rust/aether-v5/assets/aether_v51_nano_int8.aeth'
        : 'rust/aether-v5/assets/aether_v52_micro_int8.aeth';

    v52InstancePromise = (async () => {
      const [wasmBytes, encoderBytes, decoderBytes] = await Promise.all([
        loadBinaryAsset(
          'public/wasm/v52/aether_v52.wasm',
          'rust/aether-v5/target/wasm32-unknown-unknown/release/aether_wasm.wasm'
        ),
        loadBinaryAsset(encoderPub, encoderRust),
        loadBinaryAsset(
          'public/wasm/v52/aether_v52_decoder_int8.aethd',
          'rust/aether-v5/assets/aether_v52_decoder_int8.aethd'
        ),
      ]);

      const { instance } = await WebAssembly.instantiate(
        wasmBytes as unknown as BufferSource,
        {}
      );
      const exports = instance.exports as unknown as V52WasmExports;

      const modPtr = exports.v5_alloc(encoderBytes.length);
      new Uint8Array(exports.memory.buffer, modPtr, encoderBytes.length).set(encoderBytes);
      const modRc = exports.v5_load_model_bytes(modPtr, encoderBytes.length);
      if (modRc !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot encoder AETHER V5.2 gagal.');
      }

      const decPtr = exports.v5_alloc(decoderBytes.length);
      new Uint8Array(exports.memory.buffer, decPtr, decoderBytes.length).set(decoderBytes);
      const decRc = exports.v5_load_decoder_bytes(decPtr, decoderBytes.length);
      if (decRc !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot GRU decoder AETHER V5.2 gagal.');
      }

      return exports;
    })().catch((err) => {
      v52InstancePromise = null;
      throw err;
    });
  }
  return v52InstancePromise;
}

export async function getAetherV52Provenance(): Promise<AetherV52Provenance> {
  const exports = await initAetherV52Core(activeProfile);
  return readPackedJson<AetherV52Provenance>(exports, exports.v5_provenance_json());
}

export async function resetAetherV52Session(
  domain: AetherV52Domain,
  userId: string,
  sessionId: string
): Promise<void> {
  if (!v52InstancePromise) return;
  const exports = await v52InstancePromise;
  const payload = textEncoder.encode(JSON.stringify({ domain, userId, sessionId }));
  const ptr = exports.v5_alloc(payload.length);
  new Uint8Array(exports.memory.buffer, ptr, payload.length).set(payload);
  exports.v5_reset_session(ptr, payload.length);
}

/**
 * Executes a turn strictly inside the shared AETHER V5.2 Rust/WASM Cognitive Core.
 * Enforces Opus/Fable audit gates and attaches transparent runtime telemetry.
 * Never silently falls back to V4.1 or TypeScript rule stubs.
 */
export async function processWithAetherV52(req: AetherV52Request): Promise<AetherV52Response> {
  if (!req.userId.trim() || !req.sessionId.trim()) {
    throw new Error('AETHER V5.2 mewajibkan userId dan sessionId valid untuk isolasi namespace.');
  }

  const t0 = performance.now();
  const exports = await initAetherV52Core(activeProfile);
  const payload = textEncoder.encode(
    JSON.stringify({
      domain: req.domain,
      userId: req.userId,
      sessionId: req.sessionId,
      message: req.message,
      budget: req.budget ?? 'standard',
      adaptiveBudget: req.adaptiveBudget ?? true,
      nlgStrategy: req.nlgStrategy ?? 'hybrid_constrained',
      trades: req.trades,
      initialCapital: req.initialCapital,
    })
  );

  const ptr = exports.v5_alloc(payload.length);
  new Uint8Array(exports.memory.buffer, ptr, payload.length).set(payload);
  const packed = exports.v5_process_json(ptr, payload.length);
  const raw = readPackedJson<Omit<AetherV52Response, 'latencyMs' | 'runtimeMeta'> & { error?: string }>(
    exports,
    packed
  );
  const latencyMs = Number((performance.now() - t0).toFixed(2));

  if (raw.error) {
    throw new Error(`AETHER V5.2 runtime error: ${raw.error}`);
  }
  if (!raw.verified_passed) {
    throw new Error('AETHER V5.2 policy gate memblokir respons yang tidak lolos verifikasi.');
  }
  const lowReply = raw.reply.toLowerCase();
  if (lowReply.includes('<think>') || lowReply.includes('</think>') || lowReply.includes('chain-of-thought')) {
    throw new Error('AETHER V5.2 audit gate memblokir kebocoran reasoning tag.');
  }

  const runtimeMeta: AetherRuntimeMeta = {
    engineVersion: raw.engine_version,
    modelChecksum: raw.model_checksum,
    runtimeProfile: raw.runtime_profile,
    activeDomain: raw.domain,
    neuralStatus: 'active',
    thinkingBudget: raw.thinking.budget_used,
    reasoningSteps: raw.thinking.inference_steps,
    verifiedPassed: raw.verified_passed,
    fallbackStatus: 'none',
    dialogueAct: raw.dialogue_act,
    resolvedReferences: raw.resolved_references,
  };

  // Expose structured diagnostic trace for automated & manual browser auditing (no UI redesign)
  const g = globalThis as unknown as {
    __AETHER_V52_TRACE__?: Array<AetherRuntimeMeta & { latencyMs: number; intent: string; replyPreview: string }>;
  };
  if (!g.__AETHER_V52_TRACE__) {
    g.__AETHER_V52_TRACE__ = [];
  }
  g.__AETHER_V52_TRACE__.push({
    ...runtimeMeta,
    latencyMs,
    intent: raw.intent,
    replyPreview: raw.reply.slice(0, 120),
  });
  if (g.__AETHER_V52_TRACE__.length > 50) {
    g.__AETHER_V52_TRACE__.shift();
  }

  return {
    ...raw,
    latencyMs,
    runtimeMeta,
  };
}
