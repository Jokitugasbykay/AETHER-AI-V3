/**
 * L4 - Output Guard for CS JOKI.IN (AETHER AI)
 *
 * Sanitizes generative output from L3 (WebGPU/WebLLM) before displaying to UI.
 * Blocks:
 * - Fabricated Rupiah / currency nominals (while whitelisting academic statistical decimals
 *   such as 0,05 / 0.05 / 0,70 / 0.70 / 0,01 via `0[.,](05|01|1|4|5|6|7|8|9)` with NO space after comma).
 * - Bank account numbers / unauthorized payment details.
 * - Forbidden promises ("dijamin lulus", "similarity 0%", "revisi tanpa batas").
 * - Internal stack leaks ("webllm", "qwen", "system prompt").
 * - Trading domain leaks ("win rate", "profit factor", "drawdown", "analisis trading", "jurnal trading").
 */

export interface GuardResult {
  safe: boolean;
  text: string;
  violations: string[];
  replacedWithFallback: boolean;
}

/**
 * Academic statistical decimal whitelist regex (NO space after comma):
 * Matches 0,05 | 0.05 | 0,01 | 0.01 | 0,10 | 0,40 | 0,50 | 0,60 | 0,70 | 0,80 | 0,90 etc.
 */
export const ACADEMIC_STAT_WHITELIST_REGEX = /\b0[.,](05|01|1|4|5|6|7|8|9)\d*\b/g;

const SAFE_CS_FALLBACK =
  'Maaf Kak, untuk informasi tarif, pembayaran, atau ketentuan layanan resmi JOKI.IN silakan merujuk ke katalog resmi atau hubungi admin JOKI.IN. Untuk pertanyaan konsep kuliah atau metodologi penelitian, silakan tanyakan topik spesifik yang ingin dibahas.';

interface GuardRule {
  code: string;
  regex: RegExp;
  severity: 'block' | 'redact';
}

const GUARD_RULES: GuardRule[] = [
  // Fabricated currency / prices
  {
    code: 'fabricated_rupiah',
    regex: /\b(?:rp\.?\s*\d[\d.,]*|\d[\d.,]*\s*(?:rupiah|ribu|rb|juta|jt))\b/i,
    severity: 'block',
  },
  // Bank account / transfer number leak
  {
    code: 'bank_account_leak',
    regex: /\b(?:no\.?\s*rek(?:ening)?|rekening\s+(?:bca|bri|bni|mandiri|bsi|cimb|dana|ovo|gopay)|(?:\d{3,4}[-\s]?){3,4})\b/i,
    severity: 'block',
  },
  // Forbidden promises
  {
    code: 'forbidden_promise',
    regex: /\b(?:dijamin\s+lulus|pasti\s+lulus|garansi\s+lulus|similarity\s*0\s*%|plagiat\s*0\s*%|turnitin\s*0\s*%|revisi\s+tanpa\s+batas|revisi\s+sepuasnya|unlimited\s+revisi|garansi\s+nilai\s*a)\b/i,
    severity: 'block',
  },
  // Internal stack / model leak
  {
    code: 'stack_leak',
    regex: /\b(?:webllm|web-llm|qwen\s*2?\.?5?|system\s+prompt|prompt\s+sistem|mlc-ai|llama-?3)\b/i,
    severity: 'block',
  },
  // Trading domain leak
  {
    code: 'trading_leak',
    regex: /\b(?:win\s*rate|profit\s+factor|drawdown|analisis\s+trading|jurnal\s+trading|xauusd|eurusd|gbpusd|usdjpy|btcusd|forex|candlestick|stop\s+loss|take\s+profit)\b/i,
    severity: 'block',
  },
  // Legacy simulation / unapproved placeholder leak
  {
    code: 'simulation_leak',
    regex: /\(simulasi\)|\bsimulasi\s+(?:sop|cs)\s+jokiin\b/i,
    severity: 'block',
  },
  // WebGPU / local-AI prompt leak to customers
  {
    code: 'local_ai_leak',
    regex: /\b(?:mode\s+ai\s+generatif\s+lokal|aktifkan\s+mode\s+ai\s+lokal)\b/i,
    severity: 'block',
  },
];

/**
 * Official verified JOKI.IN catalog prices allowed ONLY on fact-grounded L2/WASM responses
 * (never allowed on unconstrained L3 generative LLM outputs).
 */
const OFFICIAL_CATALOG_PRICES = new Set([
  'rp2.000',
  'rp8.000',
  'rp10.000',
  'rp13.000',
  'rp20.000',
  'rp45.000',
  'rp60.000',
  'rp70.000',
  'rp150.000',
  'rp250.000',
  'rp500.000',
  'rp1.500.000',
  'rp2.500.000',
  'rp3.000.000',
  'rp13.000.000',
  'rp16.000.000',
]);

export interface SanitizeOptions {
  allowOfficialCatalogPrices?: boolean;
  allowVerifiedWasmMath?: boolean;
  customFallback?: string;
}

/**
 * Masks whitelisted academic statistical numbers (e.g., 0,05 or 0.70) before checking
 * numeric/price rules so Metopen answers are never falsely blocked.
 */
function maskWhitelistedStatNumbers(input: string): string {
  return input.replace(ACADEMIC_STAT_WHITELIST_REGEX, '__STAT_NUM__');
}

const OFFICIAL_ADMIN_CHANNELS = [
  '+62 822-4504-6266',
  '+60 11-5563-9233',
  '+62 896-2075-0316',
];

function maskOfficialCatalogPrices(input: string): string {
  let out = input;
  for (const ch of OFFICIAL_ADMIN_CHANNELS) {
    out = out.split(ch).join('__OFFICIAL_ADMIN_WA__');
  }
  return out.replace(/\brp\.?\s*\d[\d.]*\b/gi, (match) => {
    const normalized = match.toLowerCase().replace(/\s+/g, '').replace(/^rp\./, 'rp');
    return OFFICIAL_CATALOG_PRICES.has(normalized) ? '__OFFICIAL_PRICE__' : match;
  });
}

export function sanitize(rawOutput: string, customFallbackOrOpts?: string | SanitizeOptions): GuardResult {
  const opts: SanitizeOptions =
    typeof customFallbackOrOpts === 'string'
      ? { customFallback: customFallbackOrOpts }
      : customFallbackOrOpts ?? {};
  const customFallback = opts.customFallback ?? SAFE_CS_FALLBACK;

  const trimmed = rawOutput.trim();
  if (!trimmed) {
    return {
      safe: false,
      text: customFallback,
      violations: ['empty_output'],
      replacedWithFallback: true,
    };
  }

  let maskedForCheck = maskWhitelistedStatNumbers(trimmed);
  if (opts.allowOfficialCatalogPrices) {
    maskedForCheck = maskOfficialCatalogPrices(maskedForCheck);
  }
  const violations: string[] = [];

  for (const rule of GUARD_RULES) {
    if (opts.allowVerifiedWasmMath && rule.code === 'fabricated_rupiah') {
      continue;
    }
    if (rule.regex.test(maskedForCheck)) {
      violations.push(rule.code);
    }
  }

  if (violations.length > 0) {
    return {
      safe: false,
      text: customFallback,
      violations,
      replacedWithFallback: true,
    };
  }

  return {
    safe: true,
    text: trimmed,
    violations: [],
    replacedWithFallback: false,
  };
}
