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

    // Verify strict privacy, safety, and no-hallucination rules
    expect(prompt).toContain('DILARANG membuat-buat (halusinasi) angka atau metrik baru');
    expect(prompt).toContain('DILARANG memberikan sinyal transaksi langsung');
    expect(prompt).not.toContain('undefined');
    expect(prompt).not.toContain('NaN');
  });

  it('deterministic fallback generator produces coherent quantitative insights for various queries', () => {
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
  });
});
