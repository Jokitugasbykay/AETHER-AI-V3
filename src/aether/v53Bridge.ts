/**
 * AETHER V5.3 Shared Cognitive Core Bridge (Rust + WebAssembly).
 * Serves ALL domains (`jokiin`, `trading`, and future domains) through ONE shared cognitive brain
 * with Semantic Role Parsing, 5-State Epistemic Provenance Verification, and Thinking Engine V4.
 *
 * Security & Runtime Transparency Gates:
 * - Explicit WASM & FNV-1a checksum verification (zero silent fallback to V4.1 or TS stubs).
 * - Mandatory policy consistency (`verified_passed === true`), zero reasoning-tag leakage,
 *   and language consistency verification.
 * - Strict `(domain, userId, sessionId)` namespace isolation across JOKI.IN & Trading Journal.
 */

import type { AetherRuntimeMeta } from '../types/llm';

export type AetherV53Domain = 'jokiin' | 'trading' | 'general';
export type AetherV53Budget = 'fast' | 'standard' | 'deep' | 'extended';
export type AetherV53Profile = 'resmlp' | 'attention';
export type AetherV53NlgStrategy = 'compositional' | 'neural_decoder' | 'hybrid_constrained';

export interface AetherV53TradeEntry {
  pair: string;
  session: string;
  pnl: number;
  return_r: number;
}

export interface AetherV53Request {
  domain: AetherV53Domain;
  userId: string;
  sessionId: string;
  message: string;
  budget?: AetherV53Budget;
  adaptiveBudget?: boolean;
  nlgStrategy?: AetherV53NlgStrategy;
  trades?: AetherV53TradeEntry[];
  initialCapital?: number;
}

export interface AetherV53Provenance {
  architecture: string;
  tier: string;
  param_count: number;
  int8_weight_bytes: number;
  quantization: string;
  teacher_provenance: string;
  teacher_license: string;
  artifact_checksum: number;
}

export interface AetherV53Response {
  engine_version: string;
  model_checksum: number;
  runtime_profile: string;
  domain: AetherV53Domain;
  intent: string;
  secondary_intents: string[];
  dialogue_act: string;
  dialogue_act_prob: number;
  emotional_tone: string;
  resolved_references: string[];
  epistemic_status: string;
  epistemic_grade: string;
  provenance_sources: string[];
  alternatives_considered: number;
  semantic_action: string;
  facets_resolved: string[];
  confidence: number;
  ood_energy: number;
  reply: string;
  nlg_strategy_used: AetherV53NlgStrategy;
  derived_final_cost: number | null;
  derived_budget_sufficient: boolean | null;
  thinking: {
    budget_requested: AetherV53Budget;
    budget_used: AetherV53Budget;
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
  genesis_accepted?: boolean | null;
  genesis_raw_draft?: string | null;
  genesis_rejection_reason?: string | null;
  response_source?: string | null;
  domain_route?: {
    route: 'jokiin' | 'trading' | 'ambiguous' | 'out_of_domain';
    active_domain: 'jokiin' | 'trading' | 'general';
    explicit_switch_requested: boolean;
    joki_evidence_score: number;
    trading_evidence_score: number;
    ood_evidence: boolean;
    reason: string;
  } | null;
  requires_llm_tutor?: boolean | null;
  tutor_system_prompt?: string | null;
  semantic_frame?: {
    raw_text: string;
    normalized_text: string;
    typo_analysis?: {
      raw_input: string;
      interpreted_text: string;
      confidence: 'high' | 'medium' | 'low';
      confidence_score: number;
      detected_errors: Array<{
        original: string;
        interpreted: string;
        kind: string;
        score: number;
        context_boost: number;
      }>;
      alternatives: Array<{
        original: string;
        interpreted: string;
        kind: string;
        score: number;
        context_boost: number;
      }>;
      unclear_tokens: string[];
      slang_preserved: string[];
      needs_clarification: boolean;
      clarification_prompt?: string | null;
    } | null;
  };
  latencyMs: number;
  runtimeMeta: AetherRuntimeMeta;
}

interface V53WasmExports {
  memory: WebAssembly.Memory;
  v5_alloc: (size: number) => number;
  v5_load_model_bytes: (ptr: number, len: number) => number;
  v5_load_decoder_bytes: (ptr: number, len: number) => number;
  v5_reset_session: (ptr: number, len: number) => number;
  v5_provenance_json: () => bigint;
  v5_process_json: (ptr: number, len: number) => bigint;
  genesis_input: (len: number) => number;
  genesis_load: () => number;
}

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();
let activeProfile: AetherV53Profile = 'resmlp';
let v53InstancePromise: Promise<V53WasmExports> | null = null;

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
    throw new Error(`AETHER V5.3 asset tidak ditemukan: ${candidates.join(', ')}`);
  }

  const baseUrl = import.meta.env.BASE_URL || './';
  const url = `${baseUrl}${relPublicPath.replace(/^public\//, '')}`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Gagal memuat aset AETHER V5.3 (${url}): HTTP ${res.status}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

