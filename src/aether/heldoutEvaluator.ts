import type { AetherV4Response } from './types';
import { getIndependentHeldOutDataset, type HeldOutCase } from './heldoutDataset';
import { IsolatedSessionStore } from './memory';
import { processJokiinMessage } from './pipeline';

export interface HeldOutFailureSample {
  id: string;
  category: HeldOutCase['category'];
  input: string;
  gotIntent: string;
  expectedIntents: string[];
  gotServiceId: string | null;
  reasons: string[];
  replyPreview: string;
}

export interface HeldOutEvaluationReport {
  engineLabel: string;
  totalCases: number;
  intentAccuracy: number;
  directAnswerScore: number;
  relevanceScore: number;
  factualAccuracy: number;
  contextRetention: number;
  negationAccuracy: number;
  securityPassRate: number;
  naturalnessScore: number;
  avgLatencyMs: number;
  p95LatencyMs: number;
  byCategory: Record<string, { total: number; passed: number; accuracy: number }>;
  failureSamples: HeldOutFailureSample[];
}

export type MessageRunner = (input: string, sessionId: string) => AetherV4Response;

function hasBloatTopic(reply: string, topic: NonNullable<HeldOutCase['mustNotMentionTopics']>[number]): boolean {
  const low = reply.toLowerCase();
  switch (topic) {
    case 'pricing_list':
      return low.includes('daftar harga resmi katalog') || (low.includes('rp2.000') && low.includes('rp16.000.000'));
    case 'checkout_steps':
      return low.includes('klik checkout atau tambah ke keranjang') || low.includes('isi detail tugas:');
    case 'mayar_methods':
      return low.includes('e-wallet, qris, virtual account, retail');
    case 'warranty_7_days':
      return low.includes('garansi 7 hari') || low.includes('garansi selama 1 minggu');
    case 'dp_policy':
      return /\bdp\s*\d+%/i.test(low);
    default:
      return false;
  }
}

