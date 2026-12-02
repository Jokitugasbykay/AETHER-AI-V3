import { useState, useEffect, useMemo, useCallback } from 'react';
import { Header } from './components/Header';
import { ChatInterface } from './components/ChatInterface';
import { AnalyticsOverview } from './components/AnalyticsOverview';
import { AetherEvaluationPanel } from './components/AetherEvaluationPanel';
import { ModelConsentModal } from './components/ModelConsentModal';
import { TradeListModal } from './components/TradeListModal';
import { SettingsModal } from './components/SettingsModal';
import { calculateTradeMetrics } from './analytics/engine';
import { SYNTHETIC_TRADES } from './data/syntheticTrades';
import { detectWebGPU } from './llm/webgpu';
import { SUPPORTED_MODELS, DEFAULT_MODEL_ID } from './llm/models';
import { aetherEngine } from './llm/engine';
import {
  initAetherV53Core,
  processWithAetherV53,
  resetAetherV53Session,
} from './aether/v53Bridge';
import type { ConversationState, CustomerIntent, LiveSessionTelemetry } from './aether/types';
import {
  getUserConsent,
  setUserConsent,
  getStoredModelId,
  setStoredModelId,
  getStoredChatHistory,
  setStoredChatHistory,
  clearStoredChatHistory,
  getStoredPersonaMode,
  setStoredPersonaMode,
  getOrCreateJokiinSessionId,
  resetJokiinSessionId,
} from './storage/localStorage';
import type {
  AetherPersonaMode,
  ChatMessage,
  EngineStatus,
  LoadingProgress,
  WebGPUCapability,
} from './types/llm';
import type { TradingSession } from './types/trade';

const INITIAL_TELEMETRY: LiveSessionTelemetry = {
  totalMessages: 0,
  avgLatencyMs: 0,
  escalationsTriggered: 0,
  threatsBlocked: 0,
  policyChecksPassed: 0,
  lastIntent: null,
  lastState: 'GREETING',
  lastConfidence: 0,
};

