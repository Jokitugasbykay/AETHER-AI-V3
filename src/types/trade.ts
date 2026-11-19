export type TradeDirection = 'BUY' | 'SELL';
export type TradeOutcome = 'WIN' | 'LOSS' | 'BREAKEVEN';
export type TradingSession = 'ASIA' | 'LONDON' | 'NEW_YORK';

export interface Trade {
  id: string;
  timestamp: string; // ISO 8601
  pair: string;
  direction: TradeDirection;
  entryPrice: number;
  exitPrice: number;
  stopLoss: number;
  takeProfit: number;
  pnl: number; // Net dollar amount
  returnR: number; // Return in terms of Risk (R)
  session: TradingSession;
  outcome: TradeOutcome;
  strategy: string;
  notes: string;
}

export interface SessionStats {
  session: TradingSession;
  tradeCount: number;
  winningTrades: number;
  winRate: number;
  netProfit: number;
}

export interface PairStats {
  pair: string;
  tradeCount: number;
  winningTrades: number;
  winRate: number;
  netProfit: number;
}

export interface EquityPoint {
  tradeIndex: number;
  date: string;
  pnl: number;
  equity: number;
  peak: number;
  drawdown: number;
  drawdownPercent: number;
}

export interface TradeMetrics {
  totalTrades: number;
  winningTrades: number;
  losingTrades: number;
  breakevenTrades: number;
  winRate: number; // 0 to 100 percentage
  grossProfit: number;
  grossLoss: number;
  netProfit: number;
  profitFactor: number; // grossProfit / grossLoss (0 if no loss and no profit, Infinity if profit with 0 loss)
  averageWin: number;
  averageLoss: number;
  winLossRatio: number; // averageWin / Math.abs(averageLoss)
  averageR: number;
  expectancy: number; // Average expected $ return per trade
  expectancyR: number; // Average expected R return per trade
  maxDrawdown: number; // Maximum peak to trough decline ($)
  maxDrawdownPercent: number; // Maximum peak to trough decline (%)
  maxConsecutiveWins: number;
  maxConsecutiveLosses: number;
  initialCapital: number;
  finalEquity: number;
  sessionStats: SessionStats[];
  pairStats: PairStats[];
  equityCurve: EquityPoint[];
}
