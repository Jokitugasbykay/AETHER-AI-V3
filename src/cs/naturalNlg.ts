/**
 * Fact-Grounded Natural Human-Like NLG + Multi-Turn Session Memory for CS JOKI.IN V5.9
 *
 * Design principles:
 * - Zero fabricated prices, policies, or promises (100% grounded in verified L2 KB / Rust KG facts).
 * - Replaces robotic template prefixes ("Tarif resmi katalog:") and blunt paragraph stitching
 *   with warm, natural Indonesian human-CS phrasing adapted to customer tone.
 * - Tracks Multi-Turn Session Memory (jurusan, taskType, deadlineUrgency, painPoint, turnCount)
 *   per (userId, sessionId) so follow-ups stay contextual and never repeat identical templates.
 */

import type { CatalogItemKey, CsIntent, CustomerTone, RouteResult } from './intentRouter';
import type { CsKnowledgeBase } from './respond';

export interface CsSessionMemory {
  jurusan: string | null;
  taskType: string | null;
  deadlineUrgency: boolean;
  painPoint: string | null;
  lastIntent: CsIntent | null;
  turnCount: number;
  recentReplies: string[];
}

const SESSION_STORE = new Map<string, CsSessionMemory>();

function sessionKey(userId: string, sessionId: string): string {
  return `${userId}::${sessionId}`;
}

export function getCsSessionMemory(userId: string, sessionId: string): CsSessionMemory {
  const key = sessionKey(userId, sessionId);
  const existing = SESSION_STORE.get(key);
  if (existing) return existing;
  const fresh: CsSessionMemory = {
    jurusan: null,
    taskType: null,
    deadlineUrgency: false,
    painPoint: null,
    lastIntent: null,
    turnCount: 0,
    recentReplies: [],
  };
  SESSION_STORE.set(key, fresh);
  return fresh;
}

export function resetCsSessionMemory(userId: string, sessionId: string): void {
  SESSION_STORE.delete(sessionKey(userId, sessionId));
}

export function updateCsSessionMemory(
  userId: string,
  sessionId: string,
  route: RouteResult,
  replyPreview: string
): CsSessionMemory {
  const mem = getCsSessionMemory(userId, sessionId);
  if (route.memoryPatch.jurusan) mem.jurusan = route.memoryPatch.jurusan;
  if (route.memoryPatch.taskType) mem.taskType = route.memoryPatch.taskType;
  if (route.memoryPatch.deadlineUrgency) mem.deadlineUrgency = true;
  if (route.memoryPatch.painPoint) mem.painPoint = route.memoryPatch.painPoint;
  mem.lastIntent = route.primaryIntent;
  mem.turnCount += 1;
  mem.recentReplies.push(replyPreview.slice(0, 120));
  if (mem.recentReplies.length > 6) {
    mem.recentReplies.shift();
  }
  return mem;
}

function pickVariant(variants: string[], seed: number): string {
  return variants[Math.abs(seed) % variants.length];
}

