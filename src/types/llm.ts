import type { ConversationState, CustomerIntent, EscalationSummary } from '../aether/types';

export type AetherPersonaMode = 'trading' | 'cs_jokiin';

export type EngineStatus =
  | 'unsupported'
  | 'uninitialized'
  | 'consent_required'
  | 'downloading'
  | 'ready'
  | 'generating'
  | 'error';

export interface ModelInfo {
  id: string;
  name: string;
  sizeLabel: string;
  downloadBytesApprox: number;
  vramReq: string;
  description: string;
  recommended: boolean;
}

export interface LoadingProgress {
  progress: number; // 0 to 1
  text: string;
  currentStep: string;
}

export interface AetherRuntimeMeta {
  engineVersion: string;
  modelChecksum: number;
  runtimeProfile: string;
  activeDomain: 'jokiin' | 'trading' | 'general';
  neuralStatus: 'active' | 'error';
  thinkingBudget: string;
  reasoningSteps: number;
  verifiedPassed: boolean;
  fallbackStatus: 'none' | 'error_blocked';
  dialogueAct?: string;
  resolvedReferences?: string[];
  epistemicGrade?: string;
  provenanceSources?: string[];
  semanticAction?: string;
  alternativesConsidered?: number;
  genesisLoaded?: boolean;
  genesisParams?: number;
  csLayerUsed?: string;
  customerTone?: string;
}

export interface ChatMessage {
  id: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp: number;
  isFallback?: boolean;
  meta?: {
    tokenCount?: number;
    durationMs?: number;
    modelId?: string;
    intent?: CustomerIntent;
    state?: ConversationState;
    confidence?: number;
    escalation?: EscalationSummary | null;
    runtimeMeta?: AetherRuntimeMeta;
  };
}

export interface WebGPUCapability {
  supported: boolean;
  adapterName?: string;
  reason?: string;
}
