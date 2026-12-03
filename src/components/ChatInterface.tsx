import React, { useState, useRef, useEffect } from 'react';
import {
  Send,
  Square,
  Bot,
  User,
  RefreshCw,
  Copy,
  Check,
  Trash2,
  Filter,
  X,
  Briefcase,
  LineChart,
} from 'lucide-react';
import type { AetherPersonaMode, ChatMessage, LoadingProgress, EngineStatus } from '../types/llm';

interface Props {
  messages: ChatMessage[];
  followUps: string[];
  personaMode: AetherPersonaMode;
  onChangePersonaMode: (mode: AetherPersonaMode) => void;
  onSendMessage: (text: string) => void;
  onStopGeneration: () => void;
  onClearChat: () => void;
  engineStatus: EngineStatus;
  loadingProgress: LoadingProgress | null;
  activeFilterLabel: string | null;
  activeTradeCount: number;
  onResetFilters: () => void;
}

const TRADING_CHIPS = [
  { label: 'Sesi Trading', prompt: 'Bandingkan performa sesi London, New York, dan Asia' },
  { label: 'Detail XAUUSD', prompt: 'Gimana performa XAUUSD?' },
  { label: 'Pair Terbaik', prompt: 'Pair mana yang paling menguntungkan dan paling lemah?' },
  { label: 'Max Drawdown', prompt: 'Evaluasi max drawdown dan batas risiko aman saya' },
  { label: 'Profit Factor', prompt: 'Berapa profit factor, expectancy, dan rata-rata R saya?' },
  { label: 'Hitung Risiko', prompt: 'Risiko 1% dari modal 10000' },
];

const CS_JOKIIN_CHIPS = [
  { label: 'Layanan & Harga Resmi', prompt: 'Lihat daftar harga semua layanan reguler JOKI.IN' },
  { label: 'Konsultasi Skripsi', prompt: 'skripsi' },
  { label: 'Cek Turnitin', prompt: 'Info dan harga Cek Turnitin' },
  { label: 'Checkout Tamu', prompt: 'Cara checkout tanpa login dan upload lampiran' },
  { label: 'Garansi Gemini', prompt: 'Gemini aku hilang' },
  { label: 'Admin Manusia', prompt: 'aku pengen ngomong sama manusia' },
];

