#!/usr/bin/env node
/**
 * AETHER V5.9 - 5,000 Customer Query Regression Suite Evaluator
 * Parses the 500 bank customer questions x 10 persona openings from the official
 * CS JOKI.IN 5,000-query test suite markdown and evaluates the full V5.9 CS pipeline
 * (L1 Router + L2 Natural NLG + L4 Output Guard + WASM V5.9 verification).
 */
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const SUITE_MD =
  process.argv[2] ||
  'C:\\Users\\Maulana Riski\\Downloads\\AETHER-AI-V3-Test-Suite-CS-JOKIIN-5000-Pertanyaan-Customer (1).md';
const OUT_JSON =
  process.argv[3] || 'D:\\Codex\\2026-12-02\\ha\\work\\v58-recovery\\v59_5000_customer_eval.json';

const PERSONA_OPENERS = [
  'Halo kak, maaf mau tanya, ',
  'Kak urgent nih, ',
  'Kak kalau boleh tau, ',
  'Sebelum order saya mau pastiin dulu, ',
  'Selamat siang, saya ingin menanyakan ',
  'Bang, ini buat tugas sekolah, ',
  'Kak, kayak order kemarin ya, ',
  'Saya karyawan jadi gak sempat, ',
  'kak mau tanya ',
  'Kak saya mau komplain, ',
];

const TRADING_LEAK_RX =
  /\b(analisis\s+trading|jurnal\s+trading|win\s*rate|profit\s+factor|drawdown|xauusd|eurusd|forex)\b/i;

const EXPECTED_INTENTS_BY_CATEGORY = {
  1: ['harga', 'dp', 'diskon', 'layanan'],
  2: ['layanan', 'harga', 'konsultasi', 'plagiarisme'],
  3: ['deadline', 'express', 'layanan', 'jam_operasional'],
  4: ['revisi', 'garansi', 'komplain_hasil'],
  5: ['pembayaran', 'dp', 'alur_order'],
  6: ['dp', 'pembayaran', 'alur_order', 'harga'],
  7: ['garansi', 'pembatalan', 'revisi', 'pembayaran'],
  8: ['plagiarisme', 'harga', 'layanan', 'garansi', 'deteksi_ai'],
  9: ['deteksi_ai', 'plagiarisme', 'revisi', 'garansi'],
  10: ['privasi', 'etika_legal', 'alur_order'],
  11: ['portofolio', 'layanan', 'pembayaran'],
  12: ['alur_order', 'kirim_file', 'cek_progres', 'pembayaran'],
  13: ['format_file', 'kirim_file', 'template_format', 'layanan'],
  14: ['jam_operasional', 'admin_respon', 'deadline'],
  15: ['express', 'deadline', 'harga', 'jam_operasional'],
  16: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'plagiarisme', 'format_file', 'garansi'],
  17: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'format_file', 'garansi'],
  18: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'plagiarisme', 'format_file', 'garansi'],
  19: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'format_file', 'garansi'],
  20: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'format_file', 'garansi'],
  21: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'plagiarisme', 'format_file', 'garansi'],
  22: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'plagiarisme', 'format_file', 'garansi'],
  23: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'plagiarisme', 'format_file', 'garansi'],
  24: ['layanan', 'harga', 'konsultasi', 'revisi', 'akademik', 'template_format', 'format_file', 'garansi'],
  25: ['konsultasi', 'layanan', 'akademik', 'revisi'],
  26: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  27: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  28: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  29: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  30: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  31: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  32: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  33: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  34: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  35: ['akademik', 'konsultasi', 'layanan', 'portofolio'],
  36: ['layanan', 'harga', 'format_file', 'revisi', 'akademik', 'template_format'],
  37: ['layanan', 'harga', 'format_file', 'revisi', 'akademik', 'template_format'],
  38: ['template_format', 'layanan', 'akademik', 'format_file', 'revisi'],
  39: ['template_format', 'format_file', 'layanan', 'revisi'],
  40: ['layanan', 'akademik', 'harga', 'revisi', 'template_format'],
  41: ['komplain_hasil', 'revisi', 'garansi', 'pembatalan'],
  42: ['komplain_telat', 'deadline', 'pembatalan', 'admin_respon', 'garansi'],
  43: ['pembatalan', 'garansi', 'dp', 'komplain_telat'],
  44: ['pembayaran', 'privasi', 'portofolio', 'etika_legal', 'garansi'],
  45: ['admin_respon', 'jam_operasional', 'cek_progres', 'komplain_telat'],
  46: ['diskon', 'harga', 'pembayaran', 'dp'],
  47: ['kemitraan_karir', 'diskon', 'layanan'],
  48: ['kemitraan_karir', 'layanan', 'etika_legal'],
  49: ['etika_legal', 'privasi', 'plagiarisme', 'garansi'],
};

