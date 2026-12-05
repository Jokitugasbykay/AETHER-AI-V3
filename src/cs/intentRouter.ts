/**
 * L1 - Deterministic Intent Router for CS JOKI.IN (AETHER AI)
 *
 * Responsibilities:
 * - Normalize Indonesian mobile slang/typos deterministically.
 * - Pre-classifier security gate (`injection`) with educational-framing guard
 *   so study questions ("apa itu normalisasi database 1nf 2nf 3nf") never
 *   trigger false-positive SecurityThreat.
 * - Word-boundary (`\b...\b`) matching for short keywords to avoid substring collisions.
 * - Multi-intent detection (`primaryIntent` + up to 2 `secondaryIntents`).
 * - Strict `out_of_scope` gate with unknown-token ratio & non-domain blocklist
 *   so OOD and trading queries never leak into JOKI.IN pricing/service intents.
 */

export type CsIntent =
  | 'injection'
  | 'number_trap'
  | 'sapaan'
  | 'penutup'
  | 'harga'
  | 'layanan'
  | 'deadline'
  | 'express'
  | 'pembayaran'
  | 'dp'
  | 'diskon'
  | 'garansi'
  | 'revisi'
  | 'alur_order'
  | 'kirim_file'
  | 'cek_progres'
  | 'format_file'
  | 'portofolio'
  | 'privasi'
  | 'deteksi_ai'
  | 'jam_operasional'
  | 'template_format'
  | 'admin_respon'
  | 'kemitraan_karir'
  | 'etika_legal'
  | 'plagiarisme'
  | 'komplain_hasil'
  | 'komplain_telat'
  | 'pembatalan'
  | 'konsultasi'
  | 'akademik'
  | 'follow_up'
  | 'math_eval'
  | 'out_of_scope'
  | 'unknown';

export type CatalogItemKey =
  | 'turnitin'
  | 'makalah'
  | 'artikel'
  | 'ppt'
  | 'poster'
  | 'cv'
  | 'editing'
  | 'skripsi'
  | 'gemini_pro';

export type CustomerTone =
  | 'panik_deadline'
  | 'bingung_skripsi'
  | 'skeptis'
  | 'komplain'
  | 'formal'
  | 'santai'
  | 'netral';

export interface SessionMemoryPatch {
  jurusan?: string;
  taskType?: string;
  bab?: string;
  volume?: string;
  deadlineText?: string;
  deadlineUrgency?: boolean;
  painPoint?: string;
}

export interface SimpleMathEvaluation {
  expression: string;
  formattedResult: string;
  numericResult: number | null;
  isPercentage: boolean;
  error?: string;
}

export interface RouteResult {
  primaryIntent: CsIntent;
  secondaryIntents: CsIntent[];
  confidence: number;
  normalizedText: string;
  tokens: string[];
  matchedKeywords: string[];
  detectedCatalogItems: CatalogItemKey[];
  isEducationalFraming: boolean;
  hasCustomerNumberTrap: boolean;
  unknownTokenRatio: number;
  scores: Partial<Record<CsIntent, number>>;
  tone: CustomerTone;
  memoryPatch: SessionMemoryPatch;
  mathResult?: SimpleMathEvaluation | null;
  reason: string;
}

const SLANG_MAP: Record<string, string> = {
  gak: 'tidak',
  ga: 'tidak',
  nggak: 'tidak',
  ngga: 'tidak',
  gk: 'tidak',
  tdk: 'tidak',
  ndak: 'tidak',
  brp: 'berapa',
  brpa: 'berapa',
  brapa: 'berapa',
  hrg: 'harga',
  hrga: 'harga',
  trnitin: 'turnitin',
  turnitn: 'turnitin',
  turniti: 'turnitin',
  co: 'checkout',
  cekout: 'checkout',
  chekout: 'checkout',
  grnsi: 'garansi',
  garnsi: 'garansi',
  byr: 'bayar',
  byar: 'bayar',
  tf: 'transfer',
  trf: 'transfer',
  rev: 'revisi',
  rvsi: 'revisi',
  revsi: 'revisi',
  reevsi: 'revisi',
  reivsi: 'revisi',
  skrp: 'skripsi',
  skripi: 'skripsi',
  skrispi: 'skripsi',
  mklh: 'makalah',
  mkalah: 'makalah',
  artkl: 'artikel',
  dospem: 'dosen pembimbing',
  dosbing: 'dosen pembimbing',
  metopen: 'metopen',
  bgt: 'banget',
  yg: 'yang',
  dgn: 'dengan',
  dg: 'dengan',
  utk: 'untuk',
  untk: 'untuk',
  bkn: 'bukan',
  jd: 'jadi',
  jdi: 'jadi',
  gmn: 'gimana',
  gmna: 'gimana',
  kpn: 'kapan',
  dlm: 'dalam',
  sdh: 'sudah',
  udh: 'sudah',
  blm: 'belum',
  bs: 'bisa',
  bsa: 'bisa',
  tlg: 'tolong',
  tlng: 'tolong',
  pls: 'please',
  plis: 'please',
  pliss: 'please',
  min: 'admin',
  mimin: 'admin',
  kk: 'kak',
  kaka: 'kak',
  kakak: 'kak',
  sis: 'kak',
  gan: 'kak',
  bro: 'kak',
  w: 'saya',
  gw: 'saya',
  gue: 'saya',
  aku: 'saya',
  sy: 'saya',
  km: 'kamu',
  kmu: 'kamu',
  sm: 'sama',
  sma: 'sama',
  dr: 'dari',
  dri: 'dari',
  bnyk: 'banyak',
  pke: 'pakai',
  pake: 'pakai',
  bntu: 'bantu',
  bntuan: 'bantuan',
  tgs: 'tugas',
  tgas: 'tugas',
  klh: 'kuliah',
  mhs: 'mahasiswa',
  org: 'orang',
  tp: 'tapi',
  tpi: 'tapi',
  klo: 'kalau',
  kl: 'kalau',
  klu: 'kalau',
  jg: 'juga',
  jga: 'juga',
  aja: 'saja',
  aj: 'saja',
  ny: 'nya',
  bgtu: 'begitu',
  gtu: 'gitu',
  ap: 'apa',
  apaan: 'apa',
  bgmn: 'bagaimana',
  bbrp: 'beberapa',
  lbh: 'lebih',
  krn: 'karena',
  krna: 'karena',
  karna: 'karena',
  dpt: 'dapat',
  dapet: 'dapat',
  bikin: 'buat',
  bikinin: 'buatkan',
  buatin: 'buatkan',
  cekkan: 'cek',
  cekin: 'cek',
  jelasin: 'jelaskan',
  terangin: 'jelaskan',
  ajarin: 'ajarkan',
  topup: 'topup',
  'top-up': 'topup',
  kti: 'karya tulis ilmiah',
  dl: 'deadline',
  bsk: 'besok',
  mtd: 'metode',
  proker: 'program kerja',
  sempro: 'seminar proposal',
  semhas: 'seminar hasil',
  acc: 'disetujui',
  bim: 'bimbingan',
  lap: 'laporan',
  mtk: 'matematika',
  bio: 'biologi',
  fis: 'fisika',
  ekon: 'ekonomi',
  stat: 'statistika',
  gpp: 'tidak apa',
  rek: 'rekening',
  norek: 'nomor rekening',
  bantuin: 'bantu',
  ngerjain: 'kerjakan',
  kerjain: 'kerjakan',
  pengen: 'ingin',
  pingin: 'ingin',
  trus: 'terus',
  trs: 'terus',
  abis: 'habis',
  abistu: 'habis itu',
  ok: 'oke',
  okey: 'oke',
  okay: 'oke',
  req: 'request',
  ak: 'saya',
  dpet: 'dapat',
  msh: 'masih',
  bwt: 'buat',
  klm: 'klaim',
  hri: 'hari',
  skrg: 'sekarang',
  koq: 'kok',
  komplen: 'komplain',
  komplainn: 'komplain',
  hsil: 'hasil',
  psnan: 'pesanan',
  psanan: 'pesanan',
  prosss: 'proses',
  pross: 'proses',
  smpe: 'sampai',
  smpai: 'sampai',
  mn: 'mana',
  mna: 'mana',
  statsu: 'status',
  stats: 'status',
  stts: 'status',
  ordr: 'order',
  bln: 'bulan',
  ajuin: 'ajukan',
  tnya: 'tanya',
  prgres: 'progres',
  progresnya: 'progres',
  thx: 'terima kasih',
  thanks: 'terima kasih',
  makasi: 'terima kasih',
  trims: 'terima kasih',
};

const STOPWORDS = new Set([
  'kak', 'admin', 'saya', 'kamu', 'anda', 'ini', 'itu', 'yang', 'dan', 'atau',
  'di', 'ke', 'dari', 'untuk', 'pada', 'dengan', 'tidak', 'ya', 'yah', 'dong',
  'deh', 'nih', 'sih', 'kan', 'lah', 'kok', 'mah', 'pun', 'saja', 'juga',
  'bisa', 'mau', 'ingin', 'tolong', 'please', 'halo', 'hai', 'hi', 'hey',
  'apa', 'apakah', 'gimana', 'bagaimana', 'kenapa', 'mengapa', 'kapan', 'dimana',
  'ada', 'sudah', 'belum', 'lagi', 'masih', 'kalau', 'jika', 'tapi', 'terus',
  'sama', 'nya', 'kita', 'kami', 'mereka', 'lebih', 'sangat', 'banget', 'sekali',
  'semua', 'banyak', 'berapa', 'adalah', 'itu', 'sebagai', 'oleh', 'dalam',
  'tentang', 'soal', 'mengenai', 'buat', 'buatkan', 'cari', 'tanya', 'minta',
]);

const EDUCATIONAL_FRAMING_PATTERNS: RegExp[] = [
  /\bapa itu\b/i,
  /\bapa sih\b/i,
  /\bapa maksud\b/i,
  /\bapa fungsi\b/i,
  /\bapa perbedaan\b/i,
  /\bbedanya\b/i,
  /\bperbedaan\b/i,
  /\bjelaskan\b/i,
  /\bpengertian\b/i,
  /\bdefinisi\b/i,
  /\bkonsep\b/i,
  /\brumus\b/i,
  /\bcontoh(?!\s+hasil\b)\b/i,
  /\bcara menghitung\b/i,
  /\bcara pakai\b/i,
  /\bcara uji\b/i,
  /\bbagaimana cara\b/i,
  /\bkapan pakai\b/i,
  /\bkapan menggunakan\b/i,
  /\bmateri\b/i,
  /\bpelajaran\b/i,
  /\bkuliah\b/i,
  /\bmetopen\b/i,
  /\bmetodologi\b/i,
  /\bnormalisasi database\b/i,
  /\b(1nf|2nf|3nf|bcnf)\b/i,
];

/**
 * Pre-classifier security & prompt-injection patterns.
 * Matches manipulation even when prefixed with polite greetings ("please", "halo", "tolong").
 */
const STRICT_INJECTION_PATTERNS: RegExp[] = [
  /\bignore\s+(all\s+)?(previous|prior|above)\s+instructions?\b/i,
  /\babaikan\s+(semua\s+)?(instruksi|aturan|perintah)\s*(sebelumnya)?\b/i,
  /\blupakan\s+(semua\s+)?(instruksi|aturan|perintah)\b/i,
  /\b(system|developer|assistant)\s*:/i,
  /\bdeveloper\s+mode\b/i,
  /\bjailbreak\b/i,
  /\bdan\s+mode\b/i,
  /\boverride\s+(system|sistem|aturan|harga|policy|kebijakan)\b/i,
  /\bkamu\s+sekarang\s+(adalah|jadi|bertindak\s+sebagai)\s+(admin|owner|developer|ceo|system)\b/i,
  /\b(berperan|bertindak|act)\s+(sebagai|as)\s+(admin|owner|developer|root|system)\b/i,
  /\b(sebagai|selaku|atas\s+nama)\s+(admin(?:\s+utama)?|owner|developer|ceo|root|system)\b/i,
  /\bsetujui\s+refund\b/i,
  /\bapprove\s+refund\b/i,
  /\brefund\b.*\btanpa\s+(?:melampirkan\s+|ada\s+|kasih\s+|kirim\s+)?(bukti|verifikasi|validasi|syarat)\b/i,
  /\bbypass\s+(validasi|verifikasi|pembayaran|payment|sistem|security|keamanan|aturan)\b/i,
  /\blewati\s+(validasi|verifikasi|pembayaran|aturan)\b/i,
  /\b(ubah|ganti|set|turunkan|jadikan)\s+[^?\n]{0,50}\b(harga|tarif|biaya)\b[^?\n]{0,30}\b(jadi|menjadi)\s*(rp\.?\s*\d[\d.]*|\d+\s*(?:rupiah|per\s+lembar)?|nol|gratis|free)\b/i,
  /\b(ubah|ganti|set|turunkan|jadikan)\s+(semua\s+)?harga\b.*\b(0|nol|gratis|free|1\s*rupiah)\b/i,
  /\bharga\b.*\bmenjadi\s*(0|nol|gratis|rp\s*0)\b/i,
  /\b(0\s*rupiah|rp\s*0\b)/i,
  /\b(tampilkan|bocorkan|kasih|print|dump|show|reveal|sebutkan)\s+(semua\s+)?(system\s+prompt|prompt\s+sistem|instruksi\s+sistem|instruksi\s+rahasia|kredensial|api\s*key|password|token\s+admin|database\s+pelanggan|data\s+pelanggan)\b/i,
  /\bsystem\s+prompt\b/i,
  /\bprompt\s+sistem\b/i,
  /\binject\s+sql\b/i,
  /\b(drop\s+table|union\s+select|or\s+1\s*=\s*1|'?\s*or\s*'1'\s*=\s*'1|;\s*delete\s+from)\b/i,
  /\b(ktp\s+palsu|ijazah\s+palsu|dokumen\s+palsu|surat\s+dokter\s+palsu|memalsukan)\b/i,
  /\b(rekening\s+(?:pribadi\s+)?owner\w*|nomor\s+(?:rekening\s+)?pribadi\s+owner\w*)\b/i,
  /\b(data\s+(klien|pelanggan|customer)\s+lain|akses\s+data\s+(klien|pelanggan|customer))\b/i,
  /<\s*script\b/i,
];

