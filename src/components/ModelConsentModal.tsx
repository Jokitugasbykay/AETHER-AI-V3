import React from 'react';
import { DownloadCloud, ShieldCheck, X, HardDrive, Cpu, AlertTriangle } from 'lucide-react';
import type { ModelInfo } from '../types/llm';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  onConfirmConsent: (modelId: string) => void;
  models: ModelInfo[];
  selectedModelId: string;
  onSelectModelId: (id: string) => void;
}

export const ModelConsentModal: React.FC<Props> = ({
  isOpen,
  onClose,
  onConfirmConsent,
  models,
  selectedModelId,
  onSelectModelId,
}) => {
  if (!isOpen) return null;

  const currentModel = models.find((m) => m.id === selectedModelId) || models[0];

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
          maxWidth: '560px',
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
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
            <div
              style={{
                width: '36px',
                height: '36px',
                borderRadius: '8px',
                background: 'rgba(56, 189, 248, 0.15)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: 'var(--accent-cyan)',
              }}
            >
              <DownloadCloud size={20} />
            </div>
            <div>
              <h2 style={{ fontSize: '17px', fontWeight: 700 }}>
                Izin Unduh Model AI Lokal (WebLLM)
              </h2>
              <p style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
                Transparansi penyimpanan dan privasi inferensi on-device
              </p>
            </div>
          </div>
          <button
            type="button"
            aria-label="Tutup modal izin unduh model"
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
          <p style={{ color: 'var(--text-secondary)', lineHeight: 1.6 }}>
            AETHER AI V3 menjalankan model bahasa murni di dalam peramban web Anda menggunakan teknologi{' '}
            <strong style={{ color: '#fff' }}>WebGPU</strong>. Tidak ada data trading Anda yang dikirim ke
            server luar atau layanan cloud.
          </p>

          {/* Model Selection */}
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px solid var(--border-subtle)',
              borderRadius: '10px',
              padding: '14px',
            }}
          >
            <label
              htmlFor="model-select"
              style={{
                display: 'block',
                fontSize: '12px',
                fontWeight: 600,
                color: 'var(--text-muted)',
                marginBottom: '8px',
                textTransform: 'uppercase',
                letterSpacing: '0.05em',
              }}
            >
              Pilih Model yang Akan Diunduh
            </label>
            <select
              id="model-select"
              value={selectedModelId}
              onChange={(e) => onSelectModelId(e.target.value)}
              style={{
                width: '100%',
                padding: '10px',
                background: 'var(--bg-primary)',
                border: '1px solid var(--border-subtle)',
                borderRadius: '6px',
                color: 'var(--text-primary)',
                fontSize: '13px',
                outline: 'none',
              }}
            >
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name} ({m.sizeLabel}) {m.recommended ? '- Rekomendasi' : ''}
                </option>
              ))}
            </select>

            <div
              style={{
                display: 'grid',
                gridTemplateColumns: '1fr 1fr',
                gap: '10px',
                marginTop: '12px',
                fontSize: '12px',
              }}
            >
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '6px',
                  color: 'var(--text-secondary)',
                }}
              >
                <HardDrive size={14} color="var(--accent-cyan)" />
                <span>Ukuran Cache: {currentModel.sizeLabel}</span>
              </div>
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '6px',
                  color: 'var(--text-secondary)',
                }}
              >
                <Cpu size={14} color="var(--accent-emerald)" />
                <span>Kebutuhan VRAM: {currentModel.vramReq}</span>
              </div>
            </div>
            <p style={{ marginTop: '8px', fontSize: '12px', color: 'var(--text-muted)' }}>
              {currentModel.description}
            </p>
          </div>

          {/* Privacy & Storage Guarantees */}
          <div
            style={{
              background: 'rgba(16, 185, 129, 0.08)',
              border: '1px solid rgba(16, 185, 129, 0.25)',
              borderRadius: '8px',
              padding: '12px',
              display: 'flex',
              gap: '10px',
              alignItems: 'flex-start',
            }}
          >
            <ShieldCheck size={18} color="var(--accent-emerald)" style={{ flexShrink: 0, marginTop: '2px' }} />
            <div>
              <div style={{ fontWeight: 600, color: '#34d399', marginBottom: '2px' }}>
                Jaminan Privasi 100% On-Device
              </div>
              <div style={{ fontSize: '12px', color: '#a7f3d0', lineHeight: 1.5 }}>
                Bobot model disimpan secara aman di browser Cache API komputer Anda. Tidak diperlukan akun,
                API key berbayar, atau transmisi token ke pihak ketiga mana pun.
              </div>
            </div>
          </div>

          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              fontSize: '11px',
              color: 'var(--text-muted)',
            }}
          >
            <AlertTriangle size={14} color="var(--accent-amber)" />
            <span>
              Proses unduhan pertama kali membutuhkan kuota internet sesuai ukuran model yang dipilih.
            </span>
          </div>
        </div>

        {/* Action Buttons */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'flex-end',
            gap: '12px',
            marginTop: '22px',
            paddingTop: '16px',
            borderTop: '1px solid var(--border-subtle)',
          }}
        >
          <button
            type="button"
            onClick={onClose}
            style={{
              background: 'transparent',
              border: '1px solid var(--border-subtle)',
              color: 'var(--text-secondary)',
              padding: '9px 16px',
              borderRadius: '8px',
              fontSize: '13px',
              fontWeight: 500,
            }}
          >
            Batal (Tetap Deterministik)
          </button>
          <button
            type="button"
            onClick={() => onConfirmConsent(selectedModelId)}
            style={{
              background: 'linear-gradient(135deg, #0284c7 0%, #059669 100%)',
              border: 'none',
              color: '#ffffff',
              padding: '9px 18px',
              borderRadius: '8px',
              fontSize: '13px',
              fontWeight: 600,
              display: 'inline-flex',
              alignItems: 'center',
              gap: '6px',
            }}
          >
            <DownloadCloud size={16} />
            Setujui & Unduh Model
          </button>
        </div>
      </div>
    </div>
  );
};