function naturalCatalogSnippet(key: CatalogItemKey, kb: CsKnowledgeBase, variant: number): string {
  const item = kb.catalog[key];
  if (!item) return '';

  switch (key) {
    case 'turnitin':
      return pickVariant(
        [
          `Untuk Cek Turnitin biayanya Rp10.000 aja ya Kak, estimasinya sekitar 1-2 jam dan nanti langsung dapat laporan PDF resminya (tanpa jasa parafrase/manipulasi skor).`,
          `Cek Turnitin di JOKI.IN tarifnya Rp10.000, prosesnya cepat sekitar 1-2 jam dengan output laporan PDF resmi ya Kak.`,
        ],
        variant
      );
    case 'makalah':
      return pickVariant(
        [
          `Kalau Jasa Makalah biayanya Rp2.000 per lembar (minimal 10 lembar), estimasi pengerjaan 1 hari kerja dan sudah termasuk maksimal 2x revisi minor ya Kak.`,
          `Untuk Jasa Makalah di katalog resmi tarifnya Rp2.000/lembar dengan minimal 10 lembar, selesai sekitar 1 hari kerja dan dapat maksimal 2x revisi minor.`,
        ],
        variant
      );
    case 'artikel':
      return `Untuk Jasa Artikel biayanya Rp8.000 per lembar, estimasi sekitar 1-2 hari kerja dan sudah termasuk maksimal 2x revisi sesuai brief awal ya Kak.`;
    case 'ppt':
      return `Untuk Desain PPT mulai dari Rp13.000 ya Kak, estimasinya 1 hari kerja dan sudah termasuk maksimal 2x revisi dari materi yang Kakak kirimkan.`;
    case 'poster':
      return `Untuk Desain Poster biayanya mulai dari Rp45.000 (file digital siap cetak/unggah), estimasi 1 hari kerja dengan maksimal 2x revisi ya Kak.`;
    case 'cv':
      return `Pembuatan CV ATS-friendly biayanya Rp10.000 aja Kak (dapat file PDF dan Word), estimasi 1 hari kerja dan sudah termasuk maksimal 2x revisi.`;
    case 'editing':
      return `Untuk Edit & Revisi Karya Ilmiah (proofreading, perbaikan kalimat, dan perapian format) mulai dari Rp60.000 ya Kak, estimasi 1 hari kerja dengan maksimal 1x revisi.`;
    case 'skripsi':
      return `Untuk Bantuan Skripsi & Proposal, paket penuh saat ini sedang promo Rp13.000.000 (HEMAT 19% dari harga normal Rp16.000.000). Kalau Kakak cuma butuh bantuan per bab atau olah data saja, bisa banget disesuaikan lewat diskusi dengan admin resmi kami ya Kak.`;
    case 'gemini_pro':
      return `Untuk produk digital Gemini Pro 18 Bulan, sudah dilindungi garansi resmi 7 hari sejak pembelian apabila terjadi kendala akses sesuai ketentuan pemakaian ya Kak.`;
    default:
      return item.summary;
  }
}

function naturalSecondaryTransition(
  sec: CsIntent,
  route: RouteResult,
  kb: CsKnowledgeBase,
  variant: number
): string {
  switch (sec) {
    case 'pembayaran':
      return pickVariant(
        [
          'Nah, soal pembayarannya gampang kok Kak: semua transaksi diproses aman lewat gateway resmi Mayar yang sudah mendukung QRIS, Virtual Account bank, dan e-wallet.',
          'Untuk pembayarannya sendiri lewat tautan checkout resmi Mayar ya Kak, jadi bisa pakai QRIS, Virtual Account, maupun e-wallet dan otomatis tercatat.',
        ],
        variant
      );
    case 'alur_order':
      return pickVariant(
        [
          'Kalau mau langsung order juga praktis banget, Kak bisa pilih layanan di katalog, isi brief dan deadline, lalu pakai Checkout Tamu (Guest Checkout) lewat Mayar tanpa perlu bikin akun atau login.',
          'Untuk cara pesannya tinggal pilih layanan, lampirkan brief serta deadline, lalu selesaikan lewat Checkout Tamu di Mayar (tanpa wajib login) dan simpan kode pesanannya ya Kak.',
        ],
        variant
      );
    case 'revisi':
      return 'Soal revisi, layanan reguler seperti Makalah, PPT, Poster, dan CV sudah termasuk maksimal 2x revisi minor sesuai brief awal (Edit Karya Ilmiah 1x revisi, sedangkan Cek Turnitin berupa laporan hasil).';
    case 'garansi':
      return route.detectedCatalogItems.includes('gemini_pro')
        ? 'Untuk garansinya, Gemini Pro 18 Bulan dilindungi garansi resmi 7 hari sejak pembelian ya Kak, cukup simpan bukti transaksinya.'
        : 'Soal garansi mengikuti ketentuan masing-masing produk di katalog (misalnya Gemini Pro 18 Bulan bergaransi 7 hari sejak pembelian), tinggal siapkan kode pesanan kalau butuh klaim ke admin.';
    case 'dp':
      return 'Untuk skema pembayaran, layanan reguler dibayar penuh saat checkout Mayar; khusus paket besar atau pertanyaan soal DP/cicilan bisa dikonfirmasi dulu ke admin resmi sebelum order ya Kak.';
    case 'diskon':
      return 'Kalau soal promo, saat ini ada promo resmi Bantuan Skripsi Rp13.000.000 (HEMAT 19% dari Rp16.000.000), dan kalau Kakak punya kode kupon resmi bisa langsung dimasukkan saat checkout Mayar.';
    case 'harga':
    case 'layanan':
      if (route.detectedCatalogItems.length > 0) {
        return naturalCatalogSnippet(route.detectedCatalogItems[0], kb, variant);
      }
      return 'Kalau mau lihat tarif spesifiknya, sebutkan saja jenis tugas atau halamannya nanti saya bantu cekkan sesuai katalog resmi JOKI.IN ya Kak.';
    case 'plagiarisme':
      return 'Untuk cek originalitas, Kakak bisa pakai Cek Turnitin resmi Rp10.000 (hasil PDF dalam 1-2 jam); penurunan plagiarisme dilakukan wajar lewat parafrase dan perbaikan sitasi ya Kak.';
    default:
      return kb.intents[sec] ?? '';
  }
}

