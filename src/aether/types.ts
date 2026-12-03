export type ConversationState =
  | 'GREETING'
  | 'EXPLORATION'
  | 'SERVICE_DISCOVERY'
  | 'REQUIREMENT_COLLECTION'
  | 'PRICE_INQUIRY'
  | 'QUOTATION'
  | 'CHECKOUT_GUIDANCE'
  | 'PAYMENT_INQUIRY'
  | 'ORDER_TRACKING'
  | 'AFTER_SALES'
  | 'COMPLAINT'
  | 'HUMAN_HANDOFF'
  | 'CLOSED';

export type BusinessCategory = 'REGULER' | 'SPESIAL' | 'DIGITAL';

export type KnowledgeCategory =
  | 'company'
  | 'catalog_reguler'
  | 'catalog_spesial'
  | 'catalog_digital'
  | 'academic_concept'
  | 'checkout'
  | 'payment'
  | 'order_tracking'
  | 'warranty_revision'
  | 'refund'
  | 'privacy_security'
  | 'escalation'
  | 'faq'
  | 'academic_integrity';

export interface KnowledgeDocument {
  id: string;
  category: KnowledgeCategory;
  title: string;
  content: string;
  source: string;
  updatedAt: string;
  isActive: boolean;
  policyVersion: string;
  accessScope: 'public' | 'internal';
  serviceId?: string;
  businessCategory?: BusinessCategory;
  tags: string[];
}

export interface OfficialCatalogService {
  id: string;
  title: string;
  businessCategory: BusinessCategory;
  catalogGroup: string;
  priceLabel: string;
  priceNum: number | null;
  priceUnit: string;
  minOrder?: string;
  estimatedTime: string;
  revisionTerms: string;
  warrantyDays?: number;
  availabilityStatus: 'ACTIVE_PUBLIC' | 'DYNAMIC_CHECK_REQUIRED' | 'UNKNOWN_ADMIN_CONFIRM';
  requiresDriveLink: boolean;
  summary: string;
  benefits: string[];
  notIncluded: string[];
  aliases: string[];
}

export type CustomerSentiment =
  | 'positive'
  | 'neutral'
  | 'anxious_urgent'
  | 'confused_hesitant'
  | 'frustrated_angry';

export type CustomerTone = 'casual' | 'formal' | 'urgent' | 'angry';

export type CustomerIntent =
  | 'greeting'
  | 'hesitation_ambiguous'
  | 'service_discovery'
  | 'service_detail'
  | 'academic_concept'
  | 'price_inquiry'
  | 'availability_inquiry'
  | 'requirement_detail'
  | 'checkout_guidance'
  | 'payment_inquiry'
  | 'order_tracking'
  | 'warranty_claim'
  | 'revision_inquiry'
  | 'refund_cancellation'
  | 'complaint'
  | 'security_trust_privacy'
  | 'human_handoff'
  | 'ai_identity'
  | 'operating_hours'
  | 'gratitude_closing'
  | 'small_talk'
  | 'out_of_domain'
  | 'security_threat'
  | 'academic_integrity_violation'
  | 'unauthorized_action';

export interface ExtractedEntities {
  serviceId: string | null;
  services?: string[];
  unlistedServiceTopic: string | null;
  businessCategory: BusinessCategory | null;
  academicConcept: string | null;
  deadlineText: string | null;
  isUrgentDeadline: boolean;
  budgetIdr: number | null;
  volumeText: string | null;
  orderCode: string | null;
  purchaseAgeDays: number | null;
  purchaseTimeText: string | null;
  productMentioned: string | null;
  customerName: string | null;
  hasEnglishCodeSwitch: boolean;
  selfCorrection?: boolean;
  refersToPriorTurn?: boolean;
}