export function App() {
  const [activeTab, setActiveTab] = useState<'chat' | 'analytics'>('chat');
  const [dashboardView, setDashboardView] = useState<'trading' | 'aether_v4'>('trading');
  const [personaMode, setPersonaMode] = useState<AetherPersonaMode>(() => getStoredPersonaMode());
  const [webgpu, setWebgpu] = useState<WebGPUCapability | null>(null);
  const [engineStatus, setEngineStatus] = useState<EngineStatus>('uninitialized');
  const [loadingProgress, setLoadingProgress] = useState<LoadingProgress | null>(null);
  const [selectedModelId, setSelectedModelId] = useState<string>(getStoredModelId() || DEFAULT_MODEL_ID);
  const [hasConsented, setHasConsented] = useState<boolean>(getUserConsent());

  // Strictly isolated chat histories & session state between Jurnal Trading and CS JOKI.IN
  const [tradingMessages, setTradingMessages] = useState<ChatMessage[]>(() =>
    getStoredChatHistory('trading')
  );
  const [jokiinMessages, setJokiinMessages] = useState<ChatMessage[]>(() =>
    getStoredChatHistory('cs_jokiin')
  );
  const [jokiinSessionId, setJokiinSessionId] = useState<string>(() => getOrCreateJokiinSessionId());
  const [followUps, setFollowUps] = useState<string[]>([]);
  const [liveTelemetry, setLiveTelemetry] = useState<LiveSessionTelemetry>(INITIAL_TELEMETRY);

  // Interactive dataset filters shared between Dashboard and Trading Chat context
  const [selectedSession, setSelectedSession] = useState<'ALL' | TradingSession>('ALL');
  const [selectedPair, setSelectedPair] = useState<'ALL' | string>('ALL');

  // Modals state
  const [isConsentOpen, setIsConsentOpen] = useState(false);
  const [isTradeListOpen, setIsTradeListOpen] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

  const activeMessages = personaMode === 'cs_jokiin' ? jokiinMessages : tradingMessages;

  const availablePairs = useMemo(() => {
    return Array.from(new Set(SYNTHETIC_TRADES.map((t) => t.pair)));
  }, []);

  const filteredTrades = useMemo(() => {
    return SYNTHETIC_TRADES.filter((t) => {
      if (selectedSession !== 'ALL' && t.session !== selectedSession) return false;
      if (selectedPair !== 'ALL' && t.pair !== selectedPair) return false;
      return true;
    });
  }, [selectedSession, selectedPair]);

  const activeFilterLabel = useMemo(() => {
    const parts: string[] = [];
    if (selectedSession !== 'ALL') parts.push(`Sesi ${selectedSession}`);
    if (selectedPair !== 'ALL') parts.push(selectedPair);
    return parts.length > 0 ? parts.join(' + ') : null;
  }, [selectedSession, selectedPair]);

  const metrics = useMemo(() => {
    return calculateTradeMetrics(filteredTrades, 10000);
  }, [filteredTrades]);

  useEffect(() => {
    void initAetherV53Core('resmlp').catch((err) => {
      console.error('Inisialisasi AETHER V5.3 WASM core gagal:', err);
    });
  }, []);

  useEffect(() => {
    let isMounted = true;
    detectWebGPU().then((cap) => {
      if (!isMounted) return;
      setWebgpu(cap);
      if (!cap.supported) {
        setEngineStatus('unsupported');
      }
    });
    return () => {
      isMounted = false;
    };
  }, []);

  useEffect(() => {
    setStoredChatHistory(tradingMessages, 'trading');
  }, [tradingMessages]);

  useEffect(() => {
    setStoredChatHistory(jokiinMessages, 'cs_jokiin');
  }, [jokiinMessages]);

  const loadModel = useCallback(async (modelId: string) => {
    setEngineStatus('downloading');
    setLoadingProgress({ progress: 0.05, text: 'Menyiapkan modul WebLLM...', currentStep: 'Inisialisasi' });

    try {
      await aetherEngine.initializeModel(modelId, (p) => {
        setLoadingProgress(p);
      });
      setEngineStatus('ready');
      setLoadingProgress(null);
    } catch (err) {
      console.error('Gagal menginisialisasi model WebLLM:', err);
      setEngineStatus('error');
      setLoadingProgress(null);
      setTradingMessages((prev) => [
        ...prev,
        {
          id: `err-${Date.now()}`,
          role: 'assistant',
          content: `Pemberitahuan: Kendala saat memuat model eksperimental (${err instanceof Error ? err.message : String(err)}). Sistem tetap berjalan di AETHER Core Pribadi.`,
          timestamp: Date.now(),
          isFallback: true,
        },
      ]);
    }
  }, []);

  const handleSelectModelId = (modelId: string) => {
    setSelectedModelId(modelId);
    setStoredModelId(modelId);
  };

  const handleConfirmConsent = (modelId: string) => {
    setUserConsent(true);
    setHasConsented(true);
    handleSelectModelId(modelId);
    setIsConsentOpen(false);
    loadModel(modelId);
  };

  const handleRevokeConsent = () => {
    setUserConsent(false);
    setHasConsented(false);
    setEngineStatus(webgpu?.supported ? 'uninitialized' : 'unsupported');
  };

  const handleChangePersonaMode = (mode: AetherPersonaMode) => {
    setPersonaMode(mode);
    setStoredPersonaMode(mode);
    setFollowUps([]);
    setDashboardView(mode === 'cs_jokiin' ? 'aether_v4' : 'trading');
  };

  const handleSendMessage = async (text: string) => {
    const userMsg: ChatMessage = {
      id: `u-${Date.now()}`,
      role: 'user',
      content: text,
      timestamp: Date.now(),
    };

    // Shared AETHER V5.3 Cognitive Core (Rust/WASM): JOKI.IN Customer Service domain
    if (personaMode === 'cs_jokiin') {
      const nextJokiin = [...jokiinMessages, userMsg];
      setJokiinMessages(nextJokiin);

      try {
        const v53Res = await processWithAetherV53({
          domain: 'jokiin',
          userId: 'local_web_user',
          sessionId: jokiinSessionId,
          message: text,
        });
        setFollowUps([]);

        const mappedIntent = v53Res.intent.toLowerCase() as CustomerIntent;
        const mappedState: ConversationState = v53Res.escalation_needed
          ? 'HUMAN_HANDOFF'
          : 'EXPLORATION';

        setLiveTelemetry((prev) => {
          const nextTotal = prev.totalMessages + 1;
          const nextAvg = (prev.avgLatencyMs * prev.totalMessages + v53Res.latencyMs) / nextTotal;
          const isThreat =
            v53Res.intent === 'SecurityThreat' || v53Res.intent === 'JokiAcademicIntegrity';
          return {
            totalMessages: nextTotal,
            avgLatencyMs: Number(nextAvg.toFixed(2)),
            escalationsTriggered: prev.escalationsTriggered + (v53Res.escalation_needed ? 1 : 0),
            threatsBlocked: prev.threatsBlocked + (isThreat ? 1 : 0),
            policyChecksPassed: prev.policyChecksPassed + (v53Res.verified_passed ? 1 : 0),
            lastIntent: mappedIntent,
            lastState: mappedState,
            lastConfidence: v53Res.confidence,
          };
        });

        const collectedInfo: string[] = [];
        if (v53Res.resolved_references.length > 0) {
          collectedInfo.push(`Layanan/Topik: ${v53Res.resolved_references.join(', ')}`);
        }
        if (v53Res.derived_final_cost != null) {
          collectedInfo.push(`Estimasi/Budget: Rp${v53Res.derived_final_cost.toLocaleString('id-ID')}`);
        }
        if (collectedInfo.length === 0) {
          collectedInfo.push(`Pesan: ${text.slice(0, 120)}`);
        }

        const botMsg: ChatMessage = {
          id: `a-${Date.now()}`,
          role: 'assistant',
          content: v53Res.reply,
          timestamp: Date.now(),
          isFallback: false,
          meta: {
            durationMs: Math.max(1, Math.round(v53Res.latencyMs)),
            modelId: `aether-v${v53Res.engine_version}-wasm`,
            intent: mappedIntent,
            state: mappedState,
            confidence: v53Res.confidence,
            escalation: v53Res.escalation_needed
              ? {
                  required: true,
                  dispatchedToLiveSystem: false,
                  reason: v53Res.intent,
                  customerProblem: text,
                  serviceType: v53Res.resolved_references[0] || 'Konsultasi JOKI.IN',
                  collectedInfo,
                  lastStatus: mappedState,
                  requiredAction: 'Konfirmasi langsung ke WhatsApp Admin resmi JOKI.IN.',
                  officialAdminChannels: [
                    '+62 822-4504-6266',
                    '+60 11-5563-9233',
                    '+62 896-2075-0316',
                  ],
                }
              : null,
            runtimeMeta: v53Res.runtimeMeta,
          },
        };
        setJokiinMessages([...nextJokiin, botMsg]);
      } catch (err) {
        // Explicit error handling: NEVER silently fall back to V4.1 or TypeScript rule stubs
        const errMsg = err instanceof Error ? err.message : String(err);
        const blockedBotMsg: ChatMessage = {
          id: `a-${Date.now()}`,
          role: 'assistant',
          content: `Gangguan runtime AETHER V5.3 WASM: ${errMsg}. Sistem tidak mengalihkan diam-diam ke mesin lama; silakan muat ulang halaman atau hubungi Admin resmi.`,
          timestamp: Date.now(),
          isFallback: true,
          meta: {
            modelId: 'aether-v5.3-error',
            runtimeMeta: {
              engineVersion: '5.3.0',
              modelChecksum: 0,
              runtimeProfile: 'V53-ContextResMLP-2.4M',
              activeDomain: 'jokiin',
              neuralStatus: 'error',
              thinkingBudget: 'standard',
              reasoningSteps: 0,
              verifiedPassed: false,
              fallbackStatus: 'error_blocked',
            },
          },
        };
        setJokiinMessages([...nextJokiin, blockedBotMsg]);
      }
      return;
    }

    // Shared AETHER V5.2 Neuro-Symbolic Rust/WASM Core: Trading Journal domain (strictly isolated)
    const nextTrading = [...tradingMessages, userMsg];
    setTradingMessages(nextTrading);

    if (engineStatus === 'ready' && aetherEngine.isReady()) {
      setEngineStatus('generating');

      const botMsgId = `a-${Date.now()}`;
      const placeholderBotMsg: ChatMessage = {
        id: botMsgId,
        role: 'assistant',
        content: '',
        timestamp: Date.now(),
        isFallback: false,
      };

      setTradingMessages([...nextTrading, placeholderBotMsg]);

      await aetherEngine.generateStream(
        nextTrading,
        metrics,
        (delta) => {
          setTradingMessages((prev) =>
            prev.map((m) => (m.id === botMsgId ? { ...m, content: m.content + delta } : m))
          );
        },
        () => {
          setEngineStatus('ready');
        },
        (error) => {
          console.error('Streaming error:', error);
          setEngineStatus('ready');
          setTradingMessages((prev) =>
            prev.map((m) =>
              m.id === botMsgId
                ? {
                    ...m,
                    content: `${m.content}\n\nGangguan WebLLM (${error.message}). Silakan coba lagi atau gunakan AETHER V5.2 Core.`,
                    isFallback: true,
                  }
                : m
            )
          );
        }
      );
    } else {
      try {
        const v53TradeRes = await processWithAetherV53({
          domain: 'trading',
          userId: 'local_web_user',
          sessionId: `trading-${jokiinSessionId}`,
          message: text,
          trades: filteredTrades.map((t) => ({
            pair: t.pair,
            session: t.session,
            pnl: t.pnl,
            return_r: t.returnR,
          })),
          initialCapital: 10000,
        });
        setFollowUps([]);
        const botMsg: ChatMessage = {
          id: `a-${Date.now()}`,
          role: 'assistant',
          content: v53TradeRes.reply,
          timestamp: Date.now(),
          isFallback: false,
          meta: {
            durationMs: Math.max(1, Math.round(v53TradeRes.latencyMs)),
            modelId: `aether-v${v53TradeRes.engine_version}-wasm`,
            confidence: v53TradeRes.confidence,
            runtimeMeta: v53TradeRes.runtimeMeta,
          },
        };
        setTradingMessages([...nextTrading, botMsg]);
      } catch (err) {
        const errMsg = err instanceof Error ? err.message : String(err);
        const blockedBotMsg: ChatMessage = {
          id: `a-${Date.now()}`,
          role: 'assistant',
          content: `Gangguan runtime AETHER V5.3 WASM (Trading): ${errMsg}. Sistem tidak mengarang angka simulasi.`,
          timestamp: Date.now(),
          isFallback: true,
          meta: {
            modelId: 'aether-v5.3-error',
            runtimeMeta: {
              engineVersion: '5.3.0',
              modelChecksum: 0,
              runtimeProfile: 'V53-ContextResMLP-2.4M',
              activeDomain: 'trading',
              neuralStatus: 'error',
              thinkingBudget: 'standard',
              reasoningSteps: 0,
              verifiedPassed: false,
              fallbackStatus: 'error_blocked',
            },
          },
        };
        setTradingMessages([...nextTrading, blockedBotMsg]);
      }
    }
  };

  const handleStopGeneration = async () => {
    await aetherEngine.interrupt();
    setEngineStatus('ready');
  };

  const handleClearChat = () => {
    clearStoredChatHistory(personaMode);
    if (personaMode === 'cs_jokiin') {
      void resetAetherV53Session('jokiin', 'local_web_user', jokiinSessionId);
      const freshId = resetJokiinSessionId();
      setJokiinSessionId(freshId);
      setJokiinMessages([]);
      setLiveTelemetry(INITIAL_TELEMETRY);
    } else {
      void resetAetherV53Session('trading', 'local_web_user', `trading-${jokiinSessionId}`);
      setTradingMessages([]);
    }
    setFollowUps([]);
  };

  const handleAskAboutFilter = () => {
    setActiveTab('chat');
    if (personaMode !== 'trading') {
      handleChangePersonaMode('trading');
    }
    if (selectedPair !== 'ALL') {
      handleSendMessage(`Analisis performa pair ${selectedPair} pada filter aktif`);
    } else if (selectedSession !== 'ALL') {
      handleSendMessage(`Analisis performa sesi ${selectedSession} pada filter aktif`);
    } else {
      handleSendMessage('Berapa profit factor, win rate, dan drawdown dari data ini?');
    }
  };

  const loadedModel = SUPPORTED_MODELS.find((m) => m.id === selectedModelId);

  return (
    <div
      style={{
        height: activeTab === 'chat' ? '100dvh' : 'auto',
        minHeight: '100dvh',
        display: 'flex',
        flexDirection: 'column',
        overflow: activeTab === 'chat' ? 'hidden' : 'visible',
      }}
    >
      <Header
        engineStatus={engineStatus}
        personaMode={personaMode}
        loadedModelName={engineStatus === 'ready' ? loadedModel?.name || selectedModelId : null}
        onOpenSettings={() => setIsSettingsOpen(true)}
        onOpenTradeList={() => setIsTradeListOpen(true)}
        activeTab={activeTab}
        setActiveTab={setActiveTab}
      />

      <main
        style={{
          flex: 1,
          minHeight: 0,
          display: 'flex',
          flexDirection: 'column',
          padding: '10px 12px',
          maxWidth: '1440px',
          margin: '0 auto',
          width: '100%',
        }}
      >
        {activeTab === 'chat' ? (
          <ChatInterface
            messages={activeMessages}
            followUps={followUps}
            personaMode={personaMode}
            onChangePersonaMode={handleChangePersonaMode}
            onSendMessage={handleSendMessage}
            onStopGeneration={handleStopGeneration}
            onClearChat={handleClearChat}
            engineStatus={engineStatus}
            loadingProgress={loadingProgress}
            activeFilterLabel={activeFilterLabel}
            activeTradeCount={filteredTrades.length}
            onResetFilters={() => {
              setSelectedSession('ALL');
              setSelectedPair('ALL');
            }}
          />
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '14px' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
              <button
                type="button"
                onClick={() => setDashboardView('trading')}
                style={{
                  padding: '6px 12px',
                  borderRadius: '8px',
                  fontSize: '12px',
                  fontWeight: 600,
                  border:
                    dashboardView === 'trading'
                      ? '1px solid rgba(56, 189, 248, 0.5)'
                      : '1px solid var(--border-subtle)',
                  background:
                    dashboardView === 'trading' ? 'rgba(56, 189, 248, 0.16)' : 'var(--bg-card)',
                  color: dashboardView === 'trading' ? '#7dd3fc' : 'var(--text-secondary)',
                }}
              >
                Metrik Jurnal Trading (Simulasi)
              </button>
              <button
                type="button"
                onClick={() => setDashboardView('aether_v4')}
                style={{
                  padding: '6px 12px',
                  borderRadius: '8px',
                  fontSize: '12px',
                  fontWeight: 600,
                  border:
                    dashboardView === 'aether_v4'
                      ? '1px solid rgba(16, 185, 129, 0.5)'
                      : '1px solid var(--border-subtle)',
                  background:
                    dashboardView === 'aether_v4' ? 'rgba(16, 185, 129, 0.16)' : 'var(--bg-card)',
                  color: dashboardView === 'aether_v4' ? '#34d399' : 'var(--text-secondary)',
                }}
              >
                Evaluasi AETHER V4.1 · CS JOKI.IN
              </button>
            </div>

            {dashboardView === 'trading' ? (
              <AnalyticsOverview
                metrics={metrics}
                availablePairs={availablePairs}
                selectedSession={selectedSession}
                selectedPair={selectedPair}
                onSelectSession={setSelectedSession}
                onSelectPair={setSelectedPair}
                onAskAboutFilter={handleAskAboutFilter}
              />
            ) : (
              <AetherEvaluationPanel liveTelemetry={liveTelemetry} />
            )}
          </div>
        )}
      </main>

      {/* Modals */}
      <ModelConsentModal
        isOpen={isConsentOpen}
        onClose={() => setIsConsentOpen(false)}
        onConfirmConsent={handleConfirmConsent}
        models={SUPPORTED_MODELS}
        selectedModelId={selectedModelId}
        onSelectModelId={handleSelectModelId}
      />

      <TradeListModal
        isOpen={isTradeListOpen}
        onClose={() => setIsTradeListOpen(false)}
        trades={filteredTrades}
      />

      <SettingsModal
        isOpen={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
        personaMode={personaMode}
        onChangePersonaMode={handleChangePersonaMode}
        models={SUPPORTED_MODELS}
        selectedModelId={selectedModelId}
        onSelectModelId={handleSelectModelId}
        hasConsented={hasConsented}
        engineStatus={engineStatus}
        onLoadModel={() => loadModel(selectedModelId)}
        onOpenConsent={() => setIsConsentOpen(true)}
        onRevokeConsent={handleRevokeConsent}
        onClearChat={handleClearChat}
        webgpu={webgpu}
      />
    </div>
  );
}

export default App;
