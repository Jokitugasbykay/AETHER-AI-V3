import type { Trade, TradeMetrics, SessionStats, PairStats, EquityPoint, TradingSession } from '../types/trade';

export const DEFAULT_INITIAL_CAPITAL = 10000;

/**
 * Deterministically computes comprehensive trading statistics.
 * No heuristic rounding during intermediate calculation; rounds cleanly on output.
 */
export function calculateTradeMetrics(
  trades: Trade[],
  initialCapital = DEFAULT_INITIAL_CAPITAL
): TradeMetrics {
  if (!trades || trades.length === 0) {
    return createEmptyMetrics(initialCapital);
  }

  // Ensure deterministic chronological ordering by timestamp
  const sortedTrades = [...trades].sort(
    (a, b) => new Date(a.timestamp).getTime() - new Date(b.timestamp).getTime()
  );

  let winningTrades = 0;
  let losingTrades = 0;
  let breakevenTrades = 0;
  let grossProfit = 0;
  let grossLoss = 0;
  let totalR = 0;

  // Streak counters
  let currentWinStreak = 0;
  let maxConsecutiveWins = 0;
  let currentLossStreak = 0;
  let maxConsecutiveLosses = 0;

  // Session & Pair maps
  const sessionMap = new Map<TradingSession, { count: number; wins: number; pnl: number }>();
  const pairMap = new Map<string, { count: number; wins: number; pnl: number }>();

  // Initialize standard sessions
  const sessions: TradingSession[] = ['ASIA', 'LONDON', 'NEW_YORK'];
  for (const s of sessions) {
    sessionMap.set(s, { count: 0, wins: 0, pnl: 0 });
  }

  // Equity curve tracking
  let currentEquity = initialCapital;
  let currentPeak = initialCapital;
  let maxDrawdown = 0;
  let maxDrawdownPercent = 0;

  const equityCurve: EquityPoint[] = [
    {
      tradeIndex: 0,
      date: sortedTrades[0]?.timestamp || new Date().toISOString(),
      pnl: 0,
      equity: initialCapital,
      peak: initialCapital,
      drawdown: 0,
      drawdownPercent: 0,
    },
  ];

  for (let i = 0; i < sortedTrades.length; i++) {
    const trade = sortedTrades[i];
    const pnl = Number(trade.pnl) || 0;
    const r = Number(trade.returnR) || 0;
    totalR += r;

    // Outcome counts & streaks
    if (pnl > 0.0001 || trade.outcome === 'WIN') {
      winningTrades++;
      grossProfit += pnl;
      currentWinStreak++;
      currentLossStreak = 0;
      if (currentWinStreak > maxConsecutiveWins) {
        maxConsecutiveWins = currentWinStreak;
      }
    } else if (pnl < -0.0001 || trade.outcome === 'LOSS') {
      losingTrades++;
      grossLoss += Math.abs(pnl);
      currentLossStreak++;
      currentWinStreak = 0;
      if (currentLossStreak > maxConsecutiveLosses) {
        maxConsecutiveLosses = currentLossStreak;
      }
    } else {
      breakevenTrades++;
      currentWinStreak = 0;
      currentLossStreak = 0;
    }

    // Session stats update
    const sStat = sessionMap.get(trade.session) || { count: 0, wins: 0, pnl: 0 };
    sStat.count++;
    if (pnl > 0) sStat.wins++;
    sStat.pnl += pnl;
    sessionMap.set(trade.session, sStat);

    // Pair stats update
    const pStat = pairMap.get(trade.pair) || { count: 0, wins: 0, pnl: 0 };
    pStat.count++;
    if (pnl > 0) pStat.wins++;
    pStat.pnl += pnl;
    pairMap.set(trade.pair, pStat);

    // Equity progression
    currentEquity += pnl;
    if (currentEquity > currentPeak) {
      currentPeak = currentEquity;
    }
    const currentDd = currentPeak - currentEquity;
    const currentDdPct = currentPeak > 0 ? (currentDd / currentPeak) * 100 : 0;

    if (currentDd > maxDrawdown) {
      maxDrawdown = currentDd;
    }
    if (currentDdPct > maxDrawdownPercent) {
      maxDrawdownPercent = currentDdPct;
    }

    equityCurve.push({
      tradeIndex: i + 1,
      date: trade.timestamp,
      pnl: Math.round(pnl * 100) / 100,
      equity: Math.round(currentEquity * 100) / 100,
      peak: Math.round(currentPeak * 100) / 100,
      drawdown: Math.round(currentDd * 100) / 100,
      drawdownPercent: Math.round(currentDdPct * 100) / 100,
    });
  }

  const totalTrades = sortedTrades.length;
  const netProfit = grossProfit - grossLoss;
  const winRate = totalTrades > 0 ? (winningTrades / totalTrades) * 100 : 0;
  
  let profitFactor: number;
  if (grossLoss === 0) {
    profitFactor = grossProfit > 0 ? Infinity : 0;
  } else {
    profitFactor = grossProfit / grossLoss;
  }

  const averageWin = winningTrades > 0 ? grossProfit / winningTrades : 0;
  const averageLoss = losingTrades > 0 ? grossLoss / losingTrades : 0;
  
  let winLossRatio = 0;
  if (averageLoss > 0) {
    winLossRatio = averageWin / averageLoss;
  } else if (averageWin > 0) {
    winLossRatio = Infinity;
  }

  const expectancy = totalTrades > 0 ? netProfit / totalTrades : 0;
  const expectancyR = totalTrades > 0 ? totalR / totalTrades : 0;
  const averageR = expectancyR;

  // Session Stats transformation
  const sessionStats: SessionStats[] = Array.from(sessionMap.entries()).map(([session, data]) => ({
    session,
    tradeCount: data.count,
    winningTrades: data.wins,
    winRate: data.count > 0 ? Math.round((data.wins / data.count) * 10000) / 100 : 0,
    netProfit: Math.round(data.pnl * 100) / 100,
  }));

  // Pair Stats transformation
  const pairStats: PairStats[] = Array.from(pairMap.entries())
    .map(([pair, data]) => ({
      pair,
      tradeCount: data.count,
      winningTrades: data.wins,
      winRate: data.count > 0 ? Math.round((data.wins / data.count) * 10000) / 100 : 0,
      netProfit: Math.round(data.pnl * 100) / 100,
    }))
    .sort((a, b) => b.tradeCount - a.tradeCount);

  return {
    totalTrades,
    winningTrades,
    losingTrades,
    breakevenTrades,
    winRate: Math.round(winRate * 100) / 100,
    grossProfit: Math.round(grossProfit * 100) / 100,
    grossLoss: Math.round(grossLoss * 100) / 100,
    netProfit: Math.round(netProfit * 100) / 100,
    profitFactor: profitFactor === Infinity ? Infinity : Math.round(profitFactor * 100) / 100,
    averageWin: Math.round(averageWin * 100) / 100,
    averageLoss: Math.round(averageLoss * 100) / 100,
    winLossRatio: winLossRatio === Infinity ? Infinity : Math.round(winLossRatio * 100) / 100,
    averageR: Math.round(averageR * 100) / 100,
    expectancy: Math.round(expectancy * 100) / 100,
    expectancyR: Math.round(expectancyR * 100) / 100,
    maxDrawdown: Math.round(maxDrawdown * 100) / 100,
    maxDrawdownPercent: Math.round(maxDrawdownPercent * 100) / 100,
    maxConsecutiveWins,
    maxConsecutiveLosses,
    initialCapital,
    finalEquity: Math.round(currentEquity * 100) / 100,
    sessionStats,
    pairStats,
    equityCurve,
  };
}

