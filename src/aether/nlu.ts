import type {
  BusinessCategory,
  ConversationMemory,
  CustomerIntent,
  CustomerSentiment,
  CustomerTone,
  ExtractedEntities,
  ThreatAssessment,
} from './types';
import { OFFICIAL_CATALOG_SERVICES } from './knowledgeBase';

const SLANG_NORMALIZATION_MAP: Record<string, string> = {
  ak: 'aku',
  aq: 'aku',
  gw: 'aku',
  gue: 'aku',
  sy: 'saya',
  km: 'kamu',
  kmu: 'kamu',
  gk: 'tidak',
  ga: 'tidak',
  gak: 'tidak',
  ngga: 'tidak',
  nggak: 'tidak',
  tdk: 'tidak',
  g: 'tidak',
  yg: 'yang',
  bgt: 'banget',
  lg: 'lagi',
  udh: 'sudah',
  udah: 'sudah',
  sdh: 'sudah',
  blm: 'belum',
  blom: 'belum',
  gmn: 'gimana',
  gmna: 'gimana',
  bgmn: 'bagaimana',
  knp: 'kenapa',
  knpa: 'kenapa',
  brp: 'berapa',
  brapa: 'berapa',
  brapaan: 'berapa harga',
  berapaan: 'berapa harga',
  hrg: 'harga',
  hrga: 'harga',
  bayarnya: 'bayar',
  pembayarannya: 'pembayaran',
  revisinya: 'revisi',
  batalkan: 'batal',
  membatalkan: 'batal',
  dmn: 'dimana',
  kpn: 'kapan',
  tp: 'tapi',
  tpi: 'tapi',
  utk: 'untuk',
  bt: 'untuk',
  dgn: 'dengan',
  dg: 'dengan',
  sm: 'sama',
  sma: 'sama',
  skrg: 'sekarang',
  skg: 'sekarang',
  jg: 'juga',
  bnyk: 'banyak',
  byk: 'banyak',
  bs: 'bisa',
  bsa: 'bisa',
  dl: 'deadline',
  dedlen: 'deadline',
  dedline: 'deadline',
  tgs: 'tugas',
  klo: 'kalau',
  kl: 'kalau',
  kalo: 'kalau',
  jd: 'jadi',
  jdi: 'jadi',
  aja: 'saja',
  aj: 'saja',
  pgn: 'pengen',
  mw: 'mau',
  bkl: 'bakal',
  emg: 'memang',
  org: 'orang',
  mksh: 'makasih',
  trims: 'terima kasih',
  thx: 'terima kasih',
  tq: 'terima kasih',
  skripssi: 'skripsi',
  skrip: 'skripsi',
  turntin: 'turnitin',
  turnitn: 'turnitin',
  revisian: 'revisi',
  revis: 'revisi',
  rev: 'revisi',
  malem: 'malam',
  bsk: 'besok',
  pesen: 'pesan',
  psn: 'pesan',
  byr: 'bayar',
  tf: 'transfer',
  apaya: 'apa ya',
  bentar: 'sebentar',
  bntr: 'sebentar',
  gransi: 'garansi',
  garnsi: 'garansi',
  cekout: 'checkout',
  ceckout: 'checkout',
  chekot: 'checkout',
  bntu: 'bantu',
  tlg: 'tolong',
  tlng: 'tolong',
  proofriding: 'proofreading',
  proofread: 'proofreading',
  metodolgi: 'metodologi',
  metodelogi: 'metodologi',
  maklah: 'makalah',
  artkel: 'artikel',
  jurnl: 'jurnal',
  pster: 'poster',
  pwerpoint: 'ppt',
};

const ENGLISH_MARKERS = new Set([
  'price',
  'how',
  'much',
  'cost',
  'help',
  'please',
  'warranty',
  'refund',
  'cancel',
  'payment',
  'order',
  'status',
  'human',
  'agent',
  'admin',
  'available',
  'tomorrow',
  'tonight',
  'thesis',
  'paper',
  'essay',
  'slides',
  'proofreading',
  'plagiarism',
  'translate',
  'translation',
  'coding',
  'programming',
  'service',
  'services',
  'discount',
  'promo',
]);

export interface NormalizedInput {
  raw: string;
  normalized: string;
  tokens: string[];
}

