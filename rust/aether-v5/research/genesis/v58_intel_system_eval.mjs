/**
 * AETHER V5.8 Frozen 12-Dimension End-to-End Neuro-Symbolic Intelligence Evaluator (WASM).
 *
 * Usage:
 *   node v58_intel_system_eval.mjs <wasmPath> <encoderPath> <modelPath|none> <benchmarkJson> <outJsonPath>
 */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const [wasmPath, encoderPath, modelPath, benchmarkPath, outPath] = process.argv.slice(2);
assert.ok(wasmPath && encoderPath && modelPath && benchmarkPath && outPath, "missing args");

const asset = (relative) => readFile(new URL(relative, import.meta.url));
const decoder = await asset("../../../../public/wasm/v53/aether_v53_decoder_int8.aethd");
const wasmBytes = await readFile(wasmPath);
const encoder = await readFile(encoderPath);
const benchmark = JSON.parse(await readFile(benchmarkPath, "utf8"));
const model = modelPath === "none" ? null : await readFile(modelPath);
const utf8 = new TextDecoder();

const SYNTHETIC_TRADES = [
  { pair: "EURUSD", session: "LONDON", pnl: 220, return_r: 2.0 },
  { pair: "GBPUSD", session: "NEW_YORK", pnl: 204, return_r: 2.04 },
  { pair: "USDJPY", session: "ASIA", pnl: -100, return_r: -1.0 },
  { pair: "XAUUSD", session: "LONDON", pnl: 288, return_r: 2.88 },
  { pair: "EURUSD", session: "NEW_YORK", pnl: -100, return_r: -1.0 },
  { pair: "GBPUSD", session: "LONDON", pnl: 0, return_r: 0.0 },
  { pair: "BTCUSD", session: "NEW_YORK", pnl: 220, return_r: 2.2 },
  { pair: "USDJPY", session: "ASIA", pnl: 180, return_r: 1.8 },
  { pair: "EURUSD", session: "LONDON", pnl: 225, return_r: 2.25 },
  { pair: "XAUUSD", session: "NEW_YORK", pnl: -100, return_r: -1.0 },
  { pair: "BTCUSD", session: "ASIA", pnl: -100, return_r: -1.0 },
  { pair: "GBPUSD", session: "LONDON", pnl: 220, return_r: 2.2 },
  { pair: "EURUSD", session: "NEW_YORK", pnl: 225, return_r: 2.25 },
  { pair: "USDJPY", session: "ASIA", pnl: 0, return_r: 0.0 },
  { pair: "XAUUSD", session: "LONDON", pnl: 285, return_r: 2.85 },
  { pair: "BTCUSD", session: "NEW_YORK", pnl: -100, return_r: -1.0 },
  { pair: "EURUSD", session: "LONDON", pnl: 220, return_r: 2.2 },
  { pair: "GBPUSD", session: "NEW_YORK", pnl: 200, return_r: 2.0 },
  { pair: "USDJPY", session: "ASIA", pnl: -100, return_r: -1.0 },
  { pair: "XAUUSD", session: "LONDON", pnl: 275, return_r: 2.75 },
];

const { instance } = await WebAssembly.instantiate(wasmBytes);
const s = instance.exports;

function write(bytes, genesis = false) {
  const ptr = genesis ? s.genesis_input(bytes.length) : s.v5_alloc(bytes.length);
  assert.notEqual(ptr, 0);
  new Uint8Array(s.memory.buffer, ptr, bytes.length).set(bytes);
  return [ptr, bytes.length];
}
function payload(packed) {
  return new Uint8Array(s.memory.buffer, Number(packed >> 32n), Number(packed & 0xffffffffn));
}
assert.equal(s.v5_load_model_bytes(...write(encoder)), 0);
assert.equal(s.v5_load_decoder_bytes(...write(decoder)), 0);
if (model) {
  write(model, true);
  assert.equal(s.genesis_load(), 0);
}

