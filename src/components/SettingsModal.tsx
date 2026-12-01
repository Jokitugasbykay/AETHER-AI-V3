import React from 'react';
import { X, Trash2, Shield, RefreshCw, Cpu, DownloadCloud } from 'lucide-react';
import type { EngineStatus, ModelInfo, WebGPUCapability } from '../types/llm';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  models: ModelInfo[];
  selectedModelId: string;
  onSelectModelId: (id: string) => void;
  hasConsented: boolean;
  engineStatus: EngineStatus;
  onLoadModel: () => void;
  onOpenConsent: () => void;
  onRevokeConsent: () => void;
  onClearChat: () => void;
  webgpu: WebGPUCapability | null;
}

export const SettingsModal: React.FC<Props> = ({
  isOpen,
  onClose,
  models,
  selectedModelId,
  onSelectModelId,
  hasConsented,
  engineStatus,
  onLoadModel,
  onOpenConsent,
  onRevokeConsent,
  onClearChat,
  webgpu,
}) => {
  if (!isOpen) return null;

  return (
    <div
      style={{
        position: 'fixed',
        inset: 0,
        backgroundColor: 'rgba(0, 0, 0, 0.75)',
        backdropFilter: 'blur(4px)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        zIndex: 50,
        padding: '20px',
      }}
    >
      <div
        style={{
          background: 'var(--bg-secondary)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '14px',
          width: '100%',
          maxWidth: '520px',
          padding: '24px',
          boxShadow: '0 20px 25px -5px rgba(0, 0, 0, 0.5)',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            marginBottom: '18px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <Cpu size={18} color="var(--accent-cyan)" />
            <h2 style={{ fontSize: '16px', fontWeight: 700 }}>Pengaturan AETHER AI</h2>
          </div>
          <button
            type="button"
            aria-label="Tutup modal pengaturan"
            onClick={onClose}
            style={{
              background: 'transparent',
              border: 'none',
              color: 'var(--text-muted)',
              cursor: 'pointer',
            }}
          >
            <X size={20} />
          </button>
        </div>

        <div style={{ display: 'flex', flexDirection: 'column', gap: '16px', fontSize: '13px' }}>
          {/* Hardware & WebGPU diagnostic */}
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '12px',
            }}
          >
            <div style={{ fontSize: '11px', fontWeight: 600, color: 'var(--text-muted)', textTransform: 'uppercase' }}>
              Status Hardware Browser
            </div>
            <div style={{ marginTop: '6px', display: 'flex', alignItems: 'center', gap: '8px' }}>
              <div
                style={{
                  width: '8px',
                  height: '8px',
                  borderRadius: '50%',
                  background: webgpu?.supported ? 'var(--accent-emerald)' : 'var(--accent-amber)',
                }}
              />
              <span style={{ fontWeight: 600 }}>
                {webgpu?.supported ? 'WebGPU Siap' : 'WebGPU Tidak Aktif'}
              </span>
            </div>
            <p style={{ marginTop: '4px', fontSize: '11px', color: 'var(--text-muted)' }}>
              {webgpu?.adapterName || webgpu?.reason || 'Deteksi otomatis oleh browser'}
            </p>
          </div>

          {/* Model selection */}
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '12px',
            }}
          >
            <label
              htmlFor="settings-model"
              style={{
                display: 'block',
                fontSize: '11px',
                fontWeight: 600,
                color: 'var(--text-muted)',
                textTransform: 'uppercase',
                marginBottom: '6px',
              }}
            >
              Model Inferensi Lokal
            </label>
            <select
              id="settings-model"
              value={selectedModelId}
              onChange={(e) => onSelectModelId(e.target.value)}
              style={{
                width: '100%',
                padding: '8px',
                background: 'var(--bg-primary)',
                border: '1px solid var(--border-subtle)',
                borderRadius: '6px',
                color: 'var(--text-primary)',
                fontSize: '13px',
              }}
            >
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name} ({m.sizeLabel})
                </option>
              ))}
            </select>

            {webgpu?.supported && (
              <button
                type="button"
                disabled={engineStatus === 'downloading' || engineStatus === 'generating'}
                onClick={() => {
                  onClose();
                  if (hasConsented) {
                    onLoadModel();
                  } else {
                    onOpenConsent();
                  }
                }}
                style={{
                  marginTop: '10px',
                  width: '100%',
                  padding: '8px 12px',
                  background: '#0284c7',
                  border: 'none',
                  borderRadius: '6px',
                  fontSize: '12px',
                  fontWeight: 600,
                  color: '#ffffff',
                  display: 'inline-flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  gap: '6px',
                  opacity: engineStatus === 'downloading' || engineStatus === 'generating' ? 0.6 : 1,
                }}
              >
                <DownloadCloud size={14} />
                {engineStatus === 'ready' ? 'Muat / Terapkan Model Terpilih' : 'Muat Model AI Sekarang'}
              </button>
            )}
          </div>

          {/* Local storage & consent management */}
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '12px',
              display: 'flex',
              flexDirection: 'column',
              gap: '10px',
            }}
          >
            <div style={{ fontSize: '11px', fontWeight: 600, color: 'var(--text-muted)', textTransform: 'uppercase' }}>
              Data & Penyimpanan Lokal
            </div>

            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <Shield size={16} color="var(--accent-emerald)" />
                <span>Izin Download Model</span>
              </div>
              <span style={{ fontSize: '12px', color: hasConsented ? 'var(--accent-emerald)' : 'var(--text-muted)' }}>
                {hasConsented ? 'Diberikan' : 'Belum Diberikan'}
              </span>
            </div>

            {hasConsented && (
              <button
                type="button"
                onClick={onRevokeConsent}
                style={{
                  padding: '6px 12px',
                  background: 'transparent',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '6px',
                  fontSize: '12px',
                  color: 'var(--accent-amber)',
                  textAlign: 'left',
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: '6px',
                }}
              >
                <RefreshCw size={13} />
                Cabut Izin Model (Kembali ke Mode Deterministik)
              </button>
            )}

            <button
              type="button"
              onClick={onClearChat}
              style={{
                padding: '6px 12px',
                background: 'transparent',
                border: '1px solid var(--border-subtle)',
                borderRadius: '6px',
                fontSize: '12px',
                color: 'var(--accent-rose)',
                textAlign: 'left',
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
              }}
            >
              <Trash2 size={13} />
              Hapus Riwayat Percakapan
            </button>
          </div>
        </div>

        <div style={{ display: 'flex', justifyContent: 'flex-end', marginTop: '20px' }}>
          <button
            type="button"
            onClick={onClose}
            style={{
              padding: '8px 18px',
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '6px',
              fontSize: '13px',
              color: 'var(--text-primary)',
            }}
          >
            Tutup
          </button>
        </div>
      </div>
    </div>
  );
};
