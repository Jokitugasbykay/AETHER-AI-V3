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
];

/**
 * Masks whitelisted academic statistical numbers (e.g., 0,05 or 0.70) before checking
 * numeric/price rules so Metopen answers are never falsely blocked.
 */
function maskWhitelistedStatNumbers(input: string): string {
  return input.replace(ACADEMIC_STAT_WHITELIST_REGEX, '__STAT_NUM__');
}

export function sanitize(rawOutput: string, customFallback = SAFE_CS_FALLBACK): GuardResult {
  const trimmed = rawOutput.trim();
  if (!trimmed) {
    return {
      safe: false,
      text: customFallback,
      violations: ['empty_output'],
      replacedWithFallback: true,
    };
  }

  const maskedForCheck = maskWhitelistedStatNumbers(trimmed);
  const violations: string[] = [];

  for (const rule of GUARD_RULES) {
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
