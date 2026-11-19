import { describe, it, expect } from 'vitest';
import { calculateTradeMetrics } from '../analytics/engine';
import { SYNTHETIC_TRADES } from './syntheticTrades';

describe('Synthetic Dataset Benchmark', () => {
  it('calculates deterministic benchmarks for the synthetic dataset', () => {
    const metrics = calculateTradeMetrics(SYNTHETIC_TRADES, 10000);
    expect(metrics.totalTrades).toBe(20);
    expect(metrics.winningTrades).toBe(12);
    expect(metrics.losingTrades).toBe(6);
    expect(metrics.breakevenTrades).toBe(2);

    // Win Rate: 12 / 20 = 60.0%
    expect(metrics.winRate).toBe(60);

    // Gross Profit: 220 + 204 + 288 + 220 + 180 + 225 + 220 + 225 + 285 + 220 + 200 + 275 = 2762
    expect(metrics.grossProfit).toBe(2762);

    // Gross Loss: 6 * 100 = 600
    expect(metrics.grossLoss).toBe(600);

    // Net Profit: 2762 - 600 = 2162
    expect(metrics.netProfit).toBe(2162);

    // Profit Factor: 2762 / 600 = 4.60
    expect(metrics.profitFactor).toBe(4.6);

    // Expectancy $: 2162 / 20 = 108.10
    expect(metrics.expectancy).toBe(108.1);

    // Max Drawdown should be tracked
    expect(metrics.maxDrawdown).toBeGreaterThan(0);
    expect(metrics.finalEquity).toBe(12162);
  });
});