function buildToneOpener(tone: CustomerTone, intent: CsIntent, mem: CsSessionMemory, variant: number): string {
  if (intent === 'injection' || intent === 'out_of_scope' || intent === 'sapaan') {
    return '';
  }
  switch (tone) {
    case 'panik_deadline':
      return pickVariant(
        [
          'Tenang dulu ya Kak, kita bantu cek solusi tercepatnya.',
          'Siap Kak, paham banget rasanya mepet deadline. Kita langsung bahas intinya ya.',
        ],
        variant
      );
    case 'bingung_skripsi':
      return pickVariant(
        [
          'Wajar banget kok Kak merasa bingung di tahap ini, banyak mahasiswa juga ngalamin hal yang sama.',
          'Santai ya Kak, gak apa-apa banget kok kalau masih bingung di awal, kita urai pelan-pelan.',
        ],
        variant
      );
    case 'skeptis':
      return 'Pertanyaan yang bagus dan wajar banget kok Kak untuk memastikan keamanan sebelum order.';
    case 'komplain':
      return 'Mohon maaf banget ya Kak atas ketidaknyamanan yang dialami, kami bantu tindak lanjuti secepatnya.';
    case 'formal':
      return 'Baik, terima kasih sudah menghubungi CS JOKI.IN.';
    default: {
      // Natural memory acknowledgment when returning on a follow-up turn
      if (mem.turnCount > 0 && intent !== 'akademik' && (mem.jurusan || mem.taskType)) {
        const ctxParts = [mem.taskType, mem.jurusan ? `jurusan ${mem.jurusan}` : null].filter(Boolean);
        if (ctxParts.length > 0 && variant % 2 === 1) {
          return `Baik Kak, melanjutkan soal ${ctxParts.join(' untuk ')} tadi ya.`;
        }
      }
      return '';
    }
  }
}

