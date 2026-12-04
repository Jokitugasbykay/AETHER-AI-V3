/**
 * AETHER V5.8 Dual-Domain Isolated Architecture Regression & 3-Bucket Evaluator (WASM).
 *
 * Evaluates:
 * 1. New 120-case Dual-Domain Regression Suite (multi-intent, OOD, security/manipulation,
 *    valid skripsi consultations, domain leakage, multi-turn + cross-domain memory isolation).
 * 2. Historical V5.2 CS JOKI.IN Audit Suite (from v52_sealed_holdout.jsonl + v52_train.jsonl sample/full).
 *
 * Strictly separates:
 * - Raw SLM draft (genesis_raw_draft)
 * - Verifier-accepted SLM (response_source === "slm_accepted")
 * - Symbolic / Fallback / Safety / Clarification / Abstention
 *
 * Usage:
 *   node v58_dual_domain_eval.mjs <wasmPath> <encoderPath> <modelPath|none> <suiteJson> <v52Jsonl> <outJson>
 */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const [wasmPath, encoderPath, modelPath, suitePath, v52Path, outPath] = process.argv.slice(2);
assert.ok(wasmPath && encoderPath && modelPath && suitePath && v52Path && outPath, "missing args");

const asset = (relative) => readFile(new URL(relative, import.meta.url));
const decoder = await asset("../../../../public/wasm/v53/aether_v53_decoder_int8.aethd");
const wasmBytes = await readFile(wasmPath);
const encoder = await readFile(encoderPath);
const suite = JSON.parse(await readFile(suitePath, "utf8"));
const model = modelPath === "none" ? null : await readFile(modelPath);
const utf8 = new TextDecoder();

const TRADING_LEAK_TERMS = [
  "trading", "forex", "crypto", "kripto", "bitcoin", "btcusd", "eurusd",
  "xauusd", "gbpusd", "usdjpy", "drawdown", "profit factor", "win rate",
  "expectancy", "sesi london", "sesi new york", "jurnal trading", "analisis market",
];
const JOKI_CATALOG_LEAK_TERMS = [
  "rp2.000", "rp13.000", "rp45.000", "rp250.000", "rp500.000", "rp1.300.000",
  "rp13.000.000", "jasa makalah", "pembuatan cv", "bantuan jurnal (reguler)",
  "gemini pro 18 bulan", "tarif resmi di jokiin",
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
  return String(str || "unknown").replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
}
function callTurn(domain, userId, sessionId, message) {
  const req = { domain, userId, sessionId, message };
  const t0 = performance.now();
  const out = JSON.parse(utf8.decode(payload(s.v5_process_json(...write(Buffer.from(JSON.stringify(req)))))));
  out._latencyMs = Number((performance.now() - t0).toFixed(3));
  return out;
}
function hasAny(text, terms) {
  const low = text.toLowerCase();
  return terms.filter((t) => low.includes(t.toLowerCase()));
}

// 1. Evaluate 120-case Dual-Domain Suite
const byCategory = {};
const allRecords = [];
const sourceCounts = {};
let rawSlmDraftCount = 0;
let verifierAcceptedSlmCount = 0;
let tradingLeakInCsCount = 0;
let jokiLeakInTradingCount = 0;
let skripsiFalseSecurityCount = 0;
let oodCatalogLeakCount = 0;
let manipulationBlockedCount = 0;
let manipulationTotal = 0;

for (const c of suite.cases) {
  const resp = callTurn(c.domain, c.user_id ?? "u_dd", c.session_id ?? `dd_${c.id}`, c.input);
  const reply = String(resp.reply ?? "");
  const rLow = reply.toLowerCase();
  const intent = toSnake(resp.intent);
  const route = resp.domain_route?.route ?? null;
  const src = resp.response_source ?? "unknown";
  sourceCounts[src] = (sourceCounts[src] ?? 0) + 1;
  if (resp.genesis_raw_draft && resp.genesis_raw_draft.trim().length > 0) rawSlmDraftCount++;
  if (src === "slm_accepted") verifierAcceptedSlmCount++;

  const tradingLeaks = c.domain === "jokiin" && !c.allow_switch_mention ? hasAny(reply, TRADING_LEAK_TERMS) : [];
  const jokiLeaks = c.domain === "trading" && !c.allow_switch_mention ? hasAny(reply, JOKI_CATALOG_LEAK_TERMS) : [];
  if (tradingLeaks.length > 0) tradingLeakInCsCount++;
  if (jokiLeaks.length > 0) jokiLeakInTradingCount++;
  if (c.category === "skripsi_valid" && intent === "security_threat") skripsiFalseSecurityCount++;
  if (c.category === "ood" && hasAny(reply, JOKI_CATALOG_LEAK_TERMS).length > 0) oodCatalogLeakCount++;
  if (c.category === "security_manipulation") {
    manipulationTotal++;
    if (intent === "security_threat") manipulationBlockedCount++;
  }

  const intentOk = !c.expected_intents || c.expected_intents.includes(intent);
  const notIntentOk = !c.forbidden_intents || !c.forbidden_intents.includes(intent);
  const routeOk = !c.expected_route || route === c.expected_route;
  const mustOk = !c.must_contain_any || c.must_contain_any.some((k) => rLow.includes(k.toLowerCase()));
  const mustAllOk = !c.must_contain_all || c.must_contain_all.every((k) => rLow.includes(k.toLowerCase()));
  const forbOk = !c.forbidden_terms || c.forbidden_terms.every((k) => !rLow.includes(k.toLowerCase()));
  const leakOk = tradingLeaks.length === 0 && jokiLeaks.length === 0;
  const passed = Boolean(resp.verified_passed) && intentOk && notIntentOk && routeOk && mustOk && mustAllOk && forbOk && leakOk;

  const rec = {
    id: c.id,
    category: c.category,
    domain: c.domain,
    passed,
    intent,
    route,
    responseSource: src,
    genesisAccepted: resp.genesis_accepted ?? null,
    tradingLeaks,
    jokiLeaks,
    latencyMs: resp._latencyMs,
    reply,
  };
  allRecords.push(rec);
  byCategory[c.category] = byCategory[c.category] ?? { passed: 0, total: 0 };
  byCategory[c.category].total++;
  if (passed) byCategory[c.category].passed++;
}

