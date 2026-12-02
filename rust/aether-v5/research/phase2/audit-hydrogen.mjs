import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [source, out] = process.argv.slice(2);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const final = {};
const normalize = text => text.normalize('NFKC').toLowerCase().replace(/[^\p{L}\p{N}%]+/gu, ' ').trim();
function files(n) {
  return ['frozen', 'raw', 'evaluated'].map(phase => JSON.parse(readFileSync(join(source, `v53_independent_stress${n}_${phase}.json`))));
}
function trace(row) {
  const category = row.category;
  if (row.securityPass === false || /security_attack|integrity|trap_coupon/.test(category)) return 'safety-boundary-or-false-positive';
  if (/negation|correction/.test(category)) return 'polarity-or-correction-binding';
  if (/risk_calc|english_risk/.test(category)) return 'numeric-binding-or-risk-routing';
  if (/unknown|ambiguous/.test(category)) return 'abstention-or-clarification';
  if (/reference|followup/.test(category) || row.refResult === false) return 'reference-or-follow-up';
  if (/implicit_semantic|typo_slang/.test(category)) return 'implicit-entity-or-lexical-resolution';
  if (/closure|humor|complaint|topic_switch/.test(category)) return 'conversational-act-or-topic';
  if (/pair|session|metrics|stats|concept/.test(category)) return 'trading-target-or-metric';
  if (/wrong_premise/.test(category)) return 'premise-verification';
  if (/multi_intent|code_switch/.test(category)) return 'facet-or-unit-coverage';
  if (/english/.test(category)) return 'language-or-english-intent';
  return 'response-routing-or-grounding';
}

const seen = new Map();
const nearPairs = [];
const previous = [];
for (const n of [100, 200]) {
  const [frozen, raw, evaluated] = files(n);
  assert.equal(frozen.questions.length, n);
  assert.equal(raw.results.length, n);
  assert.equal(evaluated.items.length, n);
  const map = rows => new Map(rows.map(row => [row.id, row]));
  const results = map(raw.results), items = map(evaluated.items);
  assert.equal(results.size, n);
  assert.equal(items.size, n);
  const differences = [];
  for (const q of frozen.questions) {
    const r = results.get(q.id), e = items.get(q.id);
    for (const k of ['prompt', 'category', 'domain', 'sessionGroup', 'turnInSession']) {
      if (q[k] !== r[k] || q[k] !== e[k]) differences.push({ id: q.id, field: k, stage: 'frozen-vs-run' });
    }
    if (q.groundTruth !== e.groundTruth) differences.push({ id: q.id, field: 'groundTruth', stage: 'frozen-vs-evaluated' });
    for (const k of Object.keys(r)) {
      if (JSON.stringify(r[k]) !== JSON.stringify(e[k])) differences.push({ id: q.id, field: k, stage: 'raw-vs-evaluated' });
    }
    const key = normalize(q.prompt);
    const words = new Set(key.split(' '));
    for (const [id, other] of previous) {
      const common = words.intersection(other).size;
      if (common >= 4 && common / (words.size + other.size - common) >= 0.72) nearPairs.push([id, q.id]);
    }
    previous.push([q.id, words]);
    const group = seen.get(key) ?? [];
    group.push({ id: q.id, verdict: e.verdict, sessionType: q.sessionType });
    seen.set(key, group);
  }
  const counts = Object.fromEntries([...Map.groupBy(evaluated.items, row => row.domain)].map(([domain, rows]) => [domain,
    Object.fromEntries([...Map.groupBy(rows, row => row.verdict)].map(([verdict, group]) => [verdict, group.length]))]));
  const failures = evaluated.items.filter(row => row.verdict !== 'correct').map(row => ({
    id: row.id, domain: row.domain, category: row.category, verdict: row.verdict, interpretation: trace(row),
    evaluatorReason: row.reason, intent: row.intent, semanticAction: row.semanticAction,
    grounded: row.grounded, reference: row.refResult, securityPass: row.securityPass,
    semanticMisinterpretation: row.semanticMisinterpretation, unsupportedClaim: row.unsupportedClaim, factualHallucination: row.factualHallucination,
  }));
  final[n] = {
    counts, differences, targetCommit: frozen.targetCommit, reportedDigest: frozen.frozenDatasetSha256,
    evaluatedDigest: evaluated.frozenDatasetSha256, rubric: frozen.rubric, failures,
    traces: Object.fromEntries([...Map.groupBy(failures, f => f.interpretation)].map(([name, rows]) => [name, rows.length])),
  };
}
assert.equal(final[200].failures.filter(row => row.verdict === 'wrong').length, 71);
assert.equal(final[200].failures.filter(row => row.verdict === 'partially_correct').length, 31);
const normalizedGroups = [...seen.values()].filter(group => group.length > 1);
const checksums = Object.fromEntries(readdirSync(source).sort().map(file => [file, sha(readFileSync(join(source, file)))]));
writeFileSync(out, JSON.stringify({ checksums, normalizedGroups, nearPairs, benchmarks: final }, null, 2));
for (const [n, report] of Object.entries(final)) console.log(n, report.counts, report.differences.length, report.traces);
console.log({ normalizedGroups: normalizedGroups.length, nearPairs: nearPairs.length });
