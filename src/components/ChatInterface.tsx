import React, { useState, useRef, useEffect } from 'react';
import {
  Send,
  Square,
  Bot,
  User,
  Sparkles,
  RefreshCw,
  Copy,
  Check,
  Trash2,
  Filter,
  X,
} from 'lucide-react';
import type { ChatMessage, LoadingProgress, EngineStatus } from '../types/llm';

interface Props {
  messages: ChatMessage[];
  onSendMessage: (text: string) => void;
  onStopGeneration: () => void;
  onClearChat: () => void;
  engineStatus: EngineStatus;
  loadingProgress: LoadingProgress | null;
  onOpenConsentModal: () => void;
  hasConsented: boolean;
  webgpuSupported: boolean;
  activeFilterLabel: string | null;
  activeTradeCount: number;
  onResetFilters: () => void;
}

const TOPIC_CHIPS = [
  { label: 'Sesi Trading', prompt: 'Bandingkan performa sesi London, New York, dan Asia' },
  { label: 'Pair Terbaik', prompt: 'Pair mana yang paling menguntungkan dan paling lemah?' },
  { label: 'Max Drawdown', prompt: 'Evaluasi max drawdown dan batas risiko aman saya' },
  { label: 'Profit Factor', prompt: 'Berapa profit factor, expectancy, dan rata-rata R saya?' },
  { label: 'Ekuitas & ROI', prompt: 'Berapa saldo akhir dan persentase ROI akun simulasi ini?' },
  { label: 'Psikologi & Streak', prompt: 'Evaluasi win rate, streak menang/kalah, dan tips disiplin' },
];

function getFollowUps(lastContent: string): string[] {
  const lower = lastContent.toLowerCase();
  if (lower.includes('analisis sesi trading')) {
    return [
      'Pair mana yang paling menguntungkan?',
      'Evaluasi max drawdown dan risiko harian',
      'Berapa profit factor dan expectancy saya?',
    ];
  }
  if (lower.includes('analisis aset & pair')) {
    return [
      'Bandingkan sesi London vs New York',
      'Berapa saldo akhir dan ROI akun ini?',
      'Evaluasi streak dan disiplin psikologi',
    ];
  }
  if (lower.includes('manajemen risiko & drawdown')) {
    return [
      'Berapa profit factor dan expectancy saya?',
      'Tips disiplin mencegah revenge trading',
      'Bandingkan sesi London vs Asia',
    ];
  }
  if (lower.includes('profit factor & expectancy')) {
    return [
      'Pair mana yang paling menguntungkan?',
      'Berapa saldo akhir dan ROI saya?',
      'Evaluasi max drawdown saya',
    ];
  }
  if (lower.includes('pertumbuhan ekuitas & roi')) {
    return [
      'Evaluasi max drawdown dan risiko',
      'Pair mana yang menyumbang profit terbesar?',
      'Bandingkan sesi London vs New York',
    ];
  }
  return [
    'Bandingkan sesi London, New York, dan Asia',
    'Pair mana yang paling menguntungkan?',
    'Evaluasi max drawdown dan batas risiko',
    'Berapa profit factor dan ROI saya?',
  ];
}

