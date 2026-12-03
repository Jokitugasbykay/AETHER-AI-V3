import type { AetherPersonaMode, ChatMessage } from '../types/llm';
import type { TradeMetrics } from '../types/trade';
import { generateDeterministicInsight } from './fallback';

export interface AetherCoreResult {
  reply: string;
  intent: string;
  followUps: string[];
}

type MemoryTopic =
  | 'none'
  | 'food_choice'
  | 'drink'
  | 'venting_tired'
  | 'venting_mood'
  | 'study_work'
  | 'trading_session'
  | 'trading_pair'
  | 'trading_risk'
  | 'trading_pf'
  | 'trading_equity'
  | 'cs_services'
  | 'cs_price'
  | 'cs_order'
  | 'cs_deadline'
  | 'cs_revision'
  | 'cs_complaint';

interface ConversationContext {
  userName: string | null;
  lastTopic: MemoryTopic;
  lastPair: string | null;
  lastSession: 'LONDON' | 'NEW_YORK' | 'ASIA' | null;
  lastService: string | null;
  turnCount: number;
}

interface CSServiceItem {
  id: string;
  name: string;
  keywords: string[];
  priceStart: string;
  etaNormal: string;
  etaExpress: string;
  note: string;
}

const CS_SERVICES: CSServiceItem[] = [
  {
    id: 'makalah',
    name: 'Makalah / Essay / Ringkasan',
    keywords: ['makalah', 'essay', 'esai', 'artikel', 'paper', 'jurnal', 'ringkasan', 'resume', 'rangkuman', 'skripsi', 'bab'],
    priceStart: 'Rp2.000 / lembar (min. 10 lembar) untuk Makalah; Rp8.000 / lembar untuk Artikel',
    etaNormal: '1-2 hari kerja',
    etaExpress: 'sesuai konfirmasi Admin resmi',
    note: 'Termasuk kerapian format, daftar pustaka, dan maksimal 2x revisi minor sesuai brief awal.',
  },
  {
    id: 'ppt',
    name: 'Presentasi / PowerPoint (PPT)',
    keywords: ['ppt', 'powerpoint', 'presentasi', 'slide', 'canva', 'deck'],
    priceStart: 'mulai Rp13.000',
    etaNormal: '1 hari kerja',
    etaExpress: 'sesuai konfirmasi Admin resmi',
    note: 'Desain visual rapi, poin ringkas siap presentasi, file editable (maksimal 2x revisi minor).',
  },
  {
    id: 'coding',
    name: 'Tugas Coding / Web / Praktikum IT',
    keywords: ['coding', 'ngoding', 'program', 'web', 'website', 'aplikasi', 'python', 'javascript', 'react', 'php', 'laravel', 'java', 'cpp', 'sql', 'database', 'praktikum'],
    priceStart: 'sesuai detail brief & konfirmasi Admin resmi',
    etaNormal: 'sesuai kompleksitas & kesepakatan',
    etaExpress: 'sesuai konfirmasi Admin resmi',
    note: 'Kode bersih, bisa dijalankan, disertai panduan singkat cara run.',
  },
  {
    id: 'desain',
    name: 'Desain Poster / Infografis / CV',
    keywords: ['desain', 'design', 'poster', 'infografis', 'banner', 'cv', 'portofolio', 'flyer', 'brosur'],
    priceStart: 'Rp10.000 (Pembuatan CV ATS) / mulai Rp45.000 (Poster)',
    etaNormal: '1 hari kerja',
    etaExpress: 'sesuai konfirmasi Admin resmi',
    note: 'Resolusi tajam, file siap cetak atau unggah, termasuk maksimal 2x revisi minor.',
  },
  {
    id: 'data',
    name: 'Olah Data / Excel / Statistik',
    keywords: ['excel', 'spreadsheet', 'spss', 'smartpls', 'statistik', 'olah data', 'hitung data', 'grafik', 'akuntansi'],
    priceStart: 'sesuai jumlah variabel & konfirmasi Admin resmi',
    etaNormal: 'sesuai kompleksitas & kesepakatan',
    etaExpress: 'sesuai konfirmasi Admin resmi',
    note: 'Hasil analisis statistik disertai output SPSS/SmartPLS dan penjelasan interpretasi data.',
  },
  {
    id: 'revisi_doc',
    name: 'Edit Karya Ilmiah / Cek Turnitin / Parafrase',
    keywords: ['rapikan', 'format', 'daftar isi', 'margin', 'proofread', 'parafrase', 'parafrasa', 'editing', 'turnitin'],
    priceStart: 'Rp10.000 (Cek Turnitin PDF) / mulai Rp60.000 (Edit Karya Ilmiah)',
    etaNormal: '1-2 jam (Turnitin) / 1 hari kerja (Editing)',
    etaExpress: 'sesuai konfirmasi Admin resmi',
    note: 'Perapian halaman, heading otomatis, daftar isi/tabel, dan pengecekan orisinalitas.',
  },
];

const SLANG_MAP: Record<string, string> = {
  ak: 'aku',
  aq: 'aku',
  gw: 'aku',
  gue: 'aku',
  sy: 'saya',
  km: 'kamu',
  kmu: 'kamu',
  lu: 'kamu',
  lo: 'kamu',
  gk: 'tidak',
  ga: 'tidak',
  gak: 'tidak',
  ngga: 'tidak',
  nggak: 'tidak',
  tdk: 'tidak',
  g: 'tidak',
  yg: 'yang',
  bgt: 'banget',
  bgtt: 'banget',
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
  jga: 'juga',
  bnyk: 'banyak',
  byk: 'banyak',
  bs: 'bisa',
  bsa: 'bisa',
  mkn: 'makan',
  tdr: 'tidur',
  cpk: 'capek',
  hrg: 'harga',
  hrga: 'harga',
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
  pgn: 'ingin',
  pengen: 'ingin',
  mw: 'mau',
  bkl: 'bakal',
  emg: 'memang',
  org: 'orang',
  mksh: 'makasih',
  trims: 'terima kasih',
  thx: 'terima kasih',
  tq: 'terima kasih',
  revis: 'revisi',
  rev: 'revisi',
  jokii: 'joki',
  jokiin: 'jokiin',
  bntu: 'bantu',
  tlg: 'tolong',
  tlng: 'tolong',
  pesen: 'pesan',
  psn: 'pesan',
  byr: 'bayar',
  tf: 'transfer',
  skrip: 'skripsi',
  bsk: 'besok',
  mlm: 'malam',
  pgi: 'pagi',
  srg: 'sering',
  dr: 'dari',
  dlm: 'dalam',
};

const KNOWN_PAIRS = ['EURUSD', 'XAUUSD', 'GBPUSD', 'USDJPY', 'BTCUSD'] as const;

function collapseElongated(word: string): string {
  // Collapse 3+ repeated letters down to 1 (never alter numeric digits like 10000 or 500000)
  return word.replace(/([a-z])\1{2,}/gi, '$1');
}

export function normalizeIndonesian(raw: string): { normalized: string; tokens: string[] } {
  const lower = raw.trim().toLowerCase();
  const cleaned = lower.replace(/[^\p{L}\p{N}\s%+\-*/().,:?]/gu, ' ');
  const rawTokens = cleaned.split(/\s+/).filter(Boolean);
  const mapped = rawTokens.map((tok) => {
    const bare = tok.replace(/[?.!,]+$/g, '');
    const collapsed = collapseElongated(bare);
    return SLANG_MAP[bare] || SLANG_MAP[collapsed] || collapsed;
  });
  return {
    normalized: mapped.join(' '),
    tokens: mapped,
  };
}