function getDefaultFollowUps(mode: AetherPersonaMode): string[] {
  if (mode === 'cs_jokiin') {
    return [
      'Lihat daftar layanan reguler',
      'Cek Turnitin berapa harganya?',
      'Cara checkout tanpa login',
      'Hubungi admin manusia',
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
  followUps,
  personaMode,
  onChangePersonaMode,
  onSendMessage,
  onStopGeneration,
  onClearChat,
  engineStatus,
  loadingProgress,
  activeFilterLabel,
  activeTradeCount,
  onResetFilters,
}) => {
  const [input, setInput] = useState('');
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const isBusy = engineStatus === 'generating' || engineStatus === 'downloading';
  const activeChips = personaMode === 'cs_jokiin' ? CS_JOKIIN_CHIPS : TRADING_CHIPS;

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
                Proses Berpikir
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

    return renderLines(content, 'main');
  };

  const lastMessage = messages[messages.length - 1];
  const showFollowUps =
    !isBusy && lastMessage && lastMessage.role === 'assistant' && lastMessage.content.trim().length > 0;
  const activeFollowUps = followUps.length > 0 ? followUps : getDefaultFollowUps(personaMode);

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
      {/* Top Interactive Mode Switcher & Context Bar */}
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          flexWrap: 'wrap',
          gap: '8px',
          padding: '8px 12px',
          background: 'var(--bg-secondary)',
          borderBottom: '1px solid var(--border-subtle)',
          fontSize: '12px',
          flexShrink: 0,
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
          {/* Dual Mode Switcher: Journaling Trade vs CS Jokiin */}
          <div
            role="group"
            aria-label="Pilih Mode Prototype AETHER"
            style={{
              display: 'inline-flex',
              background: 'var(--bg-primary)',
              padding: '2px',
              borderRadius: '8px',
              border: '1px solid var(--border-subtle)',
            }}
          >
            <button
              type="button"
              onClick={() => onChangePersonaMode('trading')}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                padding: '4px 9px',
                borderRadius: '6px',
                border: 'none',
                fontSize: '11px',
                fontWeight: 600,
                background: personaMode === 'trading' ? 'rgba(56, 189, 248, 0.18)' : 'transparent',
                color: personaMode === 'trading' ? '#7dd3fc' : 'var(--text-muted)',
              }}
            >
              <LineChart size={12} />
              Jurnal Trading
            </button>
            <button
              type="button"
              onClick={() => onChangePersonaMode('cs_jokiin')}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                padding: '4px 9px',
                borderRadius: '6px',
                border: 'none',
                fontSize: '11px',
                fontWeight: 600,
                background: personaMode === 'cs_jokiin' ? 'rgba(16, 185, 129, 0.18)' : 'transparent',
                color: personaMode === 'cs_jokiin' ? '#34d399' : 'var(--text-muted)',
              }}
            >
              <Briefcase size={12} />
              CS Jokiin
            </button>
          </div>

          {personaMode === 'trading' ? (
            <>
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
                  ? `Filter: ${activeFilterLabel} (${activeTradeCount})`
                  : `${activeTradeCount} trade simulasi`}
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
                  Reset
                </button>
              )}
            </>
          ) : (
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                padding: '2px 8px',
                borderRadius: '9999px',
                background: 'rgba(16, 185, 129, 0.14)',
                color: '#34d399',
                fontSize: '11px',
                fontWeight: 500,
              }}
            >
              CS JOKI.IN Aktif · 24/7
            </span>
          )}
        </div>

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
            Bersihkan
          </button>
        )}
      </div>

      {/* Messages Area */}
      <div
        style={{
          flex: 1,
          minHeight: 0,
          overflowY: 'auto',
          padding: '14px',
          display: 'flex',
          flexDirection: 'column',
          gap: '12px',
        }}
      >
        {messages.length === 0 && (
          <div
            style={{
              margin: 'auto',
              maxWidth: '560px',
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
                background:
                  personaMode === 'cs_jokiin'
                    ? 'rgba(16, 185, 129, 0.15)'
                    : 'rgba(56, 189, 248, 0.12)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: personaMode === 'cs_jokiin' ? '#34d399' : 'var(--accent-cyan)',
              }}
            >
              {personaMode === 'cs_jokiin' ? <Briefcase size={22} /> : <Bot size={24} />}
            </div>
            <div>
              <h3 style={{ fontSize: '16px', fontWeight: 700, color: '#fff', marginBottom: '4px' }}>
                {personaMode === 'cs_jokiin'
                  ? 'AETHER AI V5.9 · Customer Service JOKI.IN'
                  : 'AETHER V5.9 · Prototype Journaling Trade'}
              </h3>
              <p style={{ fontSize: '12px', lineHeight: 1.55, color: 'var(--text-muted)' }}>
                {personaMode === 'cs_jokiin'
                  ? 'Asisten AI resmi JOKI.IN (V5.9: jalur cepat deterministik + 110M Q4 di Web Worker) dengan memori multi-turn, L1-L4 Guardrails, dan jawaban berbasis katalog resmi.'
                  : 'Asisten analitik trading berbasis Rust + WASM dengan kalkulasi metrik deterministik, memori percakapan, dan deteksi sesi/pair instan.'}
              </p>
            </div>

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
                Coba Klik Cepat:
              </div>
              <div
                style={{
                  display: 'grid',
                  gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))',
                  gap: '8px',
                }}
              >
                {activeChips.map((chip) => (
                  <button
                    key={chip.label}
                    type="button"
                    onClick={() => onSendMessage(chip.prompt)}
                    style={{
                      background: 'var(--bg-card)',
                      border: '1px solid var(--border-subtle)',
                      borderRadius: '8px',
                      padding: '9px 11px',
                      color: 'var(--text-primary)',
                      fontSize: '12px',
                      textAlign: 'left',
                    }}
                  >
                    <div
                      style={{
                        fontWeight: 600,
                        color: personaMode === 'cs_jokiin' ? '#34d399' : '#7dd3fc',
                        marginBottom: '2px',
                      }}
                    >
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
                gap: '8px',
                alignSelf: isUser ? 'flex-end' : 'flex-start',
                maxWidth: '92%',
              }}
            >
              {!isUser && (
                <div
                  style={{
                    width: '28px',
                    height: '28px',
                    borderRadius: '8px',
                    background:
                      personaMode === 'cs_jokiin'
                        ? 'rgba(16, 185, 129, 0.15)'
                        : 'rgba(56, 189, 248, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: personaMode === 'cs_jokiin' ? '#34d399' : 'var(--accent-cyan)',
                    flexShrink: 0,
                  }}
                >
                  <Bot size={15} />
                </div>
              )}

              <div
                style={{
                  background: isUser ? '#1e293b' : 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '12px',
                  padding: '10px 13px',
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
                    <div style={{ display: 'flex', alignItems: 'center', gap: '6px', flexWrap: 'wrap' }}>
                      <span style={{ fontWeight: 600, color: '#38bdf8' }}>AETHER AI</span>
                      <span
                        style={{
                          padding: '1px 6px',
                          borderRadius: '4px',
                          background: 'rgba(16, 185, 129, 0.15)',
                          color: '#34d399',
                          fontSize: '10px',
                          fontWeight: 500,
                        }}
                      >
                        {m.meta?.modelId?.startsWith('aether-v5.9')
                          ? `AETHER V5.9 · ${m.meta?.durationMs ?? 1}ms`
                          : m.meta?.modelId?.startsWith('aether-v')
                            ? `AETHER WASM · ${m.meta?.durationMs ?? 1}ms`
                            : m.isFallback
                              ? `AETHER Core · ${m.meta?.durationMs ?? 1}ms`
                              : 'WebLLM Opsional'}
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

                {/* Structured Escalation Summary Card (honest: not auto-dispatched) */}
                {!isUser && m.meta?.escalation?.required && (
                  <div
                    style={{
                      marginTop: '10px',
                      padding: '10px 12px',
                      borderRadius: '8px',
                      background: 'rgba(15, 23, 42, 0.72)',
                      border: '1px solid rgba(251, 191, 36, 0.35)',
                      fontSize: '11.5px',
                      color: 'var(--text-secondary)',
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        justifyContent: 'space-between',
                        alignItems: 'center',
                        gap: '8px',
                        marginBottom: '6px',
                      }}
                    >
                      <strong style={{ color: '#fbbf24' }}>
                        Ringkasan Eskalasi Admin (Siap Kirim Manual ke WhatsApp)
                      </strong>
                      <button
                        type="button"
                        onClick={() => {
                          const esc = m.meta?.escalation;
                          if (!esc) return;
                          const summaryText = [
                            'Ringkasan Eskalasi JOKI.IN (dari AETHER AI)',
                            `Layanan: ${esc.serviceType}`,
                            `Permasalahan: ${esc.customerProblem}`,
                            `Alasan Eskalasi: ${esc.reason}`,
                            `Data Terkumpul: ${(esc.collectedInfo ?? []).join('; ')}`,
                            `Status Terakhir: ${esc.lastStatus}`,
                            `Tindakan Diperlukan: ${esc.requiredAction}`,
                          ].join('\n');
                          handleCopy(`${m.id}-esc`, summaryText);
                        }}
                        style={{
                          padding: '2px 8px',
                          borderRadius: '5px',
                          border: '1px solid rgba(251, 191, 36, 0.4)',
                          background: 'transparent',
                          color: copiedId === `${m.id}-esc` ? '#34d399' : '#fbbf24',
                          fontSize: '10.5px',
                          fontWeight: 600,
                        }}
                      >
                        {copiedId === `${m.id}-esc` ? 'Ringkasan Disalin' : 'Salin Ringkasan'}
                      </button>
                    </div>
                    <div>
                      <strong>Layanan:</strong> {m.meta.escalation.serviceType} | <strong>Status:</strong>{' '}
                      {m.meta.escalation.lastStatus}
                    </div>
                    <div>
                      <strong>Data Terkumpul:</strong> {(m.meta.escalation.collectedInfo ?? []).join(' · ')}
                    </div>
                    <div>
                      <strong>Tindakan Diperlukan:</strong> {m.meta.escalation.requiredAction}
                    </div>
                    <div style={{ marginTop: '4px', fontSize: '10.5px', color: 'var(--text-muted)' }}>
                      Catatan: Sistem eskalasi tiket otomatis belum terhubung; silakan kirim ringkasan ini
                      langsung ke WhatsApp Admin resmi JOKI.IN.
                    </div>
                  </div>
                )}
              </div>

              {isUser && (
                <div
                  style={{
                    width: '28px',
                    height: '28px',
                    borderRadius: '8px',
                    background: 'rgba(148, 163, 184, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: 'var(--text-secondary)',
                    flexShrink: 0,
                  }}
                >
                  <User size={15} />
                </div>
              )}
            </div>
          );
        })}

        {/* Contextual Interactive Follow-Up Suggestions */}
        {showFollowUps && (
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px', paddingLeft: '36px' }}>
            {activeFollowUps.map((suggestion) => (
              <button
                key={suggestion}
                type="button"
                onClick={() => onSendMessage(suggestion)}
                style={{
                  background:
                    personaMode === 'cs_jokiin'
                      ? 'rgba(16, 185, 129, 0.1)'
                      : 'rgba(56, 189, 248, 0.08)',
                  border:
                    personaMode === 'cs_jokiin'
                      ? '1px solid rgba(16, 185, 129, 0.3)'
                      : '1px solid rgba(56, 189, 248, 0.25)',
                  borderRadius: '9999px',
                  padding: '5px 11px',
                  color: personaMode === 'cs_jokiin' ? '#6ee7b7' : '#7dd3fc',
                  fontSize: '11px',
                  fontWeight: 500,
                }}
              >
                {suggestion}
              </button>
            ))}
          </div>
        )}

        {/* Model Loading Progress Bar (only if user explicitly triggers optional desktop WebLLM) */}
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
                <span>{loadingProgress.currentStep || 'Memuat modul...'}</span>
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

        {engineStatus === 'generating' && (
          <div
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '8px',
              alignSelf: 'flex-start',
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '12px',
              padding: '8px 12px',
              fontSize: '12px',
              color: 'var(--text-muted)',
            }}
          >
            <RefreshCw size={13} />
            <span>AETHER V5.9 sedang menyiapkan jawaban...</span>
          </div>
        )}

        <div ref={messagesEndRef} />
      </div>

      {/* Persistent Quick-Action Topic Strip + Input Area */}
      <div
        style={{
          padding: '10px 12px 12px 12px',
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
          {activeChips.map((chip) => (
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

        <form onSubmit={handleSubmit} style={{ display: 'flex', gap: '8px', alignItems: 'flex-end' }}>
          <textarea
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={
              personaMode === 'cs_jokiin'
                ? 'Tanya layanan, harga, deadline, atau chat santai...'
                : 'Tanya bebas, hitung cepat, atau analisis trading simulasi...'
            }
            rows={2}
            style={{
              flex: 1,
              background: 'var(--bg-primary)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '9px 11px',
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
                padding: '0 14px',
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
                padding: '0 14px',
                background: input.trim()
                  ? personaMode === 'cs_jokiin'
                    ? '#059669'
                    : '#0284c7'
                  : 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: '8px',
                color: input.trim() ? '#fff' : 'var(--text-muted)',
                fontSize: '13px',
                fontWeight: 600,
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                cursor: input.trim() ? 'pointer' : 'not-allowed',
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
