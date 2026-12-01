import React from 'react';
import { Cpu, Database, Settings, ShieldCheck, Sparkles } from 'lucide-react';
import type { EngineStatus, WebGPUCapability } from '../types/llm';

interface HeaderProps {
  webgpu: WebGPUCapability | null;
  engineStatus: EngineStatus;
  loadedModelName: string | null;
  onOpenSettings: () => void;
  onOpenTradeList: () => void;
  onClickModelBadge: () => void;
  activeTab: 'chat' | 'analytics';
  setActiveTab: (tab: 'chat' | 'analytics') => void;
}

export const Header: React.FC<HeaderProps> = ({
  webgpu,
  engineStatus,
  loadedModelName,
  onOpenSettings,
  onOpenTradeList,
  onClickModelBadge,
  activeTab,
  setActiveTab,
}) => {
  const getStatusBadge = () => {
    if (webgpu && !webgpu.supported) {
      return (
        <span
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '4px 10px',
            borderRadius: '9999px',
            fontSize: '12px',
            fontWeight: 500,
            background: 'rgba(245, 158, 11, 0.15)',
            color: '#fbbf24',
            border: '1px solid rgba(245, 158, 11, 0.3)',
          }}
        >
          <Cpu size={14} />
          Mode Deterministik (No WebGPU)
        </span>
      );
    }

    if (engineStatus === 'generating') {
      return (
        <span
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '4px 10px',
            borderRadius: '9999px',
            fontSize: '12px',
            fontWeight: 500,
            background: 'rgba(56, 189, 248, 0.18)',
            color: '#7dd3fc',
            border: '1px solid rgba(56, 189, 248, 0.4)',
          }}
        >
          <Sparkles size={14} />
          Menghasilkan respons...
        </span>
      );
    }

    if (engineStatus === 'ready') {
      return (
        <button
          type="button"
          onClick={onOpenSettings}
          title="Kelola model WebLLM aktif"
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '4px 10px',
            borderRadius: '9999px',
            fontSize: '12px',
            fontWeight: 500,
            background: 'rgba(16, 185, 129, 0.15)',
            color: '#34d399',
            border: '1px solid rgba(16, 185, 129, 0.3)',
          }}
        >
          <Sparkles size={14} />
          {loadedModelName || 'WebLLM On-Device Siap'}
        </button>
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
            fontSize: '12px',
            fontWeight: 500,
            background: 'rgba(56, 189, 248, 0.15)',
            color: '#38bdf8',
            border: '1px solid rgba(56, 189, 248, 0.3)',
          }}
        >
          <Cpu size={14} />
          Mengunduh Model...
        </span>
      );
    }

    return (
      <button
        type="button"
        onClick={onClickModelBadge}
        title="Klik untuk memuat model AI lokal (WebLLM)"
        style={{
          display: 'inline-flex',
          alignItems: 'center',
          gap: '6px',
          padding: '4px 10px',
          borderRadius: '9999px',
          fontSize: '12px',
          fontWeight: 500,
          background: 'rgba(56, 189, 248, 0.12)',
          color: '#7dd3fc',
          border: '1px solid rgba(56, 189, 248, 0.35)',
        }}
      >
        <ShieldCheck size={14} />
        Siaga (Klik Muat AI)
      </button>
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
        padding: '12px 20px',
        borderBottom: '1px solid var(--border-subtle)',
        background: 'var(--bg-secondary)',
        flexShrink: 0,
        zIndex: 20,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
        <div style={{ display: 'flex', flexDirection: 'column' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <span
              style={{
                fontSize: '17px',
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
              V3 STANDALONE
            </span>
          </div>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
            Quantitative Trading Journal Intelligence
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
              padding: '5px 12px',
              fontSize: '12px',
              fontWeight: 500,
              borderRadius: '6px',
              border: 'none',
              background: activeTab === 'chat' ? 'var(--bg-card)' : 'transparent',
              color: activeTab === 'chat' ? 'var(--text-primary)' : 'var(--text-secondary)',
              transition: 'all 0.15s ease',
            }}
          >
            Chat Intelligence
          </button>
          <button
            type="button"
            onClick={() => setActiveTab('analytics')}
            style={{
              padding: '5px 12px',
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
            gap: '6px',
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
          Dataset Simulasi
        </button>

        <button
          type="button"
          onClick={onOpenSettings}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '6px 10px',
            fontSize: '12px',
            color: 'var(--text-secondary)',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '8px',
          }}
          title="Pengaturan Model & Consent"
        >
          <Settings size={14} />
          Konfigurasi
        </button>
      </div>
    </header>
  );
};