export function createEmptyMetrics(initialCapital = DEFAULT_INITIAL_CAPITAL): TradeMetrics {
  return {
    totalTrades: 0,
    winningTrades: 0,
    losingTrades: 0,
    breakevenTrades: 0,
    winRate: 0,
    grossProfit: 0,
    grossLoss: 0,
    netProfit: 0,
    profitFactor: 0,
    averageWin: 0,
    averageLoss: 0,
    winLossRatio: 0,
    averageR: 0,
    expectancy: 0,
    expectancyR: 0,
    maxDrawdown: 0,
    maxDrawdownPercent: 0,
    maxConsecutiveWins: 0,
    maxConsecutiveLosses: 0,
    initialCapital,
    finalEquity: initialCapital,
    sessionStats: [
      { session: 'ASIA', tradeCount: 0, winningTrades: 0, winRate: 0, netProfit: 0 },
      { session: 'LONDON', tradeCount: 0, winningTrades: 0, winRate: 0, netProfit: 0 },
      { session: 'NEW_YORK', tradeCount: 0, winningTrades: 0, winRate: 0, netProfit: 0 },
    ],
    pairStats: [],
    equityCurve: [
      {
        tradeIndex: 0,
        date: new Date().toISOString(),
        pnl: 0,
        equity: initialCapital,
        peak: initialCapital,
        drawdown: 0,
        drawdownPercent: 0,
      },
    ],
  };
}