function readPackedJson<T>(exports: V53WasmExports, packed: bigint): T {
  const outPtr = Number(packed >> 32n);
  const outLen = Number(packed & 0xffffffffn);
  if (outLen === 0) {
    throw new Error('AETHER V5.3 WASM mengembalikan payload kosong.');
  }
  const slice = new Uint8Array(exports.memory.buffer, outPtr, outLen);
  return JSON.parse(textDecoder.decode(slice)) as T;
}

export async function initAetherV53Core(profile: AetherV53Profile = 'resmlp'): Promise<V53WasmExports> {
  if (!v53InstancePromise || profile !== activeProfile) {
    activeProfile = profile;
    const research = import.meta.env.DEV && typeof window !== 'undefined'
      && ['localhost', '127.0.0.1', '[::1]'].includes(window.location.hostname)
      && new URLSearchParams(window.location.search).get('aetherResearch') === 'v58';
    const encoderPub = research ? 'public/wasm/research-v58/encoder.aeth' :
      profile === 'attention'
        ? 'public/wasm/v53/aether_v53_role_attention_int8.aeth'
        : 'public/wasm/v53/aether_v53_context_resmlp_int8.aeth';
    const encoderRust =
      profile === 'attention'
        ? 'rust/aether-v5/assets/aether_v53_role_attention_int8.aeth'
        : 'rust/aether-v5/assets/aether_v53_context_resmlp_int8.aeth';

    v53InstancePromise = (async () => {
      const [wasmBytes, encoderBytes, decoderBytes] = await Promise.all([
        loadBinaryAsset(
          research ? 'public/wasm/research-v58/aether.wasm' : 'public/wasm/v53/aether_v53.wasm',
          'rust/aether-v5/target/wasm32-unknown-unknown/release/aether_wasm.wasm'
        ),
        loadBinaryAsset(encoderPub, encoderRust),
        loadBinaryAsset(
          'public/wasm/v53/aether_v53_decoder_int8.aethd',
          'rust/aether-v5/assets/aether_v52_decoder_int8.aethd'
        ),
      ]);

      const { instance } = await WebAssembly.instantiate(
        wasmBytes as unknown as BufferSource,
        {}
      );
      const exports = instance.exports as unknown as V53WasmExports;

      const modPtr = exports.v5_alloc(encoderBytes.length);
      new Uint8Array(exports.memory.buffer, modPtr, encoderBytes.length).set(encoderBytes);
      const modRc = exports.v5_load_model_bytes(modPtr, encoderBytes.length);
      if (modRc !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot encoder AETHER V5.3 gagal.');
      }

      const decPtr = exports.v5_alloc(decoderBytes.length);
      new Uint8Array(exports.memory.buffer, decPtr, decoderBytes.length).set(decoderBytes);
      const decRc = exports.v5_load_decoder_bytes(decPtr, decoderBytes.length);
      if (decRc !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot GRU decoder AETHER V5.3 gagal.');
      }
      if (research) {
        const genesisBytes = await loadBinaryAsset('public/wasm/research-v58/genesis.gen', '');
        const ptr = exports.genesis_input(genesisBytes.length);
        if (!ptr) throw new Error('Alokasi bobot Genesis V5.8 gagal.');
        new Uint8Array(exports.memory.buffer, ptr, genesisBytes.length).set(genesisBytes);
        if (exports.genesis_load() !== 0) throw new Error('Verifikasi bobot Genesis V5.8 gagal.');
      }

      return exports;
    })().catch((err) => {
      v53InstancePromise = null;
      throw err;
    });
  }
  return v53InstancePromise;
}

