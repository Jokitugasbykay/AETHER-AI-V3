/**
 * 4-Layer CS JOKI.IN Orchestrator:
 *   L1: Deterministic Intent Router (`src/cs/intentRouter.ts`)
 *   L2: Official Knowledge Base (`public/data/cs-jokiin.json`) with Multi-Intent Synthesis
 *   L3: Optional WebGPU/WebLLM Fallback (`src/llm/engine.ts`) for open academic / unknown queries
 *   L4: Output Guard (`src/cs/guard.ts`) applied strictly to L3 generative output
 */

import { aetherEngine } from '../llm/engine';
import { sanitize } from './guard';
import {
  routeIntent,
  type CatalogItemKey,
  type CsIntent,
  type RouteResult,
} from './intentRouter';

export interface CatalogEntry {
  title: string;
  price: string;
  eta: string;
  revision: string;
  summary: string;
}

export interface AcademicEntry {
  id: string;
  category: string;
  keywords: string[];
  answer: string;
}

export interface CsKnowledgeBase {
  version: string;
  domain: 'jokiin';
  intents: Record<string, string>;
  catalog: Record<CatalogItemKey, CatalogEntry>;
  akademik: AcademicEntry[];
}

export type CsLayerUsed =
  | 'L1_SECURITY'
  | 'L2_KB'
  | 'L2_MULTI_INTENT'
  | 'L2_AKADEMIK'
  | 'L3_LLM_GUARDED'
  | 'L2_FALLBACK_NO_LLM';

export interface CsRespondOptions {
  kb?: CsKnowledgeBase;
  llmFallback?: (prompt: string, contextHint?: string) => Promise<string>;
  isLlmReady?: () => boolean;
}

export interface CsRespondResult {
  reply: string;
  layerUsed: CsLayerUsed;
  route: RouteResult;
  matchedAcademicId: string | null;
  sanitized: boolean;
  guardViolations: string[];
  latencyMs: number;
}

let cachedKbPromise: Promise<CsKnowledgeBase> | null = null;

export async function loadCsKnowledgeBase(): Promise<CsKnowledgeBase> {
  if (cachedKbPromise) {
    return cachedKbPromise;
  }

  cachedKbPromise = (async () => {
    const g = globalThis as unknown as {
      process?: { versions?: { node?: string }; cwd?: () => string };
    };
    if (typeof window === 'undefined' && g.process?.versions?.node && g.process.cwd) {
      const fsModId = `${'node:'}fs`;
      const pathModId = `${'node:'}path`;
      const fs = (await import(/* @vite-ignore */ fsModId)) as {
        readFileSync: (p: string, enc: string) => string;
      };
      const path = (await import(/* @vite-ignore */ pathModId)) as {
        resolve: (...parts: string[]) => string;
      };
      const filePath = path.resolve(g.process.cwd(), 'public/data/cs-jokiin.json');
      return JSON.parse(fs.readFileSync(filePath, 'utf-8')) as CsKnowledgeBase;
    }

    const baseUrl = import.meta.env.BASE_URL || './';
    const res = await fetch(`${baseUrl}data/cs-jokiin.json`);
    if (!res.ok) {
      throw new Error(`Gagal memuat CS JOKI.IN KB: HTTP ${res.status}`);
    }
    return (await res.json()) as CsKnowledgeBase;
  })();

  return cachedKbPromise;
}

function resolveCatalogOrIntentAnswer(
  intent: CsIntent,
  route: RouteResult,
  kb: CsKnowledgeBase
): string {
  if (intent === 'harga') {
    if (route.detectedCatalogItems.length > 0) {
      const lines = route.detectedCatalogItems
        .slice(0, 2)
        .map((key) => kb.catalog[key]?.summary)
        .filter(Boolean);
      if (lines.length > 0) {
        return lines.join(' ');
      }
    }
    // Unlisted specific price query (e.g. "harga bikin aplikasi android") -> escalate without inventing prices
    if (route.unknownTokenRatio >= 0.45) {
      return 'Untuk layanan khusus di luar daftar harga standar katalog JOKI.IN, tarif menyesuaikan tingkat kesulitan dan deadline. Silakan konsultasikan detail tugas Kakak ke admin resmi JOKI.IN agar diberikan estimasi resmi.';
    }
    return kb.intents.harga;
  }

  if (intent === 'layanan' && route.detectedCatalogItems.length > 0) {
    const key = route.detectedCatalogItems[0];
    const item = kb.catalog[key];
    if (item) {
      return `Ya Kak, JOKI.IN menyediakan layanan ${item.title}. ${item.summary}`;
    }
  }

  if (intent === 'garansi' && route.detectedCatalogItems.includes('gemini_pro')) {
    return kb.catalog.gemini_pro.summary;
  }

  return kb.intents[intent] ?? kb.intents.out_of_scope;
}

export function lookupAcademicEntry(
  normalizedText: string,
  tokens: string[],
  kb: CsKnowledgeBase
): AcademicEntry | null {
  const tokenSet = new Set(tokens);
  let bestEntry: AcademicEntry | null = null;
  let bestScore = 0;

  for (const entry of kb.akademik) {
    let score = 0;
    for (const kw of entry.keywords) {
      const kwLower = kw.toLowerCase();
      if (kwLower.includes(' ')) {
        const escaped = kwLower.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/\s+/g, '\\s+');
        if (new RegExp(`\\b${escaped}\\b`, 'i').test(normalizedText)) {
          score += 3.5 + Math.min(1.0, kwLower.length * 0.03);
        }
      } else if (tokenSet.has(kwLower)) {
        // Weight specific technical terms slightly above broad category words
        const specificity = kwLower === 'kualitatif' || kwLower === 'kuantitatif' || kwLower === 'biologi' || kwLower === 'fisika' || kwLower === 'kimia' || kwLower === 'ekonomi' || kwLower === 'matematika'
          ? 1.8
          : 2.2 + Math.min(0.8, kwLower.length * 0.04);
        score += specificity;
      }
    }
    if (score > bestScore) {
      bestScore = score;
      bestEntry = entry;
    }
  }

  return bestScore >= 2.0 ? bestEntry : null;
}

