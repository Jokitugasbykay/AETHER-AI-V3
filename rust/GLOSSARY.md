# AETHER AI V3 Rust Migration Glossary

Mapping of original TypeScript domain terms to canonical Rust names so every ported crate uses consistent identifiers and JSON wire representations (`camelCase` on the JS/JSON boundary, `snake_case` in Rust).

| Original TS Term | Meaning | Rust Module / Type / Field | JSON Wire Name |
| --- | --- | --- | --- |
| `TradeDirection` | Trade entry side (`BUY` or `SELL`) | `String` / `enum TradeDirection { Buy, Sell }` | `"BUY" \| "SELL"` |
| `TradeOutcome` | Classified outcome (`WIN`, `LOSS`, `BREAKEVEN`) | `String` / `enum TradeOutcome` | `"WIN" \| "LOSS" \| "BREAKEVEN"` |
| `TradingSession` | Market session (`ASIA`, `LONDON`, `NEW_YORK`) | `String` / `enum TradingSession` | `"ASIA" \| "LONDON" \| "NEW_YORK"` |
| `Trade` | Single synthetic trade record | `struct Trade` | camelCase fields (`entryPrice`, `exitPrice`, `stopLoss`, `takeProfit`, `returnR`, etc.) |
| `SessionStats` | Aggregated metrics per trading session | `struct SessionStats` | `session`, `tradeCount`, `winningTrades`, `winRate`, `netProfit` |
| `PairStats` | Aggregated metrics per instrument pair | `struct PairStats` | `pair`, `tradeCount`, `winningTrades`, `winRate`, `netProfit` |
| `EquityPoint` | Point on chronological equity and drawdown curve | `struct EquityPoint` | `tradeIndex`, `date`, `pnl`, `equity`, `peak`, `drawdown`, `drawdownPercent` |
| `TradeMetrics` | Full deterministic performance report | `struct TradeMetrics` | All 23 fields in camelCase matching `src/types/trade.ts` |
| `DEFAULT_INITIAL_CAPITAL` | Default starting equity ($10,000) | `pub const DEFAULT_INITIAL_CAPITAL: f64 = 10000.0;` | `10000` |
| `calculateTradeMetrics` | Primary deterministic analytics computation | `pub fn calculate_trade_metrics(...)` | `calculateTradeMetrics` |
| `createEmptyMetrics` | Baseline zero-trade metrics snapshot | `pub fn create_empty_metrics(...)` | `createEmptyMetrics` |