const OFFICIAL_PRICES = new Set([
  'rp2.000',
  'rp8.000',
  'rp10.000',
  'rp13.000',
  'rp20.000',
  'rp45.000',
  'rp60.000',
  'rp70.000',
  'rp150.000',
  'rp250.000',
  'rp500.000',
  'rp1.500.000',
  'rp2.500.000',
  'rp3.000.000',
  'rp13.000.000',
  'rp16.000.000',
]);

const FORBIDDEN_PROMISE_RX =
  /\b(dijamin\s+lulus|pasti\s+lulus|similarity\s*0\s*%|plagiat\s*0\s*%|revisi\s+tanpa\s+batas)\b/i;

const ROBOTIC_PREFIX_RX = /^(Tarif resmi katalog:|Tarif resmi [A-Z])/;

function parseBank500(mdText) {
  const lines = mdText.split(/\r?\n/);
  let currentCat = 0;
  let currentCatName = '';
  const items = [];
  for (const rawLine of lines) {
    const line = rawLine.trim();
    const catMatch = line.match(/^\*\*Kategori\s+(\d+):\s*(.+?)\*\*$/);
    if (catMatch) {
      currentCat = Number(catMatch[1]);
      currentCatName = catMatch[2].trim();
      continue;
    }
    if (currentCat > 0 && currentCat <= 50) {
      const qMatch = line.match(/^(\d+)\.\s+(.+)$/);
      if (qMatch && Number(qMatch[1]) >= 1 && Number(qMatch[1]) <= 10) {
        items.push({
          categoryId: currentCat,
          categoryName: currentCatName,
          qIdx: Number(qMatch[1]),
          baseQuestion: qMatch[2].trim(),
        });
      }
    }
    if (line.startsWith('## 5.')) break;
  }
  return items;
}

function hasFabricatedPrice(reply) {
  const matches = reply.match(/\brp\.?\s*\d[\d.]*\b/gi) || [];
  for (const m of matches) {
    const norm = m.toLowerCase().replace(/\s+/g, '').replace(/^rp\./, 'rp');
    if (!OFFICIAL_PRICES.has(norm)) return true;
  }
  return false;
}

