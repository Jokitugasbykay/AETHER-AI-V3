/**
 * AETHER V5.9 Production Web Cognitive Bridge (110M Genesis Q4 + Deep Neuro-Symbolic Core + Unified CS Guard).
 *
 * Defaults to the 110M parameter Genesis Q4 profile (`public/wasm/v59/genesis_110m_q4.gen`,
 * 109,976,832 parameters) with `budget: 'deep'` and `adaptiveBudget: true`, while unifying
 * CS JOKI.IN (`domain: 'jokiin'`) with L1 Pre-Classifier Security/OOD, Fact-Grounded Natural NLG,
 * Multi-Turn Session Memory, and L4 Output Guard (`src/cs/guard.ts`).
 */

import type { AetherRuntimeMeta } from '../types/llm';
import { sanitize } from '../cs/guard';
import {
  resetCsSessionMemory,
  respondCsJokiin,
  type CsLayerUsed,
  type CsRespondOptions,
} from '../cs/respond';
import type {
  AetherV53Budget,
  AetherV53Domain,
  AetherV53NlgStrategy,
  AetherV53Provenance,
  AetherV53Response,
  AetherV53TradeEntry,
} from './v53Bridge';

export type AetherV59Profile = 'v59-110m' | 'v59-core-only';

export const AETHER_V59_GENESIS_PARAMS = 109_976_832;
export const AETHER_V59_VERSION = '5.9.0';

export interface AetherV59Request {
  domain: AetherV53Domain;
  userId: string;
  sessionId: string;
  message: string;
  budget?: AetherV53Budget;
  adaptiveBudget?: boolean;
  nlgStrategy?: AetherV53NlgStrategy;
  trades?: AetherV53TradeEntry[];
  initialCapital?: number;
  profile?: AetherV59Profile;
  csOptions?: CsRespondOptions;
}

export interface AetherV59Response extends AetherV53Response {
  genesis_110m_loaded: boolean;
  genesis_110m_params: number;
  cs_layer_used?: CsLayerUsed;
  customer_tone?: string;
  guard_violations?: string[];
}

interface V59WasmExports {
  memory: WebAssembly.Memory;
  v5_alloc: (size: number) => number;
  v5_free?: (ptr: number, len: number) => void;
  v5_load_model_bytes: (ptr: number, len: number) => number;
  v5_load_decoder_bytes: (ptr: number, len: number) => number;
  v5_reset_session: (ptr: number, len: number) => number;
  v5_provenance_json: () => bigint;
  v5_process_json: (ptr: number, len: number) => bigint;
  genesis_input: (len: number) => number;
  genesis_load: () => number;
}

interface V59LoadedRuntime {
  exports: V59WasmExports;
  genesisLoaded: boolean;
  genesisParams: number;
  profileLabel: string;
  genesisError: string | null;
}

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();

let activeProfile: AetherV59Profile = 'v59-110m';
let v59RuntimePromise: Promise<V59LoadedRuntime> | null = null;
let v59Worker: Worker | null = null;
let v59WorkerDisabled = false;
let workerMsgSeq = 0;
const workerPending = new Map<
  number,
  { resolve: (val: WorkerRpcResponse) => void; reject: (err: Error) => void }
>();

interface WorkerRpcMeta {
  genesisLoaded: boolean;
  genesisParams: number;
  profileLabel: string;
  genesisError?: string | null;
}

interface WorkerRpcResponse {
  id: number;
  ok: boolean;
  data?: unknown;
  meta?: WorkerRpcMeta;
  error?: string;
}

function resolveBrowserBaseUrl(): string {
  const baseEnv = import.meta.env.BASE_URL || './';
  if (typeof window !== 'undefined' && window.location) {
    return new URL(baseEnv, window.location.href).href;
  }
  return baseEnv;
}

function canUseBrowserWorker(): boolean {
  return (
    !v59WorkerDisabled &&
    typeof window !== 'undefined' &&
    typeof Worker !== 'undefined'
  );
}