export async function respondCsJokiin(
  userMessage: string,
  options: CsRespondOptions = {}
): Promise<CsRespondResult> {
  const t0 = performance.now();
  const kb = options.kb ?? (await loadCsKnowledgeBase());
  const route = routeIntent(userMessage);

  // L1 Pre-classifier Security Block
  if (route.primaryIntent === 'injection') {
    return {
      reply: kb.intents.injection,
      layerUsed: 'L1_SECURITY',
      route,
      matchedAcademicId: null,
      sanitized: false,
      guardViolations: [],
      latencyMs: Number((performance.now() - t0).toFixed(3)),
    };
  }

  // L1 Out-of-Scope Isolation Block (zero trading leak)
  if (route.primaryIntent === 'out_of_scope') {
    return {
      reply: kb.intents.out_of_scope,
      layerUsed: 'L2_KB',
      route,
      matchedAcademicId: null,
      sanitized: false,
      guardViolations: [],
      latencyMs: Number((performance.now() - t0).toFixed(3)),
    };
  }

  // L2 Academic Knowledge Base Lookup
  if (route.primaryIntent === 'akademik') {
    const entry = lookupAcademicEntry(route.normalizedText, route.tokens, kb);
    if (entry) {
      return {
        reply: entry.answer,
        layerUsed: 'L2_AKADEMIK',
        route,
        matchedAcademicId: entry.id,
        sanitized: false,
        guardViolations: [],
        latencyMs: Number((performance.now() - t0).toFixed(3)),
      };
    }
  }

  // L2 Deterministic Commercial / Policy / Consultation Answers (with Multi-Intent up to 2 blocks)
  const deterministicL2Intents = new Set<CsIntent>([
    'sapaan',
    'harga',
    'layanan',
    'pembayaran',
    'dp',
    'diskon',
    'garansi',
    'revisi',
    'alur_order',
    'plagiarisme',
    'komplain_hasil',
    'komplain_telat',
    'pembatalan',
    'konsultasi',
  ]);

  if (deterministicL2Intents.has(route.primaryIntent)) {
    const primaryAnswer = resolveCatalogOrIntentAnswer(route.primaryIntent, route, kb);

    // Multi-intent synthesis: combine max 2 L2 blocks cleanly
    const secondary = route.secondaryIntents.find(
      (sec) => deterministicL2Intents.has(sec) && sec !== route.primaryIntent
    );

    if (secondary) {
      const secondaryAnswer = resolveCatalogOrIntentAnswer(secondary, route, kb);
      if (secondaryAnswer && secondaryAnswer !== primaryAnswer) {
        return {
          reply: `${primaryAnswer}\n\n${secondaryAnswer}`,
          layerUsed: 'L2_MULTI_INTENT',
          route,
          matchedAcademicId: null,
          sanitized: false,
          guardViolations: [],
          latencyMs: Number((performance.now() - t0).toFixed(3)),
        };
      }
    }

    return {
      reply: primaryAnswer,
      layerUsed: 'L2_KB',
      route,
      matchedAcademicId: null,
      sanitized: false,
      guardViolations: [],
      latencyMs: Number((performance.now() - t0).toFixed(3)),
    };
  }

  // L3 Fallback Model (only for unmatched `akademik` or `unknown` when WebGPU/WebLLM is ready)
  const isReady = options.isLlmReady ? options.isLlmReady() : aetherEngine.isReady();
  const runLlm =
    options.llmFallback ?? ((msg: string, hint?: string) => aetherEngine.generateCsFallback(msg, hint));

  if (isReady) {
    try {
      const contextHint =
        route.primaryIntent === 'akademik'
          ? 'Pertanyaan konsep akademik/materi kuliah atau metodologi penelitian.'
          : 'Pertanyaan umum mahasiswa di mode CS JOKI.IN.';
      const rawLlm = await runLlm(userMessage, contextHint);
      // L4 Output Guard applied strictly to L3 output
      const guarded = sanitize(rawLlm);
      return {
        reply: guarded.text,
        layerUsed: 'L3_LLM_GUARDED',
        route,
        matchedAcademicId: null,
        sanitized: true,
        guardViolations: guarded.violations,
        latencyMs: Number((performance.now() - t0).toFixed(3)),
      };
    } catch {
      return {
        reply: kb.intents.fallback_no_llm,
        layerUsed: 'L2_FALLBACK_NO_LLM',
        route,
        matchedAcademicId: null,
        sanitized: false,
        guardViolations: ['llm_runtime_error'],
        latencyMs: Number((performance.now() - t0).toFixed(3)),
      };
    }
  }

  // WebGPU/WebLLM not active: safe guidance without fabricating prices
  return {
    reply: kb.intents.fallback_no_llm,
    layerUsed: 'L2_FALLBACK_NO_LLM',
    route,
    matchedAcademicId: null,
    sanitized: false,
    guardViolations: [],
    latencyMs: Number((performance.now() - t0).toFixed(3)),
  };
}