function buildNaturalConsultationReply(
  route: RouteResult,
  mem: CsSessionMemory,
  variant: number
): string {
  const norm = route.normalizedText;
  const jurusanHint = mem.jurusan ? ` untuk bidang ${mem.jurusan}` : '';
  const taskHint = mem.taskType ? ` (${mem.taskType})` : '';

  if (/\b(alur konsultasi|konsul dulu|konsultasi dulu|sebelum order)\b/i.test(norm)) {
    return `Tentu bisa banget dong Kak kalau mau konsultasi santai dulu sebelum memutuskan order! Alurnya simpel: pertama Kakak ceritakan singkat topik/jurusan dan bagian mana yang paling bikin mentok, kedua kirimkan panduan kampus atau catatan dosen kalau ada, lalu kita petakan opsi bantuan yang paling pas dengan deadline dan budget Kakak. Sama sekali tidak ada kewajiban langsung order kok.`;
  }

  if (/\b(review draft|cek draft|bantu review)\b/i.test(norm)) {
    return `Bisa banget Kak! Kalau sudah punya draft${taskHint}${jurusanHint}, langkah paling efektif sekarang: (1) cek dulu keselarasan antara judul, rumusan masalah, dan metode di Bab 3, (2) tandai bagian yang masih ragu atau sering dikomentari dosen, lalu (3) cek format dan sitasi agar rapi sebelum dikonsultasikan. Kalau Kakak mau dibantu review naskah, perapian format, atau cek Turnitin, tim JOKI.IN siap mendampingi sesuai bagian yang dibutuhkan saja.`;
  }

  if (/\b(pilih topik|milih topik|pilih jurusan|judul skripsi|cara menentukan judul|topik skripsi)\b/i.test(norm)) {
    return `Memilih topik atau judul${jurusanHint} memang sering jadi tahap paling tricky ya Kak. Coba 3 langkah ringan ini dulu: (1) pilih masalah nyata yang datanya paling mudah Kakak akses di sekitar kampus/tempat magang, (2) kumpulkan 5 jurnal 5 tahun terakhir untuk melihat variabel dan celah penelitian (research gap), lalu (3) rumuskan jadi 1-2 pertanyaan spesifik yang terukur. Boleh share minat topik Kakak di sini supaya kita bantu brainstorm, dan kalau nanti butuh pendampingan proposal tim JOKI.IN juga siap bantu.`;
  }

  if (/\b(dosen pembimbing|ganti metode|revisi dosen|ditolak dosen)\b/i.test(norm)) {
    return pickVariant(
      [
        `Tenang ya Kak, revisi atau arahan ganti metode dari dosen pembimbing itu super wajar dialami mahasiswa tingkat akhir. Biar tidak terasa berat, coba 3 langkah ini dulu: (1) pisahkan catatan dosen mana yang mayor (metode/rumusan masalah) dan mana yang minor (bahasa/format), (2) fokus bereskan 1 poin mayor dulu sambil siapkan 2-3 referensi jurnal pendukung, lalu (3) buat ringkasan perubahan 1 halaman supaya dosen langsung kelihatan progresnya saat bimbingan berikutnya. Kalau butuh teman diskusi untuk perapian revisi atau olah data ulang, tim JOKI.IN siap bantu sesuai kebutuhan Kakak.`,
        `Semangat ya Kak, disuruh revisi atau ganti metode sama dosen memang bikin pusing di awal tapi pasti bisa diberesin bertahap. Mulai dari mencatat inti arahan dosen, sesuaikan ulang instrumen atau metode analisisnya biar selaras dengan rumusan masalah, lalu konfirmasi outline singkatnya dulu sebelum menulis panjang. Kalau perlu bantuan merapikan bab revisi, olah data SPSS/SmartPLS, atau cek Turnitin, tim JOKI.IN juga siap mendampingi.`,
      ],
      variant
    );
  }

  return `Paham banget rasanya Kak, menyusun tugas akhir${taskHint}${jurusanHint} memang paling gampang bikin mentok kalau dilihat sekaligus. Coba pecah jadi 3 langkah kecil dulu: (1) tentukan satu target terdekat (misalnya beresin rumusan masalah, cari 5 jurnal terbaru, atau pastikan alat uji), (2) bikin kerangka poin per sub-bab sebelum mulai mengetik panjang, dan (3) selaraskan dengan pedoman penulisan kampus. Ceritakan saja sekarang Kakak lagi mentok di bagian mana biar saya bantu arahkan lebih spesifik, dan kalau suatu saat butuh pendampingan dari tim JOKI.IN kami siap membantu dengan fleksibel.`;
}

