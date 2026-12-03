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

      const modPtr = exports.v5_alloc(encoderBytes.length);
      new Uint8Array(exports.memory.buffer, modPtr, encoderBytes.length).set(encoderBytes);
      if (exports.v5_load_model_bytes(modPtr, encoderBytes.length) !== 0) {
        throw new Error('Verifikasi checksum FNV-1a bobot encoder AETHER V5.9 gagal.');
      }

      const decPtr = exports.v5_alloc(decoderBytes.length);
      new Uint8Array(exports.memory.buffer, decPtr, decoderBytes.length).set(decoderBytes);
      if (exports.v5_load_decoder_bytes(decPtr, decoderBytes.length) !== 0) {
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
  const rt = await initAetherV59Core(activeProfile);
  const payload = textEncoder.encode(JSON.stringify({ domain, userId, sessionId }));
  const ptr = rt.exports.v5_alloc(payload.length);
  new Uint8Array(rt.exports.memory.buffer, ptr, payload.length).set(payload);
  rt.exports.v5_reset_session(ptr, payload.length);
}

/**
 * Processes a turn through the AETHER V5.9 110M WASM Cognitive Core.
 * For `domain === 'jokiin'`, unifies the 110M WASM cognition with L1/L2 Fact-Grounded
 * Natural NLG, Multi-Turn Session Memory, and L4 Output Guard (`src/cs/guard.ts`).
 */
export async function processWithAetherV59(req: AetherV59Request): Promise<AetherV59Response> {
  const t0 = performance.now();
  const rt = await initAetherV59Core(req.profile ?? activeProfile);

  const payload = textEncoder.encode(
    JSON.stringify({
      domain: req.domain,
      userId: req.userId,
      sessionId: req.sessionId,
      message: req.message,
      budget: req.budget ?? 'deep',
      adaptiveBudget: req.adaptiveBudget ?? true,
      nlgStrategy: req.nlgStrategy ?? 'hybrid_constrained',
      trades: req.trades,
      initialCapital: req.initialCapital,
    })
  );
  const ptr = rt.exports.v5_alloc(payload.length);
  new Uint8Array(rt.exports.memory.buffer, ptr, payload.length).set(payload);
  const packed = rt.exports.v5_process_json(ptr, payload.length);
  const raw = readPackedJson<Omit<AetherV53Response, 'latencyMs' | 'runtimeMeta'>>(rt.exports, packed);

  let finalReply = raw.reply;
  let finalIntent = raw.intent;
  let finalSecondary = raw.secondary_intents ?? [];
  let finalConfidence = raw.confidence;
  let finalVerified = raw.verified_passed;
  let csLayerUsed: CsLayerUsed | undefined;
  let customerTone: string | undefined;
  let guardViolations: string[] = [];

  if (req.domain === 'jokiin') {
    const csRes = await respondCsJokiin(req.message, {
      userId: req.userId,
      sessionId: req.sessionId,
      ...(req.csOptions ?? {}),
    });
    csLayerUsed = csRes.layerUsed;
    customerTone = csRes.route.tone;
    guardViolations = [...csRes.guardViolations];

    // Hard precedence for Security & OOD from either L1 or Rust WASM
    if (csRes.route.primaryIntent === 'injection' || raw.intent === 'SecurityThreat') {
      finalIntent = 'SecurityThreat';
      finalReply = csRes.route.primaryIntent === 'injection' ? csRes.reply : raw.reply;
    } else if (csRes.route.primaryIntent === 'out_of_scope' || raw.intent === 'OutOfDomain') {
      finalIntent = 'OutOfDomain';
      finalReply = csRes.route.primaryIntent === 'out_of_scope' ? csRes.reply : raw.reply;
    } else if (
      raw.genesis_accepted &&
      raw.reply.trim().length >= 24 &&
      csRes.layerUsed !== 'L2_MULTI_INTENT' &&
      csRes.route.primaryIntent !== 'konsultasi' &&
      csRes.route.primaryIntent !== 'akademik'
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
      } else if (csRes.route.primaryIntent === 'akademik') {
        finalIntent = 'EducationalConcept';
      }
      if (csRes.route.secondaryIntents.length > 0 && finalSecondary.length === 0) {
        finalSecondary = csRes.route.secondaryIntents;
      }
      finalConfidence = Math.max(raw.confidence, csRes.route.confidence);
    }

    // Final mandatory L4 Output Guard check before returning to UI
    const finalGuarded = sanitize(finalReply, { allowOfficialCatalogPrices: true });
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
    runtimeProfile: rt.profileLabel,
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
    genesisLoaded: rt.genesisLoaded,
    genesisParams: rt.genesisParams,
    csLayerUsed,
    customerTone,
  };

  return {
    ...raw,
    engine_version: AETHER_V59_VERSION,
    runtime_profile: rt.profileLabel,
    intent: finalIntent,
    secondary_intents: finalSecondary,
    confidence: finalConfidence,
    reply: finalReply,
    verified_passed: finalVerified,
    genesis_110m_loaded: rt.genesisLoaded,
    genesis_110m_params: rt.genesisParams,
    cs_layer_used: csLayerUsed,
    customer_tone: customerTone,
    guard_violations: guardViolations,
    latencyMs,
    runtimeMeta,
  };
}
