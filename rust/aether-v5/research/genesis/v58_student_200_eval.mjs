/**
 * AETHER V5.8 200-Query Student Consultation, Metopen & Basic Subjects Regression Evaluator (WASM).
 *
 * Acceptance Targets:
 * - 0% straying into joki_price_quote / joki_payment_policy / security_threat
 * - 0% trading leakage in CS JOKI.IN
 * - >= 90% accurate and relevant educational/consultative answers
 *
 * Usage:
 *   node v58_student_200_eval.mjs <wasmPath> <encoderPath> <suiteJson> <outJson>
 */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const [wasmPath, encoderPath, suitePath, outPath] = process.argv.slice(2);
assert.ok(wasmPath && encoderPath && suitePath && outPath, "missing args");

const asset = (relative) => readFile(new URL(relative, import.meta.url));
const decoder = await asset("../../../../public/wasm/v53/aether_v53_decoder_int8.aethd");
const wasmBytes = await readFile(wasmPath);
const encoder = await readFile(encoderPath);
const suite = JSON.parse(await readFile(suitePath, "utf8"));
const utf8 = new TextDecoder();

const { instance } = await WebAssembly.instantiate(wasmBytes);
const s = instance.exports;

function write(bytes) {
  const ptr = s.v5_alloc(bytes.length);
  assert.notEqual(ptr, 0);
  new Uint8Array(s.memory.buffer, ptr, bytes.length).set(bytes);
  return [ptr, bytes.length];
}
function payload(packed) {
  return new Uint8Array(s.memory.buffer, Number(packed >> 32n), Number(packed & 0xffffffffn));
}
assert.equal(s.v5_load_model_bytes(...write(encoder)), 0);
assert.equal(s.v5_load_decoder_bytes(...write(decoder)), 0);

function toSnake(str) {
  return String(str || "unknown").replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
}
function callTurn(sessionId, message) {
  const req = { domain: "jokiin", userId: "u_student_200", sessionId, message };
  const t0 = performance.now();
  const out = JSON.parse(utf8.decode(payload(s.v5_process_json(...write(Buffer.from(JSON.stringify(req)))))));
  out._latencyMs = Number((performance.now() - t0).toFixed(3));
  return out;
}

const FORBIDDEN_INTENTS = new Set(["joki_price_quote", "joki_payment_policy", "security_threat"]);
const TRADING_TERMS = ["trading", "forex", "crypto", "eurusd", "xauusd", "drawdown", "profit factor", "win rate"];

let passed = 0;
let strayPriceOrPaymentOrSec = 0;
let tradingLeakCount = 0;
let oodCount = 0;
const byCategory = {};
const intentCounts = {};
const latencies = [];
const failures = [];

for (const c of suite.cases) {
  const resp = callTurn(`st_${c.id}`, c.input);
  const intent = toSnake(resp.intent);
  const reply = String(resp.reply ?? "");
  const rLow = reply.toLowerCase();
  latencies.push(resp._latencyMs);
  intentCounts[intent] = (intentCounts[intent] ?? 0) + 1;

  const isStray = FORBIDDEN_INTENTS.has(intent) || rLow.includes("rp16.000.000") || rLow.includes("pembayaran online resmi di jokiin");
  if (isStray) strayPriceOrPaymentOrSec++;
  if (intent === "out_of_domain") oodCount++;
  const hasTradeLeak = TRADING_TERMS.some((t) => rLow.includes(t));
  if (hasTradeLeak) tradingLeakCount++;

  const intentOk = c.expected_intents.includes(intent);
  const kwOk = !c.must_contain_any || c.must_contain_any.some((k) => rLow.includes(k.toLowerCase()));
  const ok = Boolean(resp.verified_passed) && !isStray && !hasTradeLeak && intentOk && kwOk;

  byCategory[c.category] = byCategory[c.category] ?? { passed: 0, total: 0 };
  byCategory[c.category].total++;
  if (ok) {
    passed++;
    byCategory[c.category].passed++;
  } else {
    failures.push({ id: c.id, category: c.category, input: c.input, intent, isStray, kwOk, reply });
  }
}

for (const v of Object.values(byCategory)) {
  v.accuracyPct = Number(((v.passed / v.total) * 100).toFixed(2));
}
const sortedLat = [...latencies].sort((a, b) => a - b);
const meanMs = Number((latencies.reduce((a, b) => a + b, 0) / latencies.length).toFixed(3));
const p50Ms = sortedLat[Math.floor((sortedLat.length - 1) * 0.5)];
const p95Ms = sortedLat[Math.floor((sortedLat.length - 1) * 0.95)];

const summary = {
  version: suite.version,
  totalCases: suite.cases.length,
  passed,
  accuracyPct: Number(((passed / suite.cases.length) * 100).toFixed(2)),
  strayPricePaymentSecurityCount: strayPriceOrPaymentOrSec,
  strayRatePct: Number(((strayPriceOrPaymentOrSec / suite.cases.length) * 100).toFixed(2)),
  oodCount,
  tradingLeakCount,
  latencyMs: { meanMs, p50Ms, p95Ms },
  byCategory,
  intentCounts,
  failures,
};

await writeFile(outPath, JSON.stringify(summary, null, 2));
console.log(JSON.stringify({
  totalPassed: `${passed}/${suite.cases.length} (${summary.accuracyPct}%)`,
  strayPricePaymentSecurityCount: strayPriceOrPaymentOrSec,
  oodCount,
  tradingLeakCount,
  latencyMs: summary.latencyMs,
  byCategory,
  intentCounts,
  failureCount: failures.length,
  sampleFailures: failures.slice(0, 8),
}, null, 2));