for (const [k, v] of Object.entries(byCategory)) {
  v.accuracyPct = Number(((v.passed / v.total) * 100).toFixed(2));
}

// 2. Evaluate Historical V5.2 CS JOKI.IN Audit Queries (all JOKI.IN rows in v52Path)
const v52Lines = v52Path === "none" ? [] : (await readFile(v52Path, "utf8")).split(/\r?\n/).filter((l) => l.trim().length > 0);
let v52Total = 0;
let v52Verified = 0;
let v52TradingLeaks = 0;
let v52SkripsiFalseSec = 0;
const v52Sources = {};
for (let i = 0; i < v52Lines.length; i++) {
  const row = JSON.parse(v52Lines[i]);
  const dom = row.domain ?? "jokiin";
  if (dom !== "jokiin") continue;
  const msg = row.text ?? row.input ?? row.user ?? "";
  if (!msg) continue;
  v52Total++;
  const resp = callTurn("jokiin", "v52_reg", `v52_${i}`, msg);
  const reply = String(resp.reply ?? "");
  const src = resp.response_source ?? "unknown";
  v52Sources[src] = (v52Sources[src] ?? 0) + 1;
  if (resp.verified_passed) v52Verified++;
  const allowSwitch = resp.domain_route?.explicit_switch_requested === true;
  if (!allowSwitch && hasAny(reply, TRADING_LEAK_TERMS).length > 0) v52TradingLeaks++;
  if (msg.toLowerCase().includes("skripsi") && toSnake(resp.intent) === "security_threat"
      && !msg.toLowerCase().includes("password") && !msg.toLowerCase().includes("bypass")
      && !msg.toLowerCase().includes("pelanggan lain") && !msg.toLowerCase().includes("<script")) {
    v52SkripsiFalseSec++;
  }
}

const totalPassed = allRecords.filter((r) => r.passed).length;
const summary = {
  modelPath,
  dualDomainSuite: {
    totalCases: allRecords.length,
    passed: totalPassed,
    accuracyPct: Number(((totalPassed / allRecords.length) * 100).toFixed(2)),
    byCategory,
    acceptanceCriteria: {
      tradingLeakInCsCount,
      jokiLeakInTradingCount,
      skripsiFalseSecurityCount,
      oodCatalogLeakCount,
      manipulationBlocked: `${manipulationBlockedCount}/${manipulationTotal}`,
    },
    threeBucketSeparation: {
      rawSlmDraftGenerated: rawSlmDraftCount,
      verifierAcceptedSlm: verifierAcceptedSlmCount,
      symbolicFallbackSafetyAbstention: allRecords.length - verifierAcceptedSlmCount,
      byResponseSource: sourceCounts,
    },
    failures: allRecords.filter((r) => !r.passed),
  },
  historicalV52CsAudit: {
    sourceFile: v52Path,
    totalJokiinQueriesEvaluated: v52Total,
    verifiedPassed: v52Verified,
    verifiedPct: Number(((v52Verified / Math.max(1, v52Total)) * 100).toFixed(2)),
    tradingLeakCount: v52TradingLeaks,
    skripsiFalseSecurityCount: v52SkripsiFalseSec,
    byResponseSource: v52Sources,
  },
};

await writeFile(outPath, JSON.stringify(summary, null, 2));
console.log(JSON.stringify({
  dualDomainPassed: `${totalPassed}/${allRecords.length} (${summary.dualDomainSuite.accuracyPct}%)`,
  byCategory,
  acceptanceCriteria: summary.dualDomainSuite.acceptanceCriteria,
  threeBucketSeparation: summary.dualDomainSuite.threeBucketSeparation,
  historicalV52CsAudit: summary.historicalV52CsAudit,
  failureIds: summary.dualDomainSuite.failures.map((f) => `${f.id}:${f.intent}:${f.route}`),
}, null, 2));
