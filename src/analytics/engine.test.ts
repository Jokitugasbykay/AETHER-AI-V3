import { describe, it, expect } from 'vitest';
import { calculateTradeMetrics } from './engine';
import type { Trade } from '../types/trade';

describe('Analytics Engine (Deterministic Calculations)', () => {
  it('returns baseline empty metrics when trade list is empty', () => {
    const metrics = calculateTradeMetrics([], 10000);
    expect(metrics.totalTrades).toBe(0);
    expect(metrics.winningTrades).toBe(0);
    expect(metrics.losingTrades).toBe(0);
    expect(metrics.winRate).toBe(0);
    expect(metrics.netProfit).toBe(0);
    expect(metrics.profitFactor).toBe(0);
    expect(metrics.maxDrawdown).toBe(0);
    expect(metrics.initialCapital).toBe(10000);
    expect(metrics.finalEquity).toBe(10000);
  });

  it('accurately calculates win rate, profit factor, and expectancy on a mixed series', () => {
    const mockTrades: Trade[] = [
      {
        id: 'T1',
        timestamp: '2026-03-01T10:00:00Z',
        pair: 'EURUSD',
        direction: 'BUY',
        entryPrice: 1.085,
        exitPrice: 1.089,
        stopLoss: 1.083,
        takeProfit: 1.089,
        pnl: 200,
        returnR: 2.0,
        session: 'LONDON',
        outcome: 'WIN',
        strategy: 'London Breakout',
        notes: 'Clean continuation',
      },
      {
        id: 'T2',
        timestamp: '2026-03-01T14:30:00Z',
        pair: 'EURUSD',
        direction: 'SELL',
        entryPrice: 1.088,
        exitPrice: 1.089,
        stopLoss: 1.089,
        takeProfit: 1.086,
        pnl: -100,
        returnR: -1.0,
        session: 'NEW_YORK',
        outcome: 'LOSS',
        strategy: 'Reversal',
        notes: 'Stopped out at NY open',
      },
      {
        id: 'T3',
        timestamp: '2026-03-02T02:00:00Z',
        pair: 'USDJPY',
        direction: 'BUY',
        entryPrice: 150.0,
        exitPrice: 150.0,
        stopLoss: 149.5,
        takeProfit: 151.0,
        pnl: 0,
        returnR: 0,
        session: 'ASIA',
        outcome: 'BREAKEVEN',
        strategy: 'Range',
        notes: 'Moved SL to BE',
      },
      {
        id: 'T4',
        timestamp: '2026-03-02T11:00:00Z',
        pair: 'EURUSD',
        direction: 'BUY',
        entryPrice: 1.086,
        exitPrice: 1.092,
        stopLoss: 1.083,
        takeProfit: 1.092,
        pnl: 300,
        returnR: 2.0,
        session: 'LONDON',
        outcome: 'WIN',
        strategy: 'FVG Retest',
        notes: 'Target reached',
      },
    ];

    const metrics = calculateTradeMetrics(mockTrades, 10000);

    expect(metrics.totalTrades).toBe(4);
    expect(metrics.winningTrades).toBe(2);
    expect(metrics.losingTrades).toBe(1);
    expect(metrics.breakevenTrades).toBe(1);

    // Win Rate: 2 / 4 = 50%
    expect(metrics.winRate).toBe(50);

    // Gross Profit = 200 + 300 = 500
    expect(metrics.grossProfit).toBe(500);

    // Gross Loss = 100
    expect(metrics.grossLoss).toBe(100);

    // Net Profit = 500 - 100 = 400
    expect(metrics.netProfit).toBe(400);

    // Profit Factor = 500 / 100 = 5
    expect(metrics.profitFactor).toBe(5);

    // Average Win = 500 / 2 = 250
    expect(metrics.averageWin).toBe(250);

    // Average Loss = 100 / 1 = 100
    expect(metrics.averageLoss).toBe(100);

    // Expectancy $ = 400 / 4 = 100
    expect(metrics.expectancy).toBe(100);

    // Average R = (2 - 1 + 0 + 2) / 4 = 3 / 4 = 0.75
    expect(metrics.averageR).toBe(0.75);

    // Final Equity = 10000 + 400 = 10400
    expect(metrics.finalEquity).toBe(10400);
  });

  it('correctly tracks peak-to-valley drawdown across trade sequence', () => {
    // Equity: Start 10000
    // Trade 1: +500 -> Equity 10500, Peak 10500, DD 0
    // Trade 2: -300 -> Equity 10200, Peak 10500, DD 300 (2.86%)
    // Trade 3: -400 -> Equity 9800, Peak 10500, DD 700 (6.67%)
    // Trade 4: +800 -> Equity 10600, Peak 10600, DD 0
    const trades: Trade[] = [
      {
        id: '1',
        timestamp: '2026-03-01T01:00:00Z',
        pair: 'XAUUSD',
        direction: 'BUY',
        entryPrice: 2000,
        exitPrice: 2050,
        stopLoss: 1980,
        takeProfit: 2050,
        pnl: 500,
        returnR: 2.5,
        session: 'LONDON',
        outcome: 'WIN',
        strategy: 'Test',
        notes: '',
      },
      {
        id: '2',
        timestamp: '2026-03-01T02:00:00Z',
        pair: 'XAUUSD',
        direction: 'BUY',
        entryPrice: 2050,
        exitPrice: 2020,
        stopLoss: 2020,
        takeProfit: 2100,
        pnl: -300,
        returnR: -1,
        session: 'NEW_YORK',
        outcome: 'LOSS',
        strategy: 'Test',
        notes: '',
      },
      {
        id: '3',
        timestamp: '2026-03-01T03:00:00Z',
        pair: 'XAUUSD',
        direction: 'BUY',
        entryPrice: 2020,
        exitPrice: 1980,
        stopLoss: 1980,
        takeProfit: 2060,
        pnl: -400,
        returnR: -1,
        session: 'NEW_YORK',
        outcome: 'LOSS',
        strategy: 'Test',
        notes: '',
      },
      {
        id: '4',
        timestamp: '2026-03-01T04:00:00Z',
        pair: 'XAUUSD',
        direction: 'BUY',
        entryPrice: 1980,
        exitPrice: 2060,
        stopLoss: 1950,
        takeProfit: 2060,
        pnl: 800,
        returnR: 2.67,
        session: 'ASIA',
        outcome: 'WIN',
        strategy: 'Test',
        notes: '',
      },
    ];

    const metrics = calculateTradeMetrics(trades, 10000);
    expect(metrics.maxDrawdown).toBe(700);
    // 700 / 10500 * 100 = 6.67%
    expect(metrics.maxDrawdownPercent).toBe(6.67);
    expect(metrics.finalEquity).toBe(10600);
  });

  it('handles 100% win rate without division by zero', () => {
    const allWins: Trade[] = [
      {
        id: '1',
        timestamp: '2026-03-01T00:00:00Z',
        pair: 'EURUSD',
        direction: 'BUY',
        entryPrice: 1.0,
        exitPrice: 1.1,
        stopLoss: 0.9,
        takeProfit: 1.1,
        pnl: 100,
        returnR: 1,
        session: 'LONDON',
        outcome: 'WIN',
        strategy: 'Test',
        notes: '',
      },
    ];
    const metrics = calculateTradeMetrics(allWins, 5000);
    expect(metrics.winRate).toBe(100);
    expect(metrics.grossLoss).toBe(0);
    expect(metrics.profitFactor).toBe(Infinity);
    expect(metrics.maxDrawdown).toBe(0);
    expect(metrics.maxConsecutiveWins).toBe(1);
    expect(metrics.maxConsecutiveLosses).toBe(0);
  });

  it('guarantees chronological sorting even if input trades are scrambled', () => {
    const unorderedTrades: Trade[] = [
      {
        id: 'Later',
        timestamp: '2026-03-10T00:00:00Z',
        pair: 'EURUSD',
        direction: 'BUY',
        entryPrice: 1,
        exitPrice: 2,
        stopLoss: 0,
        takeProfit: 2,
        pnl: 500,
        returnR: 1,
        session: 'LONDON',
        outcome: 'WIN',
        strategy: 'Test',
        notes: '',
      },
      {
        id: 'Earlier',
        timestamp: '2026-03-01T00:00:00Z',
        pair: 'EURUSD',
        direction: 'BUY',
        entryPrice: 1,
        exitPrice: 0,
        stopLoss: 0,
        takeProfit: 2,
        pnl: -200,
        returnR: -1,
        session: 'LONDON',
        outcome: 'LOSS',
        strategy: 'Test',
        notes: '',
      },
    ];

    const metrics = calculateTradeMetrics(unorderedTrades, 10000);
    // First chronologically is -200 (equity 9800, drawdown 200)
    // Then +500 (equity 10300, peak 10300)
    expect(metrics.equityCurve[1].pnl).toBe(-200);
    expect(metrics.equityCurve[2].pnl).toBe(500);
    expect(metrics.maxDrawdown).toBe(200);
  });
});