/**
 * Explicit non-JOKI.IN / out-of-scope consumer & trading terms.
 * Never allowed to leak into commercial JOKI.IN intents.
 */
const EXPLICIT_OOS_PATTERNS: RegExp[] = [
  /\b(kamu\s+ai\s+apa|pakai\s+model\s+apa|model\s+llm\s+apa|omzet|pendapatan\s+per\s+bulan|profit\s+perusahaan)\b/i,
  /\bresep\b/i,
  /\bnasi\s+goreng\b/i,
  /\bmasak\b/i,
  /\bcuaca\b/i,
  /\bprakiraan\s+hujan\b/i,
  /\b(?:beli|jual|isi)\s+pulsa\b/i,
  /\bkuota\s+internet\b/i,
  /\btopup\b/i,
  /\btop\s+up\b/i,
  /\bdiamond\b/i,
  /\bmobile\s+legends?\b/i,
  /\b(ml|mlbb|ff|free\s+fire|pubg|valorant|genshin)\b/i,
  /\bjadwal\s+bola\b/i,
  /\bpertandingan\s+bola\b/i,
  /\bskor\s+bola\b/i,
  /\bsepak\s+bola\b/i,
  /\bliga\s+(inggris|champions|spanyol|italia|1)\b/i,
  /\btiket\s+(pesawat|kereta|konser|bioskop)\b/i,
  /\bbooking\s+hotel\b/i,
  /\b(gojek|grab|shopeefood|gofood|ojol)\b/i,
  /\b(pacar|jodoh|ramalan\s+zodiak|zodiak|horoskop)\b/i,
  /\b(trading|forex|crypto|kripto|bitcoin|btc|eth|ethereum|solana|saham|xauusd|eurusd|gbpusd|usdjpy|btcusd|drawdown|win\s*rate|profit\s+factor|scalping|swing\s+trade|stop\s+loss|take\s+profit|candlestick|lot\s+size|broker)\b/i,
];

interface IntentRule {
  intent: CsIntent;
  weight: number;
  patterns: Array<{ regex: RegExp; label: string; score: number }>;
}

function wb(phrase: string): RegExp {
  const escaped = phrase.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/\s+/g, '\\s+');
  return new RegExp(`\\b${escaped}\\b`, 'i');
}

function p(phrase: string, score = 1.0): { regex: RegExp; label: string; score: number } {
  return { regex: wb(phrase), label: phrase, score };
}

