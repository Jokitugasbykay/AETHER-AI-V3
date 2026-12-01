import type {
  AetherV4Response,
  ConversationMemory,
  CustomerIntent,
  CustomerSentiment,
  CustomerTone,
  EscalationSummary,
  ExtractedEntities,
  PolicyValidationResult,
} from './types';

interface WasmCoreExports {
  memory: WebAssembly.Memory;
  wasm_alloc: (size: number) => number;
  wasm_dealloc: (ptr: number, size: number) => void;
  aether_process_json: (ptr: number, len: number) => bigint;
  aether_reset_session: (ptr: number, len: number) => void;
  aether_session_count: () => number;
}

let wasmPromise: Promise<WasmCoreExports> | null = null;
const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();

async function loadWasmBytes(): Promise<Uint8Array> {
  // Node.js / Vitest environment (avoid static 'node:*' literals & global `process` typing in browser build)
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
    const candidates = [
      path.resolve(cwd, 'public/wasm/aether_core.wasm'),
      path.resolve(
        cwd,
        'rust/aether-core-rs/target/wasm32-unknown-unknown/release/aether_core_rs.wasm'
      ),
    ];
    for (const candidate of candidates) {
      if (fs.existsSync(candidate)) {
        return new Uint8Array(fs.readFileSync(candidate));
      }
    }
    throw new Error(`WASM binary not found in candidates: ${candidates.join(', ')}`);
  }

  // Browser environment
  const url = `${import.meta.env.BASE_URL || './'}wasm/aether_core.wasm`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Gagal memuat ${url}: HTTP ${res.status}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

export async function initAetherWasmCore(): Promise<WasmCoreExports> {
  if (!wasmPromise) {
    wasmPromise = (async () => {
      const bytes = await loadWasmBytes();
      const instantiated = await WebAssembly.instantiate(
        bytes as unknown as BufferSource,
        {}
      );
      return instantiated.instance.exports as unknown as WasmCoreExports;
    })();
  }
  return wasmPromise;
}

interface RawRustResponse {
  reply: string;
  intent: CustomerIntent;
  secondaryIntents: CustomerIntent[];
  confidence: number;
  focus: string;
  state: AetherV4Response['state'];
  sentiment: CustomerSentiment;
  tone: CustomerTone;
  entities: ExtractedEntities;
  retrievedDocIds: string[];
  policyValidation: PolicyValidationResult;
  escalation: EscalationSummary | null;
  followUps: string[];
  neuralTopIntents: Array<[CustomerIntent, number]>;
  negationDetected: boolean;
  contextRelation?: 'carry_context' | 'topic_switch' | 'correction_of_prev';
  neuralParamCount?: number;
  engineMode: string;
  memorySnapshot: ConversationMemory;
}

export interface AetherWasmResponse extends AetherV4Response {
  focus: string;
  neuralTopIntents: Array<[CustomerIntent, number]>;
  negationDetected: boolean;
  contextRelation?: 'carry_context' | 'topic_switch' | 'correction_of_prev';
  neuralParamCount?: number;
  engineMode: string;
}

export async function processMessageViaWasm(
  message: string,
  sessionId: string,
  externalDocSimilarities?: Array<[string, number]>
): Promise<AetherWasmResponse> {
  const start = performance.now();
  const exports = await initAetherWasmCore();

  const payload = JSON.stringify({
    message,
    sessionId,
    timestampMs: Date.now(),
    externalDocSimilarities: externalDocSimilarities ?? null,
  });
  const inBytes = textEncoder.encode(payload);
  const inPtr = exports.wasm_alloc(inBytes.length);
  if (inPtr === 0) {
    throw new Error('WASM allocation failed');
  }

  let outPtr = 0;
  let outLen = 0;

  try {
    const memView = new Uint8Array(exports.memory.buffer);
    memView.set(inBytes, inPtr);

    const packed = exports.aether_process_json(inPtr, inBytes.length);
    outPtr = Number((packed >> 32n) & 0xffffffffn);
    outLen = Number(packed & 0xffffffffn);

    if (outPtr === 0 || outLen === 0) {
      throw new Error('Empty WASM response');
    }

    const latestMem = new Uint8Array(exports.memory.buffer);
    const outJson = textDecoder.decode(latestMem.subarray(outPtr, outPtr + outLen));
    const parsed = JSON.parse(outJson) as RawRustResponse & { error?: string };

    if (parsed.error) {
      throw new Error(`WASM core error: ${parsed.error}`);
    }

    const latencyMs = Number(Math.max(0.02, performance.now() - start).toFixed(3));

    return {
      reply: parsed.reply,
      intent: parsed.intent,
      secondaryIntents: parsed.secondaryIntents ?? [],
      confidence: parsed.confidence,
      state: parsed.state,
      sentiment: parsed.sentiment,
      tone: parsed.tone,
      entities: parsed.entities,
      retrievedDocIds: parsed.retrievedDocIds ?? [],
      policyValidation: parsed.policyValidation,
      escalation: parsed.escalation ?? null,
      followUps: parsed.followUps ?? [],
      latencyMs,
      memorySnapshot: parsed.memorySnapshot,
      focus: parsed.focus,
      neuralTopIntents: parsed.neuralTopIntents ?? [],
      negationDetected: parsed.negationDetected,
      contextRelation: parsed.contextRelation,
      neuralParamCount: parsed.neuralParamCount,
      engineMode: parsed.engineMode,
    };
  } finally {
    exports.wasm_dealloc(inPtr, inBytes.length);
    if (outPtr !== 0 && outLen !== 0) {
      exports.wasm_dealloc(outPtr, outLen);
    }
  }
}

export async function resetWasmSession(sessionId: string): Promise<void> {
  const exports = await initAetherWasmCore();
  const inBytes = textEncoder.encode(sessionId);
  const inPtr = exports.wasm_alloc(inBytes.length);
  if (inPtr === 0) return;
  try {
    new Uint8Array(exports.memory.buffer).set(inBytes, inPtr);
    exports.aether_reset_session(inPtr, inBytes.length);
  } finally {
    exports.wasm_dealloc(inPtr, inBytes.length);
  }
}

export async function getWasmSessionCount(): Promise<number> {
  const exports = await initAetherWasmCore();
  return exports.aether_session_count();
}
