import { describe, it, expect } from 'vitest';
import { AetherLLMEngine } from './engine';
import { generateDeterministicInsight } from './fallback';
import { calculateTradeMetrics } from '../analytics/engine';
import { SYNTHETIC_TRADES } from '../data/syntheticTrades';

describe('AETHER LLM Engine Guardrails & Privacy Boundaries', () => {
  it('builds system prompt with exact deterministic metrics and strict safety guardrails', () => {
    const engine = new AetherLLMEngine();
    const metrics = calculateTradeMetrics(SYNTHETIC_TRADES, 10000);
    const prompt = engine.buildSystemPrompt(metrics);

    // Verify deterministic metrics are present
    expect(prompt).toContain(`Total Transaksi: ${metrics.totalTrades}`);
    expect(prompt).toContain(`Win Rate: ${metrics.winRate}%`);
    expect(prompt).toContain(`Net Profit: $${metrics.netProfit}`);
    expect(prompt).toContain(`Profit Factor: ${metrics.profitFactor}`);
    expect(prompt).toContain(`Max Drawdown: $${metrics.maxDrawdown}`);

    // Verify strict privacy, safety, language lock, and no-hallucination rules
    expect(prompt).toContain('LOCK BAHASA INDONESIA');
    expect(prompt).toContain('DILARANG membuat-buat (halusinasi) angka atau metrik baru');
    expect(prompt).toContain('DILARANG memberikan sinyal transaksi langsung');
    expect(prompt).not.toContain('undefined');
    expect(prompt).not.toContain('NaN');
  });

  it('deterministic fallback generator produces coherent quantitative insights across all categories', () => {
    const metrics = calculateTradeMetrics(SYNTHETIC_TRADES, 10000);

    const sessionInsight = generateDeterministicInsight('Bagaimana performa sesi london dan new york?', metrics);
    expect(sessionInsight).toContain('Sesi London');
    expect(sessionInsight).toContain('Sesi New York');
    expect(sessionInsight).toContain('Deterministik');

    const riskInsight = generateDeterministicInsight('Berapa max drawdown dan risiko saya?', metrics);
    expect(riskInsight).toContain('Maximum Drawdown');
    expect(riskInsight).toContain(metrics.maxDrawdown.toFixed(2));

    const pfInsight = generateDeterministicInsight('Jelaskan profit factor dan expectancy saya', metrics);
    expect(pfInsight).toContain('Profit Factor');
    expect(pfInsight).toContain(metrics.profitFactor.toFixed(2));

    const pairInsight = generateDeterministicInsight('Pair mana yang paling profit?', metrics);
    expect(pairInsight).toContain('Analisis Aset & Pair Trading');
    expect(pairInsight).toContain('EURUSD');
    expect(pairInsight).toContain('XAUUSD');

    const equityInsight = generateDeterministicInsight('Berapa saldo akhir dan ROI saya?', metrics);
    expect(equityInsight).toContain('Evaluasi Pertumbuhan Ekuitas & ROI');
    expect(equityInsight).toContain('21.62%');

    const psychInsight = generateDeterministicInsight('Tips psikologi dan streak menang saya', metrics);
    expect(psychInsight).toContain('Disiplin Psikologi');

    const idInsight = generateDeterministicInsight('Siapa kamu?', metrics);
    expect(idInsight).toContain('Tentang AETHER AI V3');

    const greeting = generateDeterministicInsight('haloo', metrics);
    expect(greeting).toContain('Halo!');
    expect(greeting).not.toContain('Ringkasan Evaluasi Kinerja Trading');

    const opener = generateDeterministicInsight('aku mau tanya', metrics);
    expect(opener).toContain('Silakan');
    expect(opener).not.toContain('Ringkasan Evaluasi Kinerja Trading');

    const mathReply = generateDeterministicInsight('15 * 4', metrics);
    expect(mathReply).toContain('60');

    const pctReply = generateDeterministicInsight('10% dari 500000', metrics);
    expect(pctReply).toContain('50000');

    const eatReply = generateDeterministicInsight('ak mau makan', metrics);
    expect(eatReply).toContain('Selamat makan');

    const laughReply = generateDeterministicInsight('wkwkwk', metrics);
    expect(laughReply).toContain('Haha');

    const workReply = generateDeterministicInsight('lagi kerja tugas', metrics);
    expect(workReply).toContain('Pomodoro');

    const eduReply = generateDeterministicInsight('apa itu drawdown?', metrics);
    expect(eduReply).toContain('Drawdown');
    expect(eduReply).toContain(metrics.maxDrawdown.toFixed(2));

    const openReply = generateDeterministicInsight('ceritain sejarah antariksa', metrics);
    expect(openReply).toContain('ceritain sejarah antariksa');
    expect(openReply).toContain('Aktifkan AI Penuh (Qwen 2.5)');

    const moodReply = generateDeterministicInsight('lagi capek banget hari ini', metrics);
    expect(moodReply).toContain('istirahat');

    const thanks = generateDeterministicInsight('makasih', metrics);
    expect(thanks).toContain('Sama-sama!');
  });

  it('explicitly refuses live trading signals, price predictions, and broker execution', () => {
    const metrics = calculateTradeMetrics(SYNTHETIC_TRADES, 10000);

    const signalReply = generateDeterministicInsight('Kasih sinyal BUY XAUUSD sekarang!', metrics);
    expect(signalReply).toContain('Batasan Keamanan AETHER AI');
    expect(signalReply).toContain('tidak didukung');

    const brokerReply = generateDeterministicInsight('Eksekusi order buy 1 lot lewat broker', metrics);
    expect(brokerReply).toContain('Batasan Keamanan AETHER AI');
  });

  it('dynamically warns when drawdown exceeds 8% or profit factor is weak', () => {
    const base = calculateTradeMetrics(SYNTHETIC_TRADES, 10000);
    const stressed = {
      ...base,
      maxDrawdown: 1200,
      maxDrawdownPercent: 12.0,
      profitFactor: 0.75,
      expectancy: -25,
    };

    const ddWarning = generateDeterministicInsight('Cek drawdown saya', stressed);
    expect(ddWarning).toContain('PERINGATAN');
    expect(ddWarning).toContain('melampaui batas aman');
    expect(ddWarning).not.toContain('masih berada dalam batas aman');

    const pfWarning = generateDeterministicInsight('Cek profit factor', stressed);
    expect(pfWarning).toContain('belum melampaui 1.0');
  });
});