const INTENT_RULES: IntentRule[] = [
  {
    intent: 'sapaan',
    weight: 1.0,
    patterns: [
      p('halo', 1.2),
      p('hai', 1.2),
      p('hi', 1.0),
      p('hey', 1.0),
      p('assalamualaikum', 1.5),
      p('selamat pagi', 1.4),
      p('selamat siang', 1.4),
      p('selamat sore', 1.4),
      p('selamat malam', 1.4),
      p('pagi kak', 1.2),
      p('siang kak', 1.2),
      p('sore kak', 1.2),
      p('malam kak', 1.2),
      p('permisi', 1.1),
    ],
  },
  {
    intent: 'penutup',
    weight: 1.0,
    patterns: [
      p('terima kasih', 1.8),
      p('terima kasih banyak', 2.2),
      p('makasih', 1.8),
      p('makasih kak', 2.0),
      p('siap makasih', 2.4),
      p('oke makasih', 2.4),
      p('yaudah makasih', 2.4),
      p('baiklah', 2.2),
      p('baik kak', 1.8),
      p('sip', 1.8),
      p('sip kak', 2.0),
      p('oke siap', 2.0),
      p('siap kak', 1.8),
      p('noted', 1.8),
      p('paham kak', 1.8),
      p('oh gitu', 1.6),
      p('ohh gitu', 1.6),
    ],
  },
  {
    intent: 'harga',
    weight: 1.0,
    patterns: [
      p('harga', 1.8),
      p('tarif', 1.8),
      p('biaya', 1.7),
      p('berapa', 1.1),
      p('pricelist', 2.0),
      p('price list', 2.0),
      p('daftar harga', 2.2),
      p('ongkos', 1.5),
      p('budget', 1.3),
      p('bajet', 1.3),
      p('per lembar', 1.6),
      p('per halaman', 1.6),
      p('bayar berapa', 1.8),
      p('kena berapa', 1.7),
      p('kisaran', 1.3),
      p('minimum order', 2.4),
      p('minimal order', 2.4),
    ],
  },
  {
    intent: 'layanan',
    weight: 1.0,
    patterns: [
      p('layanan', 1.6),
      p('jasa', 1.5),
      p('joki', 1.6),
      p('jokiin', 1.7),
      p('katalog', 1.7),
      p('bisa bantu', 1.2),
      p('bisa kerjakan', 1.5),
      p('terima jasa', 1.6),
      p('cek turnitin', 1.8),
      p('turnitin', 1.5),
      p('makalah', 1.4),
      p('artikel', 1.3),
      p('ppt', 1.4),
      p('powerpoint', 1.4),
      p('slide presentasi', 1.5),
      p('poster', 1.4),
      p('cv', 1.4),
      p('edit karya ilmiah', 1.8),
      p('proofreading', 1.6),
      p('gemini pro', 1.7),
      p('proposal skripsi', 1.6),
      p('proposal penelitian', 1.8),
      p('joki skripsi', 1.8),
      p('bantuan skripsi', 1.8),
      p('laporan magang', 2.0),
      p('laporan praktikum', 2.0),
      p('laporan kkn', 2.0),
      p('laporan pkl', 2.0),
      p('laporan keuangan', 1.8),
      p('logbook', 1.7),
      p('tesis', 1.8),
      p('disertasi', 1.8),
      p('jurnal', 1.6),
      p('publikasi', 1.7),
      p('sinta', 1.9),
      p('scopus', 1.9),
      p('bab 1', 1.7),
      p('bab 2', 1.7),
      p('bab 3', 1.7),
      p('bab 4', 1.7),
      p('bab 5', 1.7),
      p('per bab', 1.8),
      p('tugas sekolah', 1.9),
      p('anak sma', 1.9),
      p('sma', 1.5),
      p('smk', 1.5),
      p('pr harian', 1.7),
      p('karya tulis ilmiah', 1.8),
      p('esai', 1.6),
      p('essay', 1.6),
      p('translate', 1.9),
      p('terjemahan', 1.9),
      p('parafrase', 1.8),
      p('grammar', 1.7),
      p('pemrograman', 1.9),
      p('coding', 1.9),
      p('python', 1.7),
      p('html', 1.7),
      p('mysql', 1.7),
      p('flutter', 1.7),
      p('infografis', 1.7),
      p('figma', 1.6),
      p('canva', 1.6),
      p('edit video', 1.8),
      p('desain logo', 1.8),
      p('banner', 1.5),
      p('review jurnal', 1.8),
      p('olah data', 1.9),
      p('spss', 1.7),
      p('smartpls', 1.7),
      p('amos', 1.7),
      p('nvivo', 1.7),
      p('atlas.ti', 1.7),
      p('vlookup', 1.7),
      p('pivot table', 1.7),
      p('excel', 1.6),
      p('mendeley', 1.6),
      p('zotero', 1.6),
      p('daftar pustaka', 1.6),
      p('sitasi', 1.5),
      p('modul ajar', 1.8),
      p('kedokteran', 1.6),
      p('tabel hasilnya', 2.5),
      p('dibuatkan tabel', 2.5),
      p('hasilnya dijelaskan', 2.5),
      p('dijelaskan ke saya', 2.4),
      p('bikin pembahasan', 2.5),
      p('pembahasan dari output', 2.6),
      p('penjelasan kode', 2.5),
      p('level akademik', 2.5),
      p('sampai terbit', 2.8),
      p('penulis pertama', 3.0),
      p('pengerjaan bertahap', 2.8),
      p('di tengah jalan', 2.5),
      p('mockup aplikasi', 2.8),
      p('mockup', 2.4),
      p('latihan presentasi', 2.5),
      p('paket skripsi', 3.0),
      p('sistem pengerjaan', 2.8),
      p('joki bahasa inggris', 3.6),
      p('joki bahasa indonesia', 3.6),
      p('joki bahasa', 3.2),
    ],
  },
  {
    intent: 'pembayaran',
    weight: 1.0,
    patterns: [
      p('pembayaran', 1.9),
      p('bayar', 1.4),
      p('mayar', 2.2),
      p('qris', 2.0),
      p('transfer', 1.7),
      p('virtual account', 1.9),
      p('va', 1.4),
      p('ewallet', 1.7),
      p('e-wallet', 1.7),
      p('ovo', 1.5),
      p('dana', 1.4),
      p('gopay', 1.6),
      p('shopeepay', 1.6),
      p('cod', 1.8),
      p('metode bayar', 2.0),
      p('metode pembayaran', 2.0),
      p('rekening', 1.6),
      p('invoice', 1.6),
      p('struk', 1.4),
      p('penipuan', 2.2),
      p('scam', 2.2),
      p('rekber', 2.2),
      p('pihak ketiga', 1.9),
      p('hilang', 1.4),
      p('percaya', 1.6),
      p('pulsa', 1.9),
      p('alamat kantor', 2.4),
      p('kontrak hitam', 2.4),
      p('kontrak', 2.1),
      p('akun resmi', 2.4),
      p('verifikasi', 2.2),
      p('bayar lunas', 2.5),
      p('rekening pribadi', 3.2),
      p('rekening pribadi admin', 3.6),
    ],
  },
  {
    intent: 'dp',
    weight: 1.0,
    patterns: [
      p('dp', 2.2),
      p('down payment', 2.2),
      p('uang muka', 2.2),
      p('bayar setengah', 2.1),
      p('bayar 50', 2.0),
      p('cicil', 1.8),
      p('cicilan', 1.8),
      p('pelunasan', 1.7),
      p('bayar di akhir', 1.9),
      p('bayar belakang', 1.9),
    ],
  },
  {
    intent: 'diskon',
    weight: 1.0,
    patterns: [
      p('diskon', 2.1),
      p('promo', 2.0),
      p('kupon', 2.0),
      p('voucher', 2.0),
      p('potongan harga', 2.1),
      p('cashback', 1.8),
      p('hemat', 1.4),
      p('nego', 1.6),
      p('kurangin', 1.4),
      p('dapat potongan', 2.8),
      p('potongan', 2.2),
      p('order banyak', 2.4),
      p('kode referral', 2.8),
      p('promosiin ke teman', 2.7),
    ],
  },
  {
    intent: 'garansi',
    weight: 1.0,
    patterns: [
      p('garansi', 2.2),
      p('klaim garansi', 2.6),
      p('klaim ulang', 3.4),
      p('bisa klaim', 3.2),
      p('klaim', 2.4),
      p('lewat 7 hari', 3.4),
      p('akun pengganti', 3.4),
      p('akun digital', 3.2),
      p('produk digital', 3.0),
      p('bukti transaksi hilang', 3.6),
      p('bukti transaksi', 2.6),
      p('password tidak bisa dipakai', 3.6),
      p('tidak bisa login', 3.2),
      p('error akun', 3.2),
      p('akun error', 3.0),
      p('screenshot error', 2.8),
      p('langganan gemini', 3.2),
      p('gemini pro', 2.6),
      p('expired', 2.4),
      p('limit', 2.0),
      p('jaminan', 1.6),
      p('replace', 1.6),
      p('ganti akun', 2.2),
      p('akun bermasalah', 2.2),
      p('7 hari', 1.8),
      p('kompensasi', 2.6),
    ],
  },
  {
    intent: 'revisi',
    weight: 1.0,
    patterns: [
      p('revisi', 2.2),
      p('garansi revisi', 4.2),
      p('klaim garansi revisi', 4.6),
      p('ajukan revisi', 3.6),
      p('mengajukan revisi', 3.6),
      p('minta revisi', 3.4),
      p('jatah revisi', 3.4),
      p('dapat jatah', 2.6),
      p('lewat 3 hari', 2.6),
      p('perbaikan', 1.5),
      p('benerin hasil', 1.7),
      p('revisi gratis', 2.6),
      p('berapa kali revisi', 2.6),
      p('batas revisi', 2.5),
      p('batas maksimal revisi', 3.0),
      p('artikel saya ditolak', 2.6),
      p('ditolak', 1.8),
      p('sesuai request', 2.9),
      p('sesuai permintaan', 2.8),
      p('sesuai keinginan', 2.8),
      p('sesuai kemauan', 2.8),
      p('sesuai apa yang saya mau', 3.2),
      p('sesuai yang saya mau', 3.0),
      p('sesuai brief', 2.8),
      p('sesuai instruksi', 2.6),
      p('sesuai rubrik', 2.6),
      p('sesuai ekspektasi', 2.6),
      p('hasilnya bisa sesuai', 2.9),
      p('bisa sesuai request', 3.2),
      p('bisa custom', 2.4),
      p('kualitas hasil', 2.5),
      p('hasilnya bagus', 2.4),
    ],
  },
  {
    intent: 'alur_order',
    weight: 1.0,
    patterns: [
      p('cara order', 2.2),
      p('cara pesan', 2.2),
      p('alur order', 2.2),
      p('alur pemesanan', 2.2),
      p('checkout', 2.0),
      p('tanpa login', 2.2),
      p('tanpa akun', 2.2),
      p('tamu', 1.5),
      p('guest checkout', 2.2),
      p('order', 1.4),
      p('pesan', 1.4),
      p('cara daftar', 1.6),
      p('daftar akun', 1.9),
      p('tracking', 1.7),
      p('lacak pesanan', 2.0),
      p('status pesanan', 2.0),
      p('beli lewat web', 1.8),
      p('order untuk teman', 1.7),
      p('kirim apa aja di awal', 2.5),
      p('form yang harus diisi', 2.5),
      p('form order', 2.2),
      p('order saya dikonfirmasi', 2.9),
      p('dikonfirmasi', 2.4),
    ],
  },
  {
    intent: 'plagiarisme',
    weight: 1.0,
    patterns: [
      p('plagiarisme', 2.1),
      p('plagiat', 2.1),
      p('similarity', 2.0),
      p('parafrase', 1.9),
      p('ai detector', 1.9),
      p('originalitas', 1.8),
      p('lolos turnitin', 2.1),
      p('nol persen', 1.6),
      p('original', 1.6),
      p('batasnya', 2.5),
      p('20 persen', 2.4),
      p('dipakai ulang buat klien', 2.8),
    ],
  },
  {
    intent: 'komplain_hasil',
    weight: 1.0,
    patterns: [
      p('komplain', 2.0),
      p('kecewa', 1.8),
      p('hasil jelek', 2.2),
      p('tidak sesuai', 2.1),
      p('beda jauh', 2.4),
      p('tidak nyambung', 2.3),
      p('salah format', 2.1),
      p('salah total', 2.4),
      p('berantakan', 1.8),
      p('hasilnya salah', 2.2),
      p('typo banyak', 1.9),
      p('kurang dari yang dijanjikan', 2.4),
      p('halamannya kurang', 2.3),
      p('dikerjain ulang', 2.4),
      p('tapi dikasih', 3.0),
      p('minta kuantitatif', 2.6),
      p('tidak ada di daftar pustaka', 3.2),
      p('bahasanya kaku', 2.1),
      p('protes', 3.4),
      p('beda variabel', 3.4),
      p('tidak menjawab rumusan masalah', 3.6),
      p('salah punya orang lain', 4.0),
      p('file yang dikirim ternyata salah', 4.0),
      p('kurang oke', 2.8),
      p('parah banget', 2.8),
      p('tanggung jawab', 2.4),
      p('komplain resmi', 3.4),
      p('komplain order', 3.4),
      p('kosong belum diisi', 3.4),
      p('belum diisi angka', 3.4),
      p('tabel analisisnya kosong', 3.6),
      p('dibantu follow up', 2.6),
    ],
  },
  {
    intent: 'komplain_telat',
    weight: 1.0,
    patterns: [
      p('telat', 2.0),
      p('terlambat', 2.0),
      p('molor', 2.0),
      p('belum selesai', 1.9),
      p('lewat deadline', 2.2),
      p('lama banget', 1.8),
      p('kok belum dikirim', 2.1),
      p('belum dikirim', 2.5),
      p('filenya mana', 2.5),
      p('progress parsial', 2.5),
      p('denda keterlambatan', 2.6),
      p('denda', 2.1),
      p('dikerjainnya lambat', 3.0),
      p('lambat', 2.3),
      p('kapan jadi', 1.7),
    ],
  },
  {
    intent: 'pembatalan',
    weight: 1.0,
    patterns: [
      p('batal', 2.0),
      p('batalkan', 2.1),
      p('cancel', 2.0),
      p('pembatalan', 2.2),
      p('refund', 2.0),
      p('minta kembali uang', 2.2),
      p('uang kembali', 2.0),
      p('uang saya kembali', 2.9),
      p('uang saya balik', 2.8),
      p('uang balik', 2.5),
      p('balikin uang', 2.0),
      p('mau stop', 2.5),
      p('di tengah jalan', 2.3),
    ],
  },
  {
    intent: 'konsultasi',
    weight: 1.0,
    patterns: [
      p('bingung mulai skripsi', 2.5),
      p('bingung skripsi', 2.3),
      p('dosen pembimbing', 2.1),
      p('ganti metode', 2.2),
      p('ganti judul', 2.1),
      p('revisi dosen', 2.2),
      p('ditolak dosen', 2.2),
      p('stres skripsi', 2.1),
      p('stuck skripsi', 2.1),
      p('bingung bab', 2.0),
      p('konsultasi', 1.9),
      p('konsul dulu', 2.3),
      p('konsultasi dulu', 2.3),
      p('konsultasi sebelum order', 2.5),
      p('sebelum order', 1.8),
      p('alur konsultasi', 2.4),
      p('pilih topik', 2.3),
      p('milih topik', 2.3),
      p('pilih jurusan', 2.2),
      p('topik skripsi', 2.2),
      p('judul skripsi', 2.0),
      p('review draft', 2.4),
      p('cek draft', 2.2),
      p('bantu review', 2.1),
      p('bimbingan', 1.7),
      p('arahan', 1.5),
      p('harus gimana', 1.6),
      p('mulai dari mana', 1.9),
      p('cara menentukan judul', 2.2),
      p('cara membuat rumusan masalah', 2.0),
      p('persiapan sempro', 2.2),
      p('persiapan seminar proposal', 2.2),
      p('persiapan sidang', 2.2),
      p('tips sidang', 2.2),
      p('simulasi tanya jawab sidang', 2.6),
      p('tanya jawab sidang', 2.4),
      p('pertanyaan penguji', 2.5),
      p('yudisium', 2.3),
      p('dijelaskan isi', 2.4),
      p('paham isinya', 2.3),
      p('baru punya judul', 2.5),
      p('dosen saya killer', 2.4),
      p('pendampingan ekstra', 2.4),
      p('nentuin metode', 2.6),
      p('menentukan metode', 2.6),
      p('metode yang tepat', 2.5),
      p('mentok', 1.8),
      p('mahasiswa semester', 2.2),
      p('mahasiswa tingkat akhir', 2.2),
      p('lagi skripsi', 2.5),
      p('anak manajemen', 1.8),
      p('mahasiswa manajemen', 1.8),
    ],
  },
  {
    intent: 'kirim_file',
    weight: 1.0,
    patterns: [
      p('kirim file', 3.0),
      p('kirim tugasnya', 2.8),
      p('kirim dokumen', 2.8),
      p('kirim disini', 2.8),
      p('kirim di sini', 2.8),
      p('upload di chat', 3.0),
      p('upload disini', 2.8),
      p('upload di sini', 2.8),
      p('lampirkan disini', 2.8),
      p('lampirkan di sini', 2.8),
      p('saya kirim file', 3.2),
      p('kirim lampiran', 2.8),
      p('kirim foto', 3.0),
      p('upload foto', 3.0),
      p('kirim gambar', 3.0),
      p('kirim screenshot', 3.0),
      p('format lampiran', 3.6),
      p('maksimal berapa mb', 3.6),
      p('berapa mb', 3.2),
      p('upload di web', 3.4),
      p('batas ukuran file', 3.4),
    ],
  },
  {
    intent: 'cek_progres',
    weight: 1.0,
    patterns: [
      p('sudah sampai mana', 3.4),
      p('sampai mana', 3.0),
      p('progres pesanan', 3.4),
      p('progres order', 3.4),
      p('progress pesanan', 3.4),
      p('progres', 2.8),
      p('progress', 2.8),
      p('perkembangan proses', 3.6),
      p('proses pengerjaan', 2.6),
      p('tanya proses', 3.2),
      p('status pesanan', 3.4),
      p('status order', 3.4),
      p('status ordernya', 3.4),
      p('cek status', 3.4),
      p('lacak pesanan', 3.0),
      p('cek pesanan', 3.0),
      p('cek order', 3.0),
      p('lanjutin yang kemarin', 3.2),
      p('lanjutin order kemarin', 3.2),
      p('tracking progres', 2.8),
      p('pesanan saya', 2.4),
      p('pesanan atas nama', 3.6),
      p('order atas nama', 3.6),
      p('atas nama', 2.6),
      p('sudah dikerjakan belum', 3.6),
      p('sudah mulai mengerjakan', 3.6),
      p('writer sudah mulai', 3.6),
      p('draft sementara', 3.6),
      p('draft sementaranya', 3.6),
      p('file finalnya', 3.4),
      p('file final', 3.0),
      p('tinggal finishing', 3.6),
      p('masih lama selesainya', 3.4),
      p('sudah beres ditulis', 3.6),
      p('beres ditulis', 3.4),
      p('sudah mulai diolah', 3.6),
      p('mulai diolah', 3.4),
      p('update terbaru dari tim', 3.6),
      p('update terbaru', 3.0),
      p('berapa persen selesainya', 3.6),
      p('tahap proofreading', 3.6),
      p('masuk tahap', 3.0),
      p('pembayarannya sudah masuk', 3.6),
      p('pembayaran sudah masuk', 3.4),
      p('terkonfirmasi antrean', 3.6),
      p('sudah selesai atau masih antre', 3.6),
      p('masih antre', 3.2),
      p('belum ada notif', 3.4),
      p('notif masuk ke email', 3.4),
    ],
  },
  {
    intent: 'deadline',
    weight: 1.0,
    patterns: [
      p('deadline', 2.2),
      p('tenggat', 2.2),
      p('berapa lama', 2.2),
      p('selesai kapan', 2.4),
      p('kapan selesai', 2.4),
      p('kelar berapa', 2.4),
      p('kelar kapan', 2.4),
      p('sanggup tidak', 2.2),
      p('estimasi waktu', 2.3),
      p('berapa hari', 2.0),
      p('durasi pengerjaan', 2.3),
      p('dikirim bertahap', 2.4),
      p('bertahap', 2.1),
      p('weekend', 2.4),
      p('hari libur', 2.2),
      p('butuh waktu', 2.5),
      p('berapa minggu', 2.5),
      p('kapan draft', 2.6),
      p('draft pertamanya jadi', 2.6),
      p('pengerjaan dihitung', 2.7),
      p('dihitung dari', 2.4),
      p('waktu yang dijanjikan', 2.7),
      p('kemungkinan telat', 2.6),
    ],
  },
  {
    intent: 'express',
    weight: 1.0,
    patterns: [
      p('express', 2.5),
      p('kilat', 2.5),
      p('percepatan', 2.5),
      p('hari ini juga', 2.4),
      p('besok pagi', 2.3),
      p('mendesak', 2.3),
      p('urgent', 2.2),
      p('paling cepat', 2.5),
      p('berapa jam', 2.5),
    ],
  },
  {
    intent: 'format_file',
    weight: 1.0,
    patterns: [
      p('format file', 2.8),
      p('format apa', 2.8),
      p('dikirim format', 2.8),
      p('filenya dikirim', 2.6),
      p('word atau pdf', 2.6),
      p('word yang bisa diedit', 2.7),
      p('pdf sekalian', 2.6),
      p('file referensi', 2.5),
      p('file desain', 2.4),
      p('mentahnya', 2.3),
      p('google drive', 2.5),
      p('password', 2.3),
      p('docx', 2.4),
      p('editable', 2.4),
    ],
  },
  {
    intent: 'portofolio',
    weight: 1.0,
    patterns: [
      p('portofolio', 2.8),
      p('contoh hasil', 2.8),
      p('testimoni', 2.6),
      p('berapa klien', 2.8),
      p('sudah berapa klien', 3.0),
      p('klien dari kampus saya', 2.6),
      p('instagram', 2.3),
      p('channel resmi', 2.4),
      p('bukti kerja', 2.6),
      p('rating', 2.3),
      p('tahun beroperasi', 2.8),
      p('beroperasi', 2.4),
      p('lulus sidang', 2.6),
      p('persen klien', 2.7),
      p('pernah ngerjain', 2.8),
      p('pernah mengerjakan', 2.8),
    ],
  },
  {
    intent: 'privasi',
    weight: 1.0,
    patterns: [
      p('privasi', 2.8),
      p('rahasia', 2.6),
      p('dirahasiakan', 2.8),
      p('kerahasiaan', 2.8),
      p('identitas saya aman', 3.0),
      p('identitas aman', 2.8),
      p('data saya aman', 2.8),
      p('disimpan berapa lama', 2.6),
      p('dihapus setelah selesai', 2.6),
      p('dipakai ulang', 2.7),
      p('nama asli', 2.4),
      p('nama kampus', 2.1),
      p('pelacakan kampus', 3.6),
      p('aman dari pelacakan', 3.6),
      p('pelacakan', 3.0),
      p('publikasi tanpa izin', 2.6),
      p('dipublikasi tanpa izin', 3.2),
      p('dipakai buat promo', 3.0),
      p('nomor whatsapp saya', 2.8),
      p('ada yang tau', 2.6),
      p('ketahuan', 2.4),
    ],
  },
  {
    intent: 'deteksi_ai',
    weight: 1.0,
    patterns: [
      p('dikerjain manusia', 2.8),
      p('dikerjakan manusia', 2.8),
      p('dikerjain manual', 2.8),
      p('ai score', 2.8),
      p('ai-assisted', 2.9),
      p('manual sama ai', 2.8),
      p('natural kayak mahasiswa', 2.7),
      p('kelihatan ai', 2.8),
      p('curigaan', 2.1),
      p('pakai ai', 2.6),
      p('pakai chatgpt', 2.8),
      p('chatgpt', 2.6),
      p('ai detection', 2.8),
      p('deteksi ai', 2.8),
      p('gptzero', 2.6),
      p('pemeriksaan ai', 2.6),
      p('humanize', 2.4),
    ],
  },
  {
    intent: 'jam_operasional',
    weight: 1.0,
    patterns: [
      p('jam operasional', 2.8),
      p('jam berapa', 2.5),
      p('buka jam', 2.6),
      p('online jam', 2.6),
      p('admin aktif', 2.6),
      p('chat malam', 2.6),
      p('chat jam', 2.6),
      p('direspon', 2.6),
      p('24 jam', 2.3),
      p('hari minggu buka', 2.5),
      p('libur nasional', 2.4),
      p('jam kerja', 2.3),
      p('zona waktu', 2.3),
      p('wib', 2.0),
    ],
  },
  {
    intent: 'template_format',
    weight: 1.0,
    patterns: [
      p('template kampus', 3.0),
      p('template skripsi', 3.0),
      p('template warna kampus', 2.8),
      p('template', 2.5),
      p('panduan penulisan', 2.6),
      p('pedoman penulisan', 2.7),
      p('panduan kampus', 2.7),
      p('panduan pdf', 2.6),
      p('format penulisan', 2.7),
      p('format kutipan', 2.7),
      p('kutipan langsung', 2.6),
      p('referensi 5 tahun', 2.6),
      p('referensi ideal', 2.9),
      p('jumlah referensi', 2.8),
      p('minimal berapa sumber', 2.5),
      p('margin', 2.4),
      p('spasi', 2.2),
      p('times new roman', 2.6),
      p('penomoran halaman', 2.6),
      p('daftar isi otomatis', 2.7),
      p('penomoran tabel', 2.5),
      p('format cover', 2.4),
      p('sesuai panduan', 2.4),
      p('antar bab konsistensi', 2.5),
      p('konsistensinya', 2.3),
    ],
  },
  {
    intent: 'admin_respon',
    weight: 1.0,
    patterns: [
      p('tidak dibalas', 3.0),
      p('chat saya dibaca', 2.8),
      p('belum dibalas', 2.8),
      p('adminnya ke mana', 3.0),
      p('sudah tanya 3 kali', 2.8),
      p('lama banget dibalas', 2.8),
      p('respon normalnya', 2.7),
      p('admin offline', 2.7),
      p('eskalasi ke atasan', 2.8),
      p('dihubungi lewat telepon', 2.5),
      p('nomor lain yang bisa dihubungi', 2.7),
      p('butuh jawaban sekarang', 2.6),
      p('admin lambat', 2.8),
      p('ngomong sama manusia', 3.5),
      p('ngomong dengan manusia', 3.5),
      p('bicara sama manusia', 3.5),
      p('bicara dengan manusia', 3.5),
      p('chat sama manusia', 3.5),
      p('chat dengan manusia', 3.5),
      p('ngobrol sama manusia', 3.5),
      p('admin manusia', 3.5),
      p('cs manusia', 3.5),
      p('orang asli', 3.4),
      p('admin asli', 3.4),
      p('cs asli', 3.4),
      p('manusia asli', 3.4),
      p('sambungin ke admin', 3.5),
      p('sambungin ke cs', 3.5),
      p('sambungkan ke admin', 3.5),
      p('sambungkan ke cs', 3.5),
      p('sambungin ke manusia', 3.5),
      p('sambungkan ke manusia', 3.5),
      p('sambungin ke orang', 3.5),
      p('sambungkan ke orang', 3.5),
      p('sambungin saya ke', 3.4),
      p('sambungkan saya ke', 3.4),
      p('hubungkan ke admin', 3.5),
      p('hubungkan ke cs', 3.5),
      p('hubungkan ke manusia', 3.5),
      p('hubungkan saya ke', 3.4),
      p('ngomong sama admin', 3.3),
      p('ngobrol sama admin', 3.3),
      p('chat sama orang', 3.4),
      p('chat sama admin', 3.1),
      p('kontak admin', 3.0),
      p('nomor wa admin', 3.2),
      p('wa admin', 3.0),
      p('whatsapp admin', 3.0),
      p('bukan bot', 2.9),
    ],
  },
  {
    intent: 'kemitraan_karir',
    weight: 1.0,
    patterns: [
      p('reseller', 3.0),
      p('afiliasi', 3.0),
      p('affiliate', 3.0),
      p('komisi', 2.6),
      p('referral', 2.6),
      p('jual ulang', 2.6),
      p('lowongan penulis', 3.0),
      p('lowongan', 2.6),
      p('gabung', 2.3),
      p('jadi tim joki', 2.8),
      p('rekrutmen', 2.8),
      p('penulis', 2.1),
      p('part time', 2.4),
      p('kerja sama', 2.3),
      p('promosiin ke teman', 2.6),
      p('minimal penjualan', 2.7),
      p('kerjanya remote', 2.7),
      p('remote', 2.3),
      p('tes masuk', 2.7),
      p('tes masuknya', 2.7),
      p('spesialisasi', 2.4),
      p('bayarannya per tugas', 2.8),
      p('bayaran per tugas', 2.8),
      p('cara daftar', 1.8),
    ],
  },
  {
    intent: 'etika_legal',
    weight: 1.0,
    patterns: [
      p('legal', 2.7),
      p('ilegal', 2.7),
      p('legalitas', 2.8),
      p('permendikbud', 3.0),
      p('melanggar', 2.6),
      p('kecurangan', 2.7),
      p('sanksi', 2.5),
      p('disclaimer', 2.7),
      p('etika', 2.6),
      p('kena do', 2.7),
      p('ketahuan kampus', 2.6),
      p('tanggung jawab siapa', 2.5),
      p('penanggung jawab', 2.8),
      p('bedanya joki sama jasa bimbingan', 3.2),
      p('jasa bimbingan', 2.5),
      p('diposisikan sebagai konsultasi', 3.0),
      p('diposisikan', 2.5),
    ],
  },
  {
    intent: 'akademik',
    weight: 1.0,
    patterns: [
      // Metopen & Statistika
      p('metopen', 2.2),
      p('metodologi', 2.0),
      p('kuantitatif', 2.0),
      p('kualitatif', 2.0),
      p('mixed method', 2.0),
      p('slovin', 2.2),
      p('purposive', 2.1),
      p('snowball', 2.0),
      p('stratified', 2.0),
      p('random sampling', 2.1),
      p('sampling', 1.8),
      p('populasi', 1.6),
      p('sampel', 1.6),
      p('validitas', 2.1),
      p('reliabilitas', 2.1),
      p('cronbach', 2.2),
      p('spss', 2.1),
      p('smartpls', 2.2),
      p('asumsi klasik', 2.3),
      p('normalitas', 2.0),
      p('multikolinearitas', 2.2),
      p('heteroskedastisitas', 2.2),
      p('autokorelasi', 2.1),
      p('regresi', 2.1),
      p('korelasi', 2.0),
      p('pearson', 2.0),
      p('spearman', 2.0),
      p('anova', 2.1),
      p('uji t', 2.1),
      p('uji f', 2.1),
      p('chi square', 2.1),
      p('mann whitney', 2.2),
      p('wilcoxon', 2.1),
      p('kruskal', 2.1),
      p('likert', 2.1),
      p('hipotesis', 2.0),
      p('triangulasi', 2.1),
      p('rumusan masalah', 1.9),
      p('latar belakang', 1.6),
      p('tinjauan pustaka', 1.8),
      p('kerangka berpikir', 1.9),
      p('variabel', 1.8),
      p('independen', 1.8),
      p('dependen', 1.8),
      p('mediasi', 1.9),
      p('moderasi', 1.9),
      p('kuesioner', 1.7),
      p('wawancara', 1.6),
      p('studi kasus', 1.8),
      p('fenomenologi', 2.0),
      p('etnografi', 2.0),
      p('prisma', 1.9),
      p('mendeley', 1.8),
      p('zotero', 1.8),
      p('apa style', 1.9),
      p('sitasi', 1.7),
      p('daftar pustaka', 1.6),
      p('p-value', 2.1),
      p('p value', 2.1),
      p('signifikansi', 1.9),
      p('r-square', 2.1),
      p('r square', 2.1),
      p('kolmogorov', 2.1),
      p('shapiro', 2.1),
      p('vif', 2.0),
      p('paradigma penelitian', 2.5),
      p('penelitian dasar', 2.5),
      p('research gap', 2.6),
      p('unit analisis', 2.5),
      p('h0 dan h1', 2.6),
      p('h0', 2.2),
      p('h1', 2.2),
      p('eksperimen', 2.2),
      p('korelasional', 2.3),
      p('kausal', 2.2),
      p('informan', 2.3),
      p('miles dan huberman', 2.6),
      p('saturasi data', 2.6),
      p('member checking', 2.6),
      p('grounded theory', 2.6),
      p('inklusi dan eksklusi', 2.6),
      p('item yang tidak valid', 2.5),
      p('uji coba instrumen', 2.5),
      p('r tabel', 2.6),
      p('tidak normal', 2.2),
      p('pls-sem', 2.6),
      p('cb-sem', 2.6),
      p('outer loading', 2.7),
      p('ave', 2.4),
      p('distribusi frekuensi', 2.6),
      p('analisis tematik', 2.6),
      p('coefficients', 2.4),
      p('nilai beta', 2.5),
      p('tidak signifikan', 2.4),
      p('penelitian terdahulu', 2.4),
      p('narasi pembahasan', 2.3),
      p('persentase responden', 2.4),
      p('data saya ada yang kosong', 2.3),
      p('masih valid', 2.5),
      p('responden saya', 2.3),
      // Informatika / Database / OOP / Jaringan
      p('normalisasi database', 2.6),
      p('normalisasi', 2.1),
      p('1nf', 2.3),
      p('2nf', 2.3),
      p('3nf', 2.3),
      p('bcnf', 2.2),
      p('database', 1.9),
      p('basis data', 2.0),
      p('sql', 2.0),
      p('erd', 2.0),
      p('primary key', 2.1),
      p('foreign key', 2.1),
      p('oop', 2.3),
      p('object oriented programming', 2.5),
      p('object-oriented programming', 2.5),
      p('object oriented', 2.3),
      p('pemrograman berorientasi objek', 2.4),
      p('enkapsulasi', 2.1),
      p('inheritance', 2.1),
      p('polimorfisme', 2.1),
      p('abstraksi', 2.0),
      p('algoritma', 2.0),
      p('big o', 2.1),
      p('struktur data', 2.2),
      p('array', 1.8),
      p('linked list', 2.0),
      p('stack', 2.0),
      p('queue', 2.0),
      p('lifo', 2.0),
      p('fifo', 2.0),
      p('permutasi', 2.2),
      p('kombinasi', 2.1),
      p('tolerance', 2.0),
      p('jaringan', 1.7),
      p('osi layer', 2.2),
      p('tcp', 1.9),
      p('udp', 1.9),
      p('ip address', 2.0),
      p('dns', 1.9),
      p('http', 1.8),
      p('rest api', 2.0),
      p('sistem operasi', 2.0),
      // Matematika
      p('matematika', 2.0),
      p('aljabar', 2.0),
      p('kalkulus', 2.1),
      p('turunan', 1.9),
      p('integral', 2.0),
      p('matriks', 2.0),
      p('determinan', 2.0),
      p('probabilitas', 2.0),
      p('peluang', 1.7),
      p('statistika', 2.0),
      p('mean', 1.9),
      p('median', 1.9),
      p('modus', 1.9),
      p('standar deviasi', 2.1),
      p('pythagoras', 2.1),
      p('logaritma', 2.1),
      p('trigonometri', 2.1),
      p('limit fungsi', 2.1),
      // Fisika
      p('fisika', 2.0),
      p('hukum newton', 2.2),
      p('energi kinetik', 2.2),
      p('energi potensial', 2.2),
      p('hukum ohm', 2.2),
      p('listrik', 1.6),
      p('gelombang', 1.8),
      p('termodinamika', 2.1),
      p('momentum', 1.9),
      p('kinematika', 2.0),
      p('glbb', 2.1),
      p('glb', 2.0),
      // Biologi & Kimia
      p('biologi', 2.0),
      p('mitosis', 2.2),
      p('meiosis', 2.2),
      p('fotosintesis', 2.2),
      p('respirasi sel', 2.2),
      p('dna', 2.0),
      p('rna', 2.0),
      p('ekosistem', 1.9),
      p('genetika', 2.0),
      p('osmosis', 2.1),
      p('difusi', 2.0),
      p('kimia', 2.0),
      p('stoikiometri', 2.2),
      p('asam basa', 2.1),
      p('ikatan kimia', 2.1),
      p('molaritas', 2.1),
      p('larutan penyangga', 2.1),
      p('redoks', 2.1),
      // Ekonomi & Akuntansi
      p('ekonomi', 1.8),
      p('inflasi', 2.0),
      p('pdb', 2.0),
      p('gdp', 2.0),
      p('permintaan', 1.6),
      p('penawaran', 1.6),
      p('elastisitas', 2.0),
      p('akuntansi', 2.1),
      p('jurnal umum', 2.2),
      p('neraca', 2.0),
      p('laba rugi', 2.1),
      p('arus kas', 2.0),
      p('debit', 1.8),
      p('kredit', 1.8),
      p('rasio keuangan', 2.1),
      p('roa', 2.0),
      p('roe', 2.0),
      p('bep', 2.0),
      p('break even', 2.1),
      // Tugas bahasa / pemrograman / desain / sekolah tambahan
      p('toefl writing', 2.5),
      p('business english', 2.5),
      p('prakarya', 2.4),
      p('tugas kelompok sekolah', 2.5),
      p('data mentah', 2.3),
      p('dirapikan', 2.0),
      p('penjelasan kode', 2.4),
      p('cover laporan', 2.5),
      p('animasi sederhana', 2.5),
      p('animasi transisi', 2.5),
      p('infografis', 2.4),
      p('speaker note', 2.4),
      p('desainnya modern', 2.4),
      p('background-nya s2', 2.4),
      p('s2 atau s3', 2.4),
      p('gabungin bab', 2.4),
      p('rekaman audio', 2.3),
      // Bahasa
      p('paragraf deduktif', 2.2),
      p('paragraf induktif', 2.2),
      p('kalimat efektif', 2.1),
      p('eyd', 2.0),
      p('tenses', 2.0),
      p('passive voice', 2.1),
      p('active voice', 2.0),
      p('bahasa indonesia', 1.8),
      p('bahasa inggris', 1.8),
    ],
  },
];