export async function getAetherV53Provenance(): Promise<AetherV53Provenance> {
  const exports = await initAetherV53Core(activeProfile);
  return readPackedJson<AetherV53Provenance>(exports, exports.v5_provenance_json());
}

export async function resetAetherV53Session(
  domain: AetherV53Domain,
  userId: string,
  sessionId: string
): Promise<void> {
  if (!v53InstancePromise) return;
  const exports = await v53InstancePromise;
  const payload = textEncoder.encode(JSON.stringify({ domain, userId, sessionId }));
  const ptr = exports.v5_alloc(payload.length);
  new Uint8Array(exports.memory.buffer, ptr, payload.length).set(payload);
  exports.v5_reset_session(ptr, payload.length);
}

/**
 * Executes a turn strictly inside the shared AETHER V5.3 Rust/WASM Cognitive Core.
 * Enforces epistemic audit gates and attaches runtime transparency telemetry.
 */
export async function processWithAetherV53(req: AetherV53Request): Promise<AetherV53Response> {
  if (!req.userId.trim() || !req.sessionId.trim()) {
    throw new Error('AETHER V5.3 mewajibkan userId dan sessionId valid untuk isolasi namespace.');
  }

  const t0 = performance.now();
  const exports = await initAetherV53Core(activeProfile);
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
  const raw = readPackedJson<Omit<AetherV53Response, 'latencyMs' | 'runtimeMeta'> & { error?: string }>(
    exports,
    packed
  );
  const latencyMs = Number((performance.now() - t0).toFixed(2));

  if (raw.error) {
    throw new Error(`AETHER V5.3 runtime error: ${raw.error}`);
  }
  if (!raw.verified_passed) {
    throw new Error('AETHER V5.3 policy gate memblokir respons yang tidak lolos verifikasi.');
  }
  const lowReply = raw.reply.toLowerCase();
  if (lowReply.includes('<think>') || lowReply.includes('</think>') || lowReply.includes('chain-of-thought')) {
    throw new Error('AETHER V5.3 audit gate memblokir kebocoran reasoning tag.');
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
    epistemicGrade: raw.epistemic_grade,
    provenanceSources: raw.provenance_sources,
    semanticAction: raw.semantic_action,
    alternativesConsidered: raw.alternatives_considered,
  };

  const g = globalThis as unknown as {
    __AETHER_V53_TRACE__?: Array<AetherRuntimeMeta & { latencyMs: number; intent: string; replyPreview: string }>;
  };
  if (!g.__AETHER_V53_TRACE__) {
    g.__AETHER_V53_TRACE__ = [];
  }
  g.__AETHER_V53_TRACE__.push({
    ...runtimeMeta,
    latencyMs,
    intent: raw.intent,
    replyPreview: raw.reply.slice(0, 120),
  });
  if (g.__AETHER_V53_TRACE__.length > 80) {
    g.__AETHER_V53_TRACE__.shift();
  }

  return {
    ...raw,
    latencyMs,
    runtimeMeta,
  };
}