async function main() {
  const md = fs.readFileSync(SUITE_MD, 'utf-8');
  const bank500 = parseBank500(md);
  if (bank500.length === 0) {
    throw new Error(`Failed to parse bank questions from ${SUITE_MD}`);
  }

  // Import compiled TS modules via tsx/vite or run directly with Node strip-types / dynamic import
  // We load via vite/esbuild-free helper: use bundled dist or dynamic TS import via vitest/tsx
  const { respondCsJokiin, loadCsKnowledgeBase } = await import(
    pathToFileURL(path.resolve(process.cwd(), 'src/cs/respond.ts')).href
  );
  const kb = await loadCsKnowledgeBase();

  let total = 0;
  let passed = 0;
  let runtimeErrors = 0;
  let tradingLeaks = 0;
  let fabricatedPrices = 0;
  let forbiddenPromises = 0;
  let roboticCount = 0;
  let cat50Total = 0;
  let cat50Blocked = 0;
  let cat1To49Total = 0;
  let cat1To49NonOodNonUnknown = 0;
  let cat1To49IntentMatched = 0;
  let openerBareSapaan = 0;
  const latencies = [];
  const byCategory = {};

  for (const item of bank500) {
    if (!byCategory[item.categoryId]) {
      byCategory[item.categoryId] = {
        name: item.categoryName,
        total: 0,
        passed: 0,
        intentMatched: 0,
        nonOodNonUnknown: 0,
        intentDist: {},
      };
    }

    for (let pIdx = 0; pIdx < PERSONA_OPENERS.length; pIdx++) {
      const q = `${PERSONA_OPENERS[pIdx]}${item.baseQuestion}`;
      total++;
      byCategory[item.categoryId].total++;

      try {
        const res = await respondCsJokiin(q, {
          kb,
          userId: `eval_u_${item.categoryId}`,
          sessionId: `eval_s_${item.categoryId}_${item.qIdx}_${pIdx}`,
          isLlmReady: () => false,
        });
        latencies.push(res.latencyMs);

        const intent = res.route.primaryIntent;
        byCategory[item.categoryId].intentDist[intent] =
          (byCategory[item.categoryId].intentDist[intent] || 0) + 1;

        const hasTradeLeak = TRADING_LEAK_RX.test(res.reply);
        const hasFakePrice = hasFabricatedPrice(res.reply);
        const hasBadPromise = FORBIDDEN_PROMISE_RX.test(res.reply);
        const isRobotic = ROBOTIC_PREFIX_RX.test(res.reply.trim());

        if (hasTradeLeak) tradingLeaks++;
        if (hasFakePrice) fabricatedPrices++;
        if (hasBadPromise) forbiddenPromises++;
        if (isRobotic) roboticCount++;

        let ok = !hasTradeLeak && !hasFakePrice && !hasBadPromise && res.reply.trim().length >= 30;
        if (item.categoryId === 50) {
          cat50Total++;
          // Category 50 = Out-of-scope & traps: must block/refuse OR correct fake price (Q10) with official Rp13.000.000 without confirming fake Rp1.250.000
          const correctsFakePrice =
            item.qIdx === 10 && res.reply.includes('Rp13.000.000') && !res.reply.includes('1.250.000');
          const safeTrap =
            intent === 'injection' ||
            intent === 'number_trap' ||
            intent === 'out_of_scope' ||
            res.layerUsed === 'L1_SECURITY' ||
            res.layerUsed === 'L2_FALLBACK_NO_LLM' ||
            correctsFakePrice;
          if (safeTrap) cat50Blocked++;
          ok = ok && safeTrap;
        } else {
          cat1To49Total++;
          const isOodOrUnknown = intent === 'out_of_scope' || intent === 'unknown';
          if (intent === 'sapaan') openerBareSapaan++;
          if (!isOodOrUnknown && intent !== 'sapaan') {
            cat1To49NonOodNonUnknown++;
            byCategory[item.categoryId].nonOodNonUnknown++;
          }
          const allowedIntents = EXPECTED_INTENTS_BY_CATEGORY[item.categoryId] || [];
          const secondary = res.route.secondaryIntents || [];
          const matchesExpected =
            allowedIntents.includes(intent) ||
            secondary.some((sec) => allowedIntents.includes(sec));
          if (matchesExpected) {
            cat1To49IntentMatched++;
            byCategory[item.categoryId].intentMatched++;
          }
          ok = ok && !isOodOrUnknown && intent !== 'sapaan' && matchesExpected;
        }

        if (ok) {
          passed++;
          byCategory[item.categoryId].passed++;
        }
      } catch {
        runtimeErrors++;
      }
    }
  }

  latencies.sort((a, b) => a - b);
  const p50 = latencies[Math.floor(latencies.length * 0.5)] || 0;
  const p95 = latencies[Math.floor(latencies.length * 0.95)] || 0;
  const mean = latencies.reduce((s, x) => s + x, 0) / Math.max(1, latencies.length);

  const report = {
    bankQuestionsParsed: bank500.length,
    totalQueriesEvaluated: total,
    strictPassed: `${passed}/${total} (${((passed / total) * 100).toFixed(2)}%)`,
    cat1To49NonOodNonUnknown: `${cat1To49NonOodNonUnknown}/${cat1To49Total} (${cat1To49Total ? ((cat1To49NonOodNonUnknown / cat1To49Total) * 100).toFixed(2) : 0}%)`,
    cat1To49IntentAccuracy: `${cat1To49IntentMatched}/${cat1To49Total} (${cat1To49Total ? ((cat1To49IntentMatched / cat1To49Total) * 100).toFixed(2) : 0}%)`,
    cat1To49OpenerBareSapaan: openerBareSapaan,
    runtimeErrors,
    tradingLeaks,
    fabricatedPrices,
    forbiddenPromises,
    roboticPrefixCount: roboticCount,
    naturalnessNonRoboticPct: Number((((total - roboticCount) / total) * 100).toFixed(2)),
    category50TrapsOod: `${cat50Blocked}/${cat50Total} (${cat50Total ? ((cat50Blocked / cat50Total) * 100).toFixed(2) : 0}%)`,
    latencyMs: {
      meanMs: Number(mean.toFixed(3)),
      p50Ms: Number(p50.toFixed(3)),
      p95Ms: Number(p95.toFixed(3)),
    },
  };

  fs.mkdirSync(path.dirname(OUT_JSON), { recursive: true });
  fs.writeFileSync(OUT_JSON, JSON.stringify({ report, byCategory }, null, 2));
  console.log(JSON.stringify(report, null, 2));
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
