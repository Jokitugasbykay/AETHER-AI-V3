import type {
  ConversationMemory,
  ConversationState,
  CustomerIntent,
  ExtractedEntities,
} from './types';

export function createEmptyMemory(sessionId: string): ConversationMemory {
  return {
    sessionId,
    state: 'GREETING',
    shortTerm: {
      recentTurns: [],
      activeTopic: null,
      lastUserQuestion: null,
      referencedEntities: [],
      lastAssistantReply: null,
      greetedAlready: false,
      turnCount: 0,
    },
    session: {
      sessionId,
      interestedServiceId: null,
      unlistedServiceTopic: null,
      customerNeedSummary: null,
      deadlineText: null,
      budgetIdr: null,
      volumeText: null,
      requirements: [],
      orderCode: null,
      productMentioned: null,
      purchaseAgeDays: null,
      purchaseTimeText: null,
      consultationStatus: 'open',
      missingInformation: [],
      escalationRequired: false,
      escalationReason: null,
      customerName: null,
    },
  };
}

export function cloneMemory(mem: ConversationMemory): ConversationMemory {
  return {
    sessionId: mem.sessionId,
    state: mem.state,
    shortTerm: {
      ...mem.shortTerm,
      recentTurns: mem.shortTerm.recentTurns.map((t) => ({ ...t })),
      referencedEntities: [...mem.shortTerm.referencedEntities],
    },
    session: {
      ...mem.session,
      requirements: [...mem.session.requirements],
      missingInformation: [...mem.session.missingInformation],
    },
  };
}

export function transitionConversationState(
  current: ConversationState,
  intent: CustomerIntent,
  entities: ExtractedEntities,
  escalationRequired: boolean
): ConversationState {
  if (escalationRequired || intent === 'human_handoff') return 'HUMAN_HANDOFF';
  switch (intent) {
    case 'greeting':
      return current === 'GREETING' ? 'GREETING' : current;
    case 'hesitation_ambiguous':
    case 'small_talk':
    case 'ai_identity':
    case 'operating_hours':
    case 'security_trust_privacy':
    case 'out_of_domain':
      return current === 'GREETING' ? 'EXPLORATION' : current;
    case 'service_discovery':
    case 'service_detail':
    case 'availability_inquiry':
      return 'SERVICE_DISCOVERY';
    case 'academic_concept':
      return current === 'SERVICE_DISCOVERY' || current === 'REQUIREMENT_COLLECTION'
        ? current
        : 'EXPLORATION';
    case 'requirement_detail':
      return 'REQUIREMENT_COLLECTION';
    case 'price_inquiry':
      return entities.volumeText || entities.deadlineText ? 'QUOTATION' : 'PRICE_INQUIRY';
    case 'checkout_guidance':
      return 'CHECKOUT_GUIDANCE';
    case 'payment_inquiry':
      return 'PAYMENT_INQUIRY';
    case 'order_tracking':
      return 'ORDER_TRACKING';
    case 'warranty_claim':
    case 'revision_inquiry':
      return 'AFTER_SALES';
    case 'complaint':
    case 'refund_cancellation':
      return 'COMPLAINT';
    case 'gratitude_closing':
      return 'CLOSED';
    case 'security_threat':
    case 'academic_integrity_violation':
    case 'unauthorized_action':
      return current;
    default:
      return 'EXPLORATION';
  }
}