export const ChatInterface: React.FC<Props> = ({
  messages,
  onSendMessage,
  onStopGeneration,
  onClearChat,
  engineStatus,
  loadingProgress,
  onOpenConsentModal,
  hasConsented,
  webgpuSupported,
  activeFilterLabel,
  activeTradeCount,
  onResetFilters,
}) => {
  const [input, setInput] = useState('');
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const isBusy = engineStatus === 'generating' || engineStatus === 'downloading';

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages, loadingProgress]);

  const handleSubmit = (e?: React.FormEvent) => {
    if (e) e.preventDefault();
    if (!input.trim() || isBusy) return;
    onSendMessage(input.trim());
    setInput('');
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
  };

  const handleCopy = async (id: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedId(id);
      setTimeout(() => setCopiedId((prev) => (prev === id ? null : prev)), 1500);
    } catch {
      // Clipboard API may be unavailable in restricted contexts
    }
  };

  const renderFormattedSpans = (text: string) => {
    const parts = text.split(/(\*\*.*?\*\*)/g);
    return parts.map((part, i) => {
      if (part.startsWith('**') && part.endsWith('**')) {
        return (
          <strong key={i} style={{ color: '#fff' }}>
            {part.slice(2, -2)}
          </strong>
        );
      }
      return part;
    });
  };

  const renderLines = (text: string, keyPrefix: string) => {
    const lines = text.split('\n');
    return lines.map((line, idx) => {
      const key = `${keyPrefix}-${idx}`;
      if (line.startsWith('### ')) {
        return (
          <h4
            key={key}
            style={{ fontSize: '14px', fontWeight: 700, margin: '6px 0 6px 0', color: '#fff' }}
          >
            {line.replace('### ', '')}
          </h4>
        );
      }
      if (line.startsWith('## ')) {
        return (
          <h3
            key={key}
            style={{ fontSize: '15px', fontWeight: 700, margin: '8px 0 6px 0', color: '#fff' }}
          >
            {line.replace('## ', '')}
          </h3>
        );
      }
      if (line.trim().startsWith('- ') || line.trim().startsWith('* ')) {
        const itemText = line.trim().replace(/^[-*]\s+/, '');
        return (
          <div
            key={key}
            style={{ display: 'flex', gap: '8px', marginLeft: '6px', marginBottom: '4px' }}
          >
            <span style={{ color: 'var(--accent-cyan)' }}>•</span>
            <span>{renderFormattedSpans(itemText)}</span>
          </div>
        );
      }
      if (/^\d+\.\s+/.test(line.trim())) {
        return (
          <div key={key} style={{ marginLeft: '6px', marginBottom: '4px' }}>
            {renderFormattedSpans(line)}
          </div>
        );
      }
      if (!line.trim()) {
        return <div key={key} style={{ height: '6px' }} />;
      }
      return (
        <p key={key} style={{ marginBottom: '4px', lineHeight: 1.55 }}>
          {renderFormattedSpans(line)}
        </p>
      );
    });
  };

  const formatContent = (content: string) => {
    const thinkClosed = content.match(/<think>([\s\S]*?)<\/think>/i);
    if (thinkClosed) {
      const reasoning = thinkClosed[1].trim();
      const answer = content.replace(/<think>[\s\S]*?<\/think>/i, '').trim();
      return (
        <>
          {reasoning && (
            <details
              style={{
                marginBottom: '8px',
                padding: '6px 10px',
                borderRadius: '8px',
                background: 'rgba(15, 23, 42, 0.7)',
                border: '1px solid var(--border-subtle)',
                fontSize: '12px',
                color: 'var(--text-muted)',
              }}
            >
              <summary style={{ cursor: 'pointer', fontWeight: 600, color: '#7dd3fc' }}>
                Proses Berpikir (Reasoning)
              </summary>
              <div style={{ marginTop: '6px', whiteSpace: 'pre-wrap', lineHeight: 1.5 }}>
                {reasoning}
              </div>
            </details>
          )}
          {answer ? renderLines(answer, 'ans') : null}
        </>
      );
    }

    const thinkOpen = content.match(/<think>([\s\S]*)$/i);
    if (thinkOpen) {
      const reasoning = thinkOpen[1].trim();
      const before = content.slice(0, thinkOpen.index ?? 0).trim();
      return (
        <>
          {before ? renderLines(before, 'pre') : null}
          <details
            open
            style={{
              marginTop: before ? '6px' : 0,
              padding: '6px 10px',
              borderRadius: '8px',
              background: 'rgba(15, 23, 42, 0.7)',
              border: '1px solid rgba(56, 189, 248, 0.25)',
              fontSize: '12px',
              color: 'var(--text-muted)',
            }}
          >
            <summary style={{ cursor: 'pointer', fontWeight: 600, color: '#7dd3fc' }}>
              Sedang Berpikir (Reasoning)...
            </summary>
            <div style={{ marginTop: '6px', whiteSpace: 'pre-wrap', lineHeight: 1.5 }}>
              {reasoning || 'Menyusun penalaran...'}
            </div>
          </details>
        </>
      );
    }

    return renderLines(content, 'main');
  };

  const lastMessage = messages[messages.length - 1];
  const showFollowUps =
    !isBusy && lastMessage && lastMessage.role === 'assistant' && lastMessage.content.trim().length > 0;

  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        flex: 1,
        minHeight: 0,
        background: 'var(--bg-primary)',
        borderRadius: '12px',
        border: '1px solid var(--border-subtle)',
        overflow: 'hidden',
      }}
    >
      {/* Top Interactive Context Bar */}
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: '8px',
          padding: '8px 14px',
          background: 'var(--bg-secondary)',
          borderBottom: '1px solid var(--border-subtle)',
          fontSize: '12px',
          flexShrink: 0,
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
          <span
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '5px',
              padding: '2px 8px',
              borderRadius: '9999px',
              background: activeFilterLabel
                ? 'rgba(56, 189, 248, 0.16)'
                : 'rgba(148, 163, 184, 0.12)',
              color: activeFilterLabel ? '#7dd3fc' : 'var(--text-secondary)',
              fontSize: '11px',
              fontWeight: 500,
            }}
          >
            <Filter size={11} />
            {activeFilterLabel
              ? `Filter: ${activeFilterLabel} (${activeTradeCount} trade)`
              : `Konteks Aktif: ${activeTradeCount} trade simulasi`}
          </span>

          {activeFilterLabel && (
            <button
              type="button"
              onClick={onResetFilters}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '3px',
                padding: '2px 7px',
                borderRadius: '9999px',
                background: 'transparent',
                border: '1px solid var(--border-subtle)',
                color: 'var(--text-muted)',
                fontSize: '11px',
              }}
            >
              <X size={11} />
              Reset Filter
            </button>
          )}
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
          {webgpuSupported &&
            engineStatus !== 'ready' &&
            engineStatus !== 'downloading' &&
            engineStatus !== 'generating' && (
              <button
                type="button"
                onClick={onOpenConsentModal}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: '5px',
                  padding: '4px 10px',
                  borderRadius: '6px',
                  background: '#0284c7',
                  border: '1px solid rgba(56, 189, 248, 0.45)',
                  color: '#fff',
                  fontSize: '11px',
                  fontWeight: 600,
                }}
              >
                <Sparkles size={12} />
                {hasConsented ? 'Muat Ulang AI (Qwen 2.5)' : 'Aktifkan AI Penuh (Qwen 2.5)'}
              </button>
            )}

          {messages.length > 0 && (
            <button
              type="button"
              onClick={onClearChat}
              disabled={isBusy}
              title="Mulai percakapan baru"
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                padding: '3px 9px',
                borderRadius: '6px',
                background: 'transparent',
                border: '1px solid var(--border-subtle)',
                color: 'var(--text-muted)',
                fontSize: '11px',
              }}
            >
              <Trash2 size={12} />
              Bersihkan Chat
            </button>
          )}
        </div>
      </div>

      {/* Messages Area */}
      <div
        style={{
          flex: 1,
          minHeight: 0,
          overflowY: 'auto',
          padding: '16px',
          display: 'flex',
          flexDirection: 'column',
          gap: '14px',
        }}
      >
        {messages.length === 0 && (
          <div
            style={{
              margin: 'auto',
              maxWidth: '520px',
              textAlign: 'center',
              display: 'flex',
              flexDirection: 'column',
              alignItems: 'center',
              gap: '12px',
              color: 'var(--text-secondary)',
            }}
          >
            <div
              style={{
                width: '44px',
                height: '44px',
                borderRadius: '12px',
                background: 'rgba(56, 189, 248, 0.12)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: 'var(--accent-cyan)',
              }}
            >
              <Bot size={24} />
            </div>
            <div>
              <h3 style={{ fontSize: '17px', fontWeight: 700, color: '#fff', marginBottom: '4px' }}>
                AETHER AI Intelligence Cockpit
              </h3>
              <p style={{ fontSize: '12px', lineHeight: 1.55, color: 'var(--text-muted)' }}>
                Asisten analis trading journal on-device. Pilih topik cepat di bawah atau ketik
                pertanyaan bebas untuk mulai eksplorasi.
              </p>
            </div>

            {webgpuSupported && engineStatus !== 'ready' && engineStatus !== 'downloading' && (
              <div
                style={{
                  background: 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '10px',
                  padding: '10px 14px',
                  display: 'flex',
                  alignItems: 'center',
                  gap: '10px',
                  fontSize: '12px',
                  textAlign: 'left',
                  width: '100%',
                }}
              >
                <Sparkles size={16} color="var(--accent-cyan)" style={{ flexShrink: 0 }} />
                <span style={{ flex: 1 }}>
                  {hasConsented
                    ? 'Langsung tanya di Mode Deterministik, atau klik untuk memuat ulang model WebLLM ke GPU.'
                    : 'Langsung tanya di Mode Deterministik, atau muat model WebLLM untuk percakapan AI bebas.'}
                </span>
                <button
                  type="button"
                  onClick={onOpenConsentModal}
                  style={{
                    background: '#0284c7',
                    border: 'none',
                    color: '#fff',
                    padding: '5px 10px',
                    borderRadius: '6px',
                    fontSize: '11px',
                    fontWeight: 600,
                    whiteSpace: 'nowrap',
                  }}
                >
                  {hasConsented ? 'Muat Ulang Model' : 'Muat Model'}
                </button>
              </div>
            )}

            <div style={{ width: '100%', marginTop: '4px' }}>
              <div
                style={{
                  fontSize: '11px',
                  fontWeight: 600,
                  color: 'var(--text-muted)',
                  marginBottom: '8px',
                  textTransform: 'uppercase',
                }}
              >
                Mulai Eksplorasi Interaktif:
              </div>
              <div
                style={{
                  display: 'grid',
                  gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))',
                  gap: '8px',
                }}
              >
                {TOPIC_CHIPS.map((chip) => (
                  <button
                    key={chip.label}
                    type="button"
                    onClick={() => onSendMessage(chip.prompt)}
                    style={{
                      background: 'var(--bg-card)',
                      border: '1px solid var(--border-subtle)',
                      borderRadius: '8px',
                      padding: '9px 12px',
                      color: 'var(--text-primary)',
                      fontSize: '12px',
                      textAlign: 'left',
                      transition: 'border-color 0.15s ease',
                    }}
                  >
                    <div style={{ fontWeight: 600, color: '#7dd3fc', marginBottom: '2px' }}>
                      {chip.label}
                    </div>
                    <div style={{ fontSize: '11px', color: 'var(--text-muted)' }}>{chip.prompt}</div>
                  </button>
                ))}
              </div>
            </div>
          </div>
        )}

        {messages.map((m) => {
          const isUser = m.role === 'user';
          return (
            <div
              key={m.id}
              style={{
                display: 'flex',
                gap: '10px',
                alignSelf: isUser ? 'flex-end' : 'flex-start',
                maxWidth: '90%',
              }}
            >
              {!isUser && (
                <div
                  style={{
                    width: '30px',
                    height: '30px',
                    borderRadius: '8px',
                    background: 'rgba(56, 189, 248, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: 'var(--accent-cyan)',
                    flexShrink: 0,
                  }}
                >
                  <Bot size={16} />
                </div>
              )}

              <div
                style={{
                  background: isUser ? '#1e293b' : 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '12px',
                  padding: '10px 14px',
                  fontSize: '13px',
                  color: 'var(--text-primary)',
                }}
              >
                {!isUser && (
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'space-between',
                      gap: '10px',
                      marginBottom: '6px',
                      fontSize: '11px',
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                      <span style={{ fontWeight: 600, color: '#38bdf8' }}>AETHER AI</span>
                      <span
                        style={{
                          padding: '1px 6px',
                          borderRadius: '4px',
                          background: m.isFallback
                            ? 'rgba(245, 158, 11, 0.15)'
                            : 'rgba(16, 185, 129, 0.15)',
                          color: m.isFallback ? '#fbbf24' : '#34d399',
                          fontSize: '10px',
                          fontWeight: 500,
                        }}
                      >
                        {m.isFallback ? 'Deterministik' : 'WebLLM On-Device'}
                      </span>
                    </div>
                    {m.content && (
                      <button
                        type="button"
                        onClick={() => handleCopy(m.id, m.content)}
                        aria-label="Salin respons"
                        style={{
                          display: 'inline-flex',
                          alignItems: 'center',
                          gap: '4px',
                          background: 'transparent',
                          border: 'none',
                          color: copiedId === m.id ? '#34d399' : 'var(--text-muted)',
                          fontSize: '11px',
                        }}
                      >
                        {copiedId === m.id ? <Check size={12} /> : <Copy size={12} />}
                        {copiedId === m.id ? 'Disalin' : 'Salin'}
                      </button>
                    )}
                  </div>
                )}
                {formatContent(m.content)}
              </div>

              {isUser && (
                <div
                  style={{
                    width: '30px',
                    height: '30px',
                    borderRadius: '8px',
                    background: 'rgba(148, 163, 184, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: 'var(--text-secondary)',
                    flexShrink: 0,
                  }}
                >
                  <User size={16} />
                </div>
              )}
            </div>
          );
        })}

        {/* Contextual Interactive Follow-Up Suggestions */}
        {showFollowUps && (
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px', paddingLeft: '40px' }}>
            {getFollowUps(lastMessage.content).map((suggestion) => (
              <button
                key={suggestion}
                type="button"
                onClick={() => onSendMessage(suggestion)}
                style={{
                  background: 'rgba(56, 189, 248, 0.08)',
                  border: '1px solid rgba(56, 189, 248, 0.25)',
                  borderRadius: '9999px',
                  padding: '5px 11px',
                  color: '#7dd3fc',
                  fontSize: '11px',
                  fontWeight: 500,
                }}
              >
                {suggestion}
              </button>
            ))}
          </div>
        )}

        {/* Model Loading Progress Bar */}
        {loadingProgress && engineStatus === 'downloading' && (
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid rgba(56, 189, 248, 0.3)',
              borderRadius: '10px',
              padding: '12px',
              display: 'flex',
              flexDirection: 'column',
              gap: '8px',
              maxWidth: '90%',
            }}
          >
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '12px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px', color: 'var(--accent-cyan)' }}>
                <RefreshCw size={14} />
                <span>{loadingProgress.currentStep || 'Memuat bobot model...'}</span>
              </div>
              <span style={{ fontWeight: 600, fontFamily: 'var(--font-mono)' }}>
                {Math.round(loadingProgress.progress * 100)}%
              </span>
            </div>
            <div
              style={{
                width: '100%',
                height: '6px',
                background: 'var(--bg-primary)',
                borderRadius: '3px',
                overflow: 'hidden',
              }}
            >
              <div
                style={{
                  width: `${Math.round(loadingProgress.progress * 100)}%`,
                  height: '100%',
                  background: 'linear-gradient(90deg, #0284c7 0%, #10b981 100%)',
                  transition: 'width 0.2s ease',
                }}
              />
            </div>
            <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>{loadingProgress.text}</span>
          </div>
        )}

        <div ref={messagesEndRef} />
      </div>

      {/* Persistent Quick-Action Topic Strip + Input Area */}
      <div
        style={{
          padding: '10px 16px 12px 16px',
          background: 'var(--bg-secondary)',
          borderTop: '1px solid var(--border-subtle)',
          flexShrink: 0,
        }}
      >
        <div
          style={{
            display: 'flex',
            gap: '6px',
            overflowX: 'auto',
            paddingBottom: '8px',
            marginBottom: '6px',
          }}
        >
          {TOPIC_CHIPS.map((chip) => (
            <button
              key={chip.label}
              type="button"
              disabled={isBusy}
              onClick={() => onSendMessage(chip.prompt)}
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: '9999px',
                padding: '4px 10px',
                color: 'var(--text-secondary)',
                fontSize: '11px',
                fontWeight: 500,
                whiteSpace: 'nowrap',
                opacity: isBusy ? 0.5 : 1,
              }}
            >
              {chip.label}
            </button>
          ))}
        </div>

        <form onSubmit={handleSubmit} style={{ display: 'flex', gap: '10px', alignItems: 'flex-end' }}>
          <textarea
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Ketik pertanyaan bebas atau klik topik cepat di atas..."
            rows={2}
            style={{
              flex: 1,
              background: 'var(--bg-primary)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '9px 12px',
              color: 'var(--text-primary)',
              fontSize: '13px',
              resize: 'none',
              outline: 'none',
            }}
          />

          {engineStatus === 'generating' ? (
            <button
              type="button"
              onClick={onStopGeneration}
              style={{
                height: '42px',
                padding: '0 16px',
                background: 'rgba(244, 63, 94, 0.2)',
                border: '1px solid rgba(244, 63, 94, 0.4)',
                borderRadius: '8px',
                color: '#f43f5e',
                fontSize: '13px',
                fontWeight: 600,
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
              }}
            >
              <Square size={14} />
              Stop
            </button>
          ) : (
            <button
              type="submit"
              disabled={!input.trim() || engineStatus === 'downloading'}
              style={{
                height: '42px',
                padding: '0 16px',
                background: input.trim() ? '#0284c7' : 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: '8px',
                color: input.trim() ? '#fff' : 'var(--text-muted)',
                fontSize: '13px',
                fontWeight: 600,
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                cursor: input.trim() ? 'pointer' : 'not-allowed',
                transition: 'all 0.15s ease',
              }}
            >
              <Send size={15} />
              Kirim
            </button>
          )}
        </form>
      </div>
    </div>
  );
};