function levenshtein(a: string, b: string): number {
  if (a === b) return 0;
  if (a.length === 0) return b.length;
  if (b.length === 0) return a.length;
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

function hasFuzzyMatch(tokens: string[], normalized: string, targets: string[]): boolean {
  for (const t of targets) {
    if (t.includes(' ')) {
      if (normalized.includes(t)) return true;
      continue;
    }
    if (tokens.includes(t)) return true;
    const maxDist = t.length >= 7 ? 2 : t.length >= 4 ? 1 : 0;
    if (maxDist > 0) {
      for (const tok of tokens) {
        if (tok.length >= 4 && levenshtein(tok, t) <= maxDist) {
          return true;
        }
      }
    }
  }
  return false;
}

function pickVariant(options: string[], seed: number): string {
  return options[Math.abs(seed) % options.length];
}

// Safe recursive-descent arithmetic evaluator (supports +, -, *, /, parentheses; zero eval)
function evaluateSafeExpression(expr: string): number | null {
  const sanitized = expr.replace(/[x×]/gi, '*').replace(/:/g, '/').replace(/,/g, '.').replace(/\s+/g, '');
  if (!/^[0-9.+\-*/()]+$/.test(sanitized)) return null;
  if (!/[+\-*/]/.test(sanitized)) return null;

  let idx = 0;

  function parseExpr(): number | null {
    let left = parseTerm();
    if (left === null) return null;
    while (idx < sanitized.length && (sanitized[idx] === '+' || sanitized[idx] === '-')) {
      const op = sanitized[idx++];
      const right = parseTerm();
      if (right === null) return null;
      left = op === '+' ? left + right : left - right;
    }
    return left;
  }

  function parseTerm(): number | null {
    let left = parseFactor();
    if (left === null) return null;
    while (idx < sanitized.length && (sanitized[idx] === '*' || sanitized[idx] === '/')) {
      const op = sanitized[idx++];
      const right = parseFactor();
      if (right === null) return null;
      if (op === '/') {
        if (right === 0) return Number.NaN;
        left = left / right;
      } else {
        left = left * right;
      }
    }
    return left;
  }

  function parseFactor(): number | null {
    if (idx < sanitized.length && sanitized[idx] === '+') {
      idx++;
      return parseFactor();
    }
    if (idx < sanitized.length && sanitized[idx] === '-') {
      idx++;
      const v = parseFactor();
      return v === null ? null : -v;
    }
    if (idx < sanitized.length && sanitized[idx] === '(') {
      idx++;
      const v = parseExpr();
      if (v === null || sanitized[idx] !== ')') return null;
      idx++;
      return v;
    }
    const start = idx;
    let dots = 0;
    while (idx < sanitized.length && (/[0-9]/.test(sanitized[idx]) || sanitized[idx] === '.')) {
      if (sanitized[idx] === '.') dots++;
      if (dots > 1) return null;
      idx++;
    }
    if (idx === start) return null;
    const num = Number(sanitized.slice(start, idx));
    return Number.isFinite(num) ? num : null;
  }

  const result = parseExpr();
  if (result === null || idx !== sanitized.length) return null;
  return result;
}

function formatNumber(n: number): string {
  if (Number.isInteger(n)) return String(n);
  return String(Math.round(n * 10000) / 10000);
}

function trySmartCalculator(raw: string, normalized: string): string | null {
  // Discount calculation: "diskon 20% dari 150000"
  const discMatch = normalized.match(
    /(?:diskon|potongan)\s*(\d+(?:\.\d+)?)\s*%\s*(?:dari|harga)?\s*(\d+(?:\.\d+)?)/
  );
  if (discMatch) {
    const pct = Number(discMatch[1]);
    const price = Number(discMatch[2]);
    if (Number.isFinite(pct) && Number.isFinite(price)) {
      const cut = (pct / 100) * price;
      const finalPrice = price - cut;
      return `Diskon **${pct}% dari ${formatNumber(price)}** adalah **${formatNumber(cut)}**, jadi harga akhirnya **${formatNumber(finalPrice)}**. Mau hitung nominal lain?`;
    }
  }

  // Risk calculation: "risiko 1% dari modal 10000"
  const riskMatch = normalized.match(
    /(?:risiko|risk)\s*(\d+(?:\.\d+)?)\s*%\s*(?:dari\s*)?(?:modal|saldo|akun|ekuitas)?\s*\$?(\d+(?:\.\d+)?)/
  );
  if (riskMatch) {
    const pct = Number(riskMatch[1]);
    const cap = Number(riskMatch[2]);
    if (Number.isFinite(pct) && Number.isFinite(cap)) {
      const riskAmount = (pct / 100) * cap;
      return `Dengan batas risiko **${pct}%** dari modal **${formatNumber(cap)}**, maksimal risiko per transaksi adalah **${formatNumber(riskAmount)}**. Menjaga batas risiko tetap seperti ini membantu melindungi ekuitas saat terjadi streak rugi.`;
    }
  }

  // Percentage: "10% dari 500000"
  const pctMatch = normalized.match(
    /^(?:berapa\s+|hitung\s+)?(-?\d+(?:\.\d+)?)\s*%\s*(?:dari|of)\s*(-?\d+(?:\.\d+)?)\s*\??$/
  );
  if (pctMatch) {
    const pct = Number(pctMatch[1]);
    const base = Number(pctMatch[2]);
    if (Number.isFinite(pct) && Number.isFinite(base)) {
      const res = (pct / 100) * base;
      return `**${pctMatch[1]}% dari ${pctMatch[2]}** adalah **${formatNumber(res)}**. Ada angka lain yang mau dihitung?`;
    }
  }

  // General arithmetic expression: "(10000 * 0.02) / 50", "150000 + 75000 - 25000"
  const stripped = raw
    .trim()
    .toLowerCase()
    .replace(/^(?:berapa|hitung|hasil|hasil dari)\s+/i, '')
    .replace(/\?+$/g, '')
    .trim();

  const exprVal = evaluateSafeExpression(stripped);
  if (exprVal !== null) {
    if (Number.isNaN(exprVal)) {
      return 'Pembagian dengan nol tidak terdefinisi ya. Coba gunakan angka pembagi selain 0.';
    }
    return `Hasil dari **${stripped}** adalah **${formatNumber(exprVal)}**. Mau hitung yang lain?`;
  }

  return null;
}

function detectService(normalized: string, tokens: string[]): CSServiceItem | null {
  for (const svc of CS_SERVICES) {
    if (hasFuzzyMatch(tokens, normalized, svc.keywords)) {
      return svc;
    }
  }
  return null;
}

function detectPair(normalized: string): string | null {
  const upper = normalized.toUpperCase();
  for (const p of KNOWN_PAIRS) {
    if (upper.includes(p)) return p;
  }
  if (normalized.includes('emas') || normalized.includes('gold')) return 'XAUUSD';
  if (normalized.includes('bitcoin') || normalized.includes('btc')) return 'BTCUSD';
  return null;
}

function detectSession(normalized: string): 'LONDON' | 'NEW_YORK' | 'ASIA' | null {
  if (normalized.includes('london')) return 'LONDON';
  if (normalized.includes('new york') || normalized.includes('newyork') || /\bny\b/.test(normalized)) {
    return 'NEW_YORK';
  }
  if (normalized.includes('asia')) return 'ASIA';
  return null;
}

function extractNameFromText(raw: string): string | null {
  const match = raw.match(
    /(?:nama\s+(?:aku|saya|ku)|namaku|panggil\s+(?:aku|saya)|kenalin\s+(?:aku|saya))\s+([A-Za-z]{2,20})/i
  );
  if (!match) return null;
  const candidate = match[1];
  const stopWords = new Set(['mau', 'lagi', 'sudah', 'belum', 'tidak', 'ingin', 'bisa', 'yang', 'dong', 'kak']);
  if (stopWords.has(candidate.toLowerCase())) return null;
  return candidate.charAt(0).toUpperCase() + candidate.slice(1);
}

function extractConversationContext(history: ChatMessage[]): ConversationContext {
  const ctx: ConversationContext = {
    userName: null,
    lastTopic: 'none',
    lastPair: null,
    lastSession: null,
    lastService: null,
    turnCount: 0,
  };

  for (const msg of history) {
    if (msg.role === 'user') {
      ctx.turnCount += 1;
      const foundName = extractNameFromText(msg.content);
      if (foundName) ctx.userName = foundName;

      const { normalized, tokens } = normalizeIndonesian(msg.content);
      const pair = detectPair(normalized);
      if (pair) ctx.lastPair = pair;
      const sess = detectSession(normalized);
      if (sess) ctx.lastSession = sess;
      const svc = detectService(normalized, tokens);
      if (svc) ctx.lastService = svc.id;
    } else if (msg.role === 'assistant') {
      const low = msg.content.toLowerCase();
      if (low.includes('selamat makan') || low.includes('bingung mau makan apa') || low.includes('berkuah, pedas')) {
        ctx.lastTopic = 'food_choice';
      } else if (low.includes('air putih') && low.includes('kopi')) {
        ctx.lastTopic = 'drink';
      } else if (low.includes('menguras tenaga') || low.includes('istirahat sebentar')) {
        ctx.lastTopic = 'venting_tired';
      } else if (low.includes('wajar kok merasa') || low.includes('lagi bosan')) {
        ctx.lastTopic = 'venting_mood';
      } else if (low.includes('pomodoro') || low.includes('ngerjain bagian apa')) {
        ctx.lastTopic = 'study_work';
      } else if (low.includes('sesi trading') || low.includes('detail sesi')) {
        ctx.lastTopic = 'trading_session';
      } else if (low.includes('aset & pair') || low.includes('detail pair')) {
        ctx.lastTopic = 'trading_pair';
      } else if (low.includes('manajemen risiko & drawdown')) {
        ctx.lastTopic = 'trading_risk';
      } else if (low.includes('profit factor & expectancy')) {
        ctx.lastTopic = 'trading_pf';
      } else if (low.includes('ekuitas & roi')) {
        ctx.lastTopic = 'trading_equity';
      } else if (low.includes('daftar layanan')) {
        ctx.lastTopic = 'cs_services';
      } else if (low.includes('estimasi biaya') || low.includes('estimasi harga')) {
        ctx.lastTopic = 'cs_price';
      } else if (low.includes('format order') || low.includes('alur pemesanan')) {
        ctx.lastTopic = 'cs_order';
      } else if (low.includes('tenggat') || low.includes('deadline')) {
        ctx.lastTopic = 'cs_deadline';
      } else if (low.includes('garansi revisi')) {
        ctx.lastTopic = 'cs_revision';
      } else if (low.includes('kendala') || low.includes('admin manusia')) {
        ctx.lastTopic = 'cs_complaint';
      }
    }
  }

  return ctx;
}

function getGreetingPrefix(normalized: string, userName: string | null, mode: AetherPersonaMode): { hasGreeting: boolean; remainder: string } {
  const match = normalized.match(
    /^(halo|hai|hi|helo|hey|pagi|selamat pagi|siang|selamat siang|sore|selamat sore|malam|selamat malam|assalamualaikum|permisi|min|kak|bro|woi)(?:\s+(?:kak|min|admin|aether|bro|sis))?[,!.\s]+(.+)$/i
  );
  if (!match) return { hasGreeting: false, remainder: normalized };
  // Ensure there's real substance after the greeting
  const remainder = match[2].trim();
  if (remainder.length < 3) return { hasGreeting: false, remainder: normalized };
  void userName;
  void mode;
  return { hasGreeting: true, remainder };
}

function buildSpecificPairReply(pairName: string, metrics: TradeMetrics): AetherCoreResult {
  const pairStat = metrics.pairStats.find((p) => p.pair.toUpperCase() === pairName.toUpperCase());
  if (!pairStat) {
    return {
      intent: 'trading_pair_detail',
      reply: `Pada filter dataset simulasi saat ini (${metrics.totalTrades} trade), belum ada transaksi tercatat untuk **${pairName}**. Coba reset filter atau cek daftar semua pair yang aktif.`,
      followUps: ['Pair mana yang paling menguntungkan?', 'Bandingkan sesi London, New York, dan Asia'],
    };
  }

  const ranked = [...metrics.pairStats].sort((a, b) => b.netProfit - a.netProfit);
  const rank = ranked.findIndex((p) => p.pair === pairStat.pair) + 1;
  const statusNote =
    pairStat.netProfit > 0
      ? `berkontribusi positif (peringkat **#${rank}** dari ${ranked.length} pair)`
      : `sedang minus (peringkat **#${rank}** dari ${ranked.length} pair) dan perlu peninjauan ulang setup entri`;

  return {
    intent: 'trading_pair_detail',
    reply: `### Detail Pair ${pairStat.pair} (AETHER Core)

Dari **${metrics.totalTrades} transaksi simulasi** yang aktif, berikut performa khusus **${pairStat.pair}**:
- **Jumlah Transaksi:** ${pairStat.tradeCount} trade (${pairStat.winningTrades} Menang)
- **Win Rate:** ${pairStat.winRate}% (rata-rata akun: ${metrics.winRate.toFixed(2)}%)
- **Net Profit:** $${pairStat.netProfit.toFixed(2)}

**Kesimpulan Cepat:** Pair **${pairStat.pair}** ${statusNote}. Mau bandingkan dengan pair lain seperti **${ranked[0].pair}** atau cek sesi terbaiknya?`,
    followUps: [
      'Bandingkan semua pair simulasi',
      'Bandingkan sesi London, New York, dan Asia',
      'Evaluasi max drawdown dan batas risiko',
    ],
  };
}

function buildSpecificSessionReply(
  sessionName: 'LONDON' | 'NEW_YORK' | 'ASIA',
  metrics: TradeMetrics
): AetherCoreResult {
  const stat = metrics.sessionStats.find((s) => s.session === sessionName);
  const label = sessionName === 'NEW_YORK' ? 'New York' : sessionName === 'LONDON' ? 'London' : 'Asia';
  if (!stat) {
    return {
      intent: 'trading_session_detail',
      reply: `Belum ada data transaksi untuk **Sesi ${label}** pada filter aktif saat ini.`,
      followUps: ['Bandingkan sesi London, New York, dan Asia', 'Ringkasan performa trading'],
    };
  }

  const ranked = [...metrics.sessionStats].sort((a, b) => b.netProfit - a.netProfit);
  const rank = ranked.findIndex((s) => s.session === sessionName) + 1;
  const note =
    stat.netProfit > 0
      ? `Sesi **${label}** berada di peringkat **#${rank}** dengan performa positif.`
      : `Sesi **${label}** berada di peringkat **#${rank}** (negatif), sebaiknya perketat filter entri atau kurangi frekuensi trade di sesi ini.`;

  return {
    intent: 'trading_session_detail',
    reply: `### Detail Sesi ${label} (AETHER Core)

- **Jumlah Transaksi:** ${stat.tradeCount} trade (${stat.winningTrades} Menang)
- **Win Rate:** ${stat.winRate}%
- **Net Profit:** $${stat.netProfit.toFixed(2)}

**Catatan:** ${note} Mau cek sesi lain (London, New York, atau Asia)?`,
    followUps: [
      'Bandingkan sesi London, New York, dan Asia',
      'Pair mana yang paling menguntungkan?',
      'Evaluasi max drawdown dan batas risiko',
    ],
  };
}

function handleCSJokiinMode(
  rawTrimmed: string,
  normalized: string,
  tokens: string[],
  ctx: ConversationContext
): AetherCoreResult | null {
  const callName = ctx.userName ? `Kak ${ctx.userName}` : 'Kak';
  const matchedService = detectService(normalized, tokens);
  const activeService =
    matchedService || (ctx.lastService ? CS_SERVICES.find((s) => s.id === ctx.lastService) || null : null);

  // 1. Order brief intake detection (e.g. "mau joki makalah 5 halaman deadline besok")
  const hasOrderIntent = hasFuzzyMatch(tokens, normalized, [
    'order',
    'pesan',
    'joki',
    'jokiin',
    'bantu kerjain',
    'kerjain',
    'bikinin',
    'buatin',
  ]);
  const hasDeadlineHint = hasFuzzyMatch(tokens, normalized, [
    'besok',
    'malam ini',
    'hari ini',
    'lusa',
    'deadline',
    'jam',
    'hari',
    'minggu',
    'cepet',
    'cepat',
    'ekspres',
    'urgent',
    'mepet',
  ]);

  if (hasOrderIntent && matchedService && hasDeadlineHint) {
    return {
      intent: 'cs_order_intake',
      reply: `Siap ${callName}! Saya sudah catat kebutuhan awal kamu untuk **${matchedService.name}**:

- **Layanan Terdeteksi:** ${matchedService.name}
- **Referensi Tarif Resmi:** ${matchedService.priceStart}
- **Estimasi Waktu:** ${matchedService.etaNormal} (kebutuhan mendesak: ${matchedService.etaExpress})
- **Catatan Kamu:** "${rawTrimmed}"

Untuk cek ketersediaan slot & estimasi pastinya, kirim detail singkat ini ke Admin resmi atau melalui Checkout Tamu di jokiin.my.id ya ${callName}:
1. **Topik / instruksi tugas** (atau file rubrik/soal)
2. **Jumlah halaman / slide / fitur**
3. **Jam & tanggal deadline pasti**`,
      followUps: ['Bagaimana alur pembayarannya?', 'Apakah ada garansi revisi?', 'Apakah privasi data aman?'],
    };
  }

  // 2. Complaint / status / human escalation
  if (
    hasFuzzyMatch(tokens, normalized, [
      'komplain',
      'keluhan',
      'kendala',
      'telat',
      'lambat',
      'belum selesai',
      'status order',
      'status pesanan',
      'cek pesanan',
      'refund',
      'cancel',
      'batal',
      'admin',
      'manusia',
      'owner',
    ])
  ) {
    return {
      intent: 'cs_complaint',
      reply: `Mohon maaf atas ketidaknyamanannya ya ${callName}. Saya tidak memiliki akses ke database pesanan secara langsung, jadi untuk cek status pesanan atau tindak lanjut kendala, silakan hubungi **Admin Resmi JOKI.IN** (05.00 - 22.00 WIB) dengan menyertakan:
- **Nomor Order / Nama & Email Pemesan**
- **Ringkasan kendala atau bagian yang perlu ditinjau**

Tim admin akan langsung menindaklanjuti sesuai prioritas deadline kamu. Ada detail yang mau dicatat dulu ${callName}?`,
      followUps: ['Bagaimana kebijakan revisi?', 'Jam operasional CS kapan saja?', 'Lihat daftar layanan'],
    };
  }

  // 3. Revision & guarantee / plagiarism
  if (
    hasFuzzyMatch(tokens, normalized, [
      'revisi',
      'garansi',
      'plagiasi',
      'turnitin',
      'cek plagiat',
      'salah',
      'perbaiki',
      'ubah',
    ])
  ) {
    return {
      intent: 'cs_revision',
      reply: `Tenang saja ${callName}, berikut **Ketentuan Garansi Revisi & Kualitas Resmi JOKI.IN**:
- **Layanan Reguler (Makalah, PPT, Poster, CV):** Maksimal **2x revisi minor** sesuai brief awal (Edit Karya Ilmiah maks. **1x revisi**).
- **Orisinalitas:** Dikerjakan sesuai instruksi/rubrik; Cek Turnitin resmi tersedia seharga **Rp10.000** (hasil PDF, tanpa manipulasi skor atau janji similarity 0%).
- **Garansi Produk Digital (Gemini Pro 18 Bulan):** Berlaku **7 hari** sejak pembelian sesuai ketentuan pemakaian.

Mau lanjut konsultasi brief tugasnya ${callName}?`,
      followUps: ['Cara order dan format brief', 'Cek estimasi harga layanan', 'Apakah privasi aman?'],
    };
  }

  // 4. Privacy & security
  if (
    hasFuzzyMatch(tokens, normalized, [
      'aman',
      'privasi',
      'rahasia',
      'ketahuan',
      'bocor',
      'terpercaya',
      'trusted',
      'penipu',
      'scam',
    ])
  ) {
    return {
      intent: 'cs_privacy',
      reply: `Keamanan dan privasi klien adalah prioritas utama di **JOKI.IN**, ${callName}:
- **Data Rahasia:** Identitas, kampus, dan isi tugas tidak dibagikan ke pihak lain atau dipakai ulang.
- **Gateway Resmi:** Pembayaran hanya melalui checkout resmi **Mayar** (QRIS, Virtual Account, e-wallet) dengan bukti transaksi tercatat.
- **Transparan:** Estimasi biaya, cakupan revisi, dan tenggat dikonfirmasi jelas sejak awal oleh Admin resmi.`,
      followUps: ['Lihat daftar layanan Jokiin', 'Bagaimana cara pembayaran?', 'Cara order tugas'],
    };
  }

  // 5. Payment & DP
  if (
    hasFuzzyMatch(tokens, normalized, [
      'bayar',
      'pembayaran',
      'transfer',
      'qris',
      'dana',
      'ovo',
      'gopay',
      'bca',
      'dp',
      'lunas',
      'cicil',
    ])
  ) {
    return {
      intent: 'cs_payment',
      reply: `Untuk **Metode & Alur Pembayaran Resmi JOKI.IN**, ${callName}:
- **Gateway Resmi:** Pembayaran diproses lewat **Mayar** (mendukung QRIS, Virtual Account bank, dan e-wallet).
- **Ketentuan Pembayaran:** Layanan reguler dibayar penuh saat checkout Mayar. Untuk paket khusus atau pertanyaan soal DP, wajib konfirmasi langsung dengan **Admin Resmi JOKI.IN** sebelum transaksi.
- **Keamanan:** Saya tidak pernah membagikan nomor rekening pribadi di chat ini.`,
      followUps: ['Buatkan format order', 'Lihat daftar layanan & estimasi harga', 'Kebijakan revisi'],
    };
  }

  // 6. Deadline / Express turnaround
  if (
    hasFuzzyMatch(tokens, normalized, ['deadline', 'berapa lama', 'ekspres', 'urgent', 'mepet', 'besok', 'malam ini', 'cepat']) &&
    (activeService || ctx.lastTopic.startsWith('cs_') || hasOrderIntent || normalized.includes('deadline'))
  ) {
    const svcInfo = activeService
      ? `Untuk **${activeService.name}**, estimasi normal **${activeService.etaNormal}** dan untuk deadline mepet (${activeService.etaExpress}) perlu cek antrean dulu.`
      : 'Estimasi waktu bergantung pada jenis dan volume tugas, sedangkan slot deadline mepet perlu konfirmasi antrean Admin resmi terlebih dahulu.';
    return {
      intent: 'cs_deadline',
      reply: `Bisa kita cek dulu ke Admin ya ${callName}. ${svcInfo}

Admin memproses konfirmasi slot pukul **05.00 - 22.00 WIB** (website order buka 24 jam). Kirimkan jenis tugas, jumlah halaman, dan jam deadlinenya agar saya siapkan ringkasan untuk dicek Admin.`,
      followUps: ['Lihat estimasi harga', 'Buatkan format order', 'Hubungkan ke admin manusia'],
    };
  }

  // 7. Price / Pricelist query
  if (hasFuzzyMatch(tokens, normalized, ['harga', 'biaya', 'tarif', 'pricelist', 'mahal', 'murah', 'ongkos', 'bayarnya', 'estimasi'])) {
    if (matchedService) {
      return {
        intent: 'cs_price_detail',
        reply: `Berikut **Referensi Tarif Resmi ${matchedService.name}**, ${callName}:
- **Tarif Katalog:** ${matchedService.priceStart}
- **Estimasi Normal:** ${matchedService.etaNormal}
- **Kebutuhan Mendesak:** ${matchedService.etaExpress}
- **Keterangan:** ${matchedService.note}

Untuk kebutuhan di luar standar katalog atau konfirmasi biaya pastinya, Admin resmi JOKI.IN akan memberi penawaran tertulis setelah melihat detail tugas kamu.`,
        followUps: ['Kalau deadline besok bisa?', 'Buatkan format order', 'Lihat semua layanan'],
      };
    }

    const priceLines = CS_SERVICES.map(
      (s, i) => `${i + 1}. **${s.name}:** ${s.priceStart} (${s.etaNormal})`
    ).join('\n');

    return {
      intent: 'cs_price',
      reply: `### Ringkasan Tarif Resmi Katalog JOKI.IN

Halo ${callName}, berikut referensi tarif resmi layanan kami:
${priceLines}

*Catatan: Untuk tugas di luar daftar standar di atas, Admin resmi akan mengonfirmasi penawaran sesuai kompleksitas dan deadline.*`,
      followUps: ['Tanya harga joki PPT', 'Kalau deadline besok bisa?', 'Cara order tugas'],
    };
  }

  // 8. Services list or specific service inquiry
  if (
    hasFuzzyMatch(tokens, normalized, ['layanan', 'jasa', 'bisa apa', 'daftar layanan', 'menu layanan', 'catalog', 'katalog']) ||
    (matchedService && !hasFuzzyMatch(tokens, normalized, ['capek', 'lelah', 'stres', 'pusing']))
  ) {
    if (matchedService) {
      return {
        intent: 'cs_service_detail',
        reply: `Bisa banget ${callName}! Kami melayani **${matchedService.name}**:
- **Referensi Tarif:** ${matchedService.priceStart}
- **Waktu Pengerjaan:** ${matchedService.etaNormal} (${matchedService.etaExpress})
- **Yang Didapat:** ${matchedService.note}

Kalau mau langsung konsultasi atau pesan, cukup infoin topik dan deadlinenya ya!`,
        followUps: ['Buatkan format order', 'Kalau deadline besok bisa?', 'Apakah ada garansi revisi?'],
      };
    }

    const lines = CS_SERVICES.map((s, i) => `${i + 1}. **${s.name}** - ${s.priceStart}`).join('\n');
    return {
      intent: 'cs_services',
      reply: `### Daftar Layanan Resmi JOKI.IN

Halo ${callName}, ini daftar layanan yang bisa saya bantu arahkan:
${lines}

Kamu lagi butuh bantuan untuk tugas yang mana nih? Tulis saja topiknya!`,
      followUps: ['Cek estimasi harga', 'Bagaimana cara order?', 'Apakah ada garansi revisi?'],
    };
  }

  // 9. How to order / Order flow
  if (hasOrderIntent || hasFuzzyMatch(tokens, normalized, ['cara pesan', 'cara order', 'alur order', 'format order', 'mulai order'])) {
    return {
      intent: 'cs_order',
      reply: `### Alur Pemesanan Resmi JOKI.IN

Gampang banget ${callName}, cuma 4 langkah:
1. **Pilih Layanan & Isi Brief:** Tentukan jenis tugas, topik/soal, jumlah halaman/slide, dan deadline (bisa lewat Checkout Tamu tanpa login di jokiin.my.id).
2. **Konfirmasi Detail:** Pastikan kontak WA (+62/+60) & Gmail aktif, dan unggah file pendukung (maks. 10 file / 50 MB atau link Drive).
3. **Pembayaran Resmi Mayar:** Selesaikan pembayaran lewat link Mayar (QRIS, Virtual Account, atau e-wallet).
4. **Pengerjaan & Revisi:** Simpan kode pesanan, hasil dikirim sesuai jadwal, dan masuk masa revisi sesuai ketentuan layanan.

**Format Ringkasan Order (tinggal copy & isi):**
- Jenis Tugas: ...
- Topik / Instruksi: ...
- Jumlah Halaman / Slide: ...
- Deadline: ...`,
      followUps: ['Cek estimasi harga', 'Metode pembayaran apa saja?', 'Kebijakan revisi & garansi'],
    };
  }

  // 10. Operating hours
  if (hasFuzzyMatch(tokens, normalized, ['jam buka', 'operasional', 'buka jam', 'tutup jam', 'online'])) {
    return {
      intent: 'cs_hours',
      reply: `Website order JOKI.IN (jokiin.my.id) dan chat asisten AI buka **24 jam**, ${callName}. Untuk respons **Admin resmi manusia**, jam operasionalnya pukul **05.00 - 22.00 WIB**. Mau konsultasi tugas sekarang?`,
      followUps: ['Lihat daftar layanan', 'Cek estimasi harga', 'Cara order'],
    };
  }

  return null;
}

/**
 * AETHER Core Pribadi (Mobile-First, Zero-Download Conversational & Quantitative Engine).
 * Runs in < 2ms on any mobile or desktop browser with zero model download and zero WebGPU requirement.
 */
export function runAetherCore(
  userQuery: string,
  history: ChatMessage[],
  metrics: TradeMetrics,
  mode: AetherPersonaMode = 'trading'
): AetherCoreResult {
  const rawTrimmed = userQuery.trim();
  const ctx = extractConversationContext(history);
  const { normalized, tokens } = normalizeIndonesian(rawTrimmed);
  const defaultFollowUps =
    mode === 'cs_jokiin'
      ? ['Lihat daftar layanan Jokiin', 'Cek estimasi harga', 'Bagaimana cara order?', 'Apakah ada garansi revisi?']
      : [
          'Bandingkan sesi London, New York, dan Asia',
          'Pair mana yang paling menguntungkan?',
          'Evaluasi max drawdown dan batas risiko',
          'Berapa profit factor dan ROI saya?',
        ];

  // 0. Check if user introduces their name
  const introducedName = extractNameFromText(rawTrimmed);
  if (introducedName && tokens.length <= 6) {
    return {
      intent: 'introduce_name',
      reply:
        mode === 'cs_jokiin'
          ? `Salam kenal Kak **${introducedName}**! Senang bisa bantu hari ini. Lagi butuh bantuan untuk tugas apa nih, atau mau tanya pricelist dulu?`
          : `Salam kenal **${introducedName}**! Saya AETHER Pribadi, sekarang saya bakal ingat nama kamu di obrolan ini. Mau ngobrol santai atau langsung cek performa jurnal simulasi?`,
      followUps: defaultFollowUps,
    };
  }

  // 1. Smart Safe Calculator (arithmetic, percent, discount, risk sizing)
  const calcReply = trySmartCalculator(rawTrimmed, normalized);
  if (calcReply) {
    return {
      intent: 'calculator',
      reply: calcReply,
      followUps:
        mode === 'cs_jokiin'
          ? ['Cek estimasi harga layanan', 'Cara order tugas']
          : ['Risiko 1% dari modal 10000', 'Berapa saldo akhir dan ROI saya?'],
    };
  }

  // 2. Real-time local clock / date helper (zero network)
  if (
    hasFuzzyMatch(tokens, normalized, ['jam berapa', 'pukul berapa', 'hari apa', 'tanggal berapa'])
  ) {
    const now = new Date();
    const hari = now.toLocaleDateString('id-ID', {
      weekday: 'long',
      day: 'numeric',
      month: 'long',
      year: 'numeric',
    });
    const jam = now.toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' });
    return {
      intent: 'datetime',
      reply: `Sekarang hari **${hari}**, pukul **${jam}** (waktu perangkat kamu). Ada jadwal atau hal penting yang sedang kamu siapkan hari ini?`,
      followUps: defaultFollowUps,
    };
  }

  // 3. Multi-intent greeting composition ("halo kak, harga joki ppt brp?" or "hai, cek win rate dong")
  const { hasGreeting, remainder } = getGreetingPrefix(normalized, ctx.userName, mode);
  if (hasGreeting && remainder !== normalized) {
    const inner = runAetherCore(remainder, history, metrics, mode);
    const greetWord = ctx.userName
      ? `Halo ${mode === 'cs_jokiin' ? `Kak ${ctx.userName}` : ctx.userName}!`
      : mode === 'cs_jokiin'
        ? 'Halo Kak!'
        : 'Halo!';
    return {
      intent: `greet+${inner.intent}`,
      reply: `${greetWord}\n\n${inner.reply}`,
      followUps: inner.followUps,
    };
  }

  // 4. Multi-Turn Context Follow-Ups!
  if (ctx.lastTopic === 'food_choice') {
    const foodChoices = [
      'pedas',
      'kuah',
      'berkuah',
      'praktis',
      'nasi',
      'mie',
      'mi',
      'bakso',
      'soto',
      'ayam',
      'geprek',
      'padang',
      'sate',
      'seblak',
      'sushi',
      'ramen',
      'burger',
      'pizza',
      'roti',
      'dimsum',
      'martabak',
      'bubur',
      'pecel',
      'rendang',
      'goreng',
      'bakar',
      'ringan',
      'manis',
      'gurih',
    ];
    if (hasFuzzyMatch(tokens, normalized, foodChoices)) {
      return {
        intent: 'food_followup',
        reply: `Wah, pilihan **${rawTrimmed}** mantap banget tuh! Cocok banget buat isi ulang tenaga. Selamat menikmati ya, jangan lupa minum air putih juga. Nanti kalau sudah selesai makan dan mau lanjut ngobrol atau cek sesuatu, langsung chat lagi aja!`,
        followUps:
          mode === 'cs_jokiin'
            ? ['Lihat daftar layanan Jokiin', 'Cek estimasi harga']
            : ['Ringkasan performa trading', 'Bandingkan sesi London vs New York'],
      };
    }
  }

  if (ctx.lastTopic === 'venting_tired' || ctx.lastTopic === 'venting_mood') {
    if (hasFuzzyMatch(tokens, normalized, ['tugas', 'skripsi', 'kerja', 'deadline', 'kuliah', 'numpuk', 'banyak'])) {
      const extraCs =
        mode === 'cs_jokiin'
          ? ' Kalau mau dibantu ringankan sebagian tugasnya di **Jokiin**, tinggal cerita saja tugas mana yang paling bikin pusing ya!'
          : ' Coba pilih 1 tugas paling kecil dulu, kerjakan 15 menit tanpa distraksi, lalu jeda sebentar biar kepala tidak penuh.';
      return {
        intent: 'empathy_workload_followup',
        reply: `Pantesan kerasa capek banget kalau "${rawTrimmed}" lagi numpuk gitu. Pelan-pelan ya, tidak usah dipaksa beres semua sekaligus.${extraCs}`,
        followUps:
          mode === 'cs_jokiin'
            ? ['Lihat daftar layanan Jokiin', 'Kalau deadline besok bisa?']
            : ['Tips fokus kerja', 'Evaluasi psikologi & disiplin trading'],
      };
    }
  }

  // Follow-up in Trading Mode: "kalau new york?", "yang paling jelek?", "yang terburuk?"
  if (mode === 'trading' && (ctx.lastTopic === 'trading_session' || ctx.lastTopic === 'trading_pair')) {
    if (hasFuzzyMatch(tokens, normalized, ['terburuk', 'paling jelek', 'paling rugi', 'paling lemah'])) {
      if (ctx.lastTopic === 'trading_session' && metrics.sessionStats.length > 0) {
        const worst = [...metrics.sessionStats].sort((a, b) => a.netProfit - b.netProfit)[0];
        return buildSpecificSessionReply(worst.session as 'LONDON' | 'NEW_YORK' | 'ASIA', metrics);
      }
      if (ctx.lastTopic === 'trading_pair' && metrics.pairStats.length > 0) {
        const worst = [...metrics.pairStats].sort((a, b) => a.netProfit - b.netProfit)[0];
        return buildSpecificPairReply(worst.pair, metrics);
      }
    }
    if (hasFuzzyMatch(tokens, normalized, ['terbaik', 'paling untung', 'paling cuan', 'paling bagus'])) {
      if (ctx.lastTopic === 'trading_session' && metrics.sessionStats.length > 0) {
        const best = [...metrics.sessionStats].sort((a, b) => b.netProfit - a.netProfit)[0];
        return buildSpecificSessionReply(best.session as 'LONDON' | 'NEW_YORK' | 'ASIA', metrics);
      }
      if (ctx.lastTopic === 'trading_pair' && metrics.pairStats.length > 0) {
        const best = [...metrics.pairStats].sort((a, b) => b.netProfit - a.netProfit)[0];
        return buildSpecificPairReply(best.pair, metrics);
      }
    }
  }

  // 5. Mode-specific pure greeting (short message)
  if (
    /^(halo|hai|hi|helo|hey|p|tes|test|pagi|selamat pagi|siang|selamat siang|sore|selamat sore|malam|selamat malam|assalamualaikum|permisi|woi|bro|kak|min)[!?. ]*$/i.test(
      normalized
    ) ||
    normalized === ''
  ) {
    const who = ctx.userName ? ` ${ctx.userName}` : '';
    if (mode === 'cs_jokiin') {
      return {
        intent: 'greeting_cs',
        reply: pickVariant(
          [
            `Halo Kak${who}! Selamat datang di **AETHER CS Jokiin (Prototype)**. Ada tugas, makalah, PPT, coding, atau desain yang mau dikonsultasikan hari ini?`,
            `Hai Kak${who}! Saya AETHER CS, siap bantu cek layanan, estimasi harga, atau alur order di Jokiin. Lagi cari bantuan apa nih?`,
          ],
          ctx.turnCount
        ),
        followUps: defaultFollowUps,
      };
    }
    return {
      intent: 'greeting_trading',
      reply: pickVariant(
        [
          `Halo${who}! AETHER Pribadi siap nemenin hari ini. Mau ngobrol santai, hitung cepat, atau cek performa **${metrics.totalTrades} transaksi simulasi** (Win Rate **${metrics.winRate.toFixed(2)}%**, Net Profit **$${metrics.netProfit.toFixed(2)}**)?`,
          `Hai${who}! Ada yang bisa saya bantu sekarang? Kamu bisa cerita aktivitas harianmu, tanya konsep trading, atau bedah statistik simulasi aktif di sini.`,
        ],
        ctx.turnCount
      ),
      followUps: defaultFollowUps,
    };
  }

  // 6. Identity & Capabilities ("siapa kamu", "kamu pakai model apa", "ini ringan di hp?")
  if (
    hasFuzzyMatch(tokens, normalized, [
      'siapa kamu',
      'kamu siapa',
      'apa itu aether',
      'fitur aether',
      'kamu bisa apa',
      'cara pakai',
      'pakai model apa',
      'ringan di hp',
      'bisa di mobile',
    ])
  ) {
    return {
      intent: 'identity',
      reply: `### Tentang AETHER Core Pribadi (Mobile-First · 0 MB)

Saya adalah **AETHER Pribadi**, engine AI ringan buatan sendiri yang berjalan langsung di perangkat (HP maupun laptop) **tanpa download model besar (0 MB)** dan **tanpa GPU/WebGPU**.

**Kemampuan Utama Prototype Ini:**
- **Super Ringan untuk Mobile:** Respon instan (< 2 ms), hemat kuota, hemat RAM.
- **Mode Jurnal Trading:** Bedah statistik sesi/pair, edukasi metrik, kalkulator risiko, dan guardrail keamanan.
- **Mode CS Jokiin (Prototype):** Jawab pertanyaan layanan, estimasi biaya, deadline, alur order, revisi, dan eskalasi admin secara ramah.
- **Obrolan Sehari-hari Bahasa Indonesia:** Paham singkatan/typo chat HP, ingat konteks percakapan sebelumnya, dan kalkulator otomatis.`,
      followUps: defaultFollowUps,
    };
  }

  // 7. CS Jokiin Mode priority handler
  if (mode === 'cs_jokiin') {
    const csResult = handleCSJokiinMode(rawTrimmed, normalized, tokens, ctx);
    if (csResult) return csResult;
  }

  // 8. Trading Mode: specific pair or specific session deep-dive before general fallback
  if (mode === 'trading') {
    // Check safety guardrail first via deterministic engine
    if (
      normalized.includes('sinyal') ||
      normalized.includes('signal') ||
      normalized.includes('eksekusi order') ||
      normalized.includes('order buy') ||
      normalized.includes('order sell') ||
      normalized.includes('open posisi') ||
      normalized.includes('prediksi harga') ||
      normalized.includes('bakal naik') ||
      normalized.includes('bakal turun') ||
      normalized.includes('broker') ||
      /\b(buy|sell)\b.*\b(lot|sekarang|xauusd|eurusd|gbpusd|usdjpy|btcusd)\b/.test(normalized)
    ) {
      return {
        intent: 'safety_guardrail',
        reply: generateDeterministicInsight(normalized, metrics),
        followUps: defaultFollowUps,
      };
    }

    // Specific single pair query (not asking to compare all pairs)
    const mentionedPairs = KNOWN_PAIRS.filter(
      (p) =>
        normalized.toUpperCase().includes(p) ||
        (p === 'XAUUSD' && (normalized.includes('emas') || normalized.includes('gold'))) ||
        (p === 'BTCUSD' && (normalized.includes('bitcoin') || normalized.includes('btc')))
    );
    if (mentionedPairs.length === 1 && !normalized.includes('semua pair') && !normalized.includes('banding')) {
      return buildSpecificPairReply(mentionedPairs[0], metrics);
    }

    // Specific single session query (not asking to compare multiple sessions)
    const mentionedSessions: Array<'LONDON' | 'NEW_YORK' | 'ASIA'> = [];
    if (normalized.includes('london')) mentionedSessions.push('LONDON');
    if (normalized.includes('new york') || normalized.includes('newyork') || /\bny\b/.test(normalized)) {
      mentionedSessions.push('NEW_YORK');
    }
    if (normalized.includes('asia')) mentionedSessions.push('ASIA');
    if (mentionedSessions.length === 1 && !normalized.includes('banding')) {
      return buildSpecificSessionReply(mentionedSessions[0], metrics);
    }

    // Extra trading education concepts not in basic fallback
    if (
      hasFuzzyMatch(tokens, normalized, ['apa itu', 'pengertian', 'maksudnya', 'jelasin']) &&
      hasFuzzyMatch(tokens, normalized, ['lot', 'leverage', 'margin', 'stop loss', 'take profit', 'sl', 'tp'])
    ) {
      if (hasFuzzyMatch(tokens, normalized, ['lot'])) {
        return {
          intent: 'trading_edu',
          reply:
            '**Lot** adalah satuan ukuran volume transaksi di forex/komoditas (1.00 lot standar = 100.000 unit mata uang dasar; 0.10 = mini lot; 0.01 = micro lot). Ukuran lot sebaiknya selalu dihitung dari batas risiko per trade (misalnya 1% dari modal), bukan asal tebak.',
          followUps: ['Risiko 1% dari modal 10000', 'Apa itu drawdown?'],
        };
      }
      if (hasFuzzyMatch(tokens, normalized, ['stop loss', 'take profit', 'sl', 'tp'])) {
        return {
          intent: 'trading_edu',
          reply:
            '**Stop Loss (SL)** adalah batas harga keluar otomatis untuk membatasi kerugian jika arah pasar berlawanan, sedangkan **Take Profit (TP)** adalah target harga untuk mengamankan keuntungan. Memasang SL & TP sejak awal membantu menjaga rasio payoff tetap konsisten.',
          followUps: ['Evaluasi max drawdown dan batas risiko', 'Apa itu profit factor?'],
        };
      }
      return {
        intent: 'trading_edu',
        reply:
          '**Leverage & Margin** memungkinkan trader mengontrol posisi lebih besar dari modal jaminan (margin). Leverage tinggi memperbesar potensi hasil sekaligus risiko drawdown, sehingga pengendalian lot dan Stop Loss tetap jauh lebih penting daripada besarnya leverage.',
        followUps: ['Evaluasi max drawdown dan batas risiko', 'Apa itu expectancy?'],
      };
    }
  }

  // 9. Everyday Indonesian conversation (fuzzy-matched, typo-tolerant, zero Qwen nagging)
  if (hasFuzzyMatch(tokens, normalized, ['makan', 'lapar', 'laper', 'sarapan', 'jajan', 'ngemil', 'cemilan', 'masak'])) {
    if (hasFuzzyMatch(tokens, normalized, ['rekomendasi', 'makan apa', 'bingung', 'menu'])) {
      return {
        intent: 'food_recommend',
        reply: `Kalau lagi bingung mau makan apa, ini pilihan yang aman dan enak:
- **Gurih & hangat:** Soto ayam, nasi goreng, atau mie kuah.
- **Praktis & mengenyangkan:** Ayam geprek/bakar, nasi padang, atau rice bowl teriyaki.
- **Ringan:** Roti bakar, dimsum, atau buah potong.

Lagi pengen yang **berkuah**, **pedas**, atau yang **praktis** saja nih?`,
        followUps: ['Yang pedas', 'Yang berkuah', 'Nasi goreng'],
      };
    }
    return {
      intent: 'food_choice',
      reply: pickVariant(
        [
          'Selamat makan ya! Lagi pengen menu yang berkuah, pedas, atau yang praktis saja nih? Jangan lupa minum air putih yang cukup biar energimu cepat balik.',
          'Mantap, jangan sampai telat makan ya! Hari ini mau makan menu apa nih? Kalau sudah selesai makan nanti kita bisa lanjut ngobrol lagi.',
        ],
        ctx.turnCount
      ),
      followUps: ['Rekomendasi makanan enak', 'Yang pedas', 'Nasi goreng'],
    };
  }

  if (hasFuzzyMatch(tokens, normalized, ['kopi', 'ngopi', 'minum', 'haus', 'teh', 'matcha', 'boba'])) {
    return {
      intent: 'drink',
      reply:
        'Enak banget tuh! Jangan lupa imbangi juga dengan air putih yang cukup ya supaya badan tetap segar dan fokus tidak turun.',
      followUps: defaultFollowUps,
    };
  }

  if (hasFuzzyMatch(tokens, normalized, ['tidur', 'bobok', 'bobo', 'ngantuk', 'begadang', 'rebahan', 'istirahat'])) {
    return {
      intent: 'rest',
      reply:
        'Kalau sudah ngantuk atau butuh istirahat, jangan dipaksakan ya. Tidur yang cukup jauh lebih penting supaya besok pikiran segar. Selamat istirahat, nanti kita lanjut ngobrol lagi kapan saja!',
      followUps: defaultFollowUps,
    };
  }

  if (hasFuzzyMatch(tokens, normalized, ['capek', 'lelah', 'stres', 'stress', 'pusing', 'burnout', 'overthinking'])) {
    return {
      intent: 'venting_tired',
      reply: `Kedengarannya hari ini lumayan menguras tenaga ya. Coba tarik napas pelan, minum air putih, dan istirahat sebentar dari layar 10 sampai 15 menit dulu.

Lagi capek karena tugas, kerjaan, atau ada hal lain yang bikin pusing? Cerita saja pelan-pelan di sini.`,
      followUps:
        mode === 'cs_jokiin'
          ? ['Tugas lagi numpuk banget', 'Lihat daftar layanan Jokiin']
          : ['Kerjaan lagi banyak', 'Tips biar fokus lagi'],
    };
  }

  if (hasFuzzyMatch(tokens, normalized, ['bosan', 'gabut', 'mager', 'malas', 'sepi'])) {
    return {
      intent: 'venting_mood',
      reply:
        'Kalau lagi bosan atau mager, coba pilih satu hal ringan dulu: dengar lagu favorit, jalan sebentar 5 menit, atau ngobrol santai di sini. Mau bahas topik santai, hitung cepat, atau coba tes mode lain?',
      followUps: defaultFollowUps,
    };
  }

  if (hasFuzzyMatch(tokens, normalized, ['sedih', 'galau', 'kecewa', 'badmood', 'marah', 'kesel', 'kesal'])) {
    return {
      intent: 'venting_mood',
      reply:
        'Wajar kok merasa seperti itu, tidak perlu dipendam sendirian. Tarik napas dulu, beri ruang buat dirimu sendiri, dan jangan ambil keputusan besar saat emosi masih tinggi. Kalau mau cerita pelan-pelan, saya siap dengerin di sini.',
      followUps: defaultFollowUps,
    };
  }

  if (hasFuzzyMatch(tokens, normalized, ['senang', 'bahagia', 'semangat', 'alhamdulillah', 'excited'])) {
    return {
      intent: 'positive_mood',
      reply:
        'Ikut senang mendengarnya! Semoga suasana positifnya bertahan seharian penuh. Lagi ada momen seru apa hari ini?',
      followUps: defaultFollowUps,
    };
  }

  if (
    hasFuzzyMatch(tokens, normalized, [
      'kuliah',
      'tugas',
      'skripsi',
      'belajar',
      'ujian',
      'kerja',
      'kantor',
      'coding',
      'ngoding',
      'produktif',
      'fokus',
    ])
  ) {
    const csHint =
      mode === 'cs_jokiin'
        ? '\n\nKalau butuh dibantu biar tidak kewalahan mengejar deadline, kamu juga bisa langsung konsultasikan tugasnya di sini ya!'
        : '';
    return {
      intent: 'study_work',
      reply: `Semangat ya! Tips cepat biar tidak kewalahan:
- Pecah jadi 1 langkah paling kecil yang bisa selesai dalam 15 menit.
- Pakai ritme **25 menit fokus + 5 menit jeda** (Pomodoro) tanpa distraksi.
- Bereskan prioritas utama dulu, baru rapikan detail kecil belakangan.

Lagi ngerjain bagian apa sekarang?${csHint}`,
      followUps:
        mode === 'cs_jokiin'
          ? ['Lihat daftar layanan Jokiin', 'Cek estimasi harga']
          : ['Evaluasi psikologi & disiplin trading', 'Ringkasan performa trading'],
    };
  }

  // 10. Delegate quantitative & remaining conversational intents to verified deterministic core
  const detReply = generateDeterministicInsight(normalized, metrics);
  // Check if deterministic core hit its open-ended fallback
  if (detReply.startsWith('Saya tangkap kamu membahas soal')) {
    const who = ctx.userName ? ` ${ctx.userName}` : '';
    if (mode === 'cs_jokiin') {
      return {
        intent: 'cs_open_clarify',
        reply: `Baik Kak${who}, saya catat pesan kamu tentang "${rawTrimmed}". Supaya saya bisa kasih info yang paling pas di **CS Jokiin**, kamu sedang ingin menanyakan **daftar layanan**, **estimasi harga**, **deadline pengerjaan**, atau **cara order**?`,
        followUps: defaultFollowUps,
      };
    }
    return {
      intent: 'open_clarify',
      reply: `Saya tangkap kamu membahas soal "${rawTrimmed}"${who ? `, ${ctx.userName}` : ''}. Boleh ceritakan sedikit lebih detail maksud atau tujuannya?

Kalau mau, kita bisa langsung lanjut bahas **obrolan harian**, **hitung cepat/kalkulator risiko**, **edukasi konsep trading**, atau **bedah statistik simulasi** (${metrics.totalTrades} transaksi aktif).`,
      followUps: defaultFollowUps,
    };
  }

  return {
    intent: 'deterministic_core',
    reply: detReply,
    followUps: defaultFollowUps,
  };
}
