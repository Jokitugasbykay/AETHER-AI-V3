import { useState, useEffect, useMemo, useCallback } from 'react';
import { Header } from './components/Header';
import { ChatInterface } from './components/ChatInterface';
import { AnalyticsOverview } from './components/AnalyticsOverview';
import { ModelConsentModal } from './components/ModelConsentModal';
import { TradeListModal } from './components/TradeListModal';
import { SettingsModal } from './components/SettingsModal';
import { calculateTradeMetrics } from './analytics/engine';
import { SYNTHETIC_TRADES } from './data/syntheticTrades';
import { detectWebGPU } from './llm/webgpu';
import { SUPPORTED_MODELS, DEFAULT_MODEL_ID } from './llm/models';
import { aetherEngine } from './llm/engine';
import { runAetherCore } from './llm/aetherCore';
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
} from './storage/localStorage';
import type {
  AetherPersonaMode,
  ChatMessage,
  EngineStatus,
  LoadingProgress,
  WebGPUCapability,
} from './types/llm';
import type { TradingSession } from './types/trade';

export function App() {
  const [activeTab, setActiveTab] = useState<'chat' | 'analytics'>('chat');
  const [personaMode, setPersonaMode] = useState<AetherPersonaMode>(() => getStoredPersonaMode());
  const [webgpu, setWebgpu] = useState<WebGPUCapability | null>(null);
  const [engineStatus, setEngineStatus] = useState<EngineStatus>('uninitialized');
  const [loadingProgress, setLoadingProgress] = useState<LoadingProgress | null>(null);
  const [selectedModelId, setSelectedModelId] = useState<string>(getStoredModelId() || DEFAULT_MODEL_ID);
  const [hasConsented, setHasConsented] = useState<boolean>(getUserConsent());
  const [messages, setMessages] = useState<ChatMessage[]>(() => getStoredChatHistory());
  const [followUps, setFollowUps] = useState<string[]>([]);

  // Interactive dataset filters shared between Dashboard and Chat context
  const [selectedSession, setSelectedSession] = useState<'ALL' | TradingSession>('ALL');
  const [selectedPair, setSelectedPair] = useState<'ALL' | string>('ALL');

  // Modals state
  const [isConsentOpen, setIsConsentOpen] = useState(false);
  const [isTradeListOpen, setIsTradeListOpen] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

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

  // Precomputed deterministic metrics from active (filtered or full) synthetic trades
  const metrics = useMemo(() => {
    return calculateTradeMetrics(filteredTrades, 10000);
  }, [filteredTrades]);

  // Check WebGPU hardware capabilities on mount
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

  // Save messages to local storage whenever they change
  useEffect(() => {
    setStoredChatHistory(messages);
  }, [messages]);

  // Model loading handler triggered after explicit user consent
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
      setMessages((prev) => [
        ...prev,
        {
          id: `err-${Date.now()}`,
          role: 'assistant',
          content: `Pemberitahuan: Terjadi kendala saat memuat bobot model (${err instanceof Error ? err.message : String(err)}). Sistem tetap dapat merespons di Mode Deterministik.`,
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
  };

  const handleSendMessage = async (text: string) => {
    const userMsg: ChatMessage = {
      id: `u-${Date.now()}`,
      role: 'user',
      content: text,
      timestamp: Date.now(),
    };

    const newMessages = [...messages, userMsg];
    setMessages(newMessages);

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

      setMessages([...newMessages, placeholderBotMsg]);

      await aetherEngine.generateStream(
        newMessages,
        metrics,
        (delta) => {
          setMessages((prev) =>
            prev.map((m) => (m.id === botMsgId ? { ...m, content: m.content + delta } : m))
          );
        },
        () => {
          setEngineStatus('ready');
        },
        (error) => {
          console.error('Streaming error:', error);
          setEngineStatus('ready');
          const coreRes = runAetherCore(text, messages, metrics, personaMode);
          setFollowUps(coreRes.followUps);
          setMessages((prev) =>
            prev.map((m) =>
              m.id === botMsgId
                ? {
                    ...m,
                    content:
                      m.content +
                      `\n\n*(Beralih ke AETHER Core Pribadi: ${error.message})*\n\n` +
                      coreRes.reply,
                    isFallback: true,
                  }
                : m
            )
          );
        }
      );
    } else {
      const start = performance.now();
      const coreRes = runAetherCore(text, messages, metrics, personaMode);
      const durationMs = Math.max(1, Math.round(performance.now() - start));
      setFollowUps(coreRes.followUps);
      const botMsg: ChatMessage = {
        id: `a-${Date.now()}`,
        role: 'assistant',
        content: coreRes.reply,
        timestamp: Date.now(),
        isFallback: true,
        meta: {
          durationMs,
          modelId: `aether-core-${personaMode}`,
        },
      };
      setMessages([...newMessages, botMsg]);
    }
  };

  const handleStopGeneration = async () => {
    await aetherEngine.interrupt();
    setEngineStatus('ready');
  };

  const handleClearChat = () => {
    clearStoredChatHistory();
    setMessages([]);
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
            messages={messages}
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
          <AnalyticsOverview
            metrics={metrics}
            availablePairs={availablePairs}
            selectedSession={selectedSession}
            selectedPair={selectedPair}
            onSelectSession={setSelectedSession}
            onSelectPair={setSelectedPair}
            onAskAboutFilter={handleAskAboutFilter}
          />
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
