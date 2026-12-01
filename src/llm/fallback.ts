import type { TradeMetrics } from '../types/trade';

function trySimpleMath(q: string): string | null {
  const match = q.match(/^(?:berapa\s+|hitung\s+)?(-?\d+(?:\.\d+)?)\s*([+\-*/x×:])\s*(-?\d+(?:\.\d+)?)\s*\??$/);
  if (!match) return null;
  const a = Number(match[1]);
  const op = match[2];
  const b = Number(match[3]);
  if (!Number.isFinite(a) || !Number.isFinite(b)) return null;

  let res: number;
  if (op === '+') res = a + b;
  else if (op === '-') res = a - b;
  else if (op === '*' || op === 'x' || op === '×') res = a * b;
  else {
    if (b === 0) return 'Pembagian dengan nol tidak terdefinisi ya. Coba gunakan angka pembagi selain 0.';
    res = a / b;
  }

  const formatted = Number.isInteger(res) ? String(res) : String(Math.round(res * 10000) / 10000);
  return `Hasil dari **${match[1]} ${op} ${match[3]}** adalah **${formatted}**. Ada lagi yang ingin dihitung atau ditanyakan?`;
}

/**
 * Deterministic Rule-Based Fallback Engine (Locked to Bahasa Indonesia).
 * Activated when WebGPU is unsupported or before WebLLM weights are loaded.
 *
 * NOTE: This is explicitly documented and rendered as deterministic rule-based logic,
 * NOT pretending to be an LLM output.
 */