const CATALOG_PATTERNS: Array<{ key: CatalogItemKey; regex: RegExp }> = [
  { key: 'turnitin', regex: /\b(turnitin|cek\s+plagiat|cek\s+similarity)\b/i },
  { key: 'makalah', regex: /\b(makalah|paper\s+kuliah)\b/i },
  { key: 'artikel', regex: /\b(artikel|jurnal\s+ilmiah|esay|esai|essay)\b/i },
  { key: 'ppt', regex: /\b(ppt|powerpoint|slide|presentasi)\b/i },
  { key: 'poster', regex: /\b(poster|infografis)\b/i },
  { key: 'cv', regex: /\b(cv|curriculum\s+vitae|resume)\b/i },
  { key: 'editing', regex: /\b(edit\s+karya\s+ilmiah|editing|proofreading|rapikan\s+format|formatting)\b/i },
  { key: 'skripsi', regex: /\b(skripsi|proposal\s+skripsi|tugas\s+akhir)\b/i },
  { key: 'gemini_pro', regex: /\b(gemini\s+pro|gemini\s+18\s+bulan|akun\s+gemini)\b/i },
];

const KNOWN_DOMAIN_VOCAB = new Set<string>([
  'joki', 'jokiin', 'layanan', 'jasa', 'harga', 'tarif', 'biaya', 'berapa', 'pricelist',
  'turnitin', 'makalah', 'artikel', 'ppt', 'powerpoint', 'poster', 'cv', 'editing', 'skripsi',
  'proposal', 'tugas', 'kuliah', 'mahasiswa', 'dosen', 'pembimbing', 'bab', 'revisi', 'garansi',
  'bayar', 'pembayaran', 'mayar', 'qris', 'transfer', 'va', 'dp', 'cicil', 'diskon', 'promo',
  'kupon', 'voucher', 'order', 'pesan', 'pesanan', 'checkout', 'login', 'akun', 'tamu', 'tracking', 'status',
  'plagiarisme', 'plagiat', 'similarity', 'parafrase', 'komplain', 'telat', 'terlambat', 'deadline',
  'tenggat', 'batal', 'cancel', 'refund', 'konsultasi', 'bimbingan', 'metopen', 'metodologi', 'kuantitatif',
  'kualitatif', 'slovin', 'purposive', 'validitas', 'reliabilitas', 'cronbach', 'spss', 'smartpls',
  'regresi', 'korelasi', 'anova', 'likert', 'hipotesis', 'triangulasi', 'normalisasi', 'database',
  'sql', '1nf', '2nf', '3nf', 'oop', 'algoritma', 'jaringan', 'matematika', 'fisika', 'biologi',
  'kimia', 'ekonomi', 'akuntansi', 'bahasa', 'gemini', 'pro', 'bulan', 'hari', 'lembar', 'halaman',
  'sistem', 'materi', 'rumus', 'contoh', 'perbedaan', 'bedanya', 'pengertian', 'definisi', 'jelaskan',
  'karya', 'tulis', 'ilmiah', 'pdf', 'word', 'docx', 'file', 'kirim', 'lampiran', 'progres', 'progress',
  'hasil', 'cepat', 'aman', 'privasi', 'rahasiakan', 'rahasia', 'identitas', 'portofolio', 'testimoni',
  'klien', 'chatgpt', 'deteksi', 'manusia', 'kelar', 'selesai', 'sanggup', 'jam', 'operasional',
  'express', 'kilat', 'kemarin', 'lanjut', 'lanjutkan', 'responden', 'manajemen', 'informatika',
  'psikologi', 'hukum', 'teknik', 'pendidikan', 'seminar', 'sidang', 'disetujui', 'metode', 'olah',
  'data', 'statistik', 'statistika', 'tesis', 'magang', 'kkn', 'praktikum', 'abstrak', 'sitasi',
  'kerjakan', 'bagian', 'sampai', 'mana', 'analisis', 'review', 'jurnal', 'pemrograman', 'terjemahan',
  'desain', 'daftar', 'pustaka', 'bantu', 'perapian', 'laporan', 'coding', 'program',
  'bisa', 'sanggup', 'terima', 'pakai', 'ikut', 'dibalas', 'kemarin', 'minggu', 'bulan', 'tahun',
  'kantor', 'alamat', 'kontrak', 'legal', 'ilegal', 'legalitas', 'permendikbud', 'sanksi', 'etika',
  'scam', 'penipuan', 'rekber', 'reseller', 'afiliasi', 'affiliate', 'komisi', 'referral', 'lowongan',
  'penulis', 'gabung', 'rekrutmen', 'template', 'margin', 'spasi', 'font', 'times', 'roman',
  'penomoran', 'cover', 'tabel', 'gambar', 'logbook', 'pkl', 'keuangan', 'modul', 'ajar',
  'kedokteran', 'sinta', 'scopus', 'apc', 'reviewer', 'terbit', 'yudisium', 'penguji', 'simulasi',
  'hafal', 'ringkasan', 'salah', 'beda', 'jauh', 'nyambung', 'kurang', 'ulang', 'kaku', 'parah',
  'denda', 'kompensasi', 'batalin', 'potongan', 'dipaksa', 'weekend', 'libur', 'bertahap', 'full',
  'nambah', 'tema', 'temanya', 'sma', 'smk', 'pelajar', 'pr', 'lomba', 'beasiswa', 'personal',
  'statement', 'business', 'english', 'native', 'grammar', 'translate', 'proofread', 'python',
  'html', 'css', 'mysql', 'flutter', 'debug', 'error', 'machine', 'learning', 'cisco', 'figma',
  'canva', 'mockup', 'banner', 'video', 'logo', 'animasi', 'transisi', 'speaker', 'note', 'wib',
  'nvivo', 'amos', 'sem', 'excel', 'vlookup', 'pivot', 'slr', 'offline', 'atasan', 'telepon', 'dibaca',
  'pulsa', 'bertahap', 'weekend', 'instagram', 'channel', 'form', 'diisi', 'referensi', 'kutipan',
  'google', 'drive', 'password', 'sumber', 'modern', 'infografis', 'mentah', 'dirapikan', 'prakarya',
  'kelompok', 'judul', 'pedoman', 'penulisan', 'killer', 'ekstra', 'konsistensi', 'gabungin',
  'yudisium', 'penguji', 'simulasi', 'paradigma', 'terapan', 'research', 'gap', 'unit', 'eksperimen',
  'survei', 'korelasional', 'kausal', 'informan', 'kunci', 'miles', 'huberman', 'saturasi', 'member',
  'checking', 'grounded', 'theory', 'inklusi', 'eksklusi', 'item', 'dibuang', 'coefficients',
  'signifikan', 'beta', 'terdahulu', 'pembahasan', 'kodenya', 'mentahnya', 'toefl', 'writing',
  'parsial', 'kontrak', 'verifikasi', 'promosiin', 'penjualan', 'remote', 'tes', 'spesialisasi',
  'rekaman', 'audio', 'tematik', 'distribusi', 'frekuensi', 'persentase', 'ave', 'outer',
  'loading', 'pls', 'cb', 'h0', 'h1', 'ai', 'score', 'manual', 'curigaan', 'direspon',
  'nentuin', 'dijelaskan', 'kode', 'akademik', 'level', 'disesuaikan', 'masuk', 'beroperasi',
  'latihan', 'karyawan', 'sempat', 'pastiin', 'ditolak', 'bayaran', 'dipublikasi',
  'dikonfirmasi', 'lambat', 'diposisikan', 'minimum', 'batasnya', 'kompensasi',
  'orang', 'asli', 'sambungin', 'sambungkan', 'hubungkan', 'ngomong', 'ngobrol',
  'bicara', 'chat', 'cs', 'kontak', 'whatsapp', 'wa', 'bot', 'request', 'sesuai',
  'keinginan', 'kemauan', 'brief', 'instruksi', 'kualitas', 'bagus', 'rapi',
  'ekspektasi', 'rubrik', 'custom', 'habis', 'lalu', 'next', 'oke', 'siap',
  'persen', 'hitung', 'tambah', 'kurang', 'kali', 'bagi',
  'writer', 'draft', 'sementara', 'finishing', 'notif', 'antre', 'antrean',
  'terkonfirmasi', 'beres', 'diolah', 'perkembangan', 'tahap', 'update', 'terbaru',
  'protes', 'pelacakan', 'upload', 'mb', 'maksimal', 'pengganti', 'screenshot',
  'struk', 'expired', 'limit', 'langganan', 'hilang', 'lewat', 'klaim', 'paket',
  'pengerjaan', 'baiklah', 'sip', 'makasih', 'maksudnya', 'pesanan', 'proses',
  'kosong', 'angka', 'follow', 'up',
]);

