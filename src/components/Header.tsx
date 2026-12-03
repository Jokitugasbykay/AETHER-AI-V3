import React from 'react';
import { Cpu, Database, Settings, Smartphone, Sparkles } from 'lucide-react';
import type { AetherPersonaMode, EngineStatus } from '../types/llm';

interface HeaderProps {
  engineStatus: EngineStatus;
  personaMode: AetherPersonaMode;
  loadedModelName: string | null;
  onOpenSettings: () => void;
  onOpenTradeList: () => void;
  activeTab: 'chat' | 'analytics';
  setActiveTab: (tab: 'chat' | 'analytics') => void;
}

export const Header: React.FC<HeaderProps> = ({
  engineStatus,
  personaMode,
  loadedModelName,
  onOpenSettings,
  onOpenTradeList,
  activeTab,
  setActiveTab,
}) => {
  const getStatusBadge = () => {
    if (engineStatus === 'generating') {
      return (
        <span
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '4px 10px',
            borderRadius: '9999px',
            fontSize: '11px',
            fontWeight: 500,
            background: 'rgba(56, 189, 248, 0.18)',
            color: '#7dd3fc',
            border: '1px solid rgba(56, 189, 248, 0.4)',
          }}
        >
          <Sparkles size={13} />
          Menghasilkan respons...
        </span>
      );
    }

    if (engineStatus === 'downloading') {
      return (
        <span
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '4px 10px',
            borderRadius: '9999px',
            fontSize: '11px',
            fontWeight: 500,
            background: 'rgba(56, 189, 248, 0.15)',
            color: '#38bdf8',
            border: '1px solid rgba(56, 189, 248, 0.3)',
          }}
        >
          <Cpu size={13} />
          Memuat Engine...
        </span>
      );
    }

    if (engineStatus === 'ready' && loadedModelName) {
      return (
        <button
          type="button"
          onClick={onOpenSettings}
          title="Engine WebLLM Opsional Aktif"
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '4px 10px',
            borderRadius: '9999px',
            fontSize: '11px',
            fontWeight: 500,
            background: 'rgba(16, 185, 129, 0.15)',
            color: '#34d399',
            border: '1px solid rgba(16, 185, 129, 0.3)',
          }}
        >
          <Sparkles size={13} />
          {loadedModelName}
        </button>
      );
    }

    return (
      <span
        title="AETHER V5.9: jalur cepat deterministik + model 110M Q4 (53 MB) dimuat di Web Worker tanpa blokir UI"
        style={{
          display: 'inline-flex',
          alignItems: 'center',
          gap: '6px',
          padding: '4px 10px',
          borderRadius: '9999px',
          fontSize: '11px',
          fontWeight: 600,
          background: 'rgba(16, 185, 129, 0.14)',
          color: '#34d399',
          border: '1px solid rgba(16, 185, 129, 0.32)',
        }}
      >
        <Smartphone size={13} />
        AETHER V5.9 · 110M Q4 (Worker)
      </span>
    );
  };

  return (
    <header
      style={{
        display: 'flex',
        flexWrap: 'wrap',
        alignItems: 'center',
        justifyContent: 'space-between',
        gap: '10px',
        padding: '10px 16px',
        borderBottom: '1px solid var(--border-subtle)',
        background: 'var(--bg-secondary)',
        flexShrink: 0,
        zIndex: 20,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
        <div style={{ display: 'flex', flexDirection: 'column' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <span
              style={{
                fontSize: '16px',
                fontWeight: 700,
                letterSpacing: '0.05em',
                background: 'linear-gradient(135deg, #38bdf8 0%, #10b981 100%)',
                WebkitBackgroundClip: 'text',
                WebkitTextFillColor: 'transparent',
              }}
            >
              AETHER AI
            </span>
            <span
              style={{
                fontSize: '10px',
                fontWeight: 600,
                padding: '2px 6px',
                background: 'rgba(56, 189, 248, 0.2)',
                color: '#7dd3fc',
                borderRadius: '4px',
              }}
            >
              V5.9 WASM · JOKI.IN + TRADING
            </span>
          </div>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
            {personaMode === 'cs_jokiin'
              ? 'Customer Service Intelligence · jokiin.my.id'
              : 'Prototype Journaling Trade · Ringan & Mobile-First'}
          </span>
        </div>

        <div>{getStatusBadge()}</div>
      </div>

      <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
        {/* Navigation Tabs */}
        <div
          style={{
            display: 'flex',
            background: 'var(--bg-primary)',
            padding: '3px',
            borderRadius: '8px',
            border: '1px solid var(--border-subtle)',
          }}
        >
          <button
            type="button"
            onClick={() => setActiveTab('chat')}
            style={{
              padding: '5px 11px',
              fontSize: '12px',
              fontWeight: 500,
              borderRadius: '6px',
              border: 'none',
              background: activeTab === 'chat' ? 'var(--bg-card)' : 'transparent',
              color: activeTab === 'chat' ? 'var(--text-primary)' : 'var(--text-secondary)',
              transition: 'all 0.15s ease',
            }}
          >
            Chat AETHER
          </button>
          <button
            type="button"
            onClick={() => setActiveTab('analytics')}
            style={{
              padding: '5px 11px',
              fontSize: '12px',
              fontWeight: 500,
              borderRadius: '6px',
              border: 'none',
              background: activeTab === 'analytics' ? 'var(--bg-card)' : 'transparent',
              color: activeTab === 'analytics' ? 'var(--text-primary)' : 'var(--text-secondary)',
              transition: 'all 0.15s ease',
            }}
          >
            Dashboard Metrik
          </button>
        </div>

        {/* Action Buttons */}
        <button
          type="button"
          onClick={onOpenTradeList}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '5px',
            padding: '6px 10px',
            fontSize: '12px',
            color: 'var(--text-secondary)',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '8px',
          }}
          title="Lihat Data Simulasi Fiktif"
        >
          <Database size={14} />
          Dataset
        </button>

        <button
          type="button"
          onClick={onOpenSettings}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '5px',
            padding: '6px 10px',
            fontSize: '12px',
            color: 'var(--text-secondary)',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '8px',
          }}
          title="Pengaturan AETHER Pribadi"
        >
          <Settings size={14} />
          Pengaturan
        </button>
      </div>
    </header>
  );
};