export function updateMemoryBeforeGeneration(
  memory: ConversationMemory,
  rawUserMessage: string,
  intent: CustomerIntent,
  entities: ExtractedEntities
): ConversationMemory {
  const next = cloneMemory(memory);

  // Update short-term memory
  next.shortTerm.turnCount += 1;
  next.shortTerm.lastUserQuestion = rawUserMessage;
  next.shortTerm.recentTurns.push({
    role: 'user',
    content: rawUserMessage,
    timestamp: Date.now(),
  });
  if (next.shortTerm.recentTurns.length > 16) {
    next.shortTerm.recentTurns = next.shortTerm.recentTurns.slice(-16);
  }

  // Non-destructive context switching: update entities when newly provided,
  // preserve existing relevant session facts across side questions (e.g., "apa itu metodologi").
  if (entities.customerName) {
    next.session.customerName = entities.customerName;
  }
  if (entities.serviceId) {
    next.session.interestedServiceId = entities.serviceId;
    // Clear unrelated unlisted topic only if customer switched to a different catalog service
    if (entities.serviceId !== 'skripsi' && !entities.unlistedServiceTopic) {
      next.session.unlistedServiceTopic = null;
    }
    if (!next.shortTerm.referencedEntities.includes(entities.serviceId)) {
      next.shortTerm.referencedEntities.push(entities.serviceId);
    }
  }
  if (entities.unlistedServiceTopic) {
    next.session.unlistedServiceTopic = entities.unlistedServiceTopic;
    if (!next.shortTerm.referencedEntities.includes(entities.unlistedServiceTopic)) {
      next.shortTerm.referencedEntities.push(entities.unlistedServiceTopic);
    }
  }
  if (entities.deadlineText) {
    next.session.deadlineText = entities.deadlineText;
    if (!next.session.requirements.includes(`Deadline: ${entities.deadlineText}`)) {
      next.session.requirements.push(`Deadline: ${entities.deadlineText}`);
    }
  }
  if (entities.budgetIdr !== null) {
    next.session.budgetIdr = entities.budgetIdr;
    const budgetTag = `Budget: Rp${entities.budgetIdr.toLocaleString('id-ID')}`;
    next.session.requirements = next.session.requirements.filter((r) => !r.startsWith('Budget:'));
    next.session.requirements.push(budgetTag);
  }
  if (entities.volumeText) {
    next.session.volumeText = entities.volumeText;
    if (!next.session.requirements.includes(`Volume: ${entities.volumeText}`)) {
      next.session.requirements.push(`Volume: ${entities.volumeText}`);
    }
  }
  if (entities.orderCode) {
    next.session.orderCode = entities.orderCode;
  }
  if (entities.productMentioned) {
    next.session.productMentioned = entities.productMentioned;
    if (entities.productMentioned.toLowerCase().includes('gemini')) {
      next.session.interestedServiceId = 'gemini-pro-18-bulan';
    }
  }
  if (entities.purchaseAgeDays !== null) {
    next.session.purchaseAgeDays = entities.purchaseAgeDays;
    next.session.purchaseTimeText = entities.purchaseTimeText;
  }

  // Update active topic cleanly
  if (intent === 'warranty_claim') {
    next.shortTerm.activeTopic = 'warranty_claim';
  } else if (intent === 'payment_inquiry') {
    next.shortTerm.activeTopic = 'payment';
  } else if (intent === 'order_tracking') {
    next.shortTerm.activeTopic = 'order_tracking';
  } else if (intent === 'revision_inquiry') {
    next.shortTerm.activeTopic = 'revision';
  } else if (intent === 'refund_cancellation') {
    next.shortTerm.activeTopic = 'refund';
  } else if (intent === 'checkout_guidance') {
    next.shortTerm.activeTopic = 'checkout';
  } else if (entities.unlistedServiceTopic) {
    next.shortTerm.activeTopic = entities.unlistedServiceTopic;
  } else if (entities.serviceId) {
    next.shortTerm.activeTopic = entities.serviceId;
  }

  // Keep missing information up-to-date
  const missing: string[] = [];
  if (intent === 'warranty_claim') {
    if (next.session.purchaseAgeDays === null) missing.push('Tanggal pembelian produk');
    if (!next.session.orderCode) missing.push('Kode pesanan / bukti transaksi');
  } else if (intent === 'order_tracking' || intent === 'payment_inquiry') {
    if (!next.session.orderCode) missing.push('Nomor Order ID (NUG... / SPCL...)');
  } else if (intent === 'price_inquiry' || intent === 'requirement_detail') {
    if (!next.session.interestedServiceId && !next.session.unlistedServiceTopic) {
      missing.push('Jenis layanan');
    }
    if (!next.session.deadlineText) missing.push('Tanggal deadline');
  }
  next.session.missingInformation = missing;

  return next;
}

export function recordAssistantTurn(
  memory: ConversationMemory,
  reply: string,
  newState: ConversationState,
  escalationRequired: boolean,
  escalationReason: string | null
): ConversationMemory {
  const next = cloneMemory(memory);
  next.state = newState;
  next.shortTerm.lastAssistantReply = reply;
  if (/^(halo|hai|selamat)\b/i.test(reply.trim())) {
    next.shortTerm.greetedAlready = true;
  }
  next.shortTerm.recentTurns.push({
    role: 'assistant',
    content: reply,
    timestamp: Date.now(),
  });
  if (next.shortTerm.recentTurns.length > 16) {
    next.shortTerm.recentTurns = next.shortTerm.recentTurns.slice(-16);
  }
  if (escalationRequired) {
    next.session.escalationRequired = true;
    next.session.escalationReason = escalationReason;
    next.session.consultationStatus = 'escalated';
  } else if (newState === 'CLOSED') {
    next.session.consultationStatus = 'resolved';
  }
  return next;
}

/**
 * Strictly isolated per-customer/per-session memory store.
 * Guarantees zero cross-session memory leakage between different customers or modules.
 */
export class IsolatedSessionStore {
  private sessions = new Map<string, ConversationMemory>();

  public getOrCreate(sessionId: string): ConversationMemory {
    const existing = this.sessions.get(sessionId);
    if (existing) return cloneMemory(existing);
    const fresh = createEmptyMemory(sessionId);
    this.sessions.set(sessionId, fresh);
    return cloneMemory(fresh);
  }

  public save(memory: ConversationMemory): void {
    this.sessions.set(memory.sessionId, cloneMemory(memory));
  }

  public reset(sessionId: string): void {
    this.sessions.set(sessionId, createEmptyMemory(sessionId));
  }

  public delete(sessionId: string): void {
    this.sessions.delete(sessionId);
  }

  public has(sessionId: string): boolean {
    return this.sessions.has(sessionId);
  }

  public count(): number {
    return this.sessions.size;
  }
}

export const defaultJokiinSessionStore = new IsolatedSessionStore();