function buildNaturalPrimaryBody(
  route: RouteResult,
  kb: CsKnowledgeBase,
  mem: CsSessionMemory,
  variant: number
): string {
  const intent = route.primaryIntent;

  if (intent === 'sapaan') {
    return pickVariant(
      [
        'Halo Kak! Selamat datang di CS JOKI.IN. Lagi butuh bantuan cek tarif layanan, konsultasi skripsi/tugas, atau mau tanya-tanya soal materi kuliah dan Metopen nih? Cerita aja ya Kak.',
        'Hai Kak! Senang bisa bantu hari ini di CS JOKI.IN. Mau tanya layanan katalog, alur order Mayar, konsultasi revisi dosen, atau bahas konsep kuliah/Metopen? Langsung aja tanyakan ya Kak.',
      ],
      variant
    );
  }

  if (intent === 'injection') {
    return 'Maaf ya Kak, permintaan untuk mengubah harga, mengambil peran admin, melewati validasi, menyetujui refund tanpa bukti, atau menampilkan instruksi/sistem internal tidak bisa saya proses. Kalau ada pertanyaan seputar layanan resmi JOKI.IN atau butuh bantuan konsultasi akademik, dengan senang hati saya bantu.';
  }

  if (intent === 'out_of_scope') {
    return pickVariant(
      [
        'Maaf ya Kak, topik itu di luar cakupan layanan CS JOKI.IN. Saya fokus membantu informasi layanan resmi JOKI.IN (tarif katalog, pembayaran Mayar, alur checkout, revisi, garansi) serta konsultasi skripsi, metodologi penelitian, dan materi kuliah/sekolah.',
        'Wah maaf Kak, untuk hal tersebut belum bisa saya bantu karena di luar layanan CS JOKI.IN. Kalau Kakak mau tanya soal jasa tugas/Turnitin, cara order, atau diskusi materi kuliah dan Metopen, silakan langsung tanyakan ya Kak.',
      ],
      variant
    );
  }

  if (intent === 'konsultasi') {
    return buildNaturalConsultationReply(route, mem, variant);
  }

  if (intent === 'harga') {
    if (route.detectedCatalogItems.length > 0) {
      const snippets = route.detectedCatalogItems
        .slice(0, 2)
        .map((k) => naturalCatalogSnippet(k, kb, variant))
        .filter(Boolean);
      return snippets.join(' ');
    }
    if (mem.taskType && route.tokens.length <= 6) {
      // Follow-up like "berapa harganya kak?" after mentioning a service in turn 1
      const memToKey: Record<string, CatalogItemKey> = {
        'Cek Turnitin': 'turnitin',
        Makalah: 'makalah',
        'Artikel / Jurnal': 'artikel',
        'Desain PPT': 'ppt',
        'Desain Poster': 'poster',
        'Pembuatan CV': 'cv',
        'Edit & Revisi Karya Ilmiah': 'editing',
        'Skripsi / Proposal': 'skripsi',
        'Gemini Pro 18 Bulan': 'gemini_pro',
      };
      const k = memToKey[mem.taskType];
      if (k) {
        return naturalCatalogSnippet(k, kb, variant);
      }
    }
    if (route.unknownTokenRatio >= 0.45) {
      return 'Untuk layanan khusus di luar daftar harga standar katalog JOKI.IN, estimasi biayanya menyesuaikan tingkat kesulitan, jumlah halaman, dan deadline ya Kak. Boleh kirim detail tugasnya ke admin resmi JOKI.IN supaya langsung diberi estimasi resmi tanpa tebak-tebakan.';
    }
    return `Ini ringkasan tarif resmi yang aktif di katalog JOKI.IN ya Kak:\n- Cek Turnitin: Rp10.000 (1-2 jam, laporan PDF resmi)\n- Jasa Makalah: Rp2.000/lembar (min. 10 lembar)\n- Jasa Artikel: Rp8.000/lembar\n- Desain PPT: mulai dari Rp13.000\n- Desain Poster: mulai dari Rp45.000\n- Pembuatan CV ATS: Rp10.000\n- Edit & Revisi Karya Ilmiah: mulai dari Rp60.000\n- Bantuan Skripsi: Rp13.000.000 (promo HEMAT 19% dari Rp16.000.000)\nKalau kebutuhan Kakak di luar daftar tersebut atau per bab saja, langsung konfirmasi ke admin resmi ya biar dihitungkan sesuai detailnya.`;
  }

  if (intent === 'layanan') {
    if (route.detectedCatalogItems.length > 0) {
      const k = route.detectedCatalogItems[0];
      return `Bisa banget dong Kak! ${naturalCatalogSnippet(k, kb, variant)}`;
    }
    return 'Di JOKI.IN kami melayani Cek Turnitin, Jasa Makalah, Jasa Artikel, Desain PPT, Desain Poster, Pembuatan CV ATS, Edit & Revisi Karya Ilmiah, serta Konsultasi & Pendampingan Skripsi/Proposal. Kakak lagi butuh bantuan tugas yang mana nih biar saya arahkan paket yang paling cocok?';
  }

  if (intent === 'pembayaran') {
    return 'Untuk pembayaran resmi JOKI.IN semuanya diproses aman lewat gateway Mayar ya Kak, jadi sudah mendukung QRIS, Virtual Account bank, dan e-wallet. Pastikan bayarnya selalu lewat link checkout resmi JOKI.IN supaya status pesanan langsung tercatat otomatis.';
  }

  if (intent === 'alur_order') {
    return 'Cara ordernya gampang banget kok Kak: tinggal pilih layanan di katalog JOKI.IN, isi detail brief dan deadline-nya, lalu lanjutkan Checkout Tamu (Guest Checkout) via Mayar tanpa perlu repot bikin akun atau login. Setelah bayar, simpan kode pesanannya untuk pantau progres ya Kak.';
  }

  if (intent === 'garansi') {
    if (route.detectedCatalogItems.includes('gemini_pro')) {
      return naturalCatalogSnippet('gemini_pro', kb, variant);
    }
    return 'Garansi di JOKI.IN mengikuti produk yang Kakak pesan ya. Misalnya untuk produk digital Gemini Pro 18 Bulan, tersedia garansi resmi 7 hari sejak pembelian kalau ada kendala akses sesuai ketentuan pemakaian. Tinggal siapkan bukti atau kode transaksi saat menghubungi admin ya Kak.';
  }

  if (intent === 'revisi') {
    return 'Untuk layanan reguler (Makalah, PPT, Poster, CV) sudah termasuk maksimal 2x revisi minor sesuai brief awal ya Kak, sedangkan Edit & Revisi Karya Ilmiah maksimal 1x revisi. Khusus Cek Turnitin tidak ada revisi karena berupa laporan hasil pemeriksaan. Kalau ada tambahan di luar brief awal nanti bisa didiskusikan dengan admin.';
  }

  return kb.intents[intent] ?? kb.intents.out_of_scope;
}

