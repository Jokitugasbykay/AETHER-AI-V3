import type { ConversationMemory, KnowledgeCategory, KnowledgeDocument, RetrievalHit } from './types';
import { JOKIIN_KNOWLEDGE_BASE } from './knowledgeBase';

const STOP_WORDS = new Set([
  'yang',
  'dan',
  'di',
  'ke',
  'dari',
  'untuk',
  'pada',
  'dengan',
  'atau',
  'ini',
  'itu',
  'ya',
  'iya',
  'kak',
  'min',
  'dong',
  'sih',
  'deh',
  'nih',
  'kan',
  'nya',
  'the',
  'is',
  'are',
  'to',
  'of',
  'a',
  'an',
  'in',
  'for',
]);

function tokenizeForSearch(text: string): string[] {
  return text
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s]/gu, ' ')
    .split(/\s+/)
    .filter((w) => w.length >= 2 && !STOP_WORDS.has(w));
}

function buildCharTrigrams(text: string): Map<string, number> {
  const clean = text.toLowerCase().replace(/[^\p{L}\p{N}\s]/gu, ' ').replace(/\s+/g, ' ').trim();
  const vec = new Map<string, number>();
  if (clean.length < 3) {
    if (clean) vec.set(clean, 1);
    return vec;
  }
  const padded = ` ${clean} `;
  for (let i = 0; i <= padded.length - 3; i++) {
    const tri = padded.slice(i, i + 3);
    vec.set(tri, (vec.get(tri) ?? 0) + 1);
  }
  return vec;
}

function cosineSimilarity(a: Map<string, number>, b: Map<string, number>, normA: number, normB: number): number {
  if (normA === 0 || normB === 0) return 0;
  let dot = 0;
  const [smaller, larger] = a.size <= b.size ? [a, b] : [b, a];
  for (const [k, v] of smaller.entries()) {
    const bv = larger.get(k);
    if (bv !== undefined) dot += v * bv;
  }
  return dot / (normA * normB);
}

function vectorNorm(v: Map<string, number>): number {
  let sum = 0;
  for (const val of v.values()) sum += val * val;
  return Math.sqrt(sum);
}

interface IndexedDoc {
  doc: KnowledgeDocument;
  tokens: string[];
  termFreq: Map<string, number>;
  trigrams: Map<string, number>;
  trigramNorm: number;
  length: number;
}

export class HybridKnowledgeRetriever {
  private indexed: IndexedDoc[] = [];
  private docFreq = new Map<string, number>();
  private avgDocLen = 1;

  constructor(docs: KnowledgeDocument[] = JOKIIN_KNOWLEDGE_BASE) {
    this.reindex(docs);
  }

  public reindex(docs: KnowledgeDocument[]): void {
    const activePublic = docs.filter((d) => d.isActive && d.accessScope === 'public');
    this.docFreq.clear();
    let totalLen = 0;

    this.indexed = activePublic.map((doc) => {
      // Weight title and tags more strongly in lexical + semantic representation
      const fullText = `${doc.title} ${doc.title} ${doc.tags.join(' ')} ${doc.tags.join(' ')} ${doc.content}`;
      const tokens = tokenizeForSearch(fullText);
      const termFreq = new Map<string, number>();
      const seen = new Set<string>();
      for (const t of tokens) {
        termFreq.set(t, (termFreq.get(t) ?? 0) + 1);
        if (!seen.has(t)) {
          seen.add(t);
          this.docFreq.set(t, (this.docFreq.get(t) ?? 0) + 1);
        }
      }
      const trigrams = buildCharTrigrams(`${doc.title} ${doc.tags.join(' ')} ${doc.content}`);
      const trigramNorm = vectorNorm(trigrams);
      totalLen += tokens.length;
      return {
        doc,
        tokens,
        termFreq,
        trigrams,
        trigramNorm,
        length: tokens.length,
      };
    });

    this.avgDocLen = this.indexed.length > 0 ? Math.max(1, totalLen / this.indexed.length) : 1;
  }

  public retrieve(
    normalizedQuery: string,
    memory: ConversationMemory,
    options?: {
      topK?: number;
      categories?: KnowledgeCategory[];
      serviceIdHint?: string | null;
    }
  ): RetrievalHit[] {
    const topK = options?.topK ?? 4;
    const queryTokens = tokenizeForSearch(normalizedQuery);
    const queryTrigrams = buildCharTrigrams(normalizedQuery);
    const queryNorm = vectorNorm(queryTrigrams);
    const nDocs = Math.max(1, this.indexed.length);
    const k1 = 1.5;
    const b = 0.75;

    const serviceHint = options?.serviceIdHint ?? memory.session.interestedServiceId;
    const activeTopic = memory.shortTerm.activeTopic;

    const hits: RetrievalHit[] = [];

    for (const item of this.indexed) {
      if (options?.categories && options.categories.length > 0 && !options.categories.includes(item.doc.category)) {
        continue;
      }

      // 1. BM25 score
      let bm25 = 0;
      for (const qt of queryTokens) {
        const tf = item.termFreq.get(qt) ?? 0;
        if (tf === 0) continue;
        const df = this.docFreq.get(qt) ?? 0;
        const idf = Math.log(1 + (nDocs - df + 0.5) / (df + 0.5));
        const denom = tf + k1 * (1 - b + (b * item.length) / this.avgDocLen);
        bm25 += idf * ((tf * (k1 + 1)) / denom);
      }

      // 2. Semantic char-3gram cosine similarity
      const semantic = cosineSimilarity(queryTrigrams, item.trigrams, queryNorm, item.trigramNorm);

      // 3. Context-aware & metadata ranking boost
      let contextBoost = 0;
      if (serviceHint && item.doc.serviceId === serviceHint) {
        contextBoost += 1.6;
      }
      if (activeTopic && item.doc.tags.some((tag) => activeTopic.includes(tag) || tag.includes(activeTopic))) {
        contextBoost += 0.7;
      }
      // Tag exact match boost
      for (const qt of queryTokens) {
        if (item.doc.tags.some((t) => t === qt || t.includes(qt))) {
          contextBoost += 0.45;
        }
      }

      const combined = bm25 * 0.55 + semantic * 3.5 + contextBoost;
      if (combined > 0.12) {
        hits.push({
          doc: item.doc,
          score: Number(combined.toFixed(4)),
          bm25Score: Number(bm25.toFixed(4)),
          semanticScore: Number(semantic.toFixed(4)),
          contextBoost: Number(contextBoost.toFixed(4)),
        });
      }
    }

    // Sort by combined score, then prefer newer updatedAt on tie
    hits.sort((a, bHit) => {
      if (Math.abs(bHit.score - a.score) > 0.001) return bHit.score - a.score;
      return bHit.doc.updatedAt.localeCompare(a.doc.updatedAt);
    });

    return hits.slice(0, topK);
  }
}

export const jokiinRetriever = new HybridKnowledgeRetriever();
