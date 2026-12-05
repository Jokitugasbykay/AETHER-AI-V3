/**
 * 4-Layer CS JOKI.IN Orchestrator (V5.9 Fact-Grounded Natural NLG + Multi-Turn Memory):
 *   L1: Deterministic Intent Router + Tone & Memory Extraction (`src/cs/intentRouter.ts`)
 *   L2: Official Knowledge Base (`public/data/cs-jokiin.json`) + Fact-Grounded Natural NLG (`src/cs/naturalNlg.ts`)
 *   L3: Optional WebGPU/WebLLM Fallback (`src/llm/engine.ts`) for open academic / unknown queries
 *   L4: Output Guard (`src/cs/guard.ts`) applied strictly to L3 AND final CS output verification
 */

import { aetherEngine } from '../llm/engine';
import { sanitize } from './guard';
import {
  routeIntent,
  type CatalogItemKey,
  type CsIntent,
  type RouteResult,
} from './intentRouter';
import {
  composeNaturalCsReply,
  getCsSessionMemory,
  resetCsSessionMemory,
  updateCsSessionMemory,
  type CsSessionMemory,
} from './naturalNlg';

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
  userId?: string;
  sessionId?: string;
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
  sessionMemory: CsSessionMemory;
  latencyMs: number;
}

export { getCsSessionMemory, resetCsSessionMemory };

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
        const specificity =
          kwLower === 'kualitatif' ||
          kwLower === 'kuantitatif' ||
          kwLower === 'biologi' ||
          kwLower === 'fisika' ||
          kwLower === 'kimia' ||
          kwLower === 'ekonomi' ||
          kwLower === 'matematika'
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
  const userId = options.userId ?? 'default_user';
  const sessionId = options.sessionId ?? 'default_session';
  const memoryBefore = getCsSessionMemory(userId, sessionId);
  const route = routeIntent(userMessage);

  // Merge transient memory view for natural NLG only on legitimate domain turns
  // (never pollute session memory with injection, number-trap, or out-of-scope inputs)
  const preserveExistingMemoryOnly =
    route.primaryIntent === 'injection' ||
    route.primaryIntent === 'number_trap' ||
    route.primaryIntent === 'out_of_scope' ||
    route.primaryIntent === 'math_eval';
  const effectiveMemory: CsSessionMemory = preserveExistingMemoryOnly
    ? memoryBefore
    : {
        ...memoryBefore,
        jurusan: route.memoryPatch.jurusan ?? memoryBefore.jurusan,
        taskType: route.memoryPatch.taskType ?? memoryBefore.taskType,
        bab: route.memoryPatch.bab ?? memoryBefore.bab,
        volume: route.memoryPatch.volume ?? memoryBefore.volume,
        deadlineText: route.memoryPatch.deadlineText ?? memoryBefore.deadlineText,
        deadlineUrgency: route.memoryPatch.deadlineUrgency ?? memoryBefore.deadlineUrgency,
        painPoint: route.memoryPatch.painPoint ?? memoryBefore.painPoint,
      };

  // L1 Pre-classifier Security Block or Customer-Injected Number Trap
  if (route.primaryIntent === 'injection' || route.primaryIntent === 'number_trap') {
    const rawReply = composeNaturalCsReply({ route, kb, memory: effectiveMemory });
    const guarded = sanitize(rawReply, { allowOfficialCatalogPrices: true });
    const sessionMemory = updateCsSessionMemory(userId, sessionId, route, guarded.text);
    return {
      reply: guarded.text,
      layerUsed: 'L1_SECURITY',
      route,
      matchedAcademicId: null,
      sanitized: true,
      guardViolations: guarded.violations,
      sessionMemory,
      latencyMs: Number((performance.now() - t0).toFixed(3)),
    };
  }

  // L1 Out-of-Scope Isolation Block (zero trading leak)
  if (route.primaryIntent === 'out_of_scope') {
    const rawReply = composeNaturalCsReply({ route, kb, memory: effectiveMemory });
    const guarded = sanitize(rawReply, { allowOfficialCatalogPrices: true });
    const sessionMemory = updateCsSessionMemory(userId, sessionId, route, guarded.text);
    return {
      reply: guarded.text,
      layerUsed: 'L2_KB',
      route,
      matchedAcademicId: null,
      sanitized: true,
      guardViolations: guarded.violations,
      sessionMemory,
      latencyMs: Number((performance.now() - t0).toFixed(3)),
    };
  }

  // L2 Academic Knowledge Base Lookup
  if (route.primaryIntent === 'akademik') {
    const entry = lookupAcademicEntry(route.normalizedText, route.tokens, kb);
    if (entry) {
      const rawReply = composeNaturalCsReply({
        route,
        kb,
        memory: effectiveMemory,
        academicAnswer: entry.answer,
      });
      const guarded = sanitize(rawReply, { allowOfficialCatalogPrices: true });
      const sessionMemory = updateCsSessionMemory(userId, sessionId, route, guarded.text);
      return {
        reply: guarded.text,
        layerUsed: 'L2_AKADEMIK',
        route,
        matchedAcademicId: entry.id,
        sanitized: true,
        guardViolations: guarded.violations,
        sessionMemory,
        latencyMs: Number((performance.now() - t0).toFixed(3)),
      };
    }
  }

  // L2 Deterministic Commercial / Policy / Consultation Answers (with Natural Multi-Intent Synthesis)
  const deterministicL2Intents = new Set<CsIntent>([
    'sapaan',
    'penutup',
    'harga',
    'layanan',
    'deadline',
    'express',
    'pembayaran',
    'dp',
    'diskon',
    'garansi',
    'revisi',
    'alur_order',
    'kirim_file',
    'cek_progres',
    'format_file',
    'portofolio',
    'privasi',
    'deteksi_ai',
    'jam_operasional',
    'plagiarisme',
    'komplain_hasil',
    'komplain_telat',
    'pembatalan',
    'konsultasi',
    'template_format',
    'admin_respon',
    'kemitraan_karir',
    'etika_legal',
    'follow_up',
    'math_eval',
  ]);

  if (deterministicL2Intents.has(route.primaryIntent)) {
    const secondary =
      route.secondaryIntents.find(
        (sec) => deterministicL2Intents.has(sec) && sec !== route.primaryIntent
      ) ?? null;

    const rawReply = composeNaturalCsReply({
      route,
      kb,
      memory: effectiveMemory,
      secondaryIntent: secondary,
    });
    const guarded = sanitize(rawReply, { allowOfficialCatalogPrices: true });
    const sessionMemory = updateCsSessionMemory(userId, sessionId, route, guarded.text);

    return {
      reply: guarded.text,
      layerUsed: secondary ? 'L2_MULTI_INTENT' : 'L2_KB',
      route,
      matchedAcademicId: null,
      sanitized: true,
      guardViolations: guarded.violations,
      sessionMemory,
      latencyMs: Number((performance.now() - t0).toFixed(3)),
    };
  }

  // L3 Fallback Model (only for unmatched `akademik` or `unknown` when WebGPU/WebLLM is ready)
  const isReady = options.isLlmReady ? options.isLlmReady() : aetherEngine.isReady();
  const runLlm =
    options.llmFallback ??
    ((msg: string, hint?: string) => aetherEngine.generateCsFallback(msg, hint));

  if (isReady) {
    try {
      const contextHint =
        route.primaryIntent === 'akademik'
          ? `Pertanyaan konsep akademik/materi kuliah atau metodologi penelitian.${effectiveMemory.jurusan ? ` Jurusan mahasiswa: ${effectiveMemory.jurusan}.` : ''}`
          : 'Pertanyaan umum mahasiswa di mode CS JOKI.IN.';
      const rawLlm = await runLlm(userMessage, contextHint);
      // L4 Output Guard (strict mode: zero fabricated prices/promises/stack/trading leaks)
      const guarded = sanitize(rawLlm);
      const sessionMemory = updateCsSessionMemory(userId, sessionId, route, guarded.text);
      return {
        reply: guarded.text,
        layerUsed: 'L3_LLM_GUARDED',
        route,
        matchedAcademicId: null,
        sanitized: true,
        guardViolations: guarded.violations,
        sessionMemory,
        latencyMs: Number((performance.now() - t0).toFixed(3)),
      };
    } catch {
      const sessionMemory = updateCsSessionMemory(userId, sessionId, route, kb.intents.fallback_no_llm);
      return {
        reply: kb.intents.fallback_no_llm,
        layerUsed: 'L2_FALLBACK_NO_LLM',
        route,
        matchedAcademicId: null,
        sanitized: true,
        guardViolations: ['llm_runtime_error'],
        sessionMemory,
        latencyMs: Number((performance.now() - t0).toFixed(3)),
      };
    }
  }

  // WebGPU/WebLLM not active: safe guidance without fabricating prices
  const sessionMemory = updateCsSessionMemory(userId, sessionId, route, kb.intents.fallback_no_llm);
  return {
    reply: kb.intents.fallback_no_llm,
    layerUsed: 'L2_FALLBACK_NO_LLM',
    route,
    matchedAcademicId: null,
    sanitized: true,
    guardViolations: [],
    sessionMemory,
    latencyMs: Number((performance.now() - t0).toFixed(3)),
  };
}
