/**
 * AETHER V5.1 Local Rust/WASM Cognitive Core Bridge.
 * Enforces Opus/Fable production integration gates:
 * - Explicit WASM & FNV-1a artifact integrity error handling (zero silent fallback to V4.1/TS).
 * - Mandatory policy verification (`verified_passed === true`, zero reasoning-tag leaks).
 * - Strict `(domain, userId, sessionId)` namespace isolation across JOKI.IN & Trading Journal.
 * - Zero simulated trading fallback: when `trades` is omitted/empty, engine reports `unknown`.
 */

export type AetherV51Domain = 'jokiin' | 'trading' | 'general';
export type AetherV51Budget = 'fast' | 'standard' | 'deep' | 'extended';
export type AetherV51NlgStrategy = 'compositional' | 'neural_decoder' | 'hybrid_constrained';

export interface AetherV51TradeEntry {
  pair: string;
  session: string;
  pnl: number;
  return_r: number;
}

export interface AetherV51Request {
  domain: AetherV51Domain;
  userId: string;
  sessionId: string;
  message: string;
  budget?: AetherV51Budget;
  adaptiveBudget?: boolean;
  nlgStrategy?: AetherV51NlgStrategy;
  trades?: AetherV51TradeEntry[];
  initialCapital?: number;
}

export interface AetherV51Provenance {
  architecture: string;
  tier: string;
  param_count: number;
  int8_weight_bytes: number;
  quantization: string;
  teacher_provenance: string;
  teacher_license: string;
  artifact_checksum: number;
}

export interface AetherV51Response {
  domain: AetherV51Domain;
  intent: string;
  secondary_intents: string[];
  dialogue_act: string;
  dialogue_act_prob: number;
  epistemic_status: string;
  confidence: number;
  ood_energy: number;
  reply: string;
  nlg_strategy_used: AetherV51NlgStrategy;
  derived_final_cost: number | null;
  derived_budget_sufficient: boolean | null;
  thinking: {
    budget_requested: AetherV51Budget;
    budget_used: AetherV51Budget;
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
}

interface V51WasmExports {
  memory: WebAssembly.Memory;
  v5_alloc: (size: number) => number;
  v5_load_model_bytes: (ptr: number, len: number) => number;
  v5_load_decoder_bytes: (ptr: number, len: number) => number;
  v5_provenance_json: () => bigint;
  v5_process_json: (ptr: number, len: number) => bigint;
}

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();
let v51InstancePromise: Promise<V51WasmExports> | null = null;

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
    throw new Error(`AETHER V5.1 asset missing: ${candidates.join(', ')}`);
  }

  const baseUrl = import.meta.env.BASE_URL || './';
  const url = `${baseUrl}${relPublicPath.replace(/^public\//, '')}`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`AETHER V5.1 failed to fetch ${url}: HTTP ${res.status}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

function readPackedJson<T>(exports: V51WasmExports, packed: bigint): T {
  const outPtr = Number(packed >> 32n);
  const outLen = Number(packed & 0xffffffffn);
  if (outLen === 0) {
    throw new Error('AETHER V5.1 WASM returned empty response payload.');
  }
  const slice = new Uint8Array(exports.memory.buffer, outPtr, outLen);
  return JSON.parse(textDecoder.decode(slice)) as T;
}

export async function initAetherV51Core(): Promise<V51WasmExports> {
  if (!v51InstancePromise) {
    v51InstancePromise = (async () => {
      const [wasmBytes, encoderBytes, decoderBytes] = await Promise.all([
        loadBinaryAsset(
          'public/wasm/v51/aether_v51.wasm',
          'rust/aether-v5/target/wasm32-unknown-unknown/release/aether_wasm.wasm'
        ),
        loadBinaryAsset(
          'public/wasm/v51/aether_v51_micro_int8.aeth',
          'rust/aether-v5/assets/aether_v51_micro_int8.aeth'
        ),
        loadBinaryAsset(
          'public/wasm/v51/aether_v51_decoder_int8.aethd',
          'rust/aether-v5/assets/aether_v51_decoder_int8.aethd'
        ),
      ]);

      const { instance } = await WebAssembly.instantiate(
        wasmBytes as unknown as BufferSource,
        {}
      );
      const exports = instance.exports as unknown as V51WasmExports;

      const modPtr = exports.v5_alloc(encoderBytes.length);
      new Uint8Array(exports.memory.buffer, modPtr, encoderBytes.length).set(encoderBytes);
      const modRc = exports.v5_load_model_bytes(modPtr, encoderBytes.length);
      if (modRc !== 0) {
        throw new Error('AETHER V5.1 encoder checksum verification failed (possible corruption/tampering).');
      }

      const decPtr = exports.v5_alloc(decoderBytes.length);
      new Uint8Array(exports.memory.buffer, decPtr, decoderBytes.length).set(decoderBytes);
      const decRc = exports.v5_load_decoder_bytes(decPtr, decoderBytes.length);
      if (decRc !== 0) {
        throw new Error('AETHER V5.1 GRU decoder checksum verification failed.');
      }

      return exports;
    })().catch((err) => {
      v51InstancePromise = null;
      throw err;
    });
  }
  return v51InstancePromise;
}

export async function getAetherV51Provenance(): Promise<AetherV51Provenance> {
  const exports = await initAetherV51Core();
  return readPackedJson<AetherV51Provenance>(exports, exports.v5_provenance_json());
}

/**
 * Executes a turn strictly inside the AETHER V5.1 Rust/WASM Cognitive Core.
 * Enforces Opus/Fable audit gates: rejects unverified outputs, blocks reasoning-tag leaks,
 * and never falls back silently to V4.1 or TypeScript rule stubs.
 */
export async function processWithAetherV51(req: AetherV51Request): Promise<AetherV51Response> {
  if (!req.userId.trim() || !req.sessionId.trim()) {
    throw new Error('AETHER V5.1 requires explicit non-empty userId and sessionId for namespace isolation.');
  }

  const exports = await initAetherV51Core();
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
  const resp = readPackedJson<AetherV51Response & { error?: string }>(exports, packed);

  if (resp.error) {
    throw new Error(`AETHER V5.1 runtime error: ${resp.error}`);
  }
  if (!resp.verified_passed) {
    throw new Error('AETHER V5.1 policy gate blocked unverified response output.');
  }
  const lowReply = resp.reply.toLowerCase();
  if (lowReply.includes('<think>') || lowReply.includes('</think>') || lowReply.includes('chain-of-thought')) {
    throw new Error('AETHER V5.1 audit gate blocked reasoning-tag leakage.');
  }

  return resp;
}
