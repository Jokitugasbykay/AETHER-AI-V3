import React from 'react';
import { X, Trash2, Smartphone, RefreshCw, Cpu, DownloadCloud } from 'lucide-react';
import type { AetherPersonaMode, EngineStatus, ModelInfo, WebGPUCapability } from '../types/llm';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  personaMode: AetherPersonaMode;
  onChangePersonaMode: (mode: AetherPersonaMode) => void;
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
  personaMode,
  onChangePersonaMode,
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
        padding: '16px',
      }}
    >
      <div
        style={{
          background: 'var(--bg-secondary)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '14px',
          width: '100%',
          maxWidth: '500px',
          maxHeight: '90dvh',
          overflowY: 'auto',
          padding: '20px',
          boxShadow: '0 20px 25px -5px rgba(0, 0, 0, 0.5)',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            marginBottom: '16px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <Cpu size={18} color="var(--accent-cyan)" />
            <h2 style={{ fontSize: '16px', fontWeight: 700 }}>Pengaturan AETHER Pribadi</h2>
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

        <div style={{ display: 'flex', flexDirection: 'column', gap: '14px', fontSize: '13px' }}>
          {/* Primary Engine Status */}
          <div
            style={{
              background: 'rgba(16, 185, 129, 0.08)',
              border: '1px solid rgba(16, 185, 129, 0.3)',
              borderRadius: '10px',
              padding: '12px',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', fontWeight: 700, color: '#34d399' }}>
              <Smartphone size={16} />
              AETHER V5.9 (Jalur Cepat + 110M Q4 di Web Worker)
            </div>
            <p style={{ marginTop: '6px', fontSize: '12px', color: 'var(--text-secondary)', lineHeight: 1.5 }}>
              Berjalan 100% di browser tanpa server eksternal: jalur deterministik L1-L2 melayani pertanyaan katalog
              dan kebijakan secara instan, sedangkan model Genesis 110M Q4 (~53 MB) dimuat di Web Worker latar belakang
              agar UI tetap lancar.
            </p>
          </div>

          {/* Persona Mode Selector */}
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '12px',
            }}
          >
            <div
              style={{
                fontSize: '11px',
                fontWeight: 600,
                color: 'var(--text-muted)',
                textTransform: 'uppercase',
                marginBottom: '8px',
              }}
            >
              Mode Prototype Aktif
            </div>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '8px' }}>
              <button
                type="button"
                onClick={() => onChangePersonaMode('trading')}
                style={{
                  padding: '8px 10px',
                  borderRadius: '6px',
                  fontSize: '12px',
                  fontWeight: 600,
                  border:
                    personaMode === 'trading'
                      ? '1px solid rgba(56, 189, 248, 0.6)'
                      : '1px solid var(--border-subtle)',
                  background:
                    personaMode === 'trading' ? 'rgba(56, 189, 248, 0.16)' : 'var(--bg-primary)',
                  color: personaMode === 'trading' ? '#7dd3fc' : 'var(--text-secondary)',
                }}
              >
                Jurnal Trading
              </button>
              <button
                type="button"
                onClick={() => onChangePersonaMode('cs_jokiin')}
                style={{
                  padding: '8px 10px',
                  borderRadius: '6px',
                  fontSize: '12px',
                  fontWeight: 600,
                  border:
                    personaMode === 'cs_jokiin'
                      ? '1px solid rgba(16, 185, 129, 0.6)'
                      : '1px solid var(--border-subtle)',
                  background:
                    personaMode === 'cs_jokiin' ? 'rgba(16, 185, 129, 0.16)' : 'var(--bg-primary)',
                  color: personaMode === 'cs_jokiin' ? '#34d399' : 'var(--text-secondary)',
                }}
              >
                CS Jokiin
              </button>
            </div>
          </div>

          {/* Chat Data */}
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
              Data & Riwayat Lokal
            </div>
            <button
              type="button"
              onClick={onClearChat}
              style={{
                padding: '7px 12px',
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

          {/* Optional Experimental Desktop WebGPU tucked away */}
          <details
            style={{
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '8px',
              padding: '10px 12px',
              fontSize: '12px',
              color: 'var(--text-muted)',
            }}
          >
            <summary style={{ cursor: 'pointer', fontWeight: 600, color: 'var(--text-secondary)' }}>
              Opsi Lanjutan Desktop (WebGPU Eksperimental, Tidak untuk Mobile)
            </summary>
            <div style={{ marginTop: '10px', display: 'flex', flexDirection: 'column', gap: '8px' }}>
              <p style={{ fontSize: '11px', lineHeight: 1.45 }}>
                Status WebGPU: <strong>{webgpu?.supported ? `Tersedia (${webgpu.adapterName})` : 'Tidak Aktif'}</strong>.
                Model eksternal membutuhkan download 230 MB sampai 2.5 GB, sehingga tidak dipakai di mode utama
                agar pengguna HP tetap lancar.
              </p>
              <select
                aria-label="Pilih model eksperimental"
                value={selectedModelId}
                onChange={(e) => onSelectModelId(e.target.value)}
                style={{
                  width: '100%',
                  padding: '7px',
                  background: 'var(--bg-primary)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: '6px',
                  color: 'var(--text-primary)',
                  fontSize: '12px',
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
                    if (hasConsented) onLoadModel();
                    else onOpenConsent();
                  }}
                  style={{
                    padding: '7px 10px',
                    background: 'var(--bg-primary)',
                    border: '1px solid var(--border-subtle)',
                    borderRadius: '6px',
                    fontSize: '12px',
                    color: 'var(--text-secondary)',
                    display: 'inline-flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    gap: '6px',
                  }}
                >
                  <DownloadCloud size={13} />
                  Muat Model Eksperimental (Desktop Only)
                </button>
              )}

              {hasConsented && (
                <button
                  type="button"
                  onClick={onRevokeConsent}
                  style={{
                    padding: '6px 10px',
                    background: 'transparent',
                    border: '1px solid var(--border-subtle)',
                    borderRadius: '6px',
                    fontSize: '11px',
                    color: 'var(--accent-amber)',
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: '6px',
                  }}
                >
                  <RefreshCw size={12} />
                  Kembali ke AETHER Core Pribadi (0 MB)
                </button>
              )}
            </div>
          </details>
        </div>

        <div style={{ display: 'flex', justifyContent: 'flex-end', marginTop: '18px' }}>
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