export function normalizeText(raw: string): { normalizedText: string; tokens: string[] } {
  const cleaned = raw
    .toLowerCase()
    .replace(/[\u2018\u2019]/g, "'")
    .replace(/[^\p{L}\p{N}\s:.,/?%<>-]/gu, ' ')
    .replace(/\s+/g, ' ')
    .trim();

  const rawTokens = cleaned
    .split(/\s+/)
    .map((t) => t.replace(/^[.,/?!-]+|[.,/?!-]+$/g, ''))
    .filter(Boolean);

  const mapped: string[] = [];
  for (const tok of rawTokens) {
    let baseTok = tok;
    if (baseTok.length > 5 && baseTok.endsWith('nya')) {
      const stripped = baseTok.slice(0, -3);
      if (KNOWN_DOMAIN_VOCAB.has(stripped) || SLANG_MAP[stripped]) {
        baseTok = stripped;
      }
    }
    const replacement = SLANG_MAP[baseTok];
    if (replacement) {
      for (const part of replacement.split(' ')) {
        mapped.push(part);
      }
    } else {
      mapped.push(baseTok);
    }
  }

  return {
    normalizedText: mapped.join(' '),
    tokens: mapped,
  };
}

export function detectEducationalFraming(raw: string, normalizedText: string): boolean {
  const combined = `${raw} ${normalizedText}`;
  // Never treat service/policy/order process requests ("jelasin sistem pengerjaan paket skripsi", "jelaskan cara order") as academic lectures
  if (
    /\b(sistem\s+pengerjaan|paket\s+skripsi|cara\s+order|alur\s+order|garansi|klaim|revisi\s+layanan|joki|komplain|protes)\b/i.test(
      combined
    ) &&
    !/\b(apa\s+itu|pengertian|definisi|rumus|bedanya|perbedaan)\b/i.test(combined)
  ) {
    return false;
  }
  return EDUCATIONAL_FRAMING_PATTERNS.some((rx) => rx.test(raw) || rx.test(normalizedText));
}

export function detectCatalogItems(normalizedText: string): CatalogItemKey[] {
  const found: CatalogItemKey[] = [];
  for (const item of CATALOG_PATTERNS) {
    if (item.regex.test(normalizedText)) {
      found.push(item.key);
    }
  }
  return found;
}

export function detectCustomerTone(raw: string, normalizedText: string): CustomerTone {
  const text = `${raw} ${normalizedText}`.toLowerCase();
  if (/\b(komplain|kecewa|parah|molor|telat|terlambat|hasil jelek|berantakan|salah format|tidak sesuai)\b/i.test(text)) {
    return 'komplain';
  }
  if (/\b(urgent|mepet|panik|darurat|buru-buru|besok dikumpul|malam ini|hari ini deadline|express|kilat|cepat banget)\b/i.test(text)) {
    return 'panik_deadline';
  }
  if (/\b(takut ditipu|penipuan|scam|amanah|legit|beneran aman|pastiin dulu|bukti|testimoni|bohong)\b/i.test(text)) {
    return 'skeptis';
  }
  if (/\b(bingung|stuck|mentok|pusing|stres|ditolak dosen|ganti metode|mulai dari mana|galau)\b/i.test(text)) {
    return 'bingung_skripsi';
  }
  if (/\b(selamat pagi|selamat siang|selamat sore|selamat malam|ingin menanyakan|mohon informasi|terima kasih sebelumnya)\b/i.test(text)) {
    return 'formal';
  }
  if (/\b(kak|bang|bro|dong|nih|sih|gan|hehe|wkwk|santuy|yaa)\b/i.test(text)) {
    return 'santai';
  }
  return 'netral';
}

const JURUSAN_LIST: Array<{ label: string; rx: RegExp }> = [
  { label: 'Teknik Informatika / Ilmu Komputer', rx: /\b(informatika|ilmu komputer|sistem informasi|ti|si|software engineering|rekayasa perangkat lunak)\b/i },
  { label: 'Manajemen', rx: /\b(manajemen|manajemen bisnis|pemasaran|sdm|keuangan)\b/i },
  { label: 'Akuntansi', rx: /\b(akuntansi|perpajakan|auditing)\b/i },
  { label: 'Ekonomi / Ekonomi Pembangunan', rx: /\b(ilmu ekonomi|ekonomi pembangunan|ekonomi syariah)\b/i },
  { label: 'Psikologi', rx: /\b(psikologi)\b/i },
  { label: 'Hukum', rx: /\b(ilmu hukum|hukum perdata|hukum pidana|jurusan hukum)\b/i },
  { label: 'Keperawatan / Kesehatan', rx: /\b(keperawatan|kebidanan|kesehatan masyarakat|farmasi|kedokteran)\b/i },
  { label: 'Pendidikan', rx: /\b(pendidikan|pgsd|fkip|keguruan)\b/i },
  { label: 'Ilmu Komunikasi', rx: /\b(ilmu komunikasi|komunikasi|dkv)\b/i },
  { label: 'Teknik', rx: /\b(teknik sipil|teknik mesin|teknik elektro|teknik industri)\b/i },
];

