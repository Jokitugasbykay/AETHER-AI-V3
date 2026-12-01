import { useState, useEffect, useMemo, useCallback } from 'react';
import { Header } from './components/Header';
import { WebGPUStatusBanner } from './components/WebGPUStatusBanner';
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
import { generateDeterministicInsight } from './llm/fallback';
import {
  getUserConsent,
  setUserConsent,
  getStoredModelId,
  setStoredModelId,
  getStoredChatHistory,
  setStoredChatHistory,
  clearStoredChatHistory,
} from './storage/localStorage';
import type { ChatMessage, EngineStatus, LoadingProgress, WebGPUCapability } from './types/llm';

export function App() {
  const [activeTab, setActiveTab] = useState<'chat' | 'analytics'>('chat');
  const [webgpu, setWebgpu] = useState<WebGPUCapability | null>(null);
  const [engineStatus, setEngineStatus] = useState<EngineStatus>('uninitialized');
  const [loadingProgress, setLoadingProgress] = useState<LoadingProgress | null>(null);
  const [selectedModelId, setSelectedModelId] = useState<string>(getStoredModelId() || DEFAULT_MODEL_ID);
  const [hasConsented, setHasConsented] = useState<boolean>(getUserConsent());
  const [messages, setMessages] = useState<ChatMessage[]>(() => getStoredChatHistory());

  // Modals state
  const [isConsentOpen, setIsConsentOpen] = useState(false);
  const [isTradeListOpen, setIsTradeListOpen] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

  // Precomputed deterministic metrics from synthetic trades
  const metrics = useMemo(() => {
    return calculateTradeMetrics(SYNTHETIC_TRADES, 10000);
  }, []);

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
      // Fallback message notification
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

  // Persist model choice whenever user switches model
  const handleSelectModelId = (modelId: string) => {
    setSelectedModelId(modelId);
    setStoredModelId(modelId);
  };

  // User confirmed model consent
  const handleConfirmConsent = (modelId: string) => {
    setUserConsent(true);
    setHasConsented(true);
    handleSelectModelId(modelId);
    setIsConsentOpen(false);
    loadModel(modelId);
  };

  // Revoke consent
  const handleRevokeConsent = () => {
    setUserConsent(false);
    setHasConsented(false);
    setEngineStatus(webgpu?.supported ? 'uninitialized' : 'unsupported');
  };

  // Send message
  const handleSendMessage = async (text: string) => {
    const userMsg: ChatMessage = {
      id: `u-${Date.now()}`,
      role: 'user',
      content: text,
      timestamp: Date.now(),
    };

    const newMessages = [...messages, userMsg];
    setMessages(newMessages);

    // If WebLLM engine is ready, stream response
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
          setMessages((prev) =>
            prev.map((m) =>
              m.id === botMsgId
                ? {
                    ...m,
                    content:
                      m.content +
                      `\n\n*(Koneksi inferensi terputus: ${error.message}. Beralih ke ringkasan deterministik)*\n\n` +
                      generateDeterministicInsight(text, metrics),
                    isFallback: true,
                  }
                : m
            )
          );
        }
      );
    } else {
      // Deterministic instant fallback analysis
      const insight = generateDeterministicInsight(text, metrics);
      const botMsg: ChatMessage = {
        id: `a-${Date.now()}`,
        role: 'assistant',
        content: insight,
        timestamp: Date.now(),
        isFallback: true,
      };
      setMessages([...newMessages, botMsg]);
    }
  };

  // Stop generation
  const handleStopGeneration = async () => {
    await aetherEngine.interrupt();
    setEngineStatus('ready');
  };

  // Clear chat
  const handleClearChat = () => {
    clearStoredChatHistory();
    setMessages([]);
  };

  const loadedModel = SUPPORTED_MODELS.find((m) => m.id === selectedModelId);

  return (
    <div style={{ minHeight: '100vh', display: 'flex', flexDirection: 'column' }}>
      <Header
        webgpu={webgpu}
        engineStatus={engineStatus}
        loadedModelName={engineStatus === 'ready' ? loadedModel?.name || selectedModelId : null}
        onOpenSettings={() => setIsSettingsOpen(true)}
        onOpenTradeList={() => setIsTradeListOpen(true)}
        activeTab={activeTab}
        setActiveTab={setActiveTab}
      />

      <WebGPUStatusBanner
        capability={webgpu}
        onOpenConsent={() => setIsConsentOpen(true)}
        onLoadModel={() => loadModel(selectedModelId)}
        hasConsented={hasConsented}
        engineStatus={engineStatus}
      />

      <main style={{ flex: 1, padding: '16px 24px', maxWidth: '1440px', margin: '0 auto', width: '100%' }}>
        {activeTab === 'chat' ? (
          <div style={{ display: 'grid', gridTemplateColumns: '1fr', gap: '20px' }}>
            <ChatInterface
              messages={messages}
              onSendMessage={handleSendMessage}
              onStopGeneration={handleStopGeneration}
              engineStatus={engineStatus}
              loadingProgress={loadingProgress}
              onOpenConsentModal={() => (hasConsented ? loadModel(selectedModelId) : setIsConsentOpen(true))}
              hasConsented={hasConsented}
              webgpuSupported={Boolean(webgpu?.supported)}
            />
          </div>
        ) : (
          <AnalyticsOverview metrics={metrics} />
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
        trades={SYNTHETIC_TRADES}
      />

      <SettingsModal
        isOpen={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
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