export function generateDeterministicInsight(
  userQuery: string,
  metrics: TradeMetrics
): string {
  const q = userQuery.trim().toLowerCase();

  // 0a. Simple arithmetic helper for everyday quick questions
  const mathReply = trySimpleMath(q);
  if (mathReply) {
    return mathReply;
  }

  // 0b. Casual greetings
  if (
    /^(h+a+l+o+|h+a+i+|h+i+|h+e+l+o+|h+e+y+|p+|t+e+s+t*|pagi|selamat pagi|siang|selamat siang|sore|selamat sore|malam|selamat malam|assalamualaikum|woi|bro|kak|min)[!?. ]*$/i.test(
      q
    ) ||
    q === ''
  ) {
    return `Halo! Ada yang bisa saya bantu hari ini?

Kamu bisa langsung ngobrol santai, tanya hal ringan, atau cek performa **${metrics.totalTrades} transaksi simulasi** yang sedang aktif (Win Rate **${metrics.winRate.toFixed(2)}%**, Net Profit **$${metrics.netProfit.toFixed(2)}**).`;
  }

  // 0c. Everyday conversational openers ("aku mau tanya", "apa kabar", "lagi apa", etc.)
  if (
    q.includes('apa kabar') ||
    q.includes('gimana kabar') ||
    q.includes('kabarnya') ||
    q.includes('lagi apa') ||
    q.includes('lagi ngapain') ||
    q.includes('sedang apa')
  ) {
    return `Kabar baik, terima kasih sudah menyapa! Saya selalu siap menemani ngobrol atau membantu memeriksa statistik trading simulasi kamu. Kamu sendiri bagaimana harinya, ada yang ingin ditanyakan atau didiskusikan?`;
  }

  if (
    q.includes('mau tanya') ||
    q.includes('boleh tanya') ||
    q.includes('tanya dong') ||
    q.includes('nanya dong') ||
    q.includes('mau nanya') ||
    q.includes('ada pertanyaan') ||
    q.includes('mau curhat') ||
    q.includes('ngobrol yuk') ||
    q.includes('temenin ngobrol')
  ) {
    return `Silakan, langsung tulis saja pertanyaan atau cerita kamu di sini!

Kalau pertanyaannya seputar **data trading simulasi** (sesi, pair, drawdown, profit factor, ekuitas), saya bisa langsung menghitung secara instan. Kalau ingin **obrolan bebas dan penalaran sehari-hari yang lebih mendalam**, klik tombol **Muat Model AI** di kanan atas agar model **Qwen 2.5 (Bahasa Indonesia)** aktif langsung di GPU perangkatmu.`;
  }

  // 0d. Everyday mood & empathy replies
  if (
    q.includes('capek') ||
    q.includes('lelah') ||
    q.includes('stres') ||
    q.includes('stress') ||
    q.includes('pusing') ||
    q.includes('ngantuk') ||
    q.includes('burnout')
  ) {
    return `Kedengarannya kamu lagi butuh istirahat sebentar. Coba tarik napas pelan, minum air putih, dan jauhkan mata dari layar 10 sampai 15 menit dulu ya.

Kalau sedang capek atau stres, sebaiknya jangan memaksakan diri mengambil keputusan penting atau membuka chart. Kalau sudah agak rileks, kita bisa lanjut ngobrol lagi kapan saja.`;
  }

  if (
    q.includes('bosan') ||
    q.includes('gabut') ||
    q.includes('bingung mau ngapain') ||
    q.includes('sepi')
  ) {
    return `Kalau lagi bosan, kita bisa ngobrol santai atau coba hal ringan! Misalnya kamu bisa eksplorasi **Dashboard Metrik** dengan klik filter sesi dan pair untuk lihat pola performanya, atau aktifkan **Muat Model AI (Qwen 2.5)** di kanan atas supaya kita bisa diskusi topik bebas apa pun dalam Bahasa Indonesia.`;
  }

  if (
    q.includes('sedih') ||
    q.includes('galau') ||
    q.includes('kecewa') ||
    q.includes('badmood')
  ) {
    return `Wajar kok sesekali merasa seperti itu, tidak perlu dipendam sendirian. Pelan-pelan saja, fokus ke satu hal kecil yang bisa bikin perasaanmu lebih tenang hari ini. Kalau mau cerita atau sekadar mengalihkan pikiran, saya siap mendengarkan di sini.`;
  }

  if (
    q.includes('lapar') ||
    q.includes('laper') ||
    q.includes('makan apa') ||
    q.includes('rekomendasi makan') ||
    q.includes('minum kopi')
  ) {
    return `Jangan sampai telat makan ya! Kalau bingung pilih menu, makanan hangat seperti nasi goreng, soto ayam, mie kuah, atau ayam bakar biasanya aman dan bikin energi cepat balik. Jangan lupa minum air putih juga supaya tetap fokus.`;
  }

  if (
    q.includes('senang') ||
    q.includes('bahagia') ||
    q.includes('semangat') ||
    q.includes('alhamdulillah')
  ) {
    return `Ikut senang mendengarnya! Semoga energi positifnya bertahan seharian. Ada rencana seru atau hal menarik apa yang ingin kamu bahas sekarang?`;
  }

  // 0e. Thanks / brief acknowledgments
  if (
    /^(makasih|terima kasih|terimakasih|thanks|thank you|thx|tq|oke+|ok+|siap|sip+|mantap+|keren+|bagus+|nice|good|iya+|ya+)[!?. ]*$/i.test(
      q
    )
  ) {
    return `Sama-sama! Kalau ada pertanyaan lain atau mau lanjut ngobrol, langsung ketik saja ya.`;
  }

  // 0f. Language / feedback meta-questions
  if (
    q.includes('bahasa indonesia') ||
    q.includes('pakai bahasa') ||
    q.includes('kok gini') ||
    q.includes('kok jawabnya') ||
    q.includes('nggak nyambung') ||
    q.includes('gak nyambung')
  ) {
    return `Saya sudah dikunci untuk selalu menjawab dalam **Bahasa Indonesia**.

Saat ini saya masih berjalan di **Mode Deterministik** (mode ringan tanpa bobot model AI, sehingga baru menangani obrolan sehari-hari dasar, hitungan cepat, dan seluruh kalkulasi statistik trading). Supaya saya bisa berpikir dan menjawab **pertanyaan bebas sehari-hari seperti AI penuh**, silakan klik tombol **Muat Model AI** di kanan atas dan pilih **Qwen 2.5 (1.5B Balanced)**.`;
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
    q.includes('kamu siapa') ||
    q.includes('apa itu aether') ||
    q.includes('fitur aether') ||
    q.includes('bisa kamu analisis') ||
    q.includes('kamu bisa apa') ||
    q.includes('cara pakai') ||
    q.includes('bantuan') ||
    q.includes('help')
  ) {
    return `### Tentang AETHER AI V3 (Deterministik)

Saya adalah **AETHER AI V3**, asisten AI lokal berbahasa Indonesia yang berjalan sepenuhnya di peramban Anda tanpa server cloud atau API key.

**Yang Bisa Saya Lakukan Saat Ini (${metrics.totalTrades} Transaksi Simulasi):**
- **Obrolan Sehari-hari:** Menyapa, berdiskusi ringan, dan menghitung operasi matematika dasar (aktifkan **Muat Model AI** untuk penalaran bebas penuh dengan Qwen 2.5).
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

  // 9. Explicit Trading Summary request
  if (
    q.includes('ringkas') ||
    q.includes('rangkum') ||
    q.includes('evaluasi') ||
    q.includes('performa') ||
    q.includes('statistik') ||
    q.includes('kinerja') ||
    q.includes('laporan') ||
    q.includes('report') ||
    q.includes('trading') ||
    q.includes('trade') ||
    q.includes('jurnal') ||
    q.includes('profit') ||
    q.includes('hasil')
  ) {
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

  // 10. Conversational fallback for open-ended everyday questions before WebLLM is loaded
  return `Pertanyaan yang menarik! Saat ini AETHER masih berada di **Mode Deterministik** (mode ringan tanpa bobot LLM, sehingga baru bisa menjawab obrolan dasar, hitungan cepat, dan analisis statistik dari ${metrics.totalTrades} transaksi simulasi).

Untuk **ngobrol bebas dan menjawab pertanyaan sehari-hari dengan penalaran AI penuh dalam Bahasa Indonesia**, klik tombol **Muat Model AI** di banner atas lalu pilih **Qwen 2.5 (1.5B Balanced)** atau **Qwen 2.5 (3B Smart)**. Atau kalau mau langsung cek statistik trading simulasi, klik salah satu topik cepat di bawah ini!`;
}
