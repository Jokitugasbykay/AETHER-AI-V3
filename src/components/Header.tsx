import React from 'react';
import { Cpu, Database, Settings, ShieldCheck, Sparkles } from 'lucide-react';
import type { EngineStatus, WebGPUCapability } from '../types/llm';

interface HeaderProps {
  webgpu: WebGPUCapability | null;
  engineStatus: EngineStatus;
  loadedModelName: string | null;
  onOpenSettings: () => void;
  onOpenTradeList: () => void;
  activeTab: 'chat' | 'analytics';
  setActiveTab: (tab: 'chat' | 'analytics') => void;
}

export const Header: React.FC<HeaderProps> = ({
  webgpu,
  engineStatus,
  loadedModelName,
  onOpenSettings,
  onOpenTradeList,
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
        <span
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
      <span
        style={{
          display: 'inline-flex',
          alignItems: 'center',
          gap: '6px',
          padding: '4px 10px',
          borderRadius: '9999px',
          fontSize: '12px',
          fontWeight: 500,
          background: 'rgba(148, 163, 184, 0.15)',
          color: '#cbd5e1',
          border: '1px solid rgba(148, 163, 184, 0.3)',
        }}
      >
        <ShieldCheck size={14} />
        Siaga (Belum Dimuat)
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
        gap: '12px',
        padding: '14px 24px',
        borderBottom: '1px solid var(--border-subtle)',
        background: 'var(--bg-secondary)',
        position: 'sticky',
        top: 0,
        zIndex: 20,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: '16px' }}>
        <div style={{ display: 'flex', flexDirection: 'column' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
            <span
              style={{
                fontSize: '18px',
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
                fontSize: '11px',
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

        <div style={{ marginLeft: '12px' }}>{getStatusBadge()}</div>
      </div>

      <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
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
              padding: '6px 14px',
              fontSize: '13px',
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
              padding: '6px 14px',
              fontSize: '13px',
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
            padding: '7px 12px',
            fontSize: '13px',
            color: 'var(--text-secondary)',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '8px',
          }}
          title="Lihat Data Simulasi Fiktif"
        >
          <Database size={15} />
          Dataset Simulasi
        </button>

        <button
          type="button"
          onClick={onOpenSettings}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            padding: '7px 12px',
            fontSize: '13px',
            color: 'var(--text-secondary)',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '8px',
          }}
          title="Pengaturan Model & Consent"
        >
          <Settings size={15} />
          Konfigurasi
        </button>
      </div>
    </header>
  );
};
