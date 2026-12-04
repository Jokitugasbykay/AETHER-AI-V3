/**
 * Web Worker runner for AETHER V5.9 WASM + 110M Genesis Q4.
 * Keeps all heavy WASM weight loading and autoregressive 110M inference
 * off the UI main thread so browser input and scrolling stay responsive.
 */

export type WorkerProfile = 'v59-110m' | 'v59-core-only';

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

interface WorkerRuntime {
  exports: V59WasmExports;
  genesisLoaded: boolean;
  genesisParams: number;
  profileLabel: string;
  genesisError: string | null;
}

type WorkerReq =
  | { id: number; type: 'init'; profile: WorkerProfile; baseUrl: string }
  | { id: number; type: 'provenance'; profile: WorkerProfile; baseUrl: string }
  | { id: number; type: 'reset'; profile: WorkerProfile; baseUrl: string; payloadJson: string }
  | { id: number; type: 'process'; profile: WorkerProfile; baseUrl: string; payloadJson: string };

const GENESIS_PARAMS = 109_976_832;
const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();

let activeProfile: WorkerProfile = 'v59-110m';
let runtimePromise: Promise<WorkerRuntime> | null = null;

async function fetchAsset(baseUrl: string, relPath: string): Promise<Uint8Array> {
  const cleanRel = relPath.replace(/^public\//, '').replace(/^\.\//, '');
  const resolved = new URL(cleanRel, baseUrl).href;
  const res = await fetch(resolved);
  if (!res.ok) {
    throw new Error(`Gagal memuat aset worker (${resolved}): HTTP ${res.status}`);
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
    throw new Error('Alokasi buffer WASM worker gagal.');
  }
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(bytes);
    return fn(ptr, bytes.length);
  } finally {
    exports.v5_free?.(ptr, bytes.length);
  }
}

function readPackedJson(exports: V59WasmExports, packed: bigint): unknown {
  const outPtr = Number(packed >> 32n);
  const outLen = Number(packed & 0xffffffffn);
  if (outLen === 0) {
    throw new Error('AETHER V5.9 WASM mengembalikan payload kosong.');
  }
  const slice = new Uint8Array(exports.memory.buffer, outPtr, outLen);
  return JSON.parse(textDecoder.decode(slice));
}

async function ensureRuntime(profile: WorkerProfile, baseUrl: string): Promise<WorkerRuntime> {
  if (!runtimePromise || profile !== activeProfile) {
    activeProfile = profile;
    runtimePromise = (async () => {
      const [wasmBytes, encoderBytes, decoderBytes] = await Promise.all([
        fetchAsset(baseUrl, 'wasm/v59/aether_v59.wasm'),
        fetchAsset(baseUrl, 'wasm/v53/aether_v53_context_resmlp_int8.aeth'),
        fetchAsset(baseUrl, 'wasm/v53/aether_v53_decoder_int8.aethd'),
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
          const genesisBytes = await fetchAsset(baseUrl, 'wasm/v59/genesis_110m_q4.gen');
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
          genesisParams = GENESIS_PARAMS;
        } catch (err) {
          genesisError = err instanceof Error ? err.message : String(err);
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
    })().catch((err) => {
      runtimePromise = null;
      throw err;
    });
  }
  return runtimePromise;
}

const workerScope = globalThis as unknown as {
  onmessage: ((ev: MessageEvent<WorkerReq>) => void) | null;
  postMessage: (msg: unknown) => void;
};

workerScope.onmessage = async (ev: MessageEvent<WorkerReq>) => {
  const req = ev.data;
  try {
    const rt = await ensureRuntime(req.profile, req.baseUrl);
    if (req.type === 'init') {
      workerScope.postMessage({
        id: req.id,
        ok: true,
        meta: {
          genesisLoaded: rt.genesisLoaded,
          genesisParams: rt.genesisParams,
          profileLabel: rt.profileLabel,
          genesisError: rt.genesisError,
        },
      });
      return;
    }

    if (req.type === 'provenance') {
      const data = readPackedJson(rt.exports, rt.exports.v5_provenance_json());
      workerScope.postMessage({
        id: req.id,
        ok: true,
        data,
        meta: {
          genesisLoaded: rt.genesisLoaded,
          genesisParams: rt.genesisParams,
          profileLabel: rt.profileLabel,
        },
      });
      return;
    }

    if (req.type === 'reset') {
      const payload = textEncoder.encode(req.payloadJson);
      withWasmBytes(rt.exports, payload, (ptr, len) => rt.exports.v5_reset_session(ptr, len));
      workerScope.postMessage({ id: req.id, ok: true });
      return;
    }

    const payload = textEncoder.encode(req.payloadJson);
    const packed = withWasmBytes(rt.exports, payload, (ptr, len) =>
      rt.exports.v5_process_json(ptr, len)
    );
    const data = readPackedJson(rt.exports, packed);
    workerScope.postMessage({
      id: req.id,
      ok: true,
      data,
      meta: {
        genesisLoaded: rt.genesisLoaded,
        genesisParams: rt.genesisParams,
        profileLabel: rt.profileLabel,
        genesisError: rt.genesisError,
      },
    });
  } catch (err) {
    workerScope.postMessage({
      id: req.id,
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    });
  }
};