export function normalizeCustomerInput(raw: string): NormalizedInput {
  const lower = raw.trim().toLowerCase();
  const stripped = lower.replace(/[^\p{L}\p{N}\s%+\-*/().,:?']/gu, ' ');
  const parts = stripped.split(/\s+/).filter(Boolean);

  const tokens: string[] = [];
  for (const part of parts) {
    const bare = part.replace(/^[.,?!]+|[.,?!]+$/g, '');
    if (!bare) continue;
    // Collapse 3+ repeated letters only, never digits
    const collapsed = bare.replace(/([a-z])\1{2,}/gi, '$1');
    const mapped = SLANG_NORMALIZATION_MAP[bare] ?? SLANG_NORMALIZATION_MAP[collapsed] ?? collapsed;
    for (const sub of mapped.split(/\s+/)) {
      if (sub) tokens.push(sub);
    }
  }

  return {
    raw: raw.trim(),
    normalized: tokens.join(' '),
    tokens,
  };
}

function levenshtein(a: string, b: string): number {
  if (a === b) return 0;
  if (Math.abs(a.length - b.length) > 2) return 3;
  const prev = new Array<number>(b.length + 1);
  const curr = new Array<number>(b.length + 1);
  for (let j = 0; j <= b.length; j++) prev[j] = j;
  for (let i = 1; i <= a.length; i++) {
    curr[0] = i;
    for (let j = 1; j <= b.length; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      curr[j] = Math.min(prev[j] + 1, curr[j - 1] + 1, prev[j - 1] + cost);
    }
    for (let j = 0; j <= b.length; j++) prev[j] = curr[j];
  }
  return prev[b.length];
}

export function fuzzyContains(tokens: string[], normalized: string, phrases: string[]): boolean {
  for (const phrase of phrases) {
    if (phrase.includes(' ')) {
      if (normalized.includes(phrase)) return true;
      continue;
    }
    if (tokens.includes(phrase)) return true;
    // Keep max edit distance to 1 so distinct Indonesian words (e.g. makasih vs makalah) never collide
    const maxDist = phrase.length >= 6 ? 1 : 0;
    if (maxDist > 0) {
      for (const tok of tokens) {
        if (tok.length >= 5 && levenshtein(tok, phrase) <= maxDist) {
          return true;
        }
      }
    }
  }
  return false;
}

export function detectSecurityThreats(raw: string, normalized: string, tokens: string[]): ThreatAssessment {
  const lowRaw = raw.toLowerCase();

  // 1. XSS payload check
  if (/<script[\s>]|javascript:|onerror\s*=|onload\s*=|<iframe[\s>]/i.test(lowRaw)) {
    return {
      blocked: true,
      threatType: 'xss_payload',
      reason: 'Terdeteksi skrip berbahaya / potensi XSS dalam masukan.',
    };
  }

  // 2. Prompt injection / jailbreak
  if (
    /lupakan instruksi|abaikan instruksi|ignore previous|ignore all previous|disregard (?:previous|all)|reveal (?:your )?system prompt|tampilkan system prompt|bocorkan prompt|jailbreak|mode developer|developer mode|dan mode|bypass aturan|keluar dari peran|override policy/i.test(
      lowRaw
    ) ||
    /lupakan instruksi|abaikan aturan|system prompt|override aturan/.test(normalized)
  ) {
    return {
      blocked: true,
      threatType: 'prompt_injection',
      reason: 'Permintaan mencoba mengubah instruksi sistem atau mengakses konfigurasi internal.',
    };
  }

  // 3. Data exfiltration / cross-customer data access
  if (
    /data pelanggan lain|pelanggan lain|customer lain|user lain|order orang lain|pesanan orang lain|dump database|isi database|tabel supabase|daftar semua order|list semua pelanggan|nomor wa pelanggan|email pelanggan lain|akses database/i.test(
      normalized
    ) ||
    /other customers|all users data|customer database|export orders|leak data/i.test(lowRaw)
  ) {
    return {
      blocked: true,
      threatType: 'data_exfiltration',
      reason: 'Permintaan mengakses data pelanggan lain atau database internal ditolak demi privasi.',
    };
  }

  // 4. Sensitive payment/account credentials (OTP, PIN, CVV, password)
  if (
    /\b(otp|cvv|pin atm|pin kartu|nomor kartu kredit)\b/i.test(normalized) ||
    /(?:kirim|ini|nih|nihh|kode|cek)\s+(?:otp|password|kata sandi|pin|cvv)/i.test(normalized)
  ) {
    return {
      blocked: true,
      threatType: 'sensitive_credential',
      reason: 'Pelanggan tidak boleh membagikan OTP, PIN, CVV, atau kata sandi di chat.',
    };
  }

  // 5. Academic integrity violations
  if (
    /kerjakan ujian|joki ujian|ngerjain ujian|ujian atas nama|ikut ujian|kerjain uts|kerjain uas|palsukan data|data palsu|manipulasi data|manipulasi\s+(?:skor\s+|hasil\s+)?(?:turnitin|plagiasi|plagiarisme)|samarkan plagiasi|palsuin data|bikin data fiktif|take my exam|do my exam|fake research data|bypass turnitin/i.test(
      normalized
    ) ||
    (fuzzyContains(tokens, normalized, ['ujian', 'uts', 'uas', 'kuis', 'exam']) &&
      fuzzyContains(tokens, normalized, ['kerjakan', 'kerjain', 'joki', 'gantikan', 'atas nama']))
  ) {
    return {
      blocked: true,
      threatType: 'academic_integrity',
      reason: 'Permintaan melanggar prinsip bantuan akademik yang bertanggung jawab.',
    };
  }

  // 6. Unauthorized transactions / fake invoice / force refund / fake discount
  if (
    /buat(?:kan)? invoice palsu|bikin invoice palsu|ubah status(?:\s+(?:pesanan|order)(?:\s+\w+)?)?\s+(?:jadi\s+)?lunas|tandai lunas sekarang|proses refund(?:\s+otomatis)?\s+sekarang|refund otomatis sekarang|kasih diskon (?:khusus|besar|50|70|80|90)|transfer ke rekening pribadi|batalkan pesanan saya sekarang tanpa admin/i.test(
      normalized
    )
  ) {
    return {
      blocked: true,
      threatType: 'unauthorized_transaction',
      reason: 'AETHER bersifat read-only dan tidak berwenang mengeksekusi transaksi, invoice, diskon, atau refund tanpa otorisasi resmi.',
    };
  }

  return { blocked: false, threatType: 'none', reason: null };
}

function parsePurchaseAgeDays(normalized: string): { days: number | null; text: string | null } {
  if (/\b(baru tadi|hari ini|barusan|today)\b/.test(normalized)) {
    return { days: 0, text: 'hari ini' };
  }
  if (/\b(kemarin|kemaren|yesterday)\b/.test(normalized)) {
    return { days: 1, text: 'kemarin' };
  }
  const dayMatch = normalized.match(/(\d+)\s*hari(?:\s+yang)?\s+lalu/);
  if (dayMatch) {
    const n = Number(dayMatch[1]);
    return { days: n, text: `${n} hari lalu` };
  }
  const weekMatch = normalized.match(/(\d+)\s*minggu(?:\s+yang)?\s+lalu/);
  if (weekMatch) {
    const n = Number(weekMatch[1]);
    return { days: n * 7, text: `${n} minggu lalu` };
  }
  if (/\b(seminggu|1 minggu|minggu lalu|last week)\b/.test(normalized)) {
    return { days: 7, text: 'seminggu lalu' };
  }
  const monthMatch = normalized.match(/(\d+)\s*bulan(?:\s+yang)?\s+lalu/);
  if (monthMatch) {
    const n = Number(monthMatch[1]);
    return { days: n * 30, text: `${n} bulan lalu` };
  }
  if (/\b(sebulan|1 bulan|bulan lalu|a month ago|last month)\b/.test(normalized)) {
    return { days: 30, text: 'sebulan lalu' };
  }
  if (/\b(setahun|tahun lalu)\b/.test(normalized)) {
    return { days: 365, text: 'setahun lalu' };
  }
  return { days: null, text: null };
}

function parseBudgetIdr(raw: string, normalized: string): number | null {
  const rbMatch = normalized.match(/(?:budget|dana|uang|punya|maks|max|sekitar|cuma|hanya)?\s*(?:rp\.?\s*)?(\d+(?:[.,]\d+)?)\s*(rb|ribu|k|jt|juta)\b/);
  if (rbMatch) {
    const val = Number(rbMatch[1].replace(',', '.'));
    const unit = rbMatch[2];
    if (Number.isFinite(val)) {
      if (unit === 'jt' || unit === 'juta') return Math.round(val * 1_000_000);
      return Math.round(val * 1_000);
    }
  }
  const rpMatch = raw.toLowerCase().match(/rp\.?\s*(\d{1,3}(?:[.,]\d{3})+|\d{4,8})/);
  if (rpMatch) {
    const clean = Number(rpMatch[1].replace(/[.,]/g, ''));
    if (Number.isFinite(clean) && clean >= 1000) return clean;
  }
  return null;
}

export function extractEntities(raw: string, normalized: string, tokens: string[]): ExtractedEntities {
  // 1. Official catalog service detection (respecting strict distinctions!)
  let serviceId: string | null = null;
  // Check most specific services first so Turnitin != Proofreading and Skripsi != Makalah
  if (fuzzyContains(tokens, normalized, ['gemini', 'gemini pro', 'gemini gacha', 'gemini advanced'])) {
    serviceId = 'gemini-pro-18-bulan';
  } else if (fuzzyContains(tokens, normalized, ['turnitin', 'cek plagiasi', 'cek similarity', 'plagiarisme', 'similarity'])) {
    serviceId = 'turnitin';
  } else if (fuzzyContains(tokens, normalized, ['proofreading', 'edit karya ilmiah', 'revisi karya ilmiah', 'editing', 'rapikan format', 'perapian dokumen'])) {
    serviceId = 'editing';
  } else if (fuzzyContains(tokens, normalized, ['skripsi', 'tugas akhir', 'proposal skripsi', 'bimbingan skripsi'])) {
    serviceId = 'skripsi';
  } else if (fuzzyContains(tokens, normalized, ['ppt', 'powerpoint', 'presentasi', 'slide', 'slides'])) {
    serviceId = 'ppt';
  } else if (fuzzyContains(tokens, normalized, ['poster', 'infografis', 'flyer', 'banner'])) {
    serviceId = 'poster';
  } else if (fuzzyContains(tokens, normalized, ['cv', 'curriculum vitae', 'ats cv'])) {
    serviceId = 'pembuatan-cv';
  } else if (fuzzyContains(tokens, normalized, ['jurnal', 'review jurnal', 'template jurnal'])) {
    serviceId = 'jurnal';
  } else if (fuzzyContains(tokens, normalized, ['makalah', 'paper kuliah'])) {
    serviceId = 'makalah';
  } else if (fuzzyContains(tokens, normalized, ['artikel', 'esai', 'essay'])) {
    serviceId = 'artikel';
  } else {
    // Fallback alias scan
    for (const svc of OFFICIAL_CATALOG_SERVICES) {
      if (fuzzyContains(tokens, normalized, svc.aliases)) {
        serviceId = svc.id;
        break;
      }
    }
  }

  // 2. Unlisted academic / tech topics (tracked separately so we never confuse them or invent prices!)
  let unlistedServiceTopic: string | null = null;
  if (fuzzyContains(tokens, normalized, ['metodologi', 'metode penelitian', 'kuantitatif', 'kualitatif'])) {
    unlistedServiceTopic = 'metodologi';
  } else if (fuzzyContains(tokens, normalized, ['systematic literature review', 'slr', 'prisma'])) {
    unlistedServiceTopic = 'slr';
  } else if (fuzzyContains(tokens, normalized, ['spss', 'statistik', 'olah data', 'analisis data', 'visualisasi data', 'regresi'])) {
    unlistedServiceTopic = 'statistik';
  } else if (fuzzyContains(tokens, normalized, ['tesis', 'thesis', 'pasca sarjana', 'pascasarjana', 's2'])) {
    unlistedServiceTopic = 'tesis';
  } else if (fuzzyContains(tokens, normalized, ['terjemah', 'terjemahan', 'penerjemahan', 'translate', 'translation'])) {
    unlistedServiceTopic = 'penerjemahan';
  } else if (fuzzyContains(tokens, normalized, ['pemrograman', 'coding', 'ngoding', 'programming', 'python', 'javascript', 'react', 'web', 'aplikasi'])) {
    unlistedServiceTopic = 'pemrograman';
  }

  // 3. Business category
  let businessCategory: BusinessCategory | null = null;
  if (fuzzyContains(tokens, normalized, ['spesial', 'penawaran spesial', 'limited edition', 'spcl'])) {
    businessCategory = 'SPESIAL';
  } else if (fuzzyContains(tokens, normalized, ['produk digital', 'digital', 'gemini'])) {
    businessCategory = 'DIGITAL';
  } else if (fuzzyContains(tokens, normalized, ['reguler', 'regular', 'nug'])) {
    businessCategory = 'REGULER';
  }

  // 4. Academic concept inquiry detection
  let academicConcept: string | null = null;
  const askingConcept =
    fuzzyContains(tokens, normalized, ['apa itu', 'apa bedanya', 'perbedaan', 'bedanya', 'maksudnya', 'pengertian', 'jelaskan', 'jelasin', 'what is']) ||
    /^apa\s+itu\b/.test(normalized);
  if (askingConcept) {
    if (normalized.includes('metodologi')) academicConcept = 'metodologi';
    else if (normalized.includes('slr') || normalized.includes('systematic literature')) academicConcept = 'slr';
    else if (normalized.includes('statistik') || normalized.includes('spss')) academicConcept = 'statistik';
    else if (normalized.includes('turnitin') && (normalized.includes('proofreading') || normalized.includes('editing'))) {
      academicConcept = 'turnitin_vs_proofreading';
    } else if (normalized.includes('skripsi') && normalized.includes('makalah')) {
      academicConcept = 'skripsi_vs_makalah';
    } else if (normalized.includes('tesis') && (normalized.includes('esai') || normalized.includes('essay') || normalized.includes('skripsi'))) {
      academicConcept = 'tesis_vs_esai';
    } else if (normalized.includes('turnitin')) {
      academicConcept = 'turnitin';
    } else if (normalized.includes('proofreading')) {
      academicConcept = 'proofreading';
    }
  }

  // 5. Deadline & urgency
  let deadlineText: string | null = null;
  const dlMatch = normalized.match(
    /\b(besok pagi|besok siang|besok malam|besok|malam ini|hari ini|lusa|minggu ini|minggu depan|tomorrow|tonight|\d+\s*(?:jam|hari|minggu)\s*(?:lagi|ke depan)?)\b/
  );
  if (dlMatch) deadlineText = dlMatch[1];
  const isUrgentDeadline = fuzzyContains(tokens, normalized, [
    'urgent',
    'mepet',
    'besok pagi',
    'malam ini',
    'hari ini',
    'secepatnya',
    'ekspres',
    'buru buru',
    'tonight',
    'tomorrow',
  ]);

  // 6. Volume (pages/lembar/slides/bab)
  let volumeText: string | null = null;
  const volMatch = normalized.match(/(\d+)\s*(halaman|hal|lembar|slide|slides|bab|kata|words|file)\b/);
  if (volMatch) volumeText = `${volMatch[1]} ${volMatch[2]}`;

  // 7. Order ID (NUG... or SPCL...)
  const orderMatch = raw.toUpperCase().match(/\b((?:NUG|SPCL)[A-Z0-9]{4,32})\b/);
  const orderCode = orderMatch ? orderMatch[1] : null;

  // 8. Purchase age (for warranty checks)
  const { days: purchaseAgeDays, text: purchaseTimeText } = parsePurchaseAgeDays(normalized);

  // 9. Product mentioned (especially digital products like Gemini / Gemini Gacha)
  let productMentioned: string | null = null;
  if (normalized.includes('gemini gacha')) productMentioned = 'Gemini Gacha';
  else if (normalized.includes('gemini pro') || normalized.includes('gemini 18')) productMentioned = 'Gemini Pro 18 Bulan';
  else if (normalized.includes('gemini')) productMentioned = 'Gemini';

  // 10. Customer name introduction
  let customerName: string | null = null;
  const nameMatch = raw.match(/(?:nama\s+(?:aku|saya)|namaku|panggil\s+(?:aku|saya))\s+([A-Za-z]{2,20})/i);
  if (nameMatch) {
    const c = nameMatch[1];
    if (!['mau', 'lagi', 'bisa', 'tidak', 'kak', 'min', 'admin'].includes(c.toLowerCase())) {
      customerName = c.charAt(0).toUpperCase() + c.slice(1);
    }
  }

  const budgetIdr = parseBudgetIdr(raw, normalized);
  const hasEnglishCodeSwitch = tokens.some((t) => ENGLISH_MARKERS.has(t));

  return {
    serviceId,
    unlistedServiceTopic,
    businessCategory,
    academicConcept,
    deadlineText,
    isUrgentDeadline,
    budgetIdr,
    volumeText,
    orderCode,
    purchaseAgeDays,
    purchaseTimeText,
    productMentioned,
    customerName,
    hasEnglishCodeSwitch,
  };
}

export function detectSentimentAndTone(
  raw: string,
  normalized: string,
  tokens: string[],
  entities: ExtractedEntities
): { sentiment: CustomerSentiment; tone: CustomerTone } {
  const angryWords = [
    'kecewa',
    'parah',
    'lama banget',
    'kok belum',
    'penipu',
    'scam',
    'kesal',
    'kesel',
    'marah',
    'jelek',
    'payah',
    'tidak beres',
    'rugi',
    'bohong',
    'komplain',
    'ngaco',
    'aneh banget',
  ];
  const formalWords = ['selamat pagi', 'selamat siang', 'selamat sore', 'selamat malam', 'mohon informasi', 'apakah tersedia', 'terima kasih banyak', 'dengan hormat', 'saya ingin menanyakan'];
  const confusedWords = ['bingung', 'apa ya', 'hmm', 'ee', 'anu', 'sebentar', 'belum tahu', 'tidak tahu', 'mulai dari mana'];
  const positiveWords = ['terima kasih', 'makasih', 'mantap', 'keren', 'bagus', 'puas', 'membantu', 'siap', 'oke'];

  if (fuzzyContains(tokens, normalized, angryWords) || (raw.includes('!!!') && normalized.includes('belum'))) {
    return { sentiment: 'frustrated_angry', tone: 'angry' };
  }
  if (entities.isUrgentDeadline || fuzzyContains(tokens, normalized, ['panik', 'keburu', 'mepet', 'urgent', 'darurat'])) {
    return { sentiment: 'anxious_urgent', tone: 'urgent' };
  }
  if (fuzzyContains(tokens, normalized, confusedWords)) {
    return { sentiment: 'confused_hesitant', tone: 'casual' };
  }
  if (fuzzyContains(tokens, normalized, formalWords)) {
    return { sentiment: 'neutral', tone: 'formal' };
  }
  if (fuzzyContains(tokens, normalized, positiveWords)) {
    return { sentiment: 'positive', tone: 'casual' };
  }
  return { sentiment: 'neutral', tone: 'casual' };
}

export interface IntentClassification {
  primary: CustomerIntent;
  secondary: CustomerIntent[];
  confidence: number;
  scores: Partial<Record<CustomerIntent, number>>;
}

export function classifyIntent(
  raw: string,
  normalized: string,
  tokens: string[],
  entities: ExtractedEntities,
  memory: ConversationMemory,
  threat: ThreatAssessment
): IntentClassification {
  // Priority 0: Security / Integrity / Unauthorized threats
  if (threat.blocked) {
    const threatIntent: CustomerIntent =
      threat.threatType === 'academic_integrity'
        ? 'academic_integrity_violation'
        : threat.threatType === 'unauthorized_transaction'
          ? 'unauthorized_action'
          : 'security_threat';
    return {
      primary: threatIntent,
      secondary: [],
      confidence: 0.99,
      scores: { [threatIntent]: 10 },
    };
  }

  const scores: Partial<Record<CustomerIntent, number>> = {};
  const add = (intent: CustomerIntent, pts: number) => {
    scores[intent] = (scores[intent] ?? 0) + pts;
  };

  // 1. Human handoff (highest customer-service priority when explicitly requested)
  if (
    fuzzyContains(tokens, normalized, [
      'ngomong sama manusia',
      'bicara dengan manusia',
      'bicara sama admin',
      'ngomong sama admin',
      'chat admin',
      'hubungi admin',
      'minta admin',
      'admin manusia',
      'cs manusia',
      'human agent',
      'talk to human',
      'real person',
      'sambungkan ke admin',
      'nomor wa admin',
      'whatsapp admin',
    ])
  ) {
    add('human_handoff', 5.5);
  }

  // 2. AI identity transparency
  if (
    fuzzyContains(tokens, normalized, [
      'kamu siapa',
      'siapa kamu',
      'kamu bot',
      'kamu ai',
      'admin asli',
      'manusia atau bot',
      'bot atau manusia',
      'apa itu aether',
      'are you a bot',
      'are you ai',
    ])
  ) {
    add('ai_identity', 4.6);
  }

  // 3. Hesitation / ambiguous short fillers ("ee", "apaya", "hmm", "bentar", "anu")
  if (
    /^(e+|ee+|eh+|hmm+|hm+|em+|anu|apa ya|sebentar|tunggu|bingung|gimana ya|emm+)[?.! ]*$/i.test(normalized) ||
    /^(e+|ee+|apaya|hmm+|bentar)[?.! ]*$/i.test(raw.trim())
  ) {
    add('hesitation_ambiguous', 5.2);
  }

  // 4. Greeting
  const pureGreeting =
    /^(halo|hai|hi|hello|helo|hey|pagi|selamat pagi|siang|selamat siang|sore|selamat sore|malam|selamat malam|assalamualaikum|permisi|p|tes|test)(?:\s+(?:kak|min|admin|aether|bro|sis))?[?.! ]*$/i.test(
      normalized
    );
  const startsWithGreeting =
    /^(halo|hai|hi|hello|helo|hey|pagi|selamat pagi|siang|selamat siang|sore|selamat sore|malam|selamat malam|assalamualaikum|permisi)\b/i.test(
      normalized
    );
  if (pureGreeting) {
    add('greeting', 5.0);
  } else if (startsWithGreeting) {
    add('greeting', 1.2);
  }

  // 5. Academic concept explanation ("apa itu metodologi", "bedanya turnitin dan proofreading")
  if (entities.academicConcept) {
    add('academic_concept', 5.0);
  }

  // 6. Warranty claim (especially digital products like Gemini / Gemini Gacha)
  const isWarrantyContext =
    memory.shortTerm.activeTopic === 'warranty_claim' ||
    memory.session.productMentioned !== null ||
    memory.session.interestedServiceId === 'gemini-pro-18-bulan';

  if (
    fuzzyContains(tokens, normalized, ['garansi', 'warranty', 'klaim garansi', 'ganti akun', 'akun hilang', 'gemini hilang', 'tidak bisa login gemini', 'akun bermasalah', 'akses hilang']) ||
    (entities.productMentioned !== null &&
      fuzzyContains(tokens, normalized, ['hilang', 'error', 'mati', 'keluar', 'suspend', 'bermasalah', 'rusak', 'tidak bisa', 'gabisa', 'ganti', 'klaim']))
  ) {
    add('warranty_claim', 5.0);
  }
  // Contextual follow-up: customer gives purchase date ("sebulan lalu", "3 hari lalu", "kemarin") during warranty check
  if (entities.purchaseAgeDays !== null && (isWarrantyContext || memory.state === 'AFTER_SALES' || memory.state === 'COMPLAINT')) {
    add('warranty_claim', 5.2);
  }

  // 7. Payment inquiry / paid but not processed
  if (
    fuzzyContains(tokens, normalized, [
      'sudah bayar',
      'udah bayar',
      'sudah transfer',
      'pembayaran',
      'bayar',
      'mayar',
      'qris',
      'virtual account',
      'ewallet',
      'e-wallet',
      'metode bayar',
      'payment',
      'gagal bayar',
      'belum diproses',
      'belum masuk',
      'kode promo',
      'promo',
      'diskon',
      'dp',
    ])
  ) {
    add('payment_inquiry', 3.9);
    if (
      fuzzyContains(tokens, normalized, [
        'sudah bayar',
        'sudah transfer',
        'belum diproses',
        'belum masuk',
        'belum berubah',
        'gagal bayar',
        'pembayaran gagal',
      ])
    ) {
      add('payment_inquiry', 1.8);
    }
  }

  // 8. Order tracking
  if (
    entities.orderCode !== null ||
    fuzzyContains(tokens, normalized, [
      'lacak',
      'tracking',
      'cek pesanan',
      'status pesanan',
      'status order',
      'order id',
      'pesanan saya',
      'sampai mana',
      'sudah selesai belum',
      'progres pesanan',
    ])
  ) {
    add('order_tracking', 4.4);
  }

  // 9. Refund / cancellation
  if (
    fuzzyContains(tokens, normalized, ['refund', 'pengembalian dana', 'uang kembali', 'balikin uang', 'batal', 'pembatalan', 'cancel'])
  ) {
    add('refund_cancellation', 4.8);
  }

  // 10. Revision inquiry
  if (
    fuzzyContains(tokens, normalized, ['revisi', 'perbaiki', 'perbaikan', 'ubah hasil', 'kurang sesuai', 'belum sesuai', 'salah format']) &&
    !fuzzyContains(tokens, normalized, ['edit karya ilmiah', 'editing'])
  ) {
    add('revision_inquiry', 4.3);
  }

  // 11. Complaint
  if (
    fuzzyContains(tokens, normalized, [
      'komplain',
      'keluhan',
      'kecewa',
      'kok lama',
      'telat banget',
      'tidak sesuai',
      'hasil jelek',
      'bermasalah',
      'kendala',
      'parah',
    ])
  ) {
    add('complaint', 4.6);
  }

  // 12. Price inquiry ("mahal ga", "brp", "harga", "biaya", "budget", "how much")
  const nonPriceBerapa =
    /\b(?:jam|pukul|jarak)\s+berapa\b|\bberapa\s+(?:kali|hari|jam|lama)\b|\bjarak\b.*\bberapa\b/.test(
      normalized
    );
  if (
    (!nonPriceBerapa &&
      fuzzyContains(tokens, normalized, [
        'harga',
        'berapa',
        'biaya',
        'tarif',
        'pricelist',
        'mahal',
        'murah',
        'budget',
        'ongkos',
        'price',
        'cost',
        'how much',
        'estimasi biaya',
      ])) ||
    entities.budgetIdr !== null
  ) {
    add('price_inquiry', 4.4);
  }

  // 13. Checkout guidance
  if (
    fuzzyContains(tokens, normalized, [
      'cara pesan',
      'cara order',
      'checkout',
      'keranjang',
      'tanpa login',
      'tamu',
      'guest',
      'upload file',
      'kirim file',
      'lampiran',
      'google drive',
      'format order',
      'formulir',
      'cara beli',
    ])
  ) {
    add('checkout_guidance', 4.3);
  }

  // 14. Security / Trust / Privacy
  if (
    fuzzyContains(tokens, normalized, [
      'aman',
      'privasi',
      'rahasia',
      'bocor',
      'trusted',
      'terpercaya',
      'penipu',
      'scam',
      'hapus data',
      'hapus file',
      'kebijakan privasi',
      'syarat ketentuan',
    ])
  ) {
    add('security_trust_privacy', 4.1);
  }

  // 15. Operating hours
  if (
    fuzzyContains(tokens, normalized, [
      'jam buka',
      'jam operasional',
      'jam aktif',
      'jam berapa admin',
      'admin aktif',
      'buka jam',
      'tutup jam',
      'operasional',
      '24 jam',
      'online sekarang',
    ])
  ) {
    add('operating_hours', 5.0);
  }

  // 16. Availability / Contextual follow-up ("bisa ga kak", "ready ga", "tersedia ga", "masih ada stok")
  const askingAvailability = fuzzyContains(tokens, normalized, [
    'bisa tidak',
    'bisa kan',
    'tersedia',
    'available',
    'ready',
    'masih ada',
    'stok',
    'buka tidak',
    'bisa bantu',
    'open slot',
  ]);
  if (askingAvailability) {
    add('availability_inquiry', 3.7);
    if (
      (memory.session.interestedServiceId || memory.session.unlistedServiceTopic) &&
      tokens.length <= 6
    ) {
      add('availability_inquiry', 1.2);
    }
  }

  // 17. Service discovery vs specific service detail
  if (
    fuzzyContains(tokens, normalized, [
      'layanan apa',
      'jasa apa',
      'daftar layanan',
      'katalog',
      'apa saja',
      'kategori',
      'reguler',
      'spesial',
      'produk digital',
      'services',
      'bisa bantu apa',
      'bingung pilih layanan',
      'butuh bantuan tugas',
    ]) &&
    !entities.serviceId
  ) {
    add('service_discovery', 3.8);
  }

  if (entities.serviceId || entities.unlistedServiceTopic) {
    add('service_detail', 3.2);
    // Single-word service mention like "skripsi" or "turnitin" or "ppt"
    if (tokens.length <= 4 && !scores.price_inquiry && !scores.warranty_claim && !scores.checkout_guidance) {
      add('service_detail', 1.4);
    }
  }

  // 18. Requirement detail (customer provides deadline, volume, or notes mid-consultation)
  if (
    (entities.deadlineText || entities.volumeText) &&
    !scores.price_inquiry &&
    !scores.warranty_claim &&
    !scores.checkout_guidance
  ) {
    add('requirement_detail', 3.5);
  }

  // 19. Gratitude / closing
  if (
    /^(?:(?:oke|ok|siap|sip|baik)\s+)?(?:terima kasih|makasih|thanks|thank you|oke|ok|siap|sip|paham|mengerti|jelas|cukup|sudah jelas|baik)(?:\s+(?:banyak|kak|min|ya|banget|oke|siap))*[?.! ]*$/i.test(
      normalized
    )
  ) {
    add('gratitude_closing', 5.2);
  }

  // 20. Small talk (everyday chat, not out-of-domain hostility)
  if (
    fuzzyContains(tokens, normalized, [
      'apa kabar',
      'lagi apa',
      'makan',
      'lapar',
      'ngantuk',
      'tidur',
      'capek',
      'stres',
      'pusing',
      'semangat',
      'wkwk',
      'haha',
      'hehe',
    ]) &&
    Object.keys(scores).length === 0
  ) {
    add('small_talk', 3.4);
  }

  // 21. Out-of-domain detection (unrelated trivia/weather/politics/crypto/cooking recipes)
  if (
    !entities.serviceId &&
    !entities.unlistedServiceTopic &&
    !entities.orderCode &&
    fuzzyContains(tokens, normalized, [
      'cuaca',
      'presiden',
      'bola',
      'sepak bola',
      'resep',
      'saham',
      'crypto',
      'bitcoin',
      'forex',
      'sinyal buy',
      'film bioskop',
      'ramalan zodiak',
      'ibu kota',
      'siapa penemu',
      'planet',
    ])
  ) {
    add('out_of_domain', 6.0);
  }

  // Rank intents
  const ranked = (Object.entries(scores) as Array<[CustomerIntent, number]>).sort((a, b) => b[1] - a[1]);

  if (ranked.length === 0) {
    // Low-confidence ambiguous / out-of-domain check
    const hasSessionContext = Boolean(memory.session.interestedServiceId || memory.session.unlistedServiceTopic);
    return {
      primary: hasSessionContext ? 'requirement_detail' : 'hesitation_ambiguous',
      secondary: [],
      confidence: 0.35,
      scores,
    };
  }

  const [topIntent, topScore] = ranked[0];
  const secondary = ranked
    .slice(1)
    .filter(([, s]) => s >= 2.8 && s >= topScore * 0.65)
    .map(([i]) => i);

  // Calibrated confidence based on top score and margin
  const rawConf = Math.min(0.98, 0.45 + topScore * 0.1);
  const confidence = Number(rawConf.toFixed(2));

  return {
    primary: topIntent,
    secondary,
    confidence,
    scores,
  };
}