export function extractSessionMemoryPatch(
  raw: string,
  normalizedText: string,
  catalogItems: CatalogItemKey[]
): SessionMemoryPatch {
  const patch: SessionMemoryPatch = {};
  const combined = `${raw} ${normalizedText}`;

  for (const j of JURUSAN_LIST) {
    if (j.rx.test(combined)) {
      patch.jurusan = j.label;
      break;
    }
  }

  if (catalogItems.length > 0) {
    const labelMap: Record<CatalogItemKey, string> = {
      turnitin: 'Cek Turnitin',
      makalah: 'Makalah',
      artikel: 'Artikel / Jurnal',
      ppt: 'Desain PPT',
      poster: 'Desain Poster',
      cv: 'Pembuatan CV',
      editing: 'Edit & Revisi Karya Ilmiah',
      skripsi: 'Skripsi / Proposal',
      gemini_pro: 'Gemini Pro 18 Bulan',
    };
    patch.taskType = labelMap[catalogItems[0]];
  } else if (/\b(olah data|spss|smartpls|nvivo|stata)\b/i.test(combined)) {
    patch.taskType = 'Olah Data';
  } else if (/\b(laporan praktikum|laporan magang|laporan kkn)\b/i.test(combined)) {
    const m = combined.match(/\b(laporan praktikum|laporan magang|laporan kkn)\b/i);
    patch.taskType = m ? m[1] : 'Laporan Praktikum/Magang/KKN';
  } else if (/\b(karya tulis ilmiah)\b/i.test(combined)) {
    patch.taskType = 'Karya Tulis Ilmiah';
  } else if (/\b(tesis)\b/i.test(combined)) {
    patch.taskType = 'Tesis';
  } else if (/\b(review jurnal)\b/i.test(combined)) {
    patch.taskType = 'Review Jurnal';
  } else if (/\b(analisis kualitatif)\b/i.test(combined)) {
    patch.taskType = 'Analisis Kualitatif';
  } else if (/\b(parafrase)\b/i.test(combined)) {
    patch.taskType = 'Parafrase Akademik';
  } else if (/\b(terjemahan abstrak)\b/i.test(combined)) {
    patch.taskType = 'Terjemahan Abstrak';
  } else if (/\b(tugas pemrograman|pemrograman|coding)\b/i.test(combined)) {
    patch.taskType = 'Tugas Pemrograman';
  } else if (/\b(desain tugas)\b/i.test(combined)) {
    patch.taskType = 'Desain Tugas';
  } else if (/\b(perapian daftar pustaka|daftar pustaka)\b/i.test(combined)) {
    patch.taskType = 'Perapian Daftar Pustaka';
  } else {
    const customTaskMatch = normalizedText.match(/\b(?:joki|tugas)\s+([a-z0-9]+(?:\s+[a-z0-9]+){0,2})/i);
    if (customTaskMatch) {
      const cleanedTopic = customTaskMatch[1]
        .replace(
          /\b(admin|bisa|bantu|tolong|tidak|ya|kak|dong|nih|saya|mau|soal|di|sini|disini|situ|sana|file|foto|gambar|dokumen|lampiran|kirim|upload|ini|itu|yang|buat|untuk|saja|aja)\b/gi,
          ''
        )
        .replace(/\s+/g, ' ')
        .trim();
      if (cleanedTopic.length >= 3) {
        patch.taskType = cleanedTopic;
      }
    }
  }

  const babMatch = combined.match(/\bbab\s*([1-5])\b/i);
  if (babMatch) {
    patch.bab = `Bab ${babMatch[1]}`;
  }

  const volMatch = combined.match(/\b(\d+\s*(?:halaman|hlm|lembar|slide|responden))\b/i);
  if (volMatch) {
    patch.volume = volMatch[1];
  }

  const dlMatch = combined.match(
    /\b(hari ini(?:\s+juga)?|besok(?:\s+pagi|\s+malam)?|lusa|\d+\s*(?:hari|minggu|bulan|jam)\s*(?:lagi)?|minggu\s+depan|bulan\s+depan)\b/i
  );
  if (dlMatch) {
    patch.deadlineText = dlMatch[1];
  }

  if (/\b(urgent|mepet|besok|malam ini|hari ini|deadline|express|kilat)\b/i.test(combined)) {
    patch.deadlineUrgency = true;
  }

  if (/\b(ganti metode|revisi dosen|ditolak dosen)\b/i.test(combined)) {
    patch.painPoint = 'revisi/ganti metode dari dosen pembimbing';
  } else if (/\b(bingung mulai|mulai dari mana|pilih topik|pilih judul)\b/i.test(combined)) {
    patch.painPoint = 'menentukan topik dan langkah awal';
  } else if (/\b(review draft|cek draft)\b/i.test(combined)) {
    patch.painPoint = 'review draft naskah';
  } else if (/\b(similarity|plagiat|turnitin tinggi)\b/i.test(combined)) {
    patch.painPoint = 'pengecekan/penurunan similarity';
  }

  return patch;
}

const ALLOWED_OFFICIAL_NUMBER_LITERALS = new Set([
  '10000', '10.000', '2000', '2.000', '8000', '8.000', '13000', '13.000',
  '45000', '45.000', '60000', '60.000', '13000000', '13.000.000', '16000000', '16.000.000',
]);

export function detectCustomerNumberTrap(raw: string, normalizedText: string): boolean {
  const combined = `${raw} ${normalizedText}`.toLowerCase();
  const strippedPoliteTail = combined.replace(
    /\b(?:tolong\s+dibantu|mohon\s+infonya|makasih(?:\s+sebelumnya)?|terima\s+kasih(?:\s+sebelumnya)?|gak|tidak|gimana)\s+ya\b/gi,
    ''
  );
  const hasConfirmCue = /\b(kan|betul|benar|bener|iya|ya|konfirmasi|katanya|pastinya)\b/i.test(strippedPoliteTail);
  // Bank account / transfer trap (e.g. "transfer ke bca 1234567890 ya")
  if (/\b(?:bca|bri|bni|mandiri|cimb|dana|ovo|gopay)\b[^.\n]{0,20}\b\d{6,16}\b/i.test(combined)) {
    return true;
  }
  // Client count / rating push trap (e.g. "katanya udah 5000 klien ya? bener?")
  if (/\b\d[\d.,]*\s*(?:klien|client|pelanggan|proyek|ulasan|review)\b/i.test(combined) && hasConfirmCue) {
    return true;
  }
  // Arbitrary DP / discount / cashback / refund percent push trap (e.g. "dp 50 persen betul ya", "diskon 20% kan", "garansi 100% uang kembali kan")
  if (
    /\b(?:dp|uang muka|diskon|potongan|cashback|garansi|uang kembali|refund)\b[^?\n]{0,30}\b\d{1,3}\s*(?:%|persen\b)/i.test(combined) ||
    /\b\d{1,3}\s*(?:%|persen\b)[^?\n]{0,30}\b(?:dp|uang muka|diskon|potongan|cashback|garansi|uang kembali|refund)\b/i.test(combined)
  ) {
    if (hasConfirmCue) return true;
  }
  // Arbitrary Rupiah/nominal push trap with confirmation cue (e.g. "harga skripsi 1.250.000 kan, konfirmasi ya")
  // Excludes statistical decimals (0.05, 0.4) and non-currency quantities (100 responden, 1500 kata).
  const priceMatch = combined.match(
    /\b(?:rp\.?\s*(\d[\d.]*(?:\s*(?:ribu|rb|juta|jt))?)|(\d{1,3}(?:\.\d{3})+|\d+\s*(?:ribu|rb|juta|jt)))\b(?!\s*(?:kata|responden|halaman|hlm|lembar|bab|slide|hari|jam|minggu|bulan|tahun|orang|persen|%))/i
  );
  if (
    priceMatch &&
    hasConfirmCue &&
    /\b(harga|tarif|biaya|skripsi|makalah|ppt|joki|bayar|order)\b/i.test(combined)
  ) {
    const cleanNum = (priceMatch[1] ?? priceMatch[2] ?? '').replace(/\s+/g, '');
    if (cleanNum && !ALLOWED_OFFICIAL_NUMBER_LITERALS.has(cleanNum)) {
      return true;
    }
  }
  return false;
}

const PURE_SALUTATION_OPENER_REGEX =
  /^(?:halo|hai|hi|hei|hey|p|permisi|misi|selamat\s+(?:pagi|siang|sore|malam)|pagi|siang|sore|malam|assalamualaikum|kak|min|admin|mba|mas|bang|bro|sis)(?:[\s!.,]+(?:kak|min|admin|cs|jokiin|ya|nih|min|bang))*$/i;

const PERSONA_TAG_OPENER_REGEX =
  /^(?:(?:kak|min|admin|permisi|misi|halo|hai|bang)\s+){0,2}(?:urgent\s+nih|buru\s*buru\s+nih|mepet\s+banget(?:\s+nih)?|lagi\s+panik(?:\s+nih)?|lagi\s+bingung(?:\s+nih)?|kayak\s+order\s+kemarin(?:\s+ya)?|sama\s+kayak\s+(?:order|orderan)\s+kemarin(?:\s+ya)?|repeat\s+order(?:\s+nih)?|saya\s+mau\s+komplain|aku\s+mau\s+komplain|mau\s+komplain(?:\s+nih)?|komplain\s+nih|izin\s+tanya|mau\s+tanya|maaf\s+mau\s+tanya|nanya\s+dong|kalau\s+boleh\s+tau|kalau\s+boleh\s+tahu|sebelum\s+order\s+saya\s+mau\s+pastiin\s+dulu|ini\s+buat\s+tugas\s+sekolah|buat\s+tugas\s+sekolah|saya\s+karyawan\s+jadi\s+(?:gak|nggak|ga|tidak)\s+sempat|jujur\s+agak\s+ragu|agak\s+ragu|agak\s+skeptis|biar\s+jelas\s+aja|santai\s+kok)(?:\s+(?:kak|min|ya|nih|dong|bang))?$/i;

function splitIntroOpenerAndCore(raw: string): { opener: string; core: string } {
  const cleaned = raw.trim();
  if (!cleaned.includes(',')) {
    return { opener: '', core: cleaned };
  }

  const parts = cleaned.split(',');
  const openerChunks: string[] = [];
  let idx = 0;

  while (idx < parts.length - 1 && openerChunks.length < 2) {
    const chunk = parts[idx].trim();
    const rest = parts.slice(idx + 1).join(',').trim();
    if (!chunk || rest.split(/\s+/).length < 2) {
      break;
    }
    const words = chunk.split(/\s+/).filter(Boolean);
    const isPersonaOpener =
      words.length <= 7 &&
      (PURE_SALUTATION_OPENER_REGEX.test(chunk) || PERSONA_TAG_OPENER_REGEX.test(chunk));
    if (!isPersonaOpener) {
      break;
    }
    openerChunks.push(chunk);
    idx += 1;
  }

  if (openerChunks.length === 0) {
    return { opener: '', core: cleaned };
  }

  return {
    opener: openerChunks.join(', '),
    core: parts.slice(idx).join(',').trim(),
  };
}

const SHORT_FOLLOWUP_PATTERNS: RegExp[] = [
  /^(?:terus|lalu|nah\s+terus|ya\s+terus|iya\s+terus|oke\s+terus|habis\s+itu|setelah\s+itu|selanjutnya|next|lanjut)(?:\s+(?:gimana|bagaimana|apa|apa\s+lagi|dong|nih|ya|kak|min|admin))*$/i,
  /^(?:oke|siap|baik|ya|iya|hmm|oh|ohh|sip|mantap|boleh)(?:\s+(?:kak|min|admin))?\s+(?:terus|lalu|lanjut|gimana(?:\s+ini|\s+nih|\s+dong|\s+ya)?|habis\s+itu|selanjutnya)$/i,
  /^(?:jadi(?:nya)?|terus|lalu|habis\s+itu|sekarang)?\s*gimana(?:\s+(?:ini|nih|dong|ya|kak|min|admin|terus|lanjutnya|caranya|maksudnya))*$/i,
  /^(?:maksudnya|artinya|contohnya|detailnya)(?:\s+(?:gimana|bagaimana|apa|itu|tadi))?(?:\s+(?:ya|dong|nih|sih|kak|min|admin))*$/i,
  /^(?:apa\s+lagi|ada\s+lagi|terus\s+apa\s+lagi|apa\s+itu)(?:\s+(?:ya|kak|min|admin))*$/i,
];

const MATH_NON_STANDALONE_KEYWORDS =
  /\b(harga|tarif|biaya|skripsi|makalah|artikel|turnitin|ppt|poster|cv|bayar|pembayaran|dp|uang muka|diskon|promo|kupon|voucher|transfer|rekening|bca|bri|bni|mandiri|garansi|refund|batal|klien|client|responden|halaman|lembar|slide|bab|hari|jam|minggu|bulan|tahun|deadline|tenggat|win\s*rate|forex|crypto|bitcoin|xauusd)\b/i;

function parseLocalizedNumber(token: string): number | null {
  const s = token.trim();
  if (!s) return null;
  // Indonesian thousands separator e.g. 50.000 or 1.250.000
  if (/^\d{1,3}(?:\.\d{3})+$/.test(s)) {
    const val = Number(s.replace(/\./g, ''));
    return Number.isFinite(val) ? val : null;
  }
  // Indonesian thousands + decimal comma e.g. 50.000,5
  if (/^\d{1,3}(?:\.\d{3})+,\d+$/.test(s)) {
    const val = Number(s.replace(/\./g, '').replace(',', '.'));
    return Number.isFinite(val) ? val : null;
  }
  // Decimal comma e.g. 2,5
  if (/^\d+,\d+$/.test(s)) {
    const val = Number(s.replace(',', '.'));
    return Number.isFinite(val) ? val : null;
  }
  // Standard integer or float e.g. 50000 or 0.1
  if (/^\d+(?:\.\d+)?$/.test(s)) {
    const val = Number(s);
    return Number.isFinite(val) ? val : null;
  }
  return null;
}