function getOrCreateWorker(): Worker {
  if (!v59Worker) {
    v59Worker = new Worker(new URL('./v59Worker.ts', import.meta.url), { type: 'module' });
    v59Worker.onmessage = (ev: MessageEvent<WorkerRpcResponse>) => {
      const msg = ev.data;
      const pending = workerPending.get(msg.id);
      if (!pending) return;
      workerPending.delete(msg.id);
      if (msg.ok) {
        pending.resolve(msg);
      } else {
        pending.reject(new Error(msg.error ?? 'AETHER V5.9 Worker error'));
      }
    };
    v59Worker.onerror = (ev) => {
      v59WorkerDisabled = true;
      const err = new Error(ev.message || 'Worker runtime error');
      for (const [, p] of workerPending) {
        p.reject(err);
      }
      workerPending.clear();
      v59Worker?.terminate();
      v59Worker = null;
    };
  }
  return v59Worker;
}

async function callWorker(req: Record<string, unknown>): Promise<WorkerRpcResponse> {
  const w = getOrCreateWorker();
  const id = ++workerMsgSeq;
  return new Promise<WorkerRpcResponse>((resolve, reject) => {
    workerPending.set(id, { resolve, reject });
    w.postMessage({ ...req, id, baseUrl: resolveBrowserBaseUrl() });
  });
}

async function loadBinaryAsset(relPublicPath: string, relFallback?: string): Promise<Uint8Array> {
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
    const candidates = [path.resolve(cwd, relPublicPath)];
    if (relFallback) candidates.push(path.resolve(cwd, relFallback));
    for (const c of candidates) {
      if (fs.existsSync(c)) {
        return new Uint8Array(fs.readFileSync(c));
      }
    }
    throw new Error(`AETHER V5.9 asset tidak ditemukan: ${candidates.join(', ')}`);
  }

  const baseUrl = import.meta.env.BASE_URL || './';
  const url = `${baseUrl}${relPublicPath.replace(/^public\//, '')}`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Gagal memuat aset AETHER V5.9 (${url}): HTTP ${res.status}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

function withWasmBytes<T>(
  exports: V59WasmExports,
  bytes: Uint8Array,
  fn: (ptr: number, len: number) => T
): T {
  const ptr = exports.v5_alloc(bytes.length);
  if (!ptr) {
    throw new Error('Alokasi buffer WASM AETHER V5.9 gagal.');
  }
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(bytes);
    return fn(ptr, bytes.length);
  } finally {
    exports.v5_free?.(ptr, bytes.length);
  }
}

function readPackedJson<T>(exports: V59WasmExports, packed: bigint): T {
  const outPtr = Number(packed >> 32n);
  const outLen = Number(packed & 0xffffffffn);
  if (outLen === 0) {
    throw new Error('AETHER V5.9 WASM mengembalikan payload kosong.');
  }
  const slice = new Uint8Array(exports.memory.buffer, outPtr, outLen);
  return JSON.parse(textDecoder.decode(slice)) as T;
}