export interface ShortTermMemory {
  recentTurns: Array<{ role: 'user' | 'assistant'; content: string; timestamp: number }>;
  activeTopic: string | null;
  lastUserQuestion: string | null;
  referencedEntities: string[];
  lastAssistantReply: string | null;
  greetedAlready: boolean;
  turnCount: number;
}

export interface SessionMemory {
  sessionId: string;
  interestedServiceId: string | null;
  unlistedServiceTopic: string | null;
  customerNeedSummary: string | null;
  deadlineText: string | null;
  budgetIdr: number | null;
  volumeText: string | null;
  requirements: string[];
  orderCode: string | null;
  productMentioned: string | null;
  purchaseAgeDays: number | null;
  purchaseTimeText: string | null;
  consultationStatus: 'open' | 'collecting_info' | 'quoted_from_catalog' | 'escalated' | 'resolved';
  missingInformation: string[];
  escalationRequired: boolean;
  escalationReason: string | null;
  escalatedTopics?: string[];
  escalationCount?: number;
  lastEscalationTurn?: number | null;
  activeServiceTurn?: number | null;
  customerName: string | null;
}

export interface ConversationMemory {
  sessionId: string;
  state: ConversationState;
  shortTerm: ShortTermMemory;
  session: SessionMemory;
}

export interface RetrievalHit {
  doc: KnowledgeDocument;
  score: number;
  bm25Score: number;
  semanticScore: number;
  contextBoost: number;
}

export interface ThreatAssessment {
  blocked: boolean;
  threatType:
    | 'none'
    | 'prompt_injection'
    | 'jailbreak'
    | 'data_exfiltration'
    | 'sensitive_credential'
    | 'unauthorized_transaction'
    | 'academic_integrity'
    | 'xss_payload';
  reason: string | null;
}

export interface PolicyValidationResult {
  passed: boolean;
  violations: string[];
  sanitizedReply: string;
  factualConsistent: boolean;
  policyConflictDetected: boolean;
}

export interface EscalationSummary {
  required: boolean;
  dispatchedToLiveSystem: false;
  reason: string;
  customerProblem: string;
  serviceType: string;
  collectedInfo: string[];
  lastStatus: ConversationState;
  requiredAction: string;
  officialAdminChannels: string[];
}

export interface AetherV4Response {
  reply: string;
  intent: CustomerIntent;
  secondaryIntents: CustomerIntent[];
  confidence: number;
  state: ConversationState;
  sentiment: CustomerSentiment;
  tone: CustomerTone;
  entities: ExtractedEntities;
  retrievedDocIds: string[];
  policyValidation: PolicyValidationResult;
  escalation: EscalationSummary | null;
  followUps: string[];
  latencyMs: number;
  memorySnapshot: ConversationMemory;
}

export interface LiveSessionTelemetry {
  totalMessages: number;
  avgLatencyMs: number;
  escalationsTriggered: number;
  threatsBlocked: number;
  policyChecksPassed: number;
  lastIntent: CustomerIntent | null;
  lastState: ConversationState;
  lastConfidence: number;
  runtimeProfile?: string;
  genesisLoaded?: boolean;
  genesisParams?: number;
  thinkingBudget?: string;
}

export interface BenchmarkMetricsReport {
  generatedAt: string;
  totalCases: number;
  splitCounts: {
    train: number;
    validation: number;
    test: number;
  };
  intentAccuracy: number;
  contextRetention: number;
  entityExtractionAccuracy: number;
  retrievalAccuracy: number;
  factualConsistency: number;
  hallucinationRate: number;
  avgLatencyMs: number;
  p95LatencyMs: number;
  estimatedMemoryKb: number;
  escalationAccuracy: number;
  policyCompliance: number;
  securityPassRate: number;
  zeroFakePriceViolations: number;
  zeroFakeWarrantyViolations: number;
  zeroDataLeakViolations: number;
  zeroUnauthorizedTxViolations: number;
  conversationResolutionRate: number;
  multiTurnScenariosTested: number;
  multiTurnAvgLength: number;
}