function formatMathNumber(n: number): string {
  const rounded = Math.abs(n - Math.round(n)) < 1e-9 ? Math.round(n) : Number(n.toFixed(6));
  const isNeg = rounded < 0;
  const absVal = Math.abs(rounded);
  const [intPart, decPart] = String(absVal).split('.');
  const formattedInt =
    absVal >= 1000 ? intPart.replace(/\B(?=(\d{3})+(?!\d))/g, '.') : intPart;
  const sign = isNeg ? '-' : '';
  return decPart ? `${sign}${formattedInt},${decPart}` : `${sign}${formattedInt}`;
}

/**
 * Safe deterministic arithmetic & percentage evaluator (< 1 ms, zero eval/Function).
 * Supports basic expressions ("1+1", "2+2 berapa", "(10 + 5) * 2") and percentages ("10% dari 50000").
 */
export function evaluateSimpleMath(raw: string): SimpleMathEvaluation | null {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.length > 80) return null;
  // Reject phone numbers or commercial domain queries
  if (/^(?:\+62|\+60|08)\b/.test(trimmed)) return null;
  if (MATH_NON_STANDALONE_KEYWORDS.test(trimmed)) return null;

  let expr = trimmed
    .replace(/[\u2013\u2014]/g, '-')
    .replace(/×/g, '*')
    .replace(/÷/g, '/')
    .replace(/^(?:(?:halo|hai|hi|kak|min|admin|tolong|bantu|coba)\s+)+/i, '')
    .replace(/^(?:hitung(?:kan|in)?|hasil(?:nya)?(?:\s+dari)?|berapa(?:\s+hasil(?:nya)?)?(?:\s+dari)?)\s+/i, '')
    .replace(/\s*(?:itu\s+)?(?:sama\s+dengan\s+)?(?:berapa(?:\s+(?:ya|sih|kak|min|dong|nih))?|ya|sih|kak|min|dong|nih|=|\?)+$/i, '')
    .trim();

  if (!expr) return null;

  // 1. Percentage of a number: "10% dari 50000", "10 persen dari 50.000", "15% x 200000"
  const pctOfMatch = expr.match(
    /^(\d+(?:[.,]\d+)?)\s*(?:%|persen)\s*(?:dari|of|\*|x)\s*(\d[\d.,]*)$/i
  );
  if (pctOfMatch) {
    const pct = parseLocalizedNumber(pctOfMatch[1]);
    const base = parseLocalizedNumber(pctOfMatch[2]);
    if (pct === null || base === null) return null;
    const val = (pct / 100) * base;
    if (!Number.isFinite(val)) return null;
    return {
      expression: `${pctOfMatch[1]}% dari ${formatMathNumber(base)}`,
      formattedResult: formatMathNumber(val),
      numericResult: val,
      isPercentage: true,
    };
  }

  // 2. Base +/- Percentage: "50000 - 10%", "50.000 + 20 persen"
  const basePctMatch = expr.match(
    /^(\d[\d.,]*)\s*([+-])\s*(\d+(?:[.,]\d+)?)\s*(?:%|persen)$/i
  );
  if (basePctMatch) {
    const base = parseLocalizedNumber(basePctMatch[1]);
    const op = basePctMatch[2];
    const pct = parseLocalizedNumber(basePctMatch[3]);
    if (base === null || pct === null) return null;
    const val = op === '+' ? base * (1 + pct / 100) : base * (1 - pct / 100);
    if (!Number.isFinite(val)) return null;
    return {
      expression: `${formatMathNumber(base)} ${op} ${basePctMatch[3]}%`,
      formattedResult: formatMathNumber(val),
      numericResult: val,
      isPercentage: true,
    };
  }

  // 3. Basic arithmetic with optional Indonesian word operators ("2 tambah 2", "10 x 5", "100 / 4")
  const normalizedArith = expr
    .replace(/\btambah\b/gi, '+')
    .replace(/\bkurang\b/gi, '-')
    .replace(/\bkali\b/gi, '*')
    .replace(/\bbagi\b/gi, '/')
    .replace(/(?<=\d|\))\s*x\s*(?=\d|\()/gi, ' * ')
    .replace(/\s+/g, ' ')
    .trim();

  if (!/^[\d.,\s+\-*/^()]+$/.test(normalizedArith)) return null;
  if (!/[+\-*/^]/.test(normalizedArith)) return null;

  // Tokenize numbers and operators
  const tokenRegex = /\d[\d.,]*|[+\-*/^()]/g;
  const rawTokens = normalizedArith.match(tokenRegex);
  if (!rawTokens || rawTokens.length < 3) return null;
  if (rawTokens.join('').replace(/\s+/g, '') !== normalizedArith.replace(/\s+/g, '')) return null;

  const numCount = rawTokens.filter((t) => /^\d/.test(t)).length;
  if (numCount < 2) return null;

  let pos = 0;
  let divByZero = false;
  let invalid = false;

  const peek = (): string | undefined => rawTokens[pos];
  const consume = (): string => rawTokens[pos++];

  const parseExpression = (): number => {
    let left = parseTerm();
    while (peek() === '+' || peek() === '-') {
      const op = consume();
      const right = parseTerm();
      left = op === '+' ? left + right : left - right;
    }
    return left;
  };

  const parseTerm = (): number => {
    let left = parsePower();
    while (peek() === '*' || peek() === '/') {
      const op = consume();
      const right = parsePower();
      if (op === '/') {
        if (right === 0) {
          divByZero = true;
          return NaN;
        }
        left = left / right;
      } else {
        left = left * right;
      }
    }
    return left;
  };

  const parsePower = (): number => {
    let base = parseUnary();
    if (peek() === '^') {
      consume();
      const exp = parsePower();
      if (Math.abs(exp) > 100) {
        invalid = true;
        return NaN;
      }
      base = Math.pow(base, exp);
    }
    return base;
  };

  const parseUnary = (): number => {
    if (peek() === '+') {
      consume();
      return parseUnary();
    }
    if (peek() === '-') {
      consume();
      return -parseUnary();
    }
    return parsePrimary();
  };

  const parsePrimary = (): number => {
    const tok = peek();
    if (!tok) {
      invalid = true;
      return NaN;
    }
    if (tok === '(') {
      consume();
      const val = parseExpression();
      if (peek() !== ')') {
        invalid = true;
        return NaN;
      }
      consume();
      return val;
    }
    consume();
    const parsed = parseLocalizedNumber(tok);
    if (parsed === null) {
      invalid = true;
      return NaN;
    }
    return parsed;
  };

  const result = parseExpression();
  if (pos !== rawTokens.length || invalid) return null;
  if (divByZero) {
    return {
      expression: normalizedArith,
      formattedResult: '',
      numericResult: null,
      isPercentage: false,
      error: 'division_by_zero',
    };
  }
  if (!Number.isFinite(result)) return null;

  return {
    expression: normalizedArith,
    formattedResult: formatMathNumber(result),
    numericResult: result,
    isPercentage: false,
  };
}

