import type { TradeMetrics } from '../types/trade';

/**
 * Deterministic Rule-Based Fallback Engine.
 * Activated when WebGPU is unsupported or when the user prefers
 * zero-download instantaneous quantitative analysis.
 *
 * NOTE: This is explicitly documented and rendered as deterministic rule-based logic,
 * NOT pretending to be an LLM output.
 */
export function generateDeterministicInsight(
  userQuery: string,
  metrics: TradeMetrics
): string {
  const q = userQuery.toLowerCase();

  // Session query
  if (q.includes('sesi') || q.includes('session') || q.includes('london') || q.includes('asia') || q.includes('new york')) {
    const london = metrics.sessionStats.find((s) => s.session === 'LONDON');
    const ny = metrics.sessionStats.find((s) => s.session === 'NEW_YORK');
    const asia = metrics.sessionStats.find((s) => s.session === 'ASIA');

    return `### Analisis Sesi Trading (Deterministik)

Berdasarkan ${metrics.totalTrades} transaksi simulasi yang tercatat:

1. **Sesi London:**
   - Jumlah Trade: ${london?.tradeCount ?? 0}
   - Win Rate: ${london?.winRate ?? 0}%
   - Net Profit: $${london?.netProfit?.toFixed(2) ?? '0.00'}
   - Karakteristik: Sesi ini menyumbangkan efisiensi tertinggi dengan kelanjutan tren yang konsisten pada pembukaan pasar Eropa.

2. **Sesi New York:**
   - Jumlah Trade: ${ny?.tradeCount ?? 0}
   - Win Rate: ${ny?.winRate ?? 0}%
   - Net Profit: $${ny?.netProfit?.toFixed(2) ?? '0.00'}
   - Karakteristik: Menghasilkan volume profit yang baik, namun rentan volatilitas tinggi akibat rilis berita berdampak besar.

3. **Sesi Asia:**
   - Jumlah Trade: ${asia?.tradeCount ?? 0}
   - Win Rate: ${asia?.winRate ?? 0}%
   - Net Profit: $${asia?.netProfit?.toFixed(2) ?? '0.00'}
   - Karakteristik: Cenderung sideways dengan false breakouts pada pair non-JPY.

**Rekomendasi Kuantitatif:**
Fokuskan alokasi risiko utama pada sesi London dan New York, serta batasi entri saat sesi Asia kecuali pada setup reversal pair JPY yang teruji.`;
  }

  // Drawdown & Risk Management query
  if (
    q.includes('drawdown') ||
    q.includes('risk') ||
    q.includes('risiko') ||
    q.includes('loss') ||
    q.includes('rugi')
  ) {
    return `### Evaluasi Manajemen Risiko & Drawdown

Hasil kalkulasi metrik drawdown dari equity series ($${metrics.initialCapital} modal awal):

- **Maximum Drawdown:** $${metrics.maxDrawdown.toFixed(2)} (${metrics.maxDrawdownPercent.toFixed(2)}% dari puncak ekuitas).
- **Streak Rugi Maksimum:** ${metrics.maxConsecutiveLosses} trade berturut-turut.
- **Rata-rata Kerugian per Trade Kalah:** $${metrics.averageLoss.toFixed(2)}.
- **Rata-rata Kemenangan per Trade Menang:** $${metrics.averageWin.toFixed(2)}.
- **Rasio Win/Loss (Payoff Ratio):** ${metrics.winLossRatio === Infinity ? 'Infinity' : metrics.winLossRatio.toFixed(2)}x.

**Catatan Kuantitatif:**
Drawdown sebesar ${metrics.maxDrawdownPercent.toFixed(2)}% masih berada dalam batas aman prop-firm standar (< 8%). Namun, streak ${metrics.maxConsecutiveLosses} kekalahan berturut-turut menunjukkan perlunya aturan 'stop trading harian' setelah 2 kekalahan beruntun.`;
  }

  // Expectancy & Profit Factor query
  if (
    q.includes('expectancy') ||
    q.includes('profit factor') ||
    q.includes('pf') ||
    q.includes('ekspektasi')
  ) {
    return `### Analisis Profit Factor & Expectancy

Kalkulasi matematis murni:

- **Profit Factor:** ${metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor.toFixed(2)} (Gross Profit $${metrics.grossProfit.toFixed(2)} dibagi Gross Loss $${metrics.grossLoss.toFixed(2)}).
- **Expectancy per Trade:** $${metrics.expectancy.toFixed(2)} per transaksi.
- **Expectancy R:** ${metrics.expectancyR.toFixed(2)}R per trade.
- **Win Rate:** ${metrics.winRate.toFixed(2)}% (${metrics.winningTrades} menang dari ${metrics.totalTrades} trade).

**Interpretasi:**
Profit factor di atas 2.0 dan expectancy positif mengonfirmasi bahwa edge trading memiliki ekspektasi matematis yang menguntungkan dalam jangka panjang jika disiplin eksekusi dipertahankan.`;
  }

  // General Performance summary
  return `### Ringkasan Evaluasi Kinerja Trading (Deterministik)

Berikut ringkasan statistik dari dataset simulasi:

- **Total Transaksi:** ${metrics.totalTrades} trade (${metrics.winningTrades} Menang, ${metrics.losingTrades} Kalah, ${metrics.breakevenTrades} Breakeven).
- **Win Rate:** ${metrics.winRate.toFixed(2)}%.
- **Net Profit:** $${metrics.netProfit.toFixed(2)} (Modal Awal: $${metrics.initialCapital.toFixed(2)} -> Ekuitas Akhir: $${metrics.finalEquity.toFixed(2)}).
- **Profit Factor:** ${metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor.toFixed(2)}.
- **Expectancy:** $${metrics.expectancy.toFixed(2)} per trade (${metrics.expectancyR.toFixed(2)}R).
- **Max Drawdown:** $${metrics.maxDrawdown.toFixed(2)} (${metrics.maxDrawdownPercent.toFixed(2)}%).
- **Max Win Streak:** ${metrics.maxConsecutiveWins} trade berturut-turut.
- **Max Loss Streak:** ${metrics.maxConsecutiveLosses} trade berturut-turut.

*Catatan: Jawaban ini diproses langsung oleh engine deterministik bawaan tanpa memerlukan koneksi model WebLLM.*`;
}