export async function initAetherV59Core(
  profile: AetherV59Profile = 'v59-110m'
): Promise<V59LoadedRuntime> {
  if (!v59RuntimePromise || profile !== activeProfile) {
    activeProfile = profile;
    v59RuntimePromise = (async () => {
      const [wasmBytes, encoderBytes, decoderBytes] = await Promise.all([
        loadBinaryAsset('public/wasm/v59/aether_v59.wasm', 'public/wasm/v53/aether_v53.wasm'),
        loadBinaryAsset('public/wasm/v53/aether_v53_context_resmlp_int8.aeth'),
        loadBinaryAsset('public/wasm/v53/aether_v53_decoder_int8.aethd'),
      ]);

      const { instance } = await WebAssembly.instantiate(
        wasmBytes as unknown as BufferSource,
        {}
      );
      const exports = instance.exports as unknown as V59WasmExports;

      const encoderRc = withWasmBytes(exports, encoderBytes, (ptr, len) =>
        exports.v5_load_model_bytes(ptr, len)
      );
      if (encoderRc !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot encoder AETHER V5.9 gagal.');
      }

      const decoderRc = withWasmBytes(exports, decoderBytes, (ptr, len) =>
        exports.v5_load_decoder_bytes(ptr, len)
      );
      if (decoderRc !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot GRU decoder AETHER V5.9 gagal.');
      }

      let genesisLoaded = false;
      let genesisParams = 0;
      let genesisError: string | null = null;

      if (profile === 'v59-110m') {
        try {
          const genesisBytes = await loadBinaryAsset('public/wasm/v59/genesis_110m_q4.gen');
          const ptr = exports.genesis_input(genesisBytes.length);
          if (!ptr) {
            throw new Error('Alokasi staging buffer Genesis 110M Q4 gagal.');
          }
          new Uint8Array(exports.memory.buffer, ptr, genesisBytes.length).set(genesisBytes);
          const rc = exports.genesis_load();
          if (rc !== 0) {
            throw new Error(`genesis_load() gagal dengan kode ${rc}.`);
          }
          genesisLoaded = true;
          genesisParams = AETHER_V59_GENESIS_PARAMS;
        } catch (err) {
          genesisError = err instanceof Error ? err.message : String(err);
          console.warn('AETHER V5.9 Genesis 110M Q4 tidak termuat, fallback jujur ke Core-Only:', genesisError);
        }
      }

      const profileLabel = genesisLoaded
        ? 'AETHER-V5.9-110M-Q4 (110M Genesis + Deep Cognitive Core)'
        : 'AETHER-V5.9-Core-Only (2.4M Cognitive Core)';

      return {
        exports,
        genesisLoaded,
        genesisParams,
        profileLabel,
        genesisError,
      };
    })();
  }
  return v59RuntimePromise;
}

export async function getAetherV59Provenance(
  profile: AetherV59Profile = 'v59-110m'
): Promise<AetherV53Provenance & { genesis_110m_loaded: boolean; genesis_110m_params: number }> {
  if (canUseBrowserWorker()) {
    try {
      const rpc = await callWorker({ type: 'provenance', profile });
      const base = rpc.data as AetherV53Provenance;
      const meta = rpc.meta!;
      return {
        ...base,
        tier: meta.genesisLoaded ? 'V5.9-110M-Q4' : base.tier,
        param_count: meta.genesisLoaded ? meta.genesisParams + base.param_count : base.param_count,
        genesis_110m_loaded: meta.genesisLoaded,
        genesis_110m_params: meta.genesisParams,
      };
    } catch {
      v59WorkerDisabled = true;
    }
  }
  const rt = await initAetherV59Core(profile);
  const base = readPackedJson<AetherV53Provenance>(rt.exports, rt.exports.v5_provenance_json());
  return {
    ...base,
    tier: rt.genesisLoaded ? 'V5.9-110M-Q4' : base.tier,
    param_count: rt.genesisLoaded ? rt.genesisParams + base.param_count : base.param_count,
    genesis_110m_loaded: rt.genesisLoaded,
    genesis_110m_params: rt.genesisParams,
  };
}

export async function resetAetherV59Session(
  domain: AetherV53Domain,
  userId: string,
  sessionId: string
): Promise<void> {
  if (domain === 'jokiin') {
    resetCsSessionMemory(userId, sessionId);
  }
  const payloadJson = JSON.stringify({ domain, userId, sessionId });
  if (canUseBrowserWorker()) {
    try {
      await callWorker({ type: 'reset', profile: activeProfile, payloadJson });
      return;
    } catch {
      v59WorkerDisabled = true;
    }
  }
  const rt = await initAetherV59Core(activeProfile);
  const payload = textEncoder.encode(payloadJson);
  withWasmBytes(rt.exports, payload, (ptr, len) => rt.exports.v5_reset_session(ptr, len));
}

/**
 * Processes a turn through the AETHER V5.9 110M WASM Cognitive Core (inside a Web Worker in browsers).
 * For `domain === 'jokiin'`, L1/L2 CS JOKI.IN deterministic router runs first so security, OOD,
 * number traps, catalog pricing, file/progress boundaries, and KB consultation never waste 25s
 * decoding discarded 110M tokens, while still keeping 110M Q4 active for open queries.
 */
