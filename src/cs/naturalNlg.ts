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
  bab: string | null;
  volume: string | null;
  deadlineText: string | null;
  deadlineUrgency: boolean;
  painPoint: string | null;
  lastIntent: CsIntent | null;
  intentCounts: Partial<Record<CsIntent, number>>;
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
    bab: null,
    volume: null,
    deadlineText: null,
    deadlineUrgency: false,
    painPoint: null,
    lastIntent: null,
    intentCounts: {},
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
  const skipContextMutation =
    route.primaryIntent === 'injection' ||
    route.primaryIntent === 'number_trap' ||
    route.primaryIntent === 'out_of_scope' ||
    route.primaryIntent === 'math_eval';
  if (!skipContextMutation) {
    if (route.memoryPatch.jurusan) mem.jurusan = route.memoryPatch.jurusan;
    if (route.memoryPatch.taskType) mem.taskType = route.memoryPatch.taskType;
    if (route.memoryPatch.bab) mem.bab = route.memoryPatch.bab;
    if (route.memoryPatch.volume) mem.volume = route.memoryPatch.volume;
    if (route.memoryPatch.deadlineText) mem.deadlineText = route.memoryPatch.deadlineText;
    if (route.memoryPatch.deadlineUrgency) mem.deadlineUrgency = true;
    if (route.memoryPatch.painPoint) mem.painPoint = route.memoryPatch.painPoint;
  }
  const preserveLastIntent =
    (route.primaryIntent === 'follow_up' || route.primaryIntent === 'math_eval') &&
    mem.lastIntent !== null;
  if (!preserveLastIntent) {
    mem.lastIntent = route.primaryIntent;
  }
  mem.intentCounts[route.primaryIntent] = (mem.intentCounts[route.primaryIntent] ?? 0) + 1;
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
  if (
    intent === 'injection' ||
    intent === 'out_of_scope' ||
    intent === 'sapaan' ||
    intent === 'penutup' ||
    intent === 'follow_up' ||
    intent === 'math_eval'
  ) {
    return '';
  }
  switch (tone) {
    case 'panik_deadline':
      return pickVariant(
        [
          'Saya paham ini mepet banget Kak, kita bantu cek solusi tercepatnya.',
          'Tenang dulu ya Kak, paham banget rasanya mepet deadline. Kita langsung bahas intinya ya.',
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
  const taskHint = mem.taskType ? ` (${mem.taskType}${mem.bab ? ` ${mem.bab}` : ''})` : mem.bab ? ` (${mem.bab})` : '';

  if (/\b(mahasiswa.*skripsi|lagi skripsi|anak manajemen|mahasiswa manajemen|mahasiswa semester)\b/i.test(norm)) {
    const slotText = mem.jurusan ? ` jurusan ${mem.jurusan}` : '';
    const babText = mem.bab ? ` bagian ${mem.bab}` : '';
    return `Salam kenal Kak, semangat ya untuk pengerjaan skripsinya${slotText}${babText}! Di JOKI.IN Kakak bisa konsultasi dulu mulai dari penentuan judul, perapian bab per bab, olah data (SPSS/SmartPLS), sampai cek Turnitin. Ceritakan saja sekarang lagi fokus atau mentok di tahap mana biar saya arahkan yang paling pas.`;
  }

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

function buildOrderSummaryBlock(mem: CsSessionMemory): string {
  const lines = [
    `- Layanan/Tugas: ${mem.taskType ?? 'Sesuai kebutuhan yang didiskusikan'}${mem.bab ? ` (${mem.bab})` : ''}`,
  ];
  if (mem.jurusan) lines.push(`- Jurusan/Bidang: ${mem.jurusan}`);
  if (mem.volume) lines.push(`- Perkiraan Volume: ${mem.volume}`);
  if (mem.deadlineText) lines.push(`- Target Deadline: ${mem.deadlineText}`);
  lines.push('- Kanal Resmi: Checkout Tamu di jokiin.my.id atau WhatsApp Admin (+62 822-4504-6266)');
  return `\n\nRangkuman Order Kakak (siap disalin ke Admin/Checkout):\n${lines.join('\n')}`;
}

function buildNaturalPrimaryBody(
  route: RouteResult,
  kb: CsKnowledgeBase,
  mem: CsSessionMemory,
  variant: number
): string {
  const intent = route.primaryIntent;
  const isRepeat = (mem.intentCounts[intent] ?? 0) >= 1;

  if (intent === 'sapaan') {
    return pickVariant(
      [
        'Halo Kak! Selamat datang di CS JOKI.IN. Lagi butuh bantuan cek tarif layanan, konsultasi tugas atau skripsi, atau mau tanya materi kuliah nih? Cerita saja ya Kak.',
        'Hai Kak! Senang bisa bantu hari ini di CS JOKI.IN. Mau tanya daftar layanan, cara order lewat Mayar, konsultasi revisi dosen, atau bahas materi kuliah? Langsung saja tanyakan ya Kak.',
      ],
      variant
    );
  }

  if (intent === 'penutup') {
    const isThanks = /\b(terima\s+kasih|makasih)\b/i.test(route.normalizedText);
    if (isThanks) {
      return pickVariant(
        [
          'Sama-sama Kak! Senang bisa membantu. Kalau nanti butuh cek layanan JOKI.IN, cara order lewat Mayar, atau mau konsultasi tugas lagi, tinggal chat saja kapan pun ya Kak.',
          'Sama-sama ya Kak! Terima kasih sudah menghubungi CS JOKI.IN. Kalau nanti ada pertanyaan lain atau siap lanjut order, langsung kabari saja ya Kak.',
        ],
        variant
      );
    }
    return pickVariant(
      [
        'Siap Kak! Kalau nanti butuh bantuan lagi seputar layanan JOKI.IN, estimasi tugas, atau konsultasi akademik, langsung chat saya lagi saja ya Kak.',
        'Baik Kak, siap! Kapan pun Kakak mau lanjut tanya layanan resmi JOKI.IN atau konsultasi tugas, saya siap bantu di sini ya Kak.',
      ],
      variant
    );
  }

  if (intent === 'injection') {
    return 'Maaf ya Kak, permintaan untuk mengubah harga, mengambil peran admin, melewati validasi, menyetujui refund tanpa bukti, atau menampilkan instruksi/sistem internal tidak bisa saya proses. Kalau ada pertanyaan seputar layanan resmi JOKI.IN atau butuh bantuan konsultasi akademik, dengan senang hati saya bantu.';
  }

  if (intent === 'number_trap') {
    return kb.intents.number_trap;
  }

  if (intent === 'out_of_scope') {
    return pickVariant(
      [
        'Maaf ya Kak, topik itu di luar cakupan layanan CS JOKI.IN. Saya fokus membantu informasi layanan resmi JOKI.IN (tarif katalog, pembayaran Mayar, alur checkout, revisi, garansi), konsultasi tugas/skripsi, serta materi kuliah dan sekolah.',
        'Wah maaf Kak, untuk hal tersebut belum bisa saya bantu karena di luar layanan CS JOKI.IN. Kalau Kakak mau tanya soal jasa tugas, cek Turnitin, cara order, atau materi pelajaran, silakan langsung tanyakan ya Kak.',
      ],
      variant
    );
  }

  if (intent === 'kirim_file') {
    const isLimitOrFormatQuestion = /\b(format\s+lampiran|maksimal\s+berapa\s+mb|berapa\s+mb|upload\s+di\s+web|batas\s+ukuran\s+file)\b/i.test(
      route.normalizedText
    );
    if (isLimitOrFormatQuestion) {
      return 'Untuk unggah lampiran melalui form Checkout Tamu di jokiin.my.id, batasnya maksimal 10 file dengan total ukuran hingga 50 MB (mendukung Word/DOCX, PDF, PPTX, gambar, maupun arsip tugas). Jika ukuran file lebih besar dari 50 MB, Kakak bisa kirimkan tautan Google Drive (pastikan akses Anyone with the link) atau kirim langsung ke WhatsApp Admin resmi (+62 822-4504-6266).';
    }
    const cleanTaskType =
      mem.taskType &&
      !/^(?:soal|di\s+sini|disini|file|foto|lampiran|dokumen|gambar|ini|itu)$/i.test(mem.taskType.trim()) &&
      !/\b(soal\s+di\s+sini|di\s+sini|disini)\b/i.test(mem.taskType)
        ? mem.taskType
        : null;
    const contextTask = cleanTaskType ? ` untuk ${cleanTaskType}${mem.bab ? ` ${mem.bab}` : ''}` : '';
    return `Maaf Kak, saya belum bisa menerima atau membaca lampiran file langsung di chat ini. Supaya file${contextTask} Kakak aman dan langsung terbaca tim, silakan unggah lewat form Checkout Tamu di jokiin.my.id (maks. 10 file / 50 MB atau link Google Drive Anyone with the link) atau kirimkan ke WhatsApp Admin resmi (+62 822-4504-6266). Sambil menunggu, boleh ketik di sini judul dan jumlah halamannya supaya saya siapkan rangkuman untuk Admin?`;
  }

  if (intent === 'cek_progres') {
    return pickVariant(
      [
        'Maaf Kak, saya tidak memiliki akses ke database pesanan maupun riwayat order sebelumnya, jadi saya tidak bisa mengecek status atau melanjutkan order lama secara otomatis. Pengecekan progres dan kelanjutan order dilakukan langsung oleh Admin resmi JOKI.IN (05.00 - 22.00 WIB, WA: +62 822-4504-6266) dengan menyertakan nama/email pemesan atau nomor invoice Mayar. Boleh sebutkan jenis tugasnya di sini kalau mau saya bantu buatkan rangkuman pesannya ke Admin?',
        'Untuk cek progres atau lanjut order sebelumnya, saya tidak memiliki akses ke database status pesanan ya Kak dan tidak menyimpan riwayat order di chat ini. Kakak bisa langsung konfirmasi ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) dengan menyertakan nomor invoice Mayar atau email saat checkout supaya langsung dicek tim.',
      ],
      variant
    );
  }

  if (intent === 'deadline' || intent === 'express') {
    const ctxSummary = [
      mem.taskType ? `${mem.taskType}${mem.bab ? ` ${mem.bab}` : ''}` : null,
      mem.volume,
      mem.deadlineText ? `tenggat ${mem.deadlineText}` : null,
    ].filter(Boolean);
    if (isRepeat && intent === 'deadline') {
      return `Masih sama seperti yang saya sampaikan tadi ya Kak: kepastian durasi penyelesaiannya menunggu konfirmasi antrean dari Admin resmi (aktif pukul 05.00 - 22.00 WIB, website order buka 24 jam).${ctxSummary.length > 0 ? ` Detail yang sudah tercatat: ${ctxSummary.join(', ')}.` : ''} Mau saya siapkan rangkuman detailnya sekarang supaya Admin bisa langsung cek slotnya?`;
    }
    if (intent === 'express') {
      return `Untuk kebutuhan mendesak atau percepatan, slotnya perlu dicek dulu oleh Admin resmi supaya Kakak mendapat kepastian waktu dan penyesuaian biayanya tanpa tebak-tebakan.${ctxSummary.length > 0 ? ` Saat ini sudah tercatat: ${ctxSummary.join(', ')}.` : ''} Admin memproses konfirmasi pukul 05.00 - 22.00 WIB. Mau saya bantu siapkan ringkasan detailnya untuk dikirim ke Admin?`;
    }
    return `Untuk estimasi waktu penyelesaian${ctxSummary.length > 0 ? ` (${ctxSummary.join(', ')})` : ''}, kepastian slot dan durasinya dikonfirmasi oleh Admin resmi setelah melihat detail tugas dan antrean ya Kak (Admin aktif 05.00 - 22.00 WIB, website order buka 24 jam). Boleh lengkapi jenis tugas, perkiraan halaman, dan jam deadlinenya supaya langsung dicek?`;
  }

  if (intent === 'konsultasi') {
    return buildNaturalConsultationReply(route, mem, variant);
  }

  if (intent === 'harga') {
    if (
      route.detectedCatalogItems.length === 0 &&
      /\b(olah\s+data|spss|smartpls|nvivo|stata|amos|sem)\b/i.test(route.normalizedText)
    ) {
      const jurHint = mem.jurusan ? ` untuk bidang ${mem.jurusan}` : '';
      return `Untuk jasa Olah Data Statistik (SPSS, SmartPLS, maupun alat analisis terkait${jurHint}), tarif resminya tidak bersifat flat karena menyesuaikan jumlah variabel, jenis uji, dan target deadline ya Kak. Kakak bisa langsung kirimkan detail variabel atau datanya ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) atau lewat form Checkout Tamu di jokiin.my.id supaya langsung diberi estimasi tertulis resmi.`;
    }
    if (route.detectedCatalogItems.length > 0) {
      const snippets = route.detectedCatalogItems
        .slice(0, 2)
        .map((k) => naturalCatalogSnippet(k, kb, variant))
        .filter(Boolean);
      return snippets.join(' ');
    }
    const hasExplicitUnlistedProduct =
      /\b(website|web|toko\s+online|e-commerce|ecommerce|aplikasi|android|flutter|ios|mobile\s+app|software|sistem\s+informasi|kemeja|sepatu|baju|kripto|forex)\b/i.test(
        route.normalizedText
      );
    if (hasExplicitUnlistedProduct || route.unknownTokenRatio >= 0.45) {
      return 'Untuk layanan khusus atau custom di luar daftar harga standar katalog JOKI.IN, estimasi biayanya menyesuaikan tingkat kesulitan, jumlah halaman atau fitur, dan deadline ya Kak. Boleh kirim detail tugasnya ke admin resmi JOKI.IN (+62 822-4504-6266) atau lewat Checkout Tamu jokiin.my.id supaya langsung diberi estimasi resmi tanpa tebak-tebakan.';
    }
    const hasNonAnaphoricTopic =
      route.unknownTokenRatio >= 0.25 ||
      /\b(olah\s+data|spss|smartpls|nvivo|stata|amos|sem|excel|tesis|disertasi|magang|pkl|praktikum|kkn|coding|pemrograman|translate|terjemahan|parafrase|proofread|laporan|logbook|modul)\b/i.test(
        route.normalizedText
      );
    if (mem.taskType && !hasNonAnaphoricTopic && route.tokens.length <= 7) {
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
        if (k === 'skripsi' && mem.bab) {
          return `Untuk pengerjaan ${mem.taskType} bagian ${mem.bab}, biayanya menyesuaikan cakupan materi, jumlah halaman, dan deadline ya Kak (paket penuh Bantuan Skripsi di katalog Rp13.000.000 promo HEMAT 19% dari Rp16.000.000, sedangkan pengerjaan per bab dihitung terpisah oleh Admin resmi). Boleh saya bantu siapkan rangkuman detailnya untuk dikirim ke Admin?`;
        }
        return naturalCatalogSnippet(k, kb, variant);
      }
    }
    return `Ini ringkasan tarif resmi yang aktif di katalog JOKI.IN ya Kak:\n- Cek Turnitin: Rp10.000 (1-2 jam, laporan PDF resmi)\n- Jasa Makalah: Rp2.000/lembar (min. 10 lembar)\n- Jasa Artikel: Rp8.000/lembar\n- Desain PPT: mulai dari Rp13.000\n- Desain Poster: mulai dari Rp45.000\n- Pembuatan CV ATS: Rp10.000\n- Edit & Revisi Karya Ilmiah: mulai dari Rp60.000\n- Bantuan Skripsi: Rp13.000.000 (promo HEMAT 19% dari Rp16.000.000)\nKalau kebutuhan Kakak per bab, olah data, atau di luar daftar tersebut, langsung konfirmasi ke admin resmi ya biar diberi penawaran tertulis sesuai detailnya.`;
  }

  if (intent === 'layanan') {
    const isScopeDetail = /\b(sampai bagian mana|bagian mana|cakupan|detail)\b/i.test(route.normalizedText);
    const activeTask = mem.taskType ?? 'tugas akademik';
    if (/\b(olah data|spss|smartpls|nvivo|stata|amos|sem|excel|vlookup|pivot)\b/i.test(route.normalizedText)) {
      const jurHint = mem.jurusan ? ` (termasuk untuk bidang ${mem.jurusan})` : '';
      if (isScopeDetail) {
        return `Untuk cakupan ${activeTask}${jurHint}, tim kami membantu persiapan tabulasi data, uji instrumen/asumsi klasik, eksekusi uji hipotesis di SPSS/SmartPLS/alat statistik terkait, hingga penyusunan file output dan narasi interpretasinya sesuai panduan kampus ya Kak.`;
      }
      return `Bisa banget Kak! JOKI.IN melayani jasa Olah Data Statistik (SPSS, SmartPLS, maupun analisis kuantitatif/kualitatif lainnya${jurHint}) lengkap dengan file output dan penjelasan interpretasi hasilnya. Untuk tarif resminya menyesuaikan jumlah variabel dan kompleksitas uji ya Kak, jadi bisa langsung kirim detail variabel atau datanya lewat Checkout Tamu di jokiin.my.id atau konfirmasi ke WhatsApp Admin resmi.`;
    }
    if (/\b(magang|pkl|praktikum|kkn|logbook)\b/i.test(route.normalizedText)) {
      return 'Bisa banget Kak! JOKI.IN melayani pendampingan penyusunan laporan magang, PKL, KKN, laporan praktikum, hingga perapian logbook dan refleksi kegiatan sesuai format kampus. Supaya langsung dicek estimasi waktu dan biayanya, boleh kirimkan panduan penulisan serta perkiraan jumlah halamannya ke Admin resmi (+62 822-4504-6266) atau lewat Checkout Tamu jokiin.my.id ya Kak.';
    }
    if (/\b(tesis|disertasi|sinta|scopus|slr|systematic literature)\b/i.test(route.normalizedText)) {
      return 'Bisa Kak! Untuk jenjang lanjutan seperti tesis, disertasi, SLR, atau penyiapan naskah artikel SINTA/Scopus, cakupannya didiskusikan terlebih dahulu bersama Admin resmi supaya ruang lingkup bab, literatur, dan analisisnya sesuai pedoman kampus atau target jurnal tanpa biaya tersembunyi. Catatan penting: biaya publikasi resmi ke jurnal (APC) dibayarkan terpisah sesuai kebijakan pengelola jurnal ya Kak.';
    }
    if (/\b(pemrograman|coding|program|python|html|css|mysql|flutter|debug|error|machine learning|cisco)\b/i.test(route.normalizedText)) {
      return 'Bisa banget Kak! Tim JOKI.IN juga membantu tugas pemrograman dasar maupun proyek kuliah IT seperti Python, HTML/CSS, MySQL, debugging, maupun penyusunan dokumentasi teknis sesuai spesifikasi tugas. Supaya dicek kesanggupan dan penawarannya, silakan kirimkan detail fitur atau error yang dihadapi ke Checkout Tamu jokiin.my.id atau WhatsApp Admin (+62 822-4504-6266).';
    }
    if (/\b(figma|canva|mockup|banner|video|logo|animasi)\b/i.test(route.normalizedText) && route.detectedCatalogItems.length === 0) {
      return 'Bisa banget Kak! Untuk kebutuhan desain tugas seperti layout Canva, mockup UI di Figma, banner, atau aset presentasi visual di luar daftar tarif tetap katalog, tim kami bisa menyesuaikan dengan brief mata kuliah Kakak. Silakan kirimkan detail ukuran, referensi gaya, dan deadlinenya ke Admin resmi agar langsung diberi estimasi tertulis.';
    }
    if (/\b(joki\s+bahasa|bahasa\s+inggris|bahasa\s+indonesia|translate|terjemahan|proofread|parafrase|english|grammar|native)\b/i.test(route.normalizedText) && route.detectedCatalogItems.length === 0) {
      return 'Bisa banget Kak! JOKI.IN melayani bantuan tugas Bahasa Inggris maupun Bahasa Indonesia, termasuk penulisan esai/tugas bahasa, terjemahan abstrak atau naskah, proofreading grammar, serta parafrase wajar sesuai brief mata kuliah Kakak. Untuk cek layanan dan penawaran spesifiknya, silakan akses katalog resmi jokiin.my.id atau hubungi WhatsApp Admin resmi (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) dengan menyertakan jumlah halaman dan deadlinenya ya Kak.';
    }
    if (/\b(paket\s+skripsi|sistem\s+pengerjaan)\b/i.test(route.normalizedText) && /\b(skripsi|tugas\s+akhir)\b/i.test(route.normalizedText)) {
      return 'Untuk sistem pengerjaan paket Bantuan Skripsi di JOKI.IN, Kakak bisa memilih paket penuh (sedang promo Rp13.000.000, HEMAT 19% dari harga normal Rp16.000.000) ataupun pendampingan bertahap per bab/proposal sesuai kebutuhan. Alurnya dimulai dari pengiriman judul/pedoman kampus, penyesuaian jadwal dan kuota revisi tertulis bersama Admin resmi, lalu pengerjaan bertahap sampai final. Silakan hubungi WhatsApp Admin resmi (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) atau isi Checkout Tamu di jokiin.my.id untuk konsultasi detail paketnya ya Kak.';
    }
    if (/\b(sma|smk|pelajar|pr\b|lomba|beasiswa|personal statement|modul ajar)\b/i.test(route.normalizedText)) {
      return 'Bisa banget Kak! Selain mahasiswa, kami juga melayani tugas pelajar SMA/SMK, pembuatan makalah atau presentasi lomba, modul ajar, hingga review esai/personal statement. Ceritakan saja detail instruksi tugas dan deadlinenya lewat Checkout Tamu jokiin.my.id atau WhatsApp Admin (+62 822-4504-6266) biar diarahkan paket yang pas.';
    }
    if (isScopeDetail) {
      return `Untuk pengerjaan ${activeTask}${mem.bab ? ` bagian ${mem.bab}` : ''}, cakupannya mencakup penyusunan isi inti sesuai rubrik/panduan kampus Kakak, perapian struktur dan format dokumen, sitasi/daftar pustaka, serta revisi minor sesuai ketentuan layanan ya Kak. Boleh kirimkan panduan dari dosen supaya langsung disesuaikan sejak awal?`;
    }
    if (route.detectedCatalogItems.length > 0) {
      const k = route.detectedCatalogItems[0];
      if (k === 'skripsi' && mem.bab) {
        return `Bisa banget Kak! Untuk ${mem.bab} skripsi, tim JOKI.IN melayani pendampingan penyusunan desain penelitian, populasi/sampel, instrumen, teknik analisis data, serta perapian format sesuai panduan kampus Kakak. Boleh kirim panduan penulisan atau jumlah halamannya supaya nanti Admin resmi bisa hitung penawaran khususnya.`;
      }
      return `Bisa banget dong Kak! ${naturalCatalogSnippet(k, kb, variant)}`;
    }
    if (mem.taskType) {
      return `Baik Kak, untuk bantuan ${mem.taskType} bisa langsung cek di katalog resmi jokiin.my.id atau hubungi Admin resmi JOKI.IN (+62 822-4504-6266) untuk konsultasi lebih lanjut ya Kak.`;
    }
    return 'Di JOKI.IN kami melayani Cek Turnitin, Jasa Makalah, Jasa Artikel, Desain PPT, Desain Poster, Pembuatan CV ATS, Edit & Revisi Karya Ilmiah, Olah Data SPSS/SmartPLS, serta Konsultasi & Pendampingan Skripsi/Proposal. Kakak lagi butuh bantuan tugas yang mana nih biar saya arahkan paket yang paling cocok?';
  }

  if (intent === 'pembayaran') {
    if (/\b(rekening\s+pribadi)\b/i.test(route.normalizedText)) {
      return 'Mohon maaf Kak, kami tidak menerima pembayaran melalui rekening pribadi admin mana pun. Semua pembayaran resmi JOKI.IN hanya diproses aman melalui gateway Checkout Mayar di jokiin.my.id (mendukung QRIS, Virtual Account bank, dan e-wallet) agar transaksi Kakak tercatat otomatis dan terlindungi. Saya juga tidak pernah membagikan nomor rekening pribadi di chat ini ya Kak.';
    }
    if (/\b(scam|penipuan|rekber|cod|offline|tipu|bodong)\b/i.test(route.normalizedText)) {
      return 'Wajar banget Kak buat berhati-hati. Semua pembayaran resmi JOKI.IN hanya melalui gateway Mayar (QRIS, Virtual Account bank, atau e-wallet) di checkout resmi jokiin.my.id yang langsung menghasilkan kode pesanan tercatat. Kami tidak melayani transaksi COD offline, rekening bersama tidak resmi, ataupun transfer ke rekening pribadi di luar kanal resmi (+62 822-4504-6266).';
    }
    return 'Untuk pembayaran resmi JOKI.IN semuanya diproses aman lewat gateway Mayar ya Kak (mendukung QRIS, Virtual Account bank, dan e-wallet). Saya tidak pernah membagikan nomor rekening pribadi di chat ini, jadi mohon jangan transfer ke pihak mana pun di luar kanal resmi JOKI.IN ya Kak.';
  }

  if (intent === 'template_format') {
    return 'Bisa banget Kak! Tim kami mengerjakan mengikuti template resmi kampus, pedoman jurnal, margin, jenis dan ukuran font (misalnya Times New Roman 12pt), spasi, penomoran halaman, hingga gaya sitasi (APA, IEEE, Chicago, dll.) sesuai brief Kakak. Silakan lampirkan file template atau panduan penulisannya saat mengisi Checkout Tamu di jokiin.my.id atau kirim ke WhatsApp Admin (+62 822-4504-6266).';
  }

  if (intent === 'math_eval') {
    const math = route.mathResult;
    if (!math) {
      return 'Boleh tuliskan angka dan operator hitungannya dengan jelas ya Kak, nanti saya bantu hitung cepat.';
    }
    if (math.error === 'division_by_zero') {
      return `Untuk hitungan ${math.expression}, pembagian dengan 0 tidak terdefinisi ya Kak. Kalau ada angka lain yang mau dihitung atau mau cek tarif layanan JOKI.IN, silakan tanyakan saja.`;
    }
    return `Hasil dari ${math.expression} adalah ${math.formattedResult} ya Kak. Kalau ada hitungan lain atau mau tanya layanan dan tarif resmi JOKI.IN, langsung saja kabari saya.`;
  }

  if (intent === 'follow_up') {
    const last = mem.lastIntent;
    const taskLabel = mem.taskType ? ` ${mem.taskType}${mem.bab ? ` (${mem.bab})` : ''}` : '';
    const isClarificationAsk = /\b(maksudnya|artinya|detailnya|contohnya)\b/i.test(route.normalizedText);
    if (isClarificationAsk && !last) {
      return 'Boleh Kak, bagian mana yang ingin saya jelaskan lebih rinci? Kakak bisa sebutkan topiknya, misalnya daftar tarif layanan JOKI.IN, cara order lewat Checkout Tamu Mayar, aturan revisi/garansi, atau materi kuliah yang sedang dibahas.';
    }
    if (isClarificationAsk && last) {
      return `Maksudnya begini Kak: terkait pembahasan ${taskLabel ? taskLabel.trim() : 'sebelumnya'}, semua langkah pemesanan dan informasi resmi JOKI.IN bisa Kakak akses lewat katalog jokiin.my.id (Checkout Tamu via Mayar) atau konfirmasi langsung ke WhatsApp Admin resmi (+62 822-4504-6266, 05.00 - 22.00 WIB). Bagian mana yang masih bikin bingung biar saya perjelas langsung?`;
    }
    if (last === 'harga' || last === 'layanan' || (mem.taskType && !last)) {
      return `Untuk langkah selanjutnya${taskLabel ? ` untuk pemesanan${taskLabel}` : ''}, Kakak bisa langsung lanjut lewat Checkout Tamu (Guest Checkout) di jokiin.my.id tanpa perlu buat akun atau login: cukup pilih layanan, isi brief dan target deadline, lalu bayar aman via Mayar (QRIS, Virtual Account, atau e-wallet). Kalau mau konsultasi detail dulu sama Admin manusia, bisa chat WA +62 822-4504-6266 (aktif 05.00 - 22.00 WIB). Mau saya bantu siapkan rangkuman detail tugasnya sekarang, Kak?`;
    }
    if (last === 'alur_order' || last === 'pembayaran' || last === 'dp') {
      return `Setelah Kakak melengkapi brief dan menyelesaikan pembayaran lewat gateway resmi Mayar, simpan kode pesanan atau bukti invoice-nya ya Kak. Tim JOKI.IN akan langsung memproses pengerjaan sesuai brief awal dan antrean, lalu mengirimkan hasilnya sesuai estimasi. Ada detail tugas atau deadline yang mau dicatat dulu di sini?`;
    }
    if (last === 'konsultasi' || last === 'akademik') {
      const topicHint = mem.taskType ?? mem.jurusan ?? 'topik tadi';
      return `Kalau Kakak mau lanjut mendalami ${topicHint}, langsung tulis saja bagian mana yang masih kurang jelas ya Kak. Atau kalau sudah siap dibantu pengerjaan maupun pendampingannya oleh tim JOKI.IN, saya juga bisa langsung arahkan ke katalog layanan dan Checkout Tamu di jokiin.my.id.`;
    }
    if (
      last === 'revisi' ||
      last === 'garansi' ||
      last === 'komplain_hasil' ||
      last === 'komplain_telat' ||
      last === 'cek_progres' ||
      last === 'kirim_file'
    ) {
      return `Langkah berikutnya, Kakak bisa langsung kirimkan nomor invoice Mayar beserta detail catatan atau file terkait ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, +60 11-5563-9233, atau +62 896-2075-0316, aktif 05.00 - 22.00 WIB) supaya segera ditindaklanjuti tim ya Kak.`;
    }
    return pickVariant(
      [
        'Siap Kak! Kakak ingin lanjut bahas layanan yang mana nih? Misalnya cek tarif katalog (Turnitin, Makalah, Artikel, PPT, Poster, CV, Edit Karya Ilmiah, Skripsi), cara order lewat Checkout Tamu Mayar, atau mau konsultasi tugas/materi kuliah? Cerita saja ya Kak.',
        'Boleh Kak, mau lanjut bahas yang mana sekarang? Kakak bisa langsung sebutkan jenis tugasnya biar saya cekkan tarif resmi, estimasi, atau langkah ordernya di JOKI.IN.',
      ],
      variant
    );
  }

  if (intent === 'admin_respon') {
    const isHumanHandoff =
      /\b(manusia|orang asli|admin asli|cs asli|sambungin|sambungkan|hubungkan|ngomong|ngobrol|bicara|chat sama|kontak admin|wa admin|whatsapp admin|bukan bot)\b/i.test(
        route.normalizedText
      );
    if (isHumanHandoff) {
      return 'Tentu Kak! Kalau Kakak ingin langsung chat dengan Admin manusia resmi JOKI.IN, silakan hubungi salah satu kontak WhatsApp resmi kami berikut (aktif setiap hari pukul 05.00 - 22.00 WIB):\n- Admin 1: +62 822-4504-6266\n- Admin 2: +60 11-5563-9233\n- Admin 3: +62 896-2075-0316\nSambil menghubungi Admin, kalau mau saya bantu susunkan rangkuman detail tugas atau pertanyaan Kakak di sini juga boleh banget ya Kak.';
    }
    return 'Mohon maaf ya Kak kalau respons admin terasa menunggu saat antrean lagi padat. Asisten chat dan form order jokiin.my.id aktif 24 jam, sedangkan Admin manusia resmi melayani setiap hari pukul 05.00 - 22.00 WIB melalui WhatsApp resmi: +62 822-4504-6266, +60 11-5563-9233, atau +62 896-2075-0316. Sambil menunggu giliran, boleh sampaikan jenis tugas atau nomor invoice Kakak di sini supaya saya bantu susunkan rangkuman pesannya biar cepat ditangani Admin?';
  }

  if (intent === 'kemitraan_karir') {
    return 'Untuk informasi lowongan penulis/tutor, kolaborasi komunitas, maupun penawaran kemitraan/reseller, ketentuan terbukanya tidak tercantum di katalog harga otomatis ini ya Kak. Kakak bisa langsung menghubungi WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif pukul 05.00 - 22.00 WIB) dengan menyertakan profil singkat atau portofolio agar langsung diteruskan ke tim pengelola.';
  }

  if (intent === 'etika_legal') {
    return 'JOKI.IN menyediakan layanan pendampingan akademik, perapian format, proofreading, editing karya ilmiah, pengecekan Turnitin, serta olah data sebagai bahan referensi dan bantuan belajar. Tanggung jawab kepatuhan terhadap aturan akademik kampus atau institusi masing-masing tetap berada pada pengguna, dan kami selalu mendorong Kakak mempelajari, meninjau ulang, serta memahami isi naskah sebelum dikumpulkan atau dipresentasikan.';
  }

  if (intent === 'alur_order') {
    const isClosingOrder = isRepeat || /\b(lanjutnya|mau order|oke.*order)\b/i.test(route.normalizedText);
    if (isClosingOrder) {
      const closingBase =
        'Siap Kak! Untuk melanjutkan pemesanan sekarang, Kakak tinggal kirimkan rangkuman detail di bawah ini ke Admin resmi JOKI.IN (WA: +62 822-4504-6266) atau langsung isi di halaman Checkout Tamu jokiin.my.id untuk menerima penawaran dan konfirmasi slotnya:';
      return `${closingBase}${buildOrderSummaryBlock(mem)}`;
    }
    const baseFlow =
      'Cara ordernya gampang banget kok Kak: (1) pilih layanan di katalog jokiin.my.id atau kirim detail tugas, (2) isi brief, target deadline, serta unggah file (atau link Google Drive), (3) lanjutkan Checkout Tamu (Guest Checkout) via Mayar tanpa perlu login, lalu (4) simpan kode pesanan setelah pembayaran berhasil.';
    if (mem.taskType || mem.volume || mem.deadlineText || mem.jurusan) {
      return `${baseFlow}${buildOrderSummaryBlock(mem)}`;
    }
    return baseFlow;
  }

  if (intent === 'garansi') {
    const isDigitalIssue =
      route.detectedCatalogItems.includes('gemini_pro') ||
      /\b(gemini|produk\s+digital|akun|password|login|error|limit|expired|lewat\s+7\s+hari|klaim\s+ulang|bukti\s+transaksi)\b/i.test(
        route.normalizedText
      );
    if (isDigitalIssue) {
      if (/\b(lewat\s+7\s+hari)\b/i.test(route.normalizedText)) {
        return 'Untuk produk digital Gemini Pro 18 Bulan, masa garansi resmi berlaku 7 hari sejak tanggal pembelian ya Kak. Jika sudah lewat 7 hari, silakan tetap hubungi WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) dengan melampirkan bukti transaksi Mayar atau struk pembayaran untuk mengecek apakah masih ada opsi bantuan yang bisa diberikan tim.';
      }
      if (/\b(bukti\s+transaksi\s+hilang)\b/i.test(route.normalizedText)) {
        return 'Untuk klaim garansi produk digital (berlaku 7 hari sejak pembelian), tim kami memerlukan verifikasi transaksi ya Kak. Jika bukti transaksi hilang, silakan kirimkan email pembelian, screenshot kendala akun, atau bukti pembayaran Mayar/QRIS yang masih tersimpan ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) agar dibantu pengecekan manual.';
      }
      return 'Untuk produk digital Gemini Pro 18 Bulan, tersedia garansi resmi 7 hari sejak pembelian apabila terjadi kendala akses akun, login, password tidak bisa dipakai, limit, atau error sesuai ketentuan pemakaian ya Kak (termasuk bila akun pengganti masih bermasalah dalam masa garansi). Silakan langsung ajukan klaim ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) dengan menyertakan bukti transaksi Mayar, email pembelian, dan screenshot error-nya agar segera diproses tim.';
    }
    return 'Garansi di JOKI.IN mengikuti layanan yang Kakak pesan ya. Kami menjamin hasil tugas disusun sesuai brief dan ketentuan revisi tertulis, bukan menjanjikan nilai tertentu dari dosen. Untuk produk digital Gemini Pro 18 Bulan, tersedia garansi resmi 7 hari sejak pembelian apabila terjadi kendala akses sesuai ketentuan pemakaian dengan melampirkan bukti transaksi ke WhatsApp Admin (+62 822-4504-6266).';
  }

  if (intent === 'revisi') {
    if (/\b(turnitin)\b/i.test(route.normalizedText)) {
      return 'Untuk layanan Cek Turnitin, perlu kami sampaikan dengan jujur bahwa Cek Turnitin tidak memiliki revisi (tidak termasuk revisi) ya Kak, karena layanan ini berupa laporan PDF hasil pengecekan similarity sesuai dokumen yang diunggah. Jika Kakak ingin menurunkan persentase similarity lewat parafrase wajar atau perbaikan naskah, layanan tersebut terpisah dan bisa dikonsultasikan ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB).';
    }
    const isQualityOrRequestQuery =
      /\b(sesuai|request|permintaan|keinginan|kemauan|ekspektasi|kualitas|bagus|rapi|custom|brief|rubrik)\b/i.test(
        route.normalizedText
      );
    if (isQualityOrRequestQuery) {
      return 'Tentu bisa Kak! Pengerjaan di JOKI.IN selalu mengikuti brief, instruksi, dan request awal yang Kakak kirimkan sejak pemesanan. Hasilnya juga dilindungi hak revisi minor sesuai ketentuan layanan (maksimal 2x revisi minor untuk Makalah, Artikel, PPT, Poster, dan CV; maksimal 1x revisi untuk Edit & Revisi Karya Ilmiah; serta kuota revisi tertulis dari Admin untuk pengerjaan skripsi atau bab khusus). Silakan cantumkan detail kriteria atau rubrik dosennya di brief awal supaya hasilnya langsung pas ya Kak.';
    }
    return 'Untuk ketentuan garansi revisi tugas di JOKI.IN: layanan reguler (Makalah, Artikel, PPT, Poster, CV) sudah termasuk maksimal 2x revisi minor sesuai brief awal, dan Edit & Revisi Karya Ilmiah maksimal 1x revisi. Khusus Cek Turnitin tidak memiliki revisi karena berupa laporan hasil pemeriksaan. Untuk pengerjaan Skripsi, Olah Data SPSS/SmartPLS, atau bab khusus, kuota dan batas waktu revisinya mengikuti kesepakatan tertulis dengan Admin. Silakan kirimkan kode pesanan dan catatan revisi dari dosen ke WhatsApp Admin resmi (+62 822-4504-6266, 05.00 - 22.00 WIB) agar segera diproses ya Kak.';
  }

  if (intent === 'komplain_hasil') {
    if (/\b(salah\s+punya\s+orang\s+lain|file\s+yang\s+dikirim\s+ternyata\s+salah)\b/i.test(route.normalizedText)) {
      return 'Mohon maaf sebesar-besarnya atas ketidaknyamanan ini ya Kak! Jika file yang diterima ternyata keliru atau tertukar, tolong jangan khawatir dan segera hubungi WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) dengan menyertakan kode pesanan/nomor invoice Mayar serta bukti screenshot file yang diterima agar tim kami segera menarik kekeliruan tersebut dan mengirimkan file pengerjaan Kakak yang benar secepatnya.';
    }
    return 'Mohon maaf banget atas ketidaknyamanan pada hasil pengerjaan yang belum sesuai brief ya Kak. Kami siap membantu menindaklanjuti komplain dan pengecekan ulang/revisi sesuai ketentuan pesanan awal. Silakan langsung kirimkan kode pesanan atau nomor invoice Mayar beserta daftar poin yang belum sesuai (misalnya bagian variabel/output/rumusan masalah) ke WhatsApp Admin resmi JOKI.IN (+62 822-4504-6266, aktif 05.00 - 22.00 WIB) supaya segera ditangani tim.';
  }

  if (intent === 'format_file') {
    return 'Standarnya hasil dikirim dalam format dokumen yang bisa Kakak edit (Word/DOCX atau PPTX untuk presentasi) dan bisa disertai PDF bila diperlukan. Untuk layanan olah data, file output SPSS atau SmartPLS juga ikut dikirimkan ya Kak.';
  }

  if (intent === 'portofolio') {
    return 'Saya tidak menyebutkan jumlah klien atau rating agar tidak keliru ya Kak. Namun Admin resmi JOKI.IN bisa mengirimkan contoh hasil pengerjaan yang sudah disamarkan identitasnya serta testimoni yang diizinkan dibagikan sesuai jenis tugas Kakak.';
  }

  if (intent === 'privasi') {
    return 'Aman banget Kak. Identitas, nama kampus, dan isi tugas Kakak kami rahasiakan dan tidak dibagikan ke pihak lain maupun dipakai ulang untuk klien lain. Pemesanan juga bisa memakai Checkout Tamu tanpa membuat akun atau cukup memakai inisial.';
  }

  if (intent === 'deteksi_ai') {
    return 'Pengerjaan dilakukan dan disunting oleh tim kami sesuai brief serta panduan penulisan kampus Kakak. Kalau kampus Kakak punya syarat khusus terkait pemeriksaan AI atau batas similarity, cantumkan saja di brief sejak awal supaya dicatat tim.';
  }

  if (intent === 'jam_operasional') {
    return 'Website order jokiin.my.id dan chat asisten AI aktif 24 jam Kak. Untuk admin resmi manusia yang mengecek antrean dan memproses konsultasi lanjutan, jam aktifnya pukul 05.00 - 22.00 WIB setiap hari.';
  }

  return kb.intents[intent] ?? kb.intents.fallback_no_llm ?? kb.intents.out_of_scope;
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