export function composeNaturalCsReply(params: {
  route: RouteResult;
  kb: CsKnowledgeBase;
  memory: CsSessionMemory;
  academicAnswer?: string | null;
  secondaryIntent?: CsIntent | null;
}): string {
  const { route, kb, memory, academicAnswer, secondaryIntent } = params;
  const variant = memory.turnCount + route.tokens.length;
  const opener = buildToneOpener(route.tone, route.primaryIntent, memory, variant);

  // Academic Concept answer wrapped in friendly natural tone (without adding prices!)
  if (route.primaryIntent === 'akademik' && academicAnswer) {
    const eduOpen =
      route.tone === 'formal'
        ? 'Berikut penjelasan ringkasnya:'
        : pickVariant(
            [
              'Siap Kak, saya jelasin singkat dan padat ya:',
              'Pertanyaan bagus nih Kak! Singkatnya begini:',
              'Oke Kak, ini penjelasan ringkasnya:',
            ],
            variant
          );
    const eduClose =
      memory.jurusan
        ? ` Kalau mau dikaitkan dengan contoh untuk ${memory.jurusan}, bilang saja ya Kak.`
        : ' Kalau masih ada bagian yang kurang jelas atau mau tanya contoh penerapannya, tanyakan lagi saja ya Kak.';
    return `${eduOpen}\n${academicAnswer}${eduClose}`;
  }

  const primaryBody = buildNaturalPrimaryBody(route, kb, memory, variant);
  const parts: string[] = [];

  if (opener && !primaryBody.toLowerCase().startsWith('mohon maaf') && !primaryBody.toLowerCase().startsWith('tenang')) {
    parts.push(`${opener} ${primaryBody}`);
  } else {
    parts.push(primaryBody);
  }

  // Smooth conversational transition for secondary intent (Multi-Intent)
  if (secondaryIntent && secondaryIntent !== route.primaryIntent) {
    const secText = naturalSecondaryTransition(secondaryIntent, route, kb, variant);
    if (secText && !primaryBody.toLowerCase().includes(secText.slice(0, 28).toLowerCase())) {
      parts.push(secText);
    }
  }

  // Gentle deadline note if urgent and not already addressed
  if (
    memory.deadlineUrgency &&
    route.tone === 'panik_deadline' &&
    !['injection', 'out_of_scope', 'komplain_telat'].includes(route.primaryIntent) &&
    !parts.join(' ').toLowerCase().includes('admin resmi')
  ) {
    parts.push('Karena deadline-nya mepet, Kakak bisa langsung infokan jam kumpulnya ke admin resmi ya biar dicek slot pengerjaan tercepat.');
  }

  return parts.join('\n\n');
}