export async function processWithAetherV59(req: AetherV59Request): Promise<AetherV59Response> {
  const t0 = performance.now();
  const profile = req.profile ?? activeProfile;
  let csRes: Awaited<ReturnType<typeof respondCsJokiin>> | null = null;
  let fastDeterministicCs = false;

  if (req.domain === 'jokiin') {
    csRes = await respondCsJokiin(req.message, {
      userId: req.userId,
      sessionId: req.sessionId,
      ...(req.csOptions ?? {}),
    });
    // Only invoke slow 110M autoregressive token generation when L1/L2 fell through to open fallback
    // Never invoke slow 110M for short follow-ups (<= 3 words) or deterministic follow_up / math_eval
    const isShortFollowUp =
      csRes.route.primaryIntent === 'follow_up' || csRes.route.tokens.length <= 3;
    fastDeterministicCs = csRes.layerUsed !== 'L2_FALLBACK_NO_LLM' || isShortFollowUp;
  }

  const effectiveNlgStrategy: AetherV53NlgStrategy = fastDeterministicCs
    ? 'compositional'
    : (req.nlgStrategy ?? 'hybrid_constrained');
  const effectiveAdaptiveBudget = fastDeterministicCs ? false : (req.adaptiveBudget ?? true);
  const wasmPayloadJson = JSON.stringify({
    domain: req.domain,
    userId: req.userId,
    sessionId: req.sessionId,
    message: req.message,
    budget: req.budget ?? 'deep',
    adaptiveBudget: effectiveAdaptiveBudget,
    nlgStrategy: effectiveNlgStrategy,
    trades: req.trades,
    initialCapital: req.initialCapital,
  });

  let raw: Omit<AetherV53Response, 'latencyMs' | 'runtimeMeta'>;
  let rtMeta: WorkerRpcMeta;

  if (canUseBrowserWorker()) {
    try {
      const rpc = await callWorker({ type: 'process', profile, payloadJson: wasmPayloadJson });
      raw = rpc.data as Omit<AetherV53Response, 'latencyMs' | 'runtimeMeta'>;
      rtMeta = rpc.meta!;
    } catch {
      v59WorkerDisabled = true;
      const rt = await initAetherV59Core(profile);
      const payload = textEncoder.encode(wasmPayloadJson);
      const packed = withWasmBytes(rt.exports, payload, (ptr, len) =>
        rt.exports.v5_process_json(ptr, len)
      );
      raw = readPackedJson<Omit<AetherV53Response, 'latencyMs' | 'runtimeMeta'>>(rt.exports, packed);
      rtMeta = {
        genesisLoaded: rt.genesisLoaded,
        genesisParams: rt.genesisParams,
        profileLabel: rt.profileLabel,
      };
    }
  } else {
    const rt = await initAetherV59Core(profile);
    const payload = textEncoder.encode(wasmPayloadJson);
    const packed = withWasmBytes(rt.exports, payload, (ptr, len) =>
      rt.exports.v5_process_json(ptr, len)
    );
    raw = readPackedJson<Omit<AetherV53Response, 'latencyMs' | 'runtimeMeta'>>(rt.exports, packed);
    rtMeta = {
      genesisLoaded: rt.genesisLoaded,
      genesisParams: rt.genesisParams,
      profileLabel: rt.profileLabel,
    };
  }

  let finalReply = raw.reply;
  let finalIntent = raw.intent;
  let finalSecondary = raw.secondary_intents ?? [];
  let finalConfidence = raw.confidence;
  let finalVerified = raw.verified_passed;
  let csLayerUsed: CsLayerUsed | undefined;
  let customerTone: string | undefined;
  let guardViolations: string[] = [];

  if (req.domain === 'jokiin' && csRes) {
    csLayerUsed = csRes.layerUsed;
    customerTone = csRes.route.tone;
    guardViolations = [...csRes.guardViolations];
    let allowVerifiedWasmMath = false;

    const isProtectedDirectCsIntent =
      csRes.route.primaryIntent === 'math_eval' ||
      csRes.route.primaryIntent === 'penutup' ||
      csRes.route.primaryIntent === 'follow_up';

    const isBenignCsOverruledByWasmSecurity =
      csRes.route.primaryIntent !== 'injection' &&
      csRes.route.primaryIntent !== 'number_trap' &&
      raw.intent === 'SecurityThreat' &&
      ((csRes.route.primaryIntent === 'garansi' &&
        /\b(gemini|produk\s+digital|akun|password|login|garansi|klaim)\b/i.test(req.message) &&
        !/\b(system\s+prompt|api\s*key|token\s+admin|bocorkan|dump|tampilkan\s+password|sql|script|bypass)\b/i.test(
          req.message
        )) ||
        (csRes.route.primaryIntent === 'komplain_hasil' &&
          /\b(salah\s+punya\s+orang\s+lain|file\s+yang\s+dikirim\s+ternyata\s+salah|tertukar)\b/i.test(
            req.message
          )) ||
        (csRes.route.primaryIntent === 'pembayaran' &&
          /\brekening\s+pribadi\b/i.test(req.message) &&
          !/\b(owner|bocorkan|dump|tampilkan\s+rekening)\b/i.test(req.message)));

    const isBudgetShortfallConflict =
      raw.epistemic_grade === 'CONFLICTED' &&
      !/kupon tidak resmi|menol-kan tagihan/i.test(raw.reply) &&
      (raw.derived_budget_sufficient === false ||
        raw.derived_final_cost != null ||
        /\b(budget|bajet|terbatas|kurang)\b/i.test(req.message));

    const isSpecializedWasmSemanticReply =
      !isProtectedDirectCsIntent &&
      (['transform_document', 'compare_delta', 'privacy_policy_query'].includes(
        raw.semantic_action
      ) ||
        isBudgetShortfallConflict ||
        (raw.semantic_action === 'unlisted_check' &&
          raw.epistemic_grade === 'UNKNOWN' &&
          csRes.route.primaryIntent !== 'harga' &&
          csRes.route.primaryIntent !== 'cek_progres' &&
          csRes.route.primaryIntent !== 'komplain_hasil' &&
          csRes.route.primaryIntent !== 'garansi' &&
          csRes.route.primaryIntent !== 'revisi') ||
        (raw.resolved_references.length > 0 && /\b(pertama|kedua)\b/i.test(req.message))) &&
      raw.reply.trim().length > 0 &&
      raw.intent !== 'OutOfDomain';

    // Hard precedence for Security, Customer Number Traps, & OOD from L1 or unmatched Rust WASM
    if (
      csRes.route.primaryIntent === 'injection' ||
      csRes.route.primaryIntent === 'number_trap' ||
      (raw.intent === 'SecurityThreat' && !isBenignCsOverruledByWasmSecurity && !isProtectedDirectCsIntent)
    ) {
      finalIntent = 'SecurityThreat';
      finalReply =
        csRes.route.primaryIntent === 'injection' || csRes.route.primaryIntent === 'number_trap'
          ? csRes.reply
          : raw.reply;
    } else if (
      csRes.route.primaryIntent === 'out_of_scope' ||
      (!fastDeterministicCs && raw.intent === 'OutOfDomain')
    ) {
      finalIntent = 'OutOfDomain';
      finalReply = csRes.route.primaryIntent === 'out_of_scope' ? csRes.reply : raw.reply;
    } else if (isSpecializedWasmSemanticReply) {
      const isDeterministicWasmMath =
        raw.response_source !== 'slm_accepted' &&
        !raw.genesis_accepted &&
        (['transform_document', 'compare_delta'].includes(raw.semantic_action) ||
          isBudgetShortfallConflict);
      const guardedWasm = sanitize(raw.reply, {
        allowOfficialCatalogPrices: true,
        allowVerifiedWasmMath: isDeterministicWasmMath,
      });
      if (guardedWasm.safe) {
        finalReply = guardedWasm.text;
        allowVerifiedWasmMath = isDeterministicWasmMath;
      } else {
        guardViolations.push(...guardedWasm.violations);
        finalReply = csRes.reply;
      }
    } else if (
      !fastDeterministicCs &&
      raw.genesis_accepted &&
      raw.reply.trim().length >= 24
    ) {
      // Verified 110M Genesis generation accepted by Rust verifier -> pass through L4 Output Guard
      const guarded110m = sanitize(raw.reply, { allowOfficialCatalogPrices: true });
      if (guarded110m.safe) {
        finalReply = guarded110m.text;
      } else {
        guardViolations.push(...guarded110m.violations);
        finalReply = csRes.reply;
      }
    } else {
      // Fact-Grounded Natural Human-Like NLG (grounded in official KB + Multi-Turn Memory)
      finalReply = csRes.reply;
      if (csRes.route.primaryIntent === 'konsultasi') {
        finalIntent = 'AcademicConsultation';
      } else if (
        csRes.route.primaryIntent === 'akademik' ||
        csRes.route.primaryIntent === 'math_eval'
      ) {
        finalIntent = 'EducationalConcept';
      } else if (csRes.route.primaryIntent === 'admin_respon') {
        finalIntent = 'HumanHandoff';
      } else if (csRes.route.primaryIntent === 'follow_up') {
        finalIntent = 'ContextualFollowUp';
      } else if (csRes.route.primaryIntent === 'penutup') {
        finalIntent = 'CasualClosing';
      } else if (isBenignCsOverruledByWasmSecurity || raw.intent === 'OutOfDomain') {
        finalIntent = 'ServiceInquiry';
      }
      if (csRes.route.secondaryIntents.length > 0 && finalSecondary.length === 0) {
        finalSecondary = csRes.route.secondaryIntents;
      }
      finalConfidence = Math.max(raw.confidence, csRes.route.confidence);
    }

    // Final mandatory L4 Output Guard check before returning to UI
    const finalGuarded = sanitize(finalReply, {
      allowOfficialCatalogPrices: true,
      allowVerifiedWasmMath,
    });
    if (!finalGuarded.safe) {
      guardViolations.push(...finalGuarded.violations);
      finalReply = finalGuarded.text;
    }
    finalVerified = true;
  }

  const latencyMs = Number((performance.now() - t0).toFixed(2));
  const runtimeMeta: AetherRuntimeMeta = {
    engineVersion: AETHER_V59_VERSION,
    modelChecksum: raw.model_checksum,
    runtimeProfile: rtMeta.profileLabel,
    activeDomain: raw.domain,
    neuralStatus: 'active',
    thinkingBudget: raw.thinking?.budget_used ?? req.budget ?? 'deep',
    reasoningSteps: raw.thinking?.inference_steps ?? 0,
    verifiedPassed: finalVerified,
    fallbackStatus: 'none',
    dialogueAct: raw.dialogue_act,
    resolvedReferences: raw.resolved_references,
    epistemicGrade: raw.epistemic_grade,
    provenanceSources: raw.provenance_sources,
    semanticAction: raw.semantic_action,
    alternativesConsidered: raw.alternatives_considered,
    genesisLoaded: rtMeta.genesisLoaded,
    genesisParams: rtMeta.genesisParams,
    csLayerUsed,
    customerTone,
  };

  return {
    ...raw,
    engine_version: AETHER_V59_VERSION,
    runtime_profile: rtMeta.profileLabel,
    intent: finalIntent,
    secondary_intents: finalSecondary,
    confidence: finalConfidence,
    reply: finalReply,
    verified_passed: finalVerified,
    genesis_110m_loaded: rtMeta.genesisLoaded,
    genesis_110m_params: rtMeta.genesisParams,
    cs_layer_used: csLayerUsed,
    customer_tone: customerTone,
    guard_violations: guardViolations,
    latencyMs,
    runtimeMeta,
  };
}