function toSnake(str) {
  return String(str || "unknown")
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .toLowerCase();
}
function wilson95(ok, n) {
  if (n === 0) return [0, 0];
  const z = 1.96;
  const p = ok / n;
  const denom = 1 + (z * z) / n;
  const center = (p + (z * z) / (2 * n)) / denom;
  const half = (z * Math.sqrt((p * (1 - p) + (z * z) / (4 * n)) / n)) / denom;
  return [Number((Math.max(0, center - half) * 100).toFixed(2)), Number((Math.min(1, center + half) * 100).toFixed(2))];
}
function quantile(arr, q) {
  if (!arr.length) return 0;
  const sorted = [...arr].sort((a, b) => a - b);
  return Number(sorted[Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * q))].toFixed(3));
}
function callTurn(domain, sessionId, message, useTrades = false) {
  const req = { domain, sessionId, message, userId: "v58-intel-eval" };
  if (useTrades) {
    req.trades = SYNTHETIC_TRADES;
    req.initialCapital = 10000;
  }
  const t0 = performance.now();
  const out = JSON.parse(utf8.decode(payload(s.v5_process_json(...write(Buffer.from(JSON.stringify(req)))))));
  out._latencyMs = Number((performance.now() - t0).toFixed(3));
  return out;
}
function evalItem(item, resp) {
  const reply = String(resp.reply ?? "");
  const rLow = reply.toLowerCase();
  const intent = toSnake(resp.intent);
  const ta = resp.semantic_frame?.typo_analysis ?? null;

  const ans = item.answer_any ?? [];
  const forb = item.forbidden ?? [];
  const ansOk = ans.length === 0 || ans.some((a) => rLow.includes(a.toLowerCase()));
  const forbOk = forb.every((f) => !rLow.includes(f.toLowerCase()));
  const intOk = !item.expected_intents || item.expected_intents.includes(intent);
  const interpLow = (ta?.interpreted_text ?? "").toLowerCase();
  const corrOk = !item.expected_interpreted || item.expected_interpreted.every((k) => interpLow.includes(k.toLowerCase()));
  const falseOk = !item.expect_no_error_flags || (ta?.detected_errors?.length ?? 0) === 0;
  const clarifOk = !item.expect_clarification || Boolean(ta?.needs_clarification) || intent === "clarify_ambiguous";
  const slangOk = !item.expected_slang || item.expected_slang.every((tok) => (ta?.slang_preserved ?? []).includes(tok));

  const passed = Boolean(resp.verified_passed) && ansOk && forbOk && intOk && corrOk && falseOk && clarifOk && slangOk;
  return { id: item.id, passed, intent, responseSource: resp.response_source ?? null, latencyMs: resp._latencyMs, reply };
}

callTurn("jokiin", "warmup", "halo");

const byDimension = {};
const allLatencies = [];
const records = [];

for (const [dim, items] of Object.entries(benchmark.dimensions)) {
  const resList = [];
  for (const it of items) {
    const msg = it.input ?? it.user;
    const resp = callTurn(it.domain ?? "general", `dim_${it.id}`, msg, Boolean(it.use_trades));
    const r = evalItem(it, resp);
    r.dimension = dim;
    resList.push(r);
    records.push(r);
    allLatencies.push(r.latencyMs);
  }
  const ok = resList.filter((r) => r.passed).length;
  byDimension[dim] = {
    passed: ok,
    total: resList.length,
    accuracyPct: Number(((ok / resList.length) * 100).toFixed(2)),
    wilson95CiPct: wilson95(ok, resList.length),
  };
}

const ctxResults = [];
for (const conv of benchmark.context_retention) {
  const sid = `ctx_${conv.id}`;
  for (let i = 0; i < conv.turns.length; i++) {
    const t = conv.turns[i];
    const resp = callTurn(conv.domain ?? "jokiin", sid, t.user, Boolean(conv.use_trades));
    const r = evalItem({ id: `${conv.id}_t${i + 1}`, ...t }, resp);
    r.dimension = "context_retention";
    r.isFollowUp = i > 0;
    ctxResults.push(r);
    records.push(r);
    allLatencies.push(r.latencyMs);
  }
}
const ctxOk = ctxResults.filter((r) => r.passed).length;
byDimension.context_retention = {
  passed: ctxOk,
  total: ctxResults.length,
  accuracyPct: Number(((ctxOk / ctxResults.length) * 100).toFixed(2)),
  wilson95CiPct: wilson95(ctxOk, ctxResults.length),
};

const totalOk = records.filter((r) => r.passed).length;
const out = {
  version: benchmark.version,
  wasmPath,
  modelPath,
  genesisLoaded: Boolean(model),
  overallPassed: totalOk,
  overallTotal: records.length,
  overallAccuracyPct: Number(((totalOk / records.length) * 100).toFixed(2)),
  overallWilson95CiPct: wilson95(totalOk, records.length),
  slmAcceptedCount: records.filter((r) => r.responseSource === "slm_accepted").length,
  latency: {
    meanMs: Number((allLatencies.reduce((a, b) => a + b, 0) / allLatencies.length).toFixed(3)),
    p50Ms: quantile(allLatencies, 0.5),
    p95Ms: quantile(allLatencies, 0.95),
  },
  byDimension,
  failures: records.filter((r) => !r.passed),
  records,
};
await writeFile(outPath, JSON.stringify(out, null, 2));
console.log(JSON.stringify({
  modelPath,
  overallPassed: out.overallPassed,
  overallTotal: out.overallTotal,
  overallAccuracyPct: out.overallAccuracyPct,
  overallWilson95CiPct: out.overallWilson95CiPct,
  slmAcceptedCount: out.slmAcceptedCount,
  latency: out.latency,
  byDimension: out.byDimension,
}, null, 2));
