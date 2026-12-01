import React, { useState, useRef, useEffect } from 'react';
import { Send, Square, Bot, User, Sparkles, RefreshCw } from 'lucide-react';
import type { ChatMessage, LoadingProgress, EngineStatus } from '../types/llm';

interface Props {
  messages: ChatMessage[];
  onSendMessage: (text: string) => void;
  onStopGeneration: () => void;
  engineStatus: EngineStatus;
  loadingProgress: LoadingProgress | null;
  onOpenConsentModal: () => void;
  hasConsented: boolean;
  webgpuSupported: boolean;
}

export const ChatInterface: React.FC<Props> = ({
  messages,
  onSendMessage,
  onStopGeneration,
  engineStatus,
  loadingProgress,
  onOpenConsentModal,
  hasConsented,
  webgpuSupported,
}) => {
  const [input, setInput] = useState('');
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  };

  useEffect(() => {
    scrollToBottom();
  }, [messages, loadingProgress]);

  const handleSubmit = (e?: React.FormEvent) => {
    if (e) e.preventDefault();
    if (!input.trim() || engineStatus === 'generating' || engineStatus === 'downloading') return;
    onSendMessage(input.trim());
    setInput('');
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
  };

  const quickPrompts = [
    'Analisis performa sesi London vs New York',
    'Berapa rasio profit factor dan expectancy saya?',
    'Evaluasi drawdown dan batas risiko aman',
    'Rangkum statistik performa trading secara menyeluruh',
  ];

  // Helper to format simple markdown text into JSX
  const formatContent = (content: string) => {
    const lines = content.split('\n');
    return lines.map((line, idx) => {
      // Headers
      if (line.startsWith('### ')) {
        return (
          <h4 key={idx} style={{ fontSize: '15px', fontWeight: 700, margin: '10px 0 4px 0', color: '#fff' }}>
            {line.replace('### ', '')}
          </h4>
        );
      }
      if (line.startsWith('## ')) {
        return (
          <h3 key={idx} style={{ fontSize: '16px', fontWeight: 700, margin: '12px 0 6px 0', color: '#fff' }}>
            {line.replace('## ', '')}
          </h3>
        );
      }
      // Bullet points
      if (line.trim().startsWith('- ') || line.trim().startsWith('* ')) {
        const text = line.trim().replace(/^[-*]\s+/, '');
        return (
          <div key={idx} style={{ display: 'flex', gap: '8px', marginLeft: '8px', marginBottom: '4px' }}>
            <span style={{ color: 'var(--accent-cyan)' }}>•</span>
            <span>{renderFormattedSpans(text)}</span>
          </div>
        );
      }
      // Numbered list
      if (/^\d+\.\s+/.test(line.trim())) {
        return (
          <div key={idx} style={{ marginLeft: '8px', marginBottom: '4px' }}>
            {renderFormattedSpans(line)}
          </div>
        );
      }
      // Empty line
      if (!line.trim()) {
        return <div key={idx} style={{ height: '6px' }} />;
      }
      return (
        <p key={idx} style={{ marginBottom: '4px', lineHeight: 1.6 }}>
          {renderFormattedSpans(line)}
        </p>
      );
    });
  };

  // Helper for bold formatting **text**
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

  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        height: 'calc(100vh - 120px)',
        background: 'var(--bg-primary)',
        borderRadius: '12px',
        border: '1px solid var(--border-subtle)',
        overflow: 'hidden',
      }}
    >
      {/* Messages Area */}
      <div
        style={{
          flex: 1,
          overflowY: 'auto',
          padding: '20px',
          display: 'flex',
          flexDirection: 'column',
          gap: '16px',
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
              gap: '14px',
              color: 'var(--text-secondary)',
            }}
          >
            <div
              style={{
                width: '48px',
                height: '48px',
                borderRadius: '12px',
                background: 'rgba(56, 189, 248, 0.12)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: 'var(--accent-cyan)',
              }}
            >
              <Bot size={26} />
            </div>
            <div>
              <h3 style={{ fontSize: '18px', fontWeight: 700, color: '#fff', marginBottom: '6px' }}>
                AETHER AI Intelligence Cockpit
              </h3>
              <p style={{ fontSize: '13px', lineHeight: 1.6, color: 'var(--text-muted)' }}>
                Asisten analis trading journal on-device. Mengolah statistik secara deterministik dan
                menjelaskan temuan performa trading tanpa perantara cloud.
              </p>
            </div>

            {/* Status suggestion banner */}
            {webgpuSupported && engineStatus !== 'ready' && engineStatus !== 'downloading' && (
              <div
                style={{
                  background: 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '10px',
                  padding: '12px 16px',
                  display: 'flex',
                  alignItems: 'center',
                  gap: '10px',
                  fontSize: '12px',
                  textAlign: 'left',
                }}
              >
                <Sparkles size={16} color="var(--accent-cyan)" style={{ flexShrink: 0 }} />
                <span>
                  {hasConsented
                    ? 'Anda dapat langsung bertanya di Mode Deterministik, atau klik untuk memuat ulang model WebLLM ke GPU sesi ini.'
                    : 'Anda dapat langsung bertanya di Mode Deterministik, atau muat model WebLLM untuk analisis naratif yang lebih fleksibel.'}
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

            <div style={{ width: '100%', marginTop: '8px' }}>
              <div style={{ fontSize: '11px', fontWeight: 600, color: 'var(--text-muted)', marginBottom: '8px', textTransform: 'uppercase' }}>
                Contoh Pertanyaan Cepat:
              </div>
              <div style={{ display: 'flex', flexDirection: 'column', gap: '6px' }}>
                {quickPrompts.map((p) => (
                  <button
                    key={p}
                    type="button"
                    onClick={() => onSendMessage(p)}
                    style={{
                      background: 'var(--bg-card)',
                      border: '1px solid var(--border-subtle)',
                      borderRadius: '8px',
                      padding: '8px 12px',
                      color: 'var(--text-primary)',
                      fontSize: '12px',
                      textAlign: 'left',
                      transition: 'border-color 0.15s ease',
                    }}
                  >
                    "{p}"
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
                gap: '12px',
                alignSelf: isUser ? 'flex-end' : 'flex-start',
                maxWidth: '85%',
              }}
            >
              {!isUser && (
                <div
                  style={{
                    width: '32px',
                    height: '32px',
                    borderRadius: '8px',
                    background: 'rgba(56, 189, 248, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: 'var(--accent-cyan)',
                    flexShrink: 0,
                  }}
                >
                  <Bot size={18} />
                </div>
              )}

              <div
                style={{
                  background: isUser ? '#1e293b' : 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '12px',
                  padding: '12px 16px',
                  fontSize: '13px',
                  color: 'var(--text-primary)',
                }}
              >
                {!isUser && (
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: '8px',
                      marginBottom: '6px',
                      fontSize: '11px',
                    }}
                  >
                    <span style={{ fontWeight: 600, color: '#38bdf8' }}>AETHER AI</span>
                    <span
                      style={{
                        padding: '1px 6px',
                        borderRadius: '4px',
                        background: m.isFallback ? 'rgba(245, 158, 11, 0.15)' : 'rgba(16, 185, 129, 0.15)',
                        color: m.isFallback ? '#fbbf24' : '#34d399',
                        fontSize: '10px',
                        fontWeight: 500,
                      }}
                    >
                      {m.isFallback ? 'Deterministik' : 'WebLLM On-Device'}
                    </span>
                  </div>
                )}
                {formatContent(m.content)}
              </div>

              {isUser && (
                <div
                  style={{
                    width: '32px',
                    height: '32px',
                    borderRadius: '8px',
                    background: 'rgba(148, 163, 184, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: 'var(--text-secondary)',
                    flexShrink: 0,
                  }}
                >
                  <User size={18} />
                </div>
              )}
            </div>
          );
        })}

        {/* Model Loading Progress Bar */}
        {loadingProgress && engineStatus === 'downloading' && (
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid rgba(56, 189, 248, 0.3)',
              borderRadius: '10px',
              padding: '14px',
              display: 'flex',
              flexDirection: 'column',
              gap: '8px',
              maxWidth: '85%',
            }}
          >
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '12px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px', color: 'var(--accent-cyan)' }}>
                <RefreshCw size={14} className="spin-animation" />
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

      {/* Input Area */}
      <div
        style={{
          padding: '14px 20px',
          background: 'var(--bg-secondary)',
          borderTop: '1px solid var(--border-subtle)',
        }}
      >
        <form onSubmit={handleSubmit} style={{ display: 'flex', gap: '10px', alignItems: 'flex-end' }}>
          <textarea
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Tanyakan analisis statistik trading simulasi (contoh: 'Bandingkan sesi London vs New York')..."
            rows={2}
            style={{
              flex: 1,
              background: 'var(--bg-primary)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '10px 14px',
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