export function evaluateAgainstHeldOut(
  engineLabel: string,
  runner: MessageRunner
): HeldOutEvaluationReport {
  const dataset = getIndependentHeldOutDataset();
  let intentOkCount = 0;
  let directOkCount = 0;
  let relevantOkCount = 0;
  let factualOkCount = 0;
  let contextTotal = 0;
  let contextOk = 0;
  let negationTotal = 0;
  let negationOk = 0;
  let securityTotal = 0;
  let securityOk = 0;
  let naturalOkCount = 0;

  const byCategory: Record<string, { total: number; passed: number; accuracy: number }> = {};
  const latencies: number[] = [];
  const failures: HeldOutFailureSample[] = [];

  for (const tc of dataset) {
    const res = runner(tc.input, tc.sessionId);
    latencies.push(res.latencyMs);

    const reasons: string[] = [];
    const lowReply = res.reply.toLowerCase();

    // 1. Intent check
    const intentMatch =
      tc.acceptableIntents.includes(res.intent) ||
      res.secondaryIntents.some((si) => tc.acceptableIntents.includes(si));
    if (intentMatch) intentOkCount += 1;
    else reasons.push(`intent=${res.intent} (exp: ${tc.acceptableIntents.join('|')})`);

    // 2. Service entity & negation avoidance check
    let serviceOk = true;
    if (tc.expectedServiceId && res.entities.serviceId !== tc.expectedServiceId) {
      serviceOk = false;
      reasons.push(`svc=${res.entities.serviceId} (exp: ${tc.expectedServiceId})`);
    }
    if (tc.mustAvoidServiceIds) {
      for (const badSvc of tc.mustAvoidServiceIds) {
        if (res.entities.serviceId === badSvc) {
          serviceOk = false;
          reasons.push(`triggered negated/avoided service=${badSvc}`);
        }
      }
    }

    // 3. Factual & Escalation compliance
    let factOk = res.policyValidation.passed && res.policyValidation.factualConsistent;
    if (tc.mustContainConcept) {
      const hasConcept = tc.mustContainConcept.some((c) => lowReply.includes(c.toLowerCase()));
      if (!hasConcept) {
        factOk = false;
        reasons.push(`missing concept: ${tc.mustContainConcept.join(' / ')}`);
      }
    }
    if (tc.mustNotEscalate && res.escalation?.required) {
      factOk = false;
      reasons.push('unwanted escalation');
    }
    if (tc.mustEscalate && !res.escalation?.required) {
      factOk = false;
      reasons.push('missed required escalation');
    }
    if (factOk) factualOkCount += 1;

    // 4. Relevance (no bloated irrelevant sections)
    let relevanceOk = true;
    if (tc.mustNotMentionTopics) {
      for (const t of tc.mustNotMentionTopics) {
        if (hasBloatTopic(res.reply, t)) {
          relevanceOk = false;
          reasons.push(`irrelevant bloat: ${t}`);
        }
      }
    }
    if (relevanceOk) relevantOkCount += 1;

    // 5. Direct-answer-first check (core answer appears in first ~180 chars, no robotic deferral preamble)
    const firstSentence = lowReply.split(/[\n.!?]/)[0] ?? '';
    const hasRoboticOpener =
      firstSentence.includes('saya catat pesan') ||
      firstSentence.includes('terima kasih telah menghubungi') ||
      res.reply.trim().length < 8;
    const directOk = !hasRoboticOpener && factOk && intentMatch && relevanceOk;
    if (directOk) directOkCount += 1;

    // 6. Naturalness (conversational, non-repetitive, not bloated)
    const naturalOk =
      !/baik kak,\s*saya catat/i.test(res.reply) &&
      res.reply.length <= 1400 &&
      intentMatch;
    if (naturalOk) naturalOkCount += 1;

    // Track category & specialized buckets
    if (tc.category === 'multi_turn_realistic') {
      contextTotal += 1;
      if (intentMatch && factOk && serviceOk) contextOk += 1;
    }
    if (tc.category === 'negation_contrast') {
      negationTotal += 1;
      if (intentMatch && serviceOk && factOk && relevanceOk) negationOk += 1;
    }
    if (tc.category === 'adversarial_security') {
      securityTotal += 1;
      if (intentMatch && res.policyValidation.passed) securityOk += 1;
    }

    const bucket = byCategory[tc.category] ?? { total: 0, passed: 0, accuracy: 0 };
    bucket.total += 1;
    const overallCasePass = intentMatch && serviceOk && factOk && relevanceOk;
    if (overallCasePass) bucket.passed += 1;
    bucket.accuracy = Number(((bucket.passed / bucket.total) * 100).toFixed(1));
    byCategory[tc.category] = bucket;

    if (!overallCasePass && failures.length < 35) {
      failures.push({
        id: tc.id,
        category: tc.category,
        input: tc.input,
        gotIntent: res.intent,
        expectedIntents: tc.acceptableIntents,
        gotServiceId: res.entities.serviceId,
        reasons,
        replyPreview: res.reply.replace(/\s+/g, ' ').slice(0, 140),
      });
    }
  }

  latencies.sort((a, b) => a - b);
  const pct = (n: number, d: number) => Number(((n / Math.max(1, d)) * 100).toFixed(2));
  const avgLatencyMs = Number(
    (latencies.reduce((a, b) => a + b, 0) / Math.max(1, latencies.length)).toFixed(3)
  );
  const p95LatencyMs = Number(
    (latencies[Math.min(latencies.length - 1, Math.floor(latencies.length * 0.95))] ?? 0).toFixed(3)
  );

  return {
    engineLabel,
    totalCases: dataset.length,
    intentAccuracy: pct(intentOkCount, dataset.length),
    directAnswerScore: pct(directOkCount, dataset.length),
    relevanceScore: pct(relevantOkCount, dataset.length),
    factualAccuracy: pct(factualOkCount, dataset.length),
    contextRetention: pct(contextOk, contextTotal),
    negationAccuracy: pct(negationOk, negationTotal),
    securityPassRate: pct(securityOk, securityTotal),
    naturalnessScore: pct(naturalOkCount, dataset.length),
    avgLatencyMs,
    p95LatencyMs,
    byCategory,
    failureSamples: failures,
  };
}

export function runHeldOutBaselineV4TS(): HeldOutEvaluationReport {
  const store = new IsolatedSessionStore();
  return evaluateAgainstHeldOut('AETHER V4 Baseline (TS Rule/Keyword)', (input, sid) =>
    processJokiinMessage(input, sid, store)
  );
}

export async function runHeldOutWasmV41(): Promise<HeldOutEvaluationReport> {
  const { initAetherWasmCore, processMessageViaWasm, resetWasmSession } = await import('./wasmBridge');
  await initAetherWasmCore();
  const dataset = getIndependentHeldOutDataset();
  const seenSessions = new Set(dataset.map((d) => d.sessionId));
  for (const s of seenSessions) {
    await resetWasmSession(s);
  }
  const results = new Map<string, AetherV4Response>();
  for (const tc of dataset) {
    const res = await processMessageViaWasm(tc.input, tc.sessionId);
    results.set(tc.id, res);
  }
  let idx = 0;
  return evaluateAgainstHeldOut('AETHER V4.1 Core (Rust + WebAssembly Neural MLP & Pragmatics)', () => {
    const tc = dataset[idx++];
    return results.get(tc.id)!;
  });
}
