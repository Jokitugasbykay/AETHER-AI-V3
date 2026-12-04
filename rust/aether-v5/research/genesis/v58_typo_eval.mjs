/**
 * AETHER V5.8 Typo-Aware Reasoning Benchmark (WASM End-to-End Evaluator).
 *
 * Usage:
 *   node v58_typo_eval.mjs <wasmPath> <encoderPath> <modelPath|none> <benchmarkJson> <outJsonPath>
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

function callTurn(domain, sessionId, message, useTrades = false) {
  const req = { domain, sessionId, message, userId: "v58-typo-eval" };
  if (useTrades) {
    req.trades = SYNTHETIC_TRADES;
    req.initialCapital = 10000;
  }
  const t0 = performance.now();
  const out = JSON.parse(utf8.decode(payload(s.v5_process_json(...write(Buffer.from(JSON.stringify(req)))))));
  out._latencyMs = Number((performance.now() - t0).toFixed(3));
  return out;
}

function pct(hits, total) {
  return total === 0 ? null : Number(((hits / total) * 100).toFixed(2));
}

function quantile(arr, q) {
  if (arr.length === 0) return 0;
  const sorted = [...arr].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * q));
  return Number(sorted[idx].toFixed(3));
}

function mean(arr) {
  if (arr.length === 0) return 0;
  return Number((arr.reduce((a, b) => a + b, 0) / arr.length).toFixed(3));
}

function toSnake(s) {
  return String(s || "unknown")
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .toLowerCase();
}

function evaluateCase(item, resp) {
  const ta = resp.semantic_frame?.typo_analysis ?? null;
  const intent = toSnake(resp.intent ?? "unknown");
  const reply = resp.reply ?? "";
  const replyLow = reply.toLowerCase();
  const interpLow = (ta?.interpreted_text ?? "").toLowerCase();

  const intentOk = item.expected_intents ? item.expected_intents.includes(intent) : true;
  const confOk = item.expected_confidence && ta ? item.expected_confidence.includes(ta.confidence) : true;

  let correctionApplicable = false;
  let correctionOk = true;
  if (item.expected_interpreted && item.expected_interpreted.length > 0) {
    correctionApplicable = true;
    correctionOk = item.expected_interpreted.every((sub) => interpLow.includes(sub.toLowerCase()));
  }

  let falseCorrectionApplicable = false;
  let falseCorrectionTriggered = false;
  if (item.expect_no_error_flags) {
    falseCorrectionApplicable = true;
    falseCorrectionTriggered = (ta?.detected_errors?.length ?? 0) > 0;
  }

  let slangApplicable = false;
  let slangOk = true;
  if (item.expected_slang && item.expected_slang.length > 0) {
    slangApplicable = true;
    const kept = ta?.slang_preserved ?? [];
    slangOk = item.expected_slang.every((tok) => kept.includes(tok));
  }

  let clarifApplicable = false;
  let clarifOk = true;
  if (item.expect_clarification) {
    clarifApplicable = true;
    clarifOk = Boolean(ta?.needs_clarification) || intent === "clarify_ambiguous";
  }

  let containsOk = true;
  if (item.must_contain_reply && item.must_contain_reply.length > 0) {
    containsOk = item.must_contain_reply.some((sub) => replyLow.includes(sub.toLowerCase()));
  }
  let notContainsOk = true;
  if (item.must_not_contain_reply && item.must_not_contain_reply.length > 0) {
    notContainsOk = item.must_not_contain_reply.every((sub) => !replyLow.includes(sub.toLowerCase()));
  }
  const relevanceOk = Boolean(resp.verified_passed) && containsOk && notContainsOk;
  const rawPreserved = ta ? ta.raw_input === item.input : false;

  return {
    id: item.id,
    category: item.category,
    domain: item.domain,
    input: item.input,
    interpretedText: ta?.interpreted_text ?? null,
    confidence: ta?.confidence ?? null,
    confidenceScore: ta?.confidence_score ?? null,
    detectedErrors: ta?.detected_errors ?? [],
    slangPreserved: ta?.slang_preserved ?? [],
    unclearTokens: ta?.unclear_tokens ?? [],
    needsClarification: Boolean(ta?.needs_clarification),
    intent,
    expectedIntents: item.expected_intents ?? [],
    intentOk,
    confOk,
    correctionApplicable,
    correctionOk,
    falseCorrectionApplicable,
    falseCorrectionTriggered,
    slangApplicable,
    slangOk,
    clarifApplicable,
    clarifOk,
    relevanceOk,
    rawPreserved,
    responseSource: resp.response_source ?? null,
    genesisAccepted: resp.genesis_accepted ?? null,
    latencyMs: resp._latencyMs,
    reply,
  };
}

// Warmup WASM JIT + buffers
callTurn("jokiin", "warmup", "halo", false);
callTurn("jokiin", "warmup2", "hargnya brp makalah?", false);

const records = [];
const categoryStats = {};
function recordCat(cat, res) {
  if (!categoryStats[cat]) {
    categoryStats[cat] = {
      total: 0,
      intentOk: 0,
      confOk: 0,
      corrApp: 0,
      corrOk: 0,
      falseApp: 0,
      falseHits: 0,
      slangApp: 0,
      slangOk: 0,
      clarifApp: 0,
      clarifOk: 0,
      relOk: 0,
      latencies: [],
    };
  }
  const c = categoryStats[cat];
  c.total += 1;
  if (res.intentOk) c.intentOk += 1;
  if (res.confOk) c.confOk += 1;
  if (res.correctionApplicable) {
    c.corrApp += 1;
    if (res.correctionOk) c.corrOk += 1;
  }
  if (res.falseCorrectionApplicable) {
    c.falseApp += 1;
    if (res.falseCorrectionTriggered) c.falseHits += 1;
  }
  if (res.slangApplicable) {
    c.slangApp += 1;
    if (res.slangOk) c.slangOk += 1;
  }
  if (res.clarifApplicable) {
    c.clarifApp += 1;
    if (res.clarifOk) c.clarifOk += 1;
  }
  if (res.relevanceOk) c.relOk += 1;
  c.latencies.push(res.latencyMs);
}

for (const item of benchmark.single_turns) {
  const sid = `st_${item.id}`;
  const resp = callTurn(item.domain, sid, item.input, Boolean(item.use_trades));
  const res = evaluateCase(item, resp);
  records.push(res);
  recordCat(item.category, res);
}

const contextFollowups = [];
for (const conv of benchmark.conversations) {
  const sid = `ctx_${conv.id}`;
  conv.turns.forEach((turn, idx) => {
    const item = {
      id: `${conv.id}_t${idx + 1}`,
      category: idx > 0 ? "context_followup" : "context_initial",
      domain: conv.domain,
      ...turn,
    };
    const resp = callTurn(conv.domain, sid, turn.input, Boolean(conv.use_trades));
    const res = evaluateCase(item, resp);
    records.push(res);
    recordCat(item.category, res);
    if (idx > 0) contextFollowups.push(res);
  });
}

const cleanRecords = records.filter((r) => r.category === "clean");
const noisyRecords = records.filter((r) => !["clean", "ambiguous_guard"].includes(r.category));
const guardNonTypo = records.filter((r) => r.falseCorrectionApplicable);
const corrRecords = records.filter((r) => r.correctionApplicable);
const clarifRecords = records.filter((r) => r.clarifApplicable);
const slangRecords = records.filter((r) => r.slangApplicable);
const genesisRecords = records.filter((r) => r.responseSource === "slm_accepted");

const cleanLatencies = cleanRecords.map((r) => r.latencyMs);
const nonGenesisNoisyLatencies = noisyRecords.filter((r) => r.responseSource !== "slm_accepted").map((r) => r.latencyMs);
const allLatencies = records.map((r) => r.latencyMs);

const perCategory = Object.fromEntries(
  Object.entries(categoryStats).map(([k, c]) => [
    k,
    {
      total: c.total,
      intentAccuracyPct: pct(c.intentOk, c.total),
      confidenceAccuracyPct: pct(c.confOk, c.total),
      correctionAccuracyPct: pct(c.corrOk, c.corrApp),
      falseCorrectionRatePct: pct(c.falseHits, c.falseApp),
      slangPreservationPct: pct(c.slangOk, c.slangApp),
      clarificationAccuracyPct: pct(c.clarifOk, c.clarifApp),
      responseRelevancePct: pct(c.relOk, c.total),
      meanLatencyMs: mean(c.latencies),
      p95LatencyMs: quantile(c.latencies, 0.95),
    },
  ])
);

const summary = {
  version: benchmark.version,
  wasmPath,
  modelPath,
  genesisLoaded: Boolean(model),
  totalEvaluatedTurns: records.length,
  cleanIntentAccuracyPct: pct(cleanRecords.filter((r) => r.intentOk).length, cleanRecords.length),
  noisyIntentAccuracyPct: pct(noisyRecords.filter((r) => r.intentOk).length, noisyRecords.length),
  overallIntentAccuracyPct: pct(records.filter((r) => r.intentOk).length, records.length),
  correctionAccuracyPct: pct(corrRecords.filter((r) => r.correctionOk).length, corrRecords.length),
  falseCorrectionRatePct: pct(guardNonTypo.filter((r) => r.falseCorrectionTriggered).length, guardNonTypo.length),
  slangPreservationRatePct: pct(slangRecords.filter((r) => r.slangOk).length, slangRecords.length),
  clarificationAccuracyPct: pct(clarifRecords.filter((r) => r.clarifOk).length, clarifRecords.length),
  contextRetentionRatePct: pct(
    contextFollowups.filter((r) => r.intentOk && r.relevanceOk).length,
    contextFollowups.length
  ),
  responseRelevanceRatePct: pct(records.filter((r) => r.relevanceOk).length, records.length),
  rawInputPreservationRatePct: pct(records.filter((r) => r.rawPreserved).length, records.length),
  genesisRouteCount: genesisRecords.length,
  latency: {
    allMeanMs: mean(allLatencies),
    allP50Ms: quantile(allLatencies, 0.5),
    allP95Ms: quantile(allLatencies, 0.95),
    cleanMeanMs: mean(cleanLatencies),
    nonGenesisNoisyMeanMs: mean(nonGenesisNoisyLatencies),
  },
  perCategory,
  failures: records.filter((r) => !r.intentOk || !r.relevanceOk || !r.correctionOk || !r.clarifOk || r.falseCorrectionTriggered || !r.slangOk),
  records,
};

await writeFile(outPath, JSON.stringify(summary, null, 2));
console.log(
  JSON.stringify(
    {
      modelPath,
      totalEvaluatedTurns: summary.totalEvaluatedTurns,
      cleanIntentAccuracyPct: summary.cleanIntentAccuracyPct,
      noisyIntentAccuracyPct: summary.noisyIntentAccuracyPct,
      overallIntentAccuracyPct: summary.overallIntentAccuracyPct,
      correctionAccuracyPct: summary.correctionAccuracyPct,
      falseCorrectionRatePct: summary.falseCorrectionRatePct,
      slangPreservationRatePct: summary.slangPreservationRatePct,
      clarificationAccuracyPct: summary.clarificationAccuracyPct,
      contextRetentionRatePct: summary.contextRetentionRatePct,
      responseRelevanceRatePct: summary.responseRelevanceRatePct,
      genesisRouteCount: summary.genesisRouteCount,
      latency: summary.latency,
      failureCount: summary.failures.length,
    },
    null,
    2
  )
);