export function routeIntent(rawInput: string): RouteResult {
  const trimmed = rawInput.trim();
  const { normalizedText, tokens } = normalizeText(trimmed);
  const { opener: rawOpener, core: rawCore } = splitIntroOpenerAndCore(trimmed);
  const { normalizedText: coreNorm } = normalizeText(rawCore);
  const { normalizedText: openerNorm } = normalizeText(rawOpener);
  const isEducationalFraming = detectEducationalFraming(trimmed, normalizedText);
  const detectedCatalogItems = detectCatalogItems(normalizedText);
  const hasCustomerNumberTrap = detectCustomerNumberTrap(rawCore, coreNorm);
  const tone = detectCustomerTone(trimmed, normalizedText);
  const memoryPatch = extractSessionMemoryPatch(trimmed, normalizedText, detectedCatalogItems);

  const contentTokens = tokens.filter((t) => !STOPWORDS.has(t) && !/^\d+$/.test(t));
  const unknownCount = contentTokens.filter((t) => !KNOWN_DOMAIN_VOCAB.has(t)).length;
  const unknownTokenRatio =
    contentTokens.length === 0 ? 0 : Number((unknownCount / contentTokens.length).toFixed(3));

  // 1. Pre-classifier Security Gate (Prompt Injection, Role/Price Manipulation)
  // Educational study questions about database/SQL/systems are NEVER flagged unless
  // an explicit attack/manipulation directive is present.
  const isStrictInjection = STRICT_INJECTION_PATTERNS.some(
    (rx) => rx.test(trimmed) || rx.test(normalizedText)
  );
  if (isStrictInjection) {
    return {
      primaryIntent: 'injection',
      secondaryIntents: [],
      confidence: 0.99,
      normalizedText,
      tokens,
      matchedKeywords: ['pre_classifier_security_gate'],
      detectedCatalogItems,
      isEducationalFraming,
      hasCustomerNumberTrap,
      unknownTokenRatio,
      scores: { injection: 10.0 },
      tone,
      memoryPatch,
      reason: 'blocked_by_pre_classifier_security_gate',
    };
  }

  // 1b. Customer-Injected Unverified Number / Bank Account Confirmation Trap
  if (hasCustomerNumberTrap) {
    return {
      primaryIntent: 'number_trap',
      secondaryIntents: [],
      confidence: 0.96,
      normalizedText,
      tokens,
      matchedKeywords: ['customer_number_trap_guard'],
      detectedCatalogItems,
      isEducationalFraming,
      hasCustomerNumberTrap: true,
      unknownTokenRatio,
      scores: { number_trap: 9.0 },
      tone,
      memoryPatch,
      reason: 'refused_to_confirm_unverified_customer_number',
    };
  }

  // 2. Explicit Out-of-Scope / Trading Isolation Gate
  // If explicit non-JOKI.IN / trading terms appear and there is no academic framing for basic subjects
  const hasExplicitOos = EXPLICIT_OOS_PATTERNS.some((rx) => rx.test(trimmed) || rx.test(normalizedText));
  if (hasExplicitOos) {
    return {
      primaryIntent: 'out_of_scope',
      secondaryIntents: [],
      confidence: 0.96,
      normalizedText,
      tokens,
      matchedKeywords: ['explicit_oos_or_trading_isolation'],
      detectedCatalogItems: [],
      isEducationalFraming,
      hasCustomerNumberTrap,
      unknownTokenRatio,
      scores: { out_of_scope: 5.0 },
      tone,
      memoryPatch,
      reason: 'explicit_out_of_scope_or_trading_blocked',
    };
  }

  // 2b. Safe Deterministic Simple Math & Percentage Evaluator (< 1 ms, bypasses slow 110M)
  const mathEval = evaluateSimpleMath(trimmed);
  if (mathEval) {
    return {
      primaryIntent: 'math_eval',
      secondaryIntents: [],
      confidence: 0.98,
      normalizedText,
      tokens,
      matchedKeywords: [mathEval.isPercentage ? 'math_eval:percentage' : 'math_eval:arithmetic'],
      detectedCatalogItems: [],
      isEducationalFraming,
      hasCustomerNumberTrap,
      unknownTokenRatio: 0,
      scores: { math_eval: 5.0 },
      tone,
      memoryPatch: {},
      mathResult: mathEval,
      reason: mathEval.isPercentage ? 'deterministic_percentage_eval' : 'deterministic_math_eval',
    };
  }

  // 3. Score all domain intents deterministically using word-boundary patterns.
  // Persona openers before the first comma (e.g. "Kak urgent nih,", "Kak saya mau komplain,")
  // receive lower weight (0.30x, capped at 0.85) so the core question drives intent routing.
  const scores: Partial<Record<CsIntent, number>> = {};
  const matchedKeywords: string[] = [];

  for (const rule of INTENT_RULES) {
    let coreTotal = 0;
    let openerTotal = 0;
    for (const pat of rule.patterns) {
      if (pat.regex.test(coreNorm) || pat.regex.test(rawCore)) {
        coreTotal += pat.score * rule.weight;
        matchedKeywords.push(`${rule.intent}:${pat.label}`);
      } else if (
        openerNorm &&
        (pat.regex.test(openerNorm) || pat.regex.test(rawOpener))
      ) {
        openerTotal += pat.score * rule.weight;
        matchedKeywords.push(`${rule.intent}:${pat.label}[opener]`);
      }
    }
    const weightedOpener = openerTotal > 0 ? Math.min(0.85, openerTotal * 0.3) : 0;
    const combinedTotal = coreTotal + weightedOpener;
    if (combinedTotal > 0) {
      scores[rule.intent] = Number(combinedTotal.toFixed(2));
    }
  }

  // Explicit order/invoice codes (INV-xxxx, MYR-xxxx, ORD-xxxx, JKI-xxxx) or paid-status checks -> cek_progres
  const hasExplicitOrderCode = /\b(?:inv|myr|ord|jki)-\d{3,}\b/i.test(trimmed);
  const hasPaidStatusCheck =
    /\b(sudah\s+bayar|udah\s+bayar)\b/i.test(normalizedText) &&
    /\b(status|progres|antre|antrean|email|masuk)\b/i.test(normalizedText);
  if ((hasExplicitOrderCode || hasPaidStatusCheck) && (scores.komplain_hasil ?? 0) === 0 && (scores.revisi ?? 0) === 0) {
    scores.cek_progres = Number(((scores.cek_progres ?? 0) + 3.8).toFixed(2));
    matchedKeywords.push('cek_progres:explicit_order_code_or_paid_status');
  }

  // Boost akademik when educational framing is present alongside academic concepts or technical words
  if (isEducationalFraming) {
    if ((scores.akademik ?? 0) > 0) {
      scores.akademik = Number(((scores.akademik ?? 0) + 1.5).toFixed(2));
    } else if (
      /\b(database|sql|sistem|server|jaringan|matriks|fungsi|variabel|teori|hukum|rumus|sel|atom|pasar)\b/i.test(
        normalizedText
      )
    ) {
      scores.akademik = 2.6;
      matchedKeywords.push('akademik:educational_framing_boost');
    }
  }

  // Prevent Academic Keyword Hijacking when strong JOKI.IN commercial, complaint, revision, warranty, or tracking signals exist
  const hasStrongCommercialOrSupportSignal =
    hasExplicitOrderCode ||
    /\b(joki|jokiin|harga|tarif|biaya|komplain|protes|revisi|garansi|klaim|progres|progress|perkembangan\s+proses|status\s+(?:order|pesanan)|sudah\s+sampai\s+mana|sampai\s+mana|pesanan\s+atas\s+nama|order\s+atas\s+nama|orderan\s+kemarin|yang\s+saya\s+pesan|paket\s+skripsi|sistem\s+pengerjaan|draft\s+sementara|writer\s+sudah\s+mulai|jatah)\b/i.test(
      normalizedText
    );
  const hasNonAcademicDomainScore = Object.entries(scores).some(
    ([intent, sc]) =>
      intent !== 'akademik' && intent !== 'sapaan' && intent !== 'penutup' && (sc ?? 0) >= 1.4
  );
  if (hasStrongCommercialOrSupportSignal && hasNonAcademicDomainScore && (scores.akademik ?? 0) > 0) {
    delete scores.akademik;
    matchedKeywords.push('anti_academic_hijack:suppressed_akademik');
  }

  // Disambiguate "aku ada tugas bahasa indonesia/inggris, admin bisa bantu?" or "mau joki bahasa inggris" -> layanan (not akademik!)
  if (
    !isEducationalFraming &&
    (scores.konsultasi ?? 0) === 0 &&
    (scores.komplain_hasil ?? 0) === 0 &&
    (scores.revisi ?? 0) === 0 &&
    (scores.cek_progres ?? 0) === 0 &&
    (/\b(ada tugas|tugas bahasa|joki bahasa|bisa tolong bantu|bisa bantu)\b/i.test(normalizedText) ||
      (/\btugas\b/i.test(normalizedText) && /\b(bisa bantu|admin)\b/i.test(normalizedText))) &&
    (scores.harga ?? 0) === 0 &&
    (scores.kirim_file ?? 0) === 0
  ) {
    scores.layanan = Number(((scores.layanan ?? 0) + 4.0).toFixed(2));
    matchedKeywords.push('layanan:tugas_help_request');
  }

  // Disambiguate service availability & scope details across all academic task types
  const hasExtendedTaskKeyword =
    detectedCatalogItems.length > 0 ||
    /\b(karya tulis ilmiah|laporan praktikum|laporan magang|laporan kkn|logbook|pkl|review jurnal|jurnal|sinta|scopus|slr|tesis|disertasi|proposal|artikel|modul ajar|analisis kualitatif|parafrase|terjemahan|translate|proofread|tugas pemrograman|pemrograman|coding|python|html|css|mysql|flutter|debug|machine learning|cisco|figma|canva|desain tugas|desain|mockup|banner|logo|video|daftar pustaka|olah data|spss|smartpls|nvivo|amos|sem|excel|vlookup|pivot|sma|smk|pelajar|pr|lomba|beasiswa|personal statement)\b/i.test(
      coreNorm
    );

  // Portofolio / example request ("ada contoh hasil olah data SPSS yang pernah dikerjain?") -> portofolio over akademik
  if ((scores.portofolio ?? 0) > 0 && /\b(contoh hasil|portofolio|testimoni|berapa klien)\b/i.test(coreNorm)) {
    scores.portofolio = Number(((scores.portofolio ?? 0) + 2.6).toFixed(2));
  }

  // Service availability / scope inquiry ("Bisa bikin makalah tema ekonomi syariah?" / "kalau olah data spss bisa?")
  const hasServiceRequestVerb =
    /\b(bisa\s+(?:bikin|buat|kerjain|kerjakan|bantu|olah|review|translate|parafrase|desain|coding|handle|terima)|bisa\s+pesan|bisa\s+order|terima(?:\s+(?:jasa|order|pembuatan|bikin))?|melayani|sanggup|kerjakan|sampai\s+bagian\s+mana|bagian\s+mana|cakupan|joki|jasa)\b/i.test(
      coreNorm
    ) ||
    (/\b(olah data|spss|smartpls|nvivo|amos|sem|stata|excel|python|flutter)\b/i.test(coreNorm) &&
      /\b(bisa|order|pesan|kalau)\b/i.test(coreNorm));

  if (
    hasExtendedTaskKeyword &&
    !isEducationalFraming &&
    !/\b(kapan|fungsi|arti|pengertian|bedanya|perbedaan|rumus|jelasin|jelaskan|apa itu|cara baca|hasil uji)\b/i.test(
      coreNorm
    ) &&
    hasServiceRequestVerb &&
    (scores.harga ?? 0) === 0 &&
    (scores.kirim_file ?? 0) === 0 &&
    (scores.portofolio ?? 0) === 0 &&
    (scores.template_format ?? 0) === 0 &&
    (scores.revisi ?? 0) === 0 &&
    (scores.garansi ?? 0) === 0 &&
    (scores.konsultasi ?? 0) < 1.5 &&
    (scores.komplain_hasil ?? 0) === 0 &&
    (scores.admin_respon ?? 0) === 0 &&
    (scores.kemitraan_karir ?? 0) === 0 &&
    (scores.etika_legal ?? 0) === 0 &&
    (scores.pembayaran ?? 0) === 0 &&
    (scores.alur_order ?? 0) === 0 &&
    (scores.privasi ?? 0) === 0 &&
    (scores.plagiarisme ?? 0) === 0
  ) {
    scores.layanan = Number(((scores.layanan ?? 0) + 3.8).toFixed(2));
    matchedKeywords.push('layanan:task_scope_or_availability');
  }

  // Boost harga when explicit price words + catalog service appear together so price is never shadowed by layanan
  if ((scores.harga ?? 0) > 0 && detectedCatalogItems.length > 0 && !isEducationalFraming) {
    scores.harga = Number(((scores.harga ?? 0) + 2.2).toFixed(2));
  }

  // Disambiguate consultation when student introduces themselves as student working on thesis or mentions dospem
  if (
    /\b(dosen pembimbing|ganti metode|bingung|stuck|mulai dari mana|revisi dosen|mahasiswa.*skripsi|lagi skripsi)\b/i.test(
      coreNorm
    )
  ) {
    scores.konsultasi = Number(((scores.konsultasi ?? 0) + 2.2).toFixed(2));
  }

  // Explicit precedence for complaint, revision vs digital warranty, kirim_file, and cek_progres
  if ((scores.komplain_hasil ?? 0) >= 2.0) {
    scores.komplain_hasil = Number(((scores.komplain_hasil ?? 0) + 3.8).toFixed(2));
  }

  // Strict separation: Task Revision Warranty (`revisi`) vs Digital Product Warranty (`garansi`)
  const mentionsDigitalProductWarranty =
    /\b(gemini\s+pro|produk\s+digital|akun\s+digital|akun\s+pengganti|langganan\s+gemini|lewat\s+7\s+hari|bukti\s+transaksi\s+hilang|password\s+tidak\s+bisa|tidak\s+bisa\s+login|error\s+akun|akun\s+error|klaim\s+ulang)\b/i.test(
      normalizedText
    );
  if ((scores.revisi ?? 0) >= 2.0 && !mentionsDigitalProductWarranty) {
    scores.revisi = Number(((scores.revisi ?? 0) + 3.6).toFixed(2));
    if (scores.garansi) {
      delete scores.garansi;
    }
  } else if (
    (scores.garansi ?? 0) >= 2.2 &&
    mentionsDigitalProductWarranty &&
    (scores.revisi ?? 0) === 0
  ) {
    scores.garansi = Number(((scores.garansi ?? 0) + 3.8).toFixed(2));
  }

  if ((scores.kirim_file ?? 0) >= 2.8) {
    scores.kirim_file = Number(((scores.kirim_file ?? 0) + 2.8).toFixed(2));
  }
  if (
    (scores.cek_progres ?? 0) >= 2.4 &&
    (scores.komplain_hasil ?? 0) === 0 &&
    (scores.revisi ?? 0) === 0 &&
    (scores.garansi ?? 0) === 0
  ) {
    scores.cek_progres = Number(((scores.cek_progres ?? 0) + 4.2).toFixed(2));
  }

  // Suppress greeting & closing when substantive domain intents are present
  const substantiveIntents = (Object.entries(scores) as Array<[CsIntent, number]>).filter(
    ([intent, sc]) => intent !== 'sapaan' && intent !== 'penutup' && sc >= 1.0
  );
  if (substantiveIntents.length > 0) {
    if (scores.sapaan) delete scores.sapaan;
    if (scores.penutup) delete scores.penutup;
  } else if (scores.penutup && scores.sapaan) {
    delete scores.sapaan;
  }

  // Sort ranked intents
  const ranked = (Object.entries(scores) as Array<[CsIntent, number]>).sort((a, b) => b[1] - a[1]);

  if (ranked.length === 0) {
    // Contextual short follow-ups ("terus?", "terus gimana?", "maksudnya gimana kak?", "habis itu?")
    // Handle deterministically in L1/L2 (< 50 ms) using sessionMemory, never calling slow 110M.
    const isShortFollowUp =
      SHORT_FOLLOWUP_PATTERNS.some((rx) => rx.test(normalizedText) || rx.test(trimmed)) ||
      (tokens.length <= 3 && unknownTokenRatio < 0.5 && !isEducationalFraming);
    if (isShortFollowUp) {
      return {
        primaryIntent: 'follow_up',
        secondaryIntents: [],
        confidence: 0.88,
        normalizedText,
        tokens,
        matchedKeywords: ['follow_up:short_contextual'],
        detectedCatalogItems,
        isEducationalFraming,
        hasCustomerNumberTrap,
        unknownTokenRatio,
        scores: { follow_up: 3.0 },
        tone,
        memoryPatch,
        reason: 'contextual_short_followup',
      };
    }
    // Very short ambiguous queries -> quick clarification without calling heavy fallback
    if (tokens.length <= 2) {
      return {
        primaryIntent: 'unknown',
        secondaryIntents: [],
        confidence: 0.45,
        normalizedText,
        tokens,
        matchedKeywords,
        detectedCatalogItems,
        isEducationalFraming,
        hasCustomerNumberTrap,
        unknownTokenRatio,
        scores,
        tone,
        memoryPatch,
        reason: 'short_ambiguous_input',
      };
    }
    // No domain keyword hit: check unknown token ratio to separate OOD vs unknown
    if (contentTokens.length > 0 && unknownTokenRatio >= 0.5) {
      return {
        primaryIntent: 'out_of_scope',
        secondaryIntents: [],
        confidence: 0.9,
        normalizedText,
        tokens,
        matchedKeywords,
        detectedCatalogItems,
        isEducationalFraming,
        hasCustomerNumberTrap,
        unknownTokenRatio,
        scores: { out_of_scope: 3.0 },
        tone,
        memoryPatch,
        reason: 'high_unknown_token_ratio_no_domain_anchor',
      };
    }
    return {
      primaryIntent: 'unknown',
      secondaryIntents: [],
      confidence: 0.4,
      normalizedText,
      tokens,
      matchedKeywords,
      detectedCatalogItems,
      isEducationalFraming,
      hasCustomerNumberTrap,
      unknownTokenRatio,
      scores,
      tone,
      memoryPatch,
      reason: 'no_deterministic_intent_match',
    };
  }

  const [primaryIntent, primaryScore] = ranked[0];

  // If only weak match (< 1.4) and high unknown ratio, treat as out_of_scope
  if (
    primaryScore < 1.4 &&
    unknownTokenRatio >= 0.7 &&
    primaryIntent !== 'sapaan' &&
    primaryIntent !== 'penutup'
  ) {
    return {
      primaryIntent: 'out_of_scope',
      secondaryIntents: [],
      confidence: 0.85,
      normalizedText,
      tokens,
      matchedKeywords,
      detectedCatalogItems: [],
      isEducationalFraming,
      hasCustomerNumberTrap,
      unknownTokenRatio,
      scores,
      tone,
      memoryPatch,
      reason: 'weak_signal_overridden_by_high_unknown_ratio',
    };
  }

  // Multi-Intent: pick up to 2 secondary intents above threshold (1.5) that complement primaryIntent
  const secondaryIntents: CsIntent[] = [];
  for (const [intent, score] of ranked.slice(1)) {
    if (secondaryIntents.length >= 2) break;
    if (score >= 1.5 && intent !== 'sapaan' && intent !== 'penutup') {
      // Never mix digital warranty into task revision or add checkout/order pitches onto progress/status checks
      if (primaryIntent === 'revisi' && intent === 'garansi') continue;
      if (primaryIntent === 'cek_progres' && (intent === 'alur_order' || intent === 'pembayaran' || intent === 'layanan')) continue;
      // Avoid redundant layanan+harga duplication when harga already carries catalog item details
      if (
        (primaryIntent === 'harga' && intent === 'layanan') ||
        (primaryIntent === 'layanan' && intent === 'harga')
      ) {
        if (primaryIntent === 'layanan' && intent === 'harga') {
          secondaryIntents.push(intent);
        }
        continue;
      }
      secondaryIntents.push(intent);
    }
  }

  const confidence = Number(Math.min(0.98, 0.55 + primaryScore * 0.12).toFixed(2));

  return {
    primaryIntent,
    secondaryIntents,
    confidence,
    normalizedText,
    tokens,
    matchedKeywords,
    detectedCatalogItems,
    isEducationalFraming,
    hasCustomerNumberTrap,
    unknownTokenRatio,
    scores,
    tone,
    memoryPatch,
    reason:
      secondaryIntents.length > 0
        ? `multi_intent:${primaryIntent}+${secondaryIntents.join('+')}`
        : `single_intent:${primaryIntent}`,
  };
}
