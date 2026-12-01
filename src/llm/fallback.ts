import type { TradeMetrics } from '../types/trade';

function trySimpleMath(q: string): string | null {
  // Percentage calculation: e.g. "10% dari 500000" or "2.5% dari 10000"
  const pctMatch = q.match(/^(?:berapa\s+|hitung\s+)?(-?\d+(?:\.\d+)?)\s*%\s*(?:dari|of)\s*(-?\d+(?:\.\d+)?)\s*\??$/);
  if (pctMatch) {
    const pct = Number(pctMatch[1]);
    const base = Number(pctMatch[2]);
    if (Number.isFinite(pct) && Number.isFinite(base)) {
      const res = (pct / 100) * base;
      const formatted = Number.isInteger(res) ? String(res) : String(Math.round(res * 10000) / 10000);
      return `**${pctMatch[1]}% dari ${pctMatch[2]}** adalah **${formatted}**. Mau hitung angka lain?`;
    }
  }

  // Basic arithmetic: e.g. "15 * 4", "25000 + 17500"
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
 * Deterministic Conversational & Quantitative Engine (Locked to Bahasa Indonesia).
 * Runs instantaneously with zero model download; pairs with WebLLM (Qwen 2.5 / Qwen 3)
 * for full open-ended on-device reasoning.
 */
export function generateDeterministicInsight(
  userQuery: string,
  metrics: TradeMetrics
): string {
  const rawTrimmed = userQuery.trim();
  const q = rawTrimmed.toLowerCase();

  // 0a. Simple arithmetic & percentage helper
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

Kamu bisa langsung ngobrol santai, cerita aktivitasmu, hitung cepat, atau cek performa **${metrics.totalTrades} transaksi simulasi** yang aktif (Win Rate **${metrics.winRate.toFixed(2)}%**, Net Profit **$${metrics.netProfit.toFixed(2)}**).`;
  }

  // 0c. Laughter / casual reactions
  if (/^((?:wk){2,}k*|(?:ha){2,}a*|(?:he){2,}e*|(?:hi){2,}i*|(?:kw){2,}w*|(?:xi){2,}i*|lol+|awok+)[!?. ]*$/i.test(q)) {
    return `Haha, senang suasananya santai begini! Ada topik seru apa lagi yang mau kita obrolin sekarang?`;
  }

  // 0d. Everyday openers & small talk
  if (
    q.includes('apa kabar') ||
    q.includes('gimana kabar') ||
    q.includes('kabarnya') ||
    q.includes('lagi apa') ||
    q.includes('lagi ngapain') ||
    q.includes('sedang apa')
  ) {
    return `Kabar baik, terima kasih sudah menyapa! Saya selalu siaga di sini buat nemenin ngobrol atau bantu analisis data kamu. Kamu sendiri lagi sibuk apa hari ini?`;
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
    return `Silakan, langsung tulis saja pertanyaan atau cerita kamu di sini! Mau bahas hal sehari-hari, tanya konsep trading, hitung cepat, atau cek statistik simulasi juga boleh.`;
  }

  // 0e. Everyday activities: eating, drinking, cooking
  if (
    q.includes('makan') ||
    q.includes('lapar') ||
    q.includes('laper') ||
    q.includes('sarapan') ||
    q.includes('jajan') ||
    q.includes('ngemil') ||
    q.includes('cemilan') ||
    q.includes('masak') ||
    q.includes('kopi') ||
    q.includes('ngopi') ||
    q.includes('minum') ||
    q.includes('haus')
  ) {
    if (q.includes('rekomendasi') || q.includes('makan apa') || q.includes('bingung')) {
      return `Kalau lagi bingung mau makan apa, ini beberapa pilihan yang aman dan enak:
- **Gurih & hangat:** Soto ayam, nasi goreng, atau mie kuah.
- **Praktis & mengenyangkan:** Ayam bakar/geprek, nasi padang, atau rice bowl teriyaki.
- **Ringan:** Roti bakar, dimsum, atau buah potong plus air putih.

Kamu lagi pengen yang berkuah, pedas, atau yang praktis saja?`;
    }
    if (q.includes('kopi') || q.includes('ngopi') || q.includes('minum') || q.includes('haus')) {
      return `Enak banget tuh! Jangan lupa imbangi juga dengan air putih yang cukup ya supaya badan tetap segar dan fokus tidak turun.`;
    }
    return `Selamat makan ya! Mau makan menu apa hari ini? Jangan lupa makan pelan-pelan dan minum air putih yang cukup supaya energimu balik lagi. Kalau sudah selesai makan, kita bisa lanjut ngobrol lagi di sini.`;
  }

  // 0f. Everyday activities: sleep, rest, tired, stress
  if (
    q.includes('tidur') ||
    q.includes('bobok') ||
    q.includes('bobo') ||
    q.includes('ngantuk') ||
    q.includes('begadang') ||
    q.includes('rebahan') ||
    q.includes('istirahat')
  ) {
    return `Kalau sudah ngantuk atau butuh istirahat, jangan dipaksakan ya. Tidur yang cukup jauh lebih penting supaya besok pikiran segar dan keputusan tetap jernih. Selamat istirahat, nanti kita lanjut ngobrol lagi kapan saja!`;
  }

  if (
    q.includes('capek') ||
    q.includes('lelah') ||
    q.includes('stres') ||
    q.includes('stress') ||
    q.includes('pusing') ||
    q.includes('burnout') ||
    q.includes('overthinking')
  ) {
    return `Kedengarannya hari ini lumayan menguras tenaga ya. Coba tarik napas pelan, minum air putih, dan istirahat sebentar dari layar 10 sampai 15 menit dulu.

Tidak semua hal harus selesai detik ini juga. Kalau mau cerita apa yang bikin pusing atau sekadar ngobrol santai biar lega, tulis saja di sini.`;
  }

  // 0g. Mood & empathy
  if (
    q.includes('bosan') ||
    q.includes('gabut') ||
    q.includes('mager') ||
    q.includes('malas') ||
    q.includes('sepi')
  ) {
    return `Kalau lagi bosan atau mager, coba pilih satu hal ringan dulu: dengar lagu favorit, jalan sebentar 5 menit, atau ngobrol santai di sini. Mau bahas topik santai, tanya konsep baru, atau utak-atik filter di Dashboard Metrik?`;
  }

  if (
    q.includes('sedih') ||
    q.includes('galau') ||
    q.includes('kecewa') ||
    q.includes('badmood') ||
    q.includes('marah') ||
    q.includes('kesel') ||
    q.includes('kesal')
  ) {
    return `Wajar kok merasa seperti itu, tidak perlu dipendam sendirian. Tarik napas dulu, beri ruang buat dirimu sendiri, dan jangan ambil keputusan besar saat emosi masih tinggi. Kalau mau cerita pelan-pelan, saya siap dengerin di sini.`;
  }

  if (
    q.includes('senang') ||
    q.includes('bahagia') ||
    q.includes('semangat') ||
    q.includes('alhamdulillah') ||
    q.includes('excited')
  ) {
    return `Ikut senang mendengarnya! Semoga suasana positifnya bertahan seharian penuh. Ada hal seru apa yang lagi terjadi hari ini?`;
  }

  // 0h. Study, work, coding, productivity
  if (
    q.includes('kuliah') ||
    q.includes('tugas') ||
    q.includes('skripsi') ||
    q.includes('belajar') ||
    q.includes('ujian') ||
    q.includes('kerja') ||
    q.includes('kantor') ||
    q.includes('coding') ||
    q.includes('ngoding') ||
    q.includes('produktif') ||
    q.includes('fokus')
  ) {
    return `Semangat ya! Tips cepat biar tidak kewalahan saat mengerjakan tugas atau kerjaan:
- Pecah jadi 1 langkah paling kecil yang bisa selesai dalam 15 menit.
- Pakai ritme **25 menit fokus + 5 menit jeda** (Pomodoro) tanpa buka media sosial.
- Kerjakan yang paling penting dulu, baru rapikan detail kecil belakangan.

Lagi ngerjain bagian apa sekarang?`;
  }

  // 0i. Hangout, weather, entertainment, health
  if (
    q.includes('hujan') ||
    q.includes('panas') ||
    q.includes('cuaca') ||
    q.includes('jalan') ||
    q.includes('nongkrong') ||
    q.includes('liburan') ||
    q.includes('pulang') ||
    q.includes('pergi')
  ) {
    return `Hati-hati di jalan dan jaga kesehatan ya! Pastikan bawa barang penting dan tetap nyaman dengan kondisi cuacanya. Mau ke mana atau lagi ada agenda seru apa hari ini?`;
  }

  if (
    q.includes('nonton') ||
    q.includes('film') ||
    q.includes('drakor') ||
    q.includes('anime') ||
    q.includes('musik') ||
    q.includes('lagu') ||
    q.includes('game')
  ) {
    return `Seru banget buat recharge pikiran! Menyeimbangkan waktu istirahat dengan hiburan yang kamu suka bikin fokus tetap terjaga. Lagi suka genre apa nih?`;
  }

  if (q.includes('olahraga') || q.includes('gym') || q.includes('lari') || q.includes('sakit') || q.includes('flu') || q.includes('demam')) {
    if (q.includes('sakit') || q.includes('flu') || q.includes('demam')) {
      return `Semoga cepat sembuh ya! Perbanyak minum air hangat, makan makanan bergizi, dan istirahat cukup. Jangan memaksakan aktivitas berat dulu, dan kalau keluhannya berlanjut sebaiknya periksa ke dokter.`;
    }
    return `Keren banget rutin jaga kebugaran! Jangan lupa pemanasan sebelum mulai dan cukupi minum air setelah selesai olahraga ya.`;
  }

  // 0j. Thanks / brief acknowledgments
  if (
    /^(makasih|terima kasih|terimakasih|thanks|thank you|thx|tq|oke+|ok+|siap|sip+|mantap+|keren+|bagus+|nice|good|iya+|ya+|sippp)[!?. ]*$/i.test(
      q
    )
  ) {
    return `Sama-sama! Kalau ada hal lain yang mau diobrolin atau ditanyakan, langsung ketik saja ya.`;
  }

  // 0k. Language / meta feedback
  if (
    q.includes('bahasa indonesia') ||
    q.includes('pakai bahasa') ||
    q.includes('kok gini') ||
    q.includes('lebih pintar') ||
    q.includes('nggak nyambung') ||
    q.includes('gak nyambung')
  ) {
    return `Semua jawaban saya sudah dikunci ke **Bahasa Indonesia** ya!

Supaya penalaran saya jauh lebih luas dan bisa menjawab **semua pertanyaan bebas sehari-hari** (bukan hanya pola cepat Mode Deterministik), klik tombol **Aktifkan AI Penuh (Qwen 2.5)** di bagian atas jendela chat ini. Setelah model **Qwen 2.5 (1.5B atau 3B)** aktif di GPU perangkatmu, kita bisa berdiskusi bebas topik apa pun secara cerdas!`;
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

  // 2. Trading Concept Education ("apa itu drawdown / profit factor / expectancy / win rate / risk reward")
  if (
    q.includes('apa itu') ||
    q.includes('pengertian') ||
    q.includes('maksudnya') ||
    q.includes('jelasin konsep')
  ) {
    if (q.includes('drawdown')) {
      return `**Drawdown** adalah penurunan saldo akun dari titik puncak tertinggi (peak) ke titik terendah berikutnya sebelum mencetak puncak baru. Metrik ini mengukur seberapa dalam tekanan risiko yang dialami akun. Pada data simulasi aktif, Max Drawdown kamu sebesar **$${metrics.maxDrawdown.toFixed(2)} (${metrics.maxDrawdownPercent.toFixed(2)}%)**.`;
    }
    if (q.includes('profit factor') || /\bpf\b/.test(q)) {
      const pfDisplay =
        metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor.toFixed(2);
      return `**Profit Factor** adalah rasio total keuntungan kotor (Gross Profit) dibagi total kerugian kotor (Gross Loss). Nilai di atas **1.0** berarti untung bersih, dan di atas **2.0** tergolong sangat kuat. Pada data simulasi aktif, Profit Factor kamu **${pfDisplay}**.`;
    }
    if (q.includes('expectancy') || q.includes('ekspektasi')) {
      return `**Expectancy** adalah rata-rata keuntungan atau kerugian yang secara matematis diharapkan per 1 kali transaksi dalam jangka panjang. Pada data simulasi aktif, Expectancy kamu sebesar **$${metrics.expectancy.toFixed(2)} (${metrics.expectancyR.toFixed(2)}R)** per trade.`;
    }
    if (q.includes('win rate') || q.includes('winrate')) {
      return `**Win Rate** adalah persentase jumlah transaksi yang berakhir profit dibanding total seluruh transaksi. Win Rate tinggi belum tentu profit jika rata-rata rugi lebih besar dari rata-rata untung, sehingga harus selalu dilihat bersama Payoff Ratio. Pada data simulasi aktif, Win Rate kamu **${metrics.winRate.toFixed(2)}%**.`;
    }
    if (q.includes('risk reward') || q.includes('payoff') || q.includes('rr')) {
      const wlr =
        metrics.winLossRatio === Infinity ? 'Infinity' : metrics.winLossRatio.toFixed(2);
      return `**Risk-to-Reward / Payoff Ratio** membandingkan rata-rata keuntungan saat menang terhadap rata-rata kerugian saat kalah. Pada data simulasi aktif, rata-rata menang kamu **$${metrics.averageWin.toFixed(2)}** vs rata-rata kalah **$${metrics.averageLoss.toFixed(2)}** (rasio **${wlr}x**).`;
    }
  }

  // 3. Identity & Help query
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
- **Obrolan Sehari-hari & Hitung Cepat:** Ngobrol santai, bahas aktivitas harian, hitung matematika/persen (aktifkan **AI Penuh Qwen 2.5** untuk penalaran bebas penuh di GPU).
- **Edukasi Konsep Trading:** Tanya *"apa itu drawdown"*, *"apa itu profit factor"*, *"apa itu expectancy"*, dll.
- **Analisis Sesi & Pair:** Perbandingan London/New York/Asia serta peringkat instrumen terbaik dan terlemah.
- **Manajemen Risiko & Ekuitas:** Drawdown, Payoff Ratio, Profit Factor, ROI, dan disiplin streak.`;
  }

  // 4. Pair / Instrument Analysis query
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

  // 5. Session query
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

  // 6. Expectancy, Profit Factor & Gross Profit/Loss query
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

  // 7. Drawdown & Risk Management query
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

  // 8. Equity, Capital & ROI query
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

  // 9. Win Rate, Streaks, Breakeven & Psychology query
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

  // 10. Explicit Trading Summary request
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

  // 11. Smart open-ended fallback referencing the user's message naturally
  return `Saya tangkap kamu membahas soal "${rawTrimmed}". Karena sekarang masih di **Mode Deterministik** (tanpa bobot model AI), saya belum bisa melakukan penalaran bebas di luar topik obrolan dasar dan statistik trading (${metrics.totalTrades} trade).

Klik tombol **Aktifkan AI Penuh (Qwen 2.5)** di bagian atas chat untuk menyalakan otak AI lokal di GPU kamu agar kita bisa ngobrol dan berdiskusi bebas tentang topik apa saja dalam Bahasa Indonesia!`;
}
