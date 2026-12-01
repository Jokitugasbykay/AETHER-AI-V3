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
  const q = userQuery.trim().toLowerCase();

  // 0. Casual greetings & small talk (keep conversational, do not dump a static wall of stats)
  if (
    /^(h+a+l+o+|h+a+i+|h+i+|h+e+l+o+|h+e+y+|p+|t+e+s+t*|pagi|selamat pagi|siang|selamat siang|sore|selamat sore|malam|selamat malam|assalamualaikum|apa kabar|woi|bro|kak|min)[!?. ]*$/i.test(
      q
    ) ||
    q === ''
  ) {
    const pfDisplay =
      metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor.toFixed(2);
    return `### Halo! AETHER AI Siap Membantu

Saya terhubung dengan **${metrics.totalTrades} transaksi simulasi** yang sedang aktif (Win Rate **${metrics.winRate.toFixed(2)}%**, Net Profit **$${metrics.netProfit.toFixed(2)}**, Profit Factor **${pfDisplay}**).

Mau mulai eksplorasi dari bagian mana?
- Bandingkan performa sesi **London, New York, dan Asia**
- Cek **pair paling untung dan paling rugi** (EURUSD, XAUUSD, GBPUSD, USDJPY, BTCUSD)
- Evaluasi **Maximum Drawdown** dan batas risiko harian
- Lihat **pertumbuhan ekuitas, ROI, dan streak** konsistensi

Ketik pertanyaan bebas atau klik salah satu tombol cepat di bawah ini.`;
  }

  // 0b. Thanks / brief acknowledgments
  if (
    /^(makasih|terima kasih|terimakasih|thanks|thank you|thx|tq|oke+|ok+|siap|sip+|mantap+|keren+|bagus+|nice|good)[!?. ]*$/i.test(
      q
    )
  ) {
    return `### Sama-sama!

Jika ingin menggali lebih dalam dari **${metrics.totalTrades} data simulasi** ini, Anda bisa menanyakan perbandingan pair spesifik (misalnya XAUUSD atau EURUSD), evaluasi sesi terlemah, rasio payoff, atau aktifkan model **WebLLM** di kanan atas untuk diskusi naratif bebas.`;
  }

  // 1. Safety Guardrail: refuse live trading signals, price predictions, or broker execution
  if (
    q.includes('sinyal') ||
    q.includes('signal') ||
    q.includes('eksekusi order') ||
    q.includes('order buy') ||
    q.includes('order sell') ||
    q.includes('open posisi') ||
    q.includes('buy sekarang') ||
    q.includes('sell sekarang') ||
    q.includes('rekomendasi entry') ||
    q.includes('entry sekarang') ||
    q.includes('bakal naik') ||
    q.includes('bakal turun') ||
    q.includes('prediksi harga') ||
    q.includes('broker') ||
    /\b(buy|sell)\b.*\b(lot|sekarang|xauusd|eurusd|gbpusd|usdjpy|btcusd)\b/.test(q)
  ) {
    return `### Batasan Keamanan AETHER AI (Deterministik)

Permintaan sinyal transaksi langsung, prediksi arah harga pasar, atau eksekusi order broker **tidak didukung** oleh AETHER AI V3.

**Prinsip Keamanan & Privasi:**
- Tidak ada koneksi broker, akun live, maupun perintah eksekusi order.
- Tidak memberikan sinyal beli/jual atau nasihat keuangan secara langsung.
- Seluruh kalkulasi hanya menganalisis data simulasi fiktif (${metrics.totalTrades} transaksi tercatat) secara read-only di perangkat Anda.

**Topik yang Dapat Saya Analisis:**
Anda dapat menanyakan evaluasi performa sesi (London/New York/Asia), perbandingan pair aset, maximum drawdown, profit factor, expectancy, ROI ekuitas, atau evaluasi streak dan disiplin manajemen risiko.`;
  }

  // 2. Identity & Help query
  if (
    q.includes('siapa kamu') ||
    q.includes('apa itu aether') ||
    q.includes('fitur aether') ||
    q.includes('bisa kamu analisis') ||
    q.includes('cara pakai') ||
    q.includes('bantuan') ||
    q.includes('help')
  ) {
    return `### Tentang AETHER AI V3 (Deterministik)

Saya adalah **AETHER AI V3**, asisten inteligensi kuantitatif lokal untuk analisis performa trading journal yang berjalan sepenuhnya di peramban Anda tanpa backend cloud atau API key.

**Kemampuan Saat Ini (${metrics.totalTrades} Transaksi Simulasi):**
- **Analisis Sesi:** Perbandingan performa sesi London, New York, dan Asia.
- **Analisis Pair/Aset:** Peringkat instrumen terbaik dan terburuk berdasarkan Win Rate dan Net Profit.
- **Manajemen Risiko:** Evaluasi Maximum Drawdown, Average Loss, dan Payoff Ratio.
- **Edge Matematis:** Kalkulasi Profit Factor, Expectancy ($ dan R), serta Gross Profit vs Gross Loss.
- **Ekuitas & Disiplin:** Pertumbuhan modal/ROI, streak menang/kalah beruntun, dan kontrol risiko harian.`;
  }

  // 3. Pair / Instrument Analysis query
  if (
    q.includes('pair') ||
    q.includes('aset') ||
    q.includes('instrumen') ||
    q.includes('eurusd') ||
    q.includes('gbpusd') ||
    q.includes('usdjpy') ||
    q.includes('xauusd') ||
    q.includes('btcusd') ||
    q.includes('emas') ||
    q.includes('gold') ||
    q.includes('bitcoin')
  ) {
    const pairs = metrics.pairStats || [];
    if (pairs.length === 0) {
      return `### Analisis Aset & Pair Trading (Deterministik)

Belum ada data pair/instrumen pada dataset saat ini (${metrics.totalTrades} transaksi).`;
    }

    const byProfit = [...pairs].sort((a, b) => b.netProfit - a.netProfit);
    const best = byProfit[0];
    const worst = byProfit[byProfit.length - 1];
    const mostTraded = [...pairs].sort((a, b) => b.tradeCount - a.tradeCount)[0];

    const pairLines = pairs
      .map(
        (p, idx) =>
          `${idx + 1}. **${p.pair}:** ${p.tradeCount} trade (${p.winningTrades} Menang) | Win Rate: ${p.winRate}% | Net Profit: $${p.netProfit.toFixed(2)}`
      )
      .join('\n');

    return `### Analisis Aset & Pair Trading (Deterministik)

Distribusi performa dari ${metrics.totalTrades} transaksi simulasi di ${pairs.length} instrumen:

${pairLines}

**Sorotan Kuantitatif:**
- **Pair Paling Menguntungkan:** ${best.pair} (Net Profit $${best.netProfit.toFixed(2)}, Win Rate ${best.winRate}%).
- **Pair Paling Lemah:** ${worst.pair} (Net Profit $${worst.netProfit.toFixed(2)}, Win Rate ${worst.winRate}%).
- **Pair Paling Sering Ditradingkan:** ${mostTraded.pair} (${mostTraded.tradeCount} transaksi).`;
  }

  // 4. Session query
  if (
    q.includes('sesi') ||
    q.includes('session') ||
    q.includes('london') ||
    q.includes('asia') ||
    q.includes('new york') ||
    q.includes('jam trading')
  ) {
    const london = metrics.sessionStats.find((s) => s.session === 'LONDON');
    const ny = metrics.sessionStats.find((s) => s.session === 'NEW_YORK');
    const asia = metrics.sessionStats.find((s) => s.session === 'ASIA');

    const rankedSessions = [...metrics.sessionStats].sort((a, b) => b.netProfit - a.netProfit);
    const bestSession = rankedSessions[0];
    const worstSession = rankedSessions[rankedSessions.length - 1];

    const recommendation =
      bestSession && worstSession && bestSession.session !== worstSession.session
        ? `Sesi paling efisien pada data ini adalah **${bestSession.session}** (Net Profit $${bestSession.netProfit.toFixed(2)}, Win Rate ${bestSession.winRate}%), sedangkan performa terlemah berada di **${worstSession.session}** (Net Profit $${worstSession.netProfit.toFixed(2)}, Win Rate ${worstSession.winRate}%). Pertimbangkan memprioritaskan risiko pada sesi ${bestSession.session} dan meninjau ulang filter entri di sesi ${worstSession.session}.`
        : 'Distribusi sesi masih belum mencukupi untuk perbandingan lintas sesi.';

    return `### Analisis Sesi Trading (Deterministik)

Berdasarkan ${metrics.totalTrades} transaksi simulasi yang tercatat:

1. **Sesi London:**
   - Jumlah Trade: ${london?.tradeCount ?? 0}
   - Win Rate: ${london?.winRate ?? 0}%
   - Net Profit: $${london?.netProfit?.toFixed(2) ?? '0.00'}

2. **Sesi New York:**
   - Jumlah Trade: ${ny?.tradeCount ?? 0}
   - Win Rate: ${ny?.winRate ?? 0}%
   - Net Profit: $${ny?.netProfit?.toFixed(2) ?? '0.00'}

3. **Sesi Asia:**
   - Jumlah Trade: ${asia?.tradeCount ?? 0}
   - Win Rate: ${asia?.winRate ?? 0}%
   - Net Profit: $${asia?.netProfit?.toFixed(2) ?? '0.00'}

**Rekomendasi Kuantitatif:**
${recommendation}`;
  }

  // 5. Expectancy, Profit Factor & Gross Profit/Loss query
  if (
    q.includes('expectancy') ||
    q.includes('profit factor') ||
    q.includes('ekspektasi') ||
    q.includes('gross profit') ||
    q.includes('gross loss') ||
    q.includes('rata-rata r') ||
    q.includes('average r') ||
    /\bpf\b/.test(q)
  ) {
    const pfDisplay =
      metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor.toFixed(2);
    const edgeInterpretation =
      metrics.profitFactor >= 2 && metrics.expectancy > 0
        ? 'Profit factor di atas 2.0 dan expectancy positif mengonfirmasi edge matematis yang sangat kuat dalam jangka panjang bila disiplin eksekusi dipertahankan.'
        : metrics.profitFactor >= 1 && metrics.expectancy > 0
          ? 'Profit factor di atas 1.0 dengan expectancy positif menunjukkan sistem sudah menghasilkan ekspektasi positif, namun masih dapat ditingkatkan melalui seleksi setup dan rasio payoff.'
          : 'Profit factor belum melampaui 1.0 atau expectancy tidak positif. Diperlukan evaluasi ketat terhadap kriteria entri, rasio risk-reward, dan pengendalian kerugian.';

    return `### Analisis Profit Factor & Expectancy

Kalkulasi matematis murni:

- **Profit Factor:** ${pfDisplay} (Gross Profit $${metrics.grossProfit.toFixed(2)} dibagi Gross Loss $${metrics.grossLoss.toFixed(2)}).
- **Net Profit:** $${metrics.netProfit.toFixed(2)}.
- **Expectancy per Trade:** $${metrics.expectancy.toFixed(2)} per transaksi.
- **Expectancy R / Average R:** ${metrics.expectancyR.toFixed(2)}R per trade.
- **Win Rate:** ${metrics.winRate.toFixed(2)}% (${metrics.winningTrades} menang dari ${metrics.totalTrades} trade).

**Interpretasi:**
${edgeInterpretation}`;
  }

  // 6. Drawdown & Risk Management query
  if (
    q.includes('drawdown') ||
    q.includes('risk') ||
    q.includes('risiko') ||
    q.includes('payoff') ||
    q.includes('stop loss') ||
    q.includes('loss') ||
    q.includes('rugi')
  ) {
    const ddNote =
      metrics.maxDrawdownPercent < 5
        ? `Drawdown sebesar ${metrics.maxDrawdownPercent.toFixed(2)}% tergolong sangat terkendali (< 5%).`
        : metrics.maxDrawdownPercent < 8
          ? `Drawdown sebesar ${metrics.maxDrawdownPercent.toFixed(2)}% masih berada dalam batas aman prop-firm standar (< 8%).`
          : `PERINGATAN: Drawdown sebesar ${metrics.maxDrawdownPercent.toFixed(2)}% sudah melampaui batas aman prop-firm standar (>= 8%). Turunkan ukuran risiko per transaksi sebelum melanjutkan.`;

    return `### Evaluasi Manajemen Risiko & Drawdown

Hasil kalkulasi metrik drawdown dari equity series ($${metrics.initialCapital} modal awal):

- **Maximum Drawdown:** $${metrics.maxDrawdown.toFixed(2)} (${metrics.maxDrawdownPercent.toFixed(2)}% dari puncak ekuitas).
- **Streak Rugi Maksimum:** ${metrics.maxConsecutiveLosses} trade berturut-turut.
- **Rata-rata Kerugian per Trade Kalah:** $${metrics.averageLoss.toFixed(2)}.
- **Rata-rata Kemenangan per Trade Menang:** $${metrics.averageWin.toFixed(2)}.
- **Rasio Win/Loss (Payoff Ratio):** ${metrics.winLossRatio === Infinity ? 'Infinity' : metrics.winLossRatio.toFixed(2)}x.

**Catatan Kuantitatif:**
${ddNote} Streak ${metrics.maxConsecutiveLosses} kekalahan berturut-turut menunjukkan pentingnya aturan batas stop trading harian setelah 2 kekalahan beruntun.`;
  }

  // 7. Equity, Capital & ROI query
  if (
    q.includes('ekuitas') ||
    q.includes('equity') ||
    q.includes('modal') ||
    q.includes('saldo') ||
    q.includes('roi') ||
    q.includes('pertumbuhan') ||
    q.includes('kurva')
  ) {
    const roiPercent =
      metrics.initialCapital > 0
        ? ((metrics.finalEquity - metrics.initialCapital) / metrics.initialCapital) * 100
        : 0;

    return `### Evaluasi Pertumbuhan Ekuitas & ROI (Deterministik)

Perkembangan saldo dari ${metrics.totalTrades} transaksi simulasi:

- **Modal Awal:** $${metrics.initialCapital.toFixed(2)}
- **Ekuitas Akhir:** $${metrics.finalEquity.toFixed(2)}
- **Net Profit / Perubahan Saldo:** $${metrics.netProfit.toFixed(2)}
- **Return on Investment (ROI):** ${roiPercent.toFixed(2)}%
- **Maximum Drawdown:** $${metrics.maxDrawdown.toFixed(2)} (${metrics.maxDrawdownPercent.toFixed(2)}%)
- **Titik Kurva Ekuitas:** ${metrics.equityCurve.length} titik (termasuk saldo awal).`;
  }

  // 8. Win Rate, Streaks, Breakeven & Psychology query
  if (
    q.includes('win rate') ||
    q.includes('winrate') ||
    q.includes('streak') ||
    q.includes('beruntun') ||
    q.includes('breakeven') ||
    q.includes('psikologi') ||
    q.includes('overtrading') ||
    q.includes('revenge') ||
    q.includes('disiplin') ||
    q.includes('menang')
  ) {
    return `### Evaluasi Win Rate, Streak & Disiplin Psikologi (Deterministik)

Statistik konsistensi dari ${metrics.totalTrades} transaksi simulasi:

- **Win Rate:** ${metrics.winRate.toFixed(2)}% (${metrics.winningTrades} Menang, ${metrics.losingTrades} Kalah, ${metrics.breakevenTrades} Breakeven).
- **Streak Menang Terpanjang:** ${metrics.maxConsecutiveWins} trade berturut-turut.
- **Streak Kalah Terpanjang:** ${metrics.maxConsecutiveLosses} trade berturut-turut.
- **Average R:** ${metrics.averageR.toFixed(2)}R per transaksi.

**Panduan Disiplin Berbasis Data:**
- Terapkan jeda otomatis (cooldown) setiap kali mengalami ${Math.max(2, metrics.maxConsecutiveLosses)} kekalahan beruntun untuk mencegah revenge trading.
- Pertahankan risiko tetap per transaksi agar euforia setelah ${metrics.maxConsecutiveWins} kemenangan beruntun tidak memicu overtrading.`;
  }

  // 9. General Performance summary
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
