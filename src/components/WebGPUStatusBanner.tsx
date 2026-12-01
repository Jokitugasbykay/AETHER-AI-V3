import React from 'react';
import { AlertCircle, CheckCircle2 } from 'lucide-react';
import type { EngineStatus, WebGPUCapability } from '../types/llm';

interface Props {
  capability: WebGPUCapability | null;
  onOpenConsent: () => void;
  onLoadModel: () => void;
  hasConsented: boolean;
  engineStatus: EngineStatus;
}

export const WebGPUStatusBanner: React.FC<Props> = ({
  capability,
  onOpenConsent,
  onLoadModel,
  hasConsented,
  engineStatus,
}) => {
  if (!capability) return null;

  if (!capability.supported) {
    return (
      <div
        style={{
          background: 'rgba(245, 158, 11, 0.08)',
          borderBottom: '1px solid rgba(245, 158, 11, 0.25)',
          padding: '10px 24px',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          fontSize: '13px',
          color: '#fbbf24',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <AlertCircle size={16} />
          <span>
            <strong>WebGPU tidak terdeteksi:</strong> {capability.reason || 'Hardware acceleration tidak tersedia.'}{' '}
            Aplikasi beralih otomatis ke <strong>Mode Analisis Deterministik</strong> (semua perhitungan metrik 100% akurat tanpa LLM).
          </span>
        </div>
      </div>
    );
  }

  const isEngineActive =
    engineStatus === 'ready' ||
    engineStatus === 'downloading' ||
    engineStatus === 'generating';

  if (!isEngineActive) {
    return (
      <div
        style={{
          background: 'rgba(56, 189, 248, 0.08)',
          borderBottom: '1px solid rgba(56, 189, 248, 0.25)',
          padding: '10px 24px',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: '12px',
          fontSize: '13px',
          color: '#7dd3fc',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <CheckCircle2 size={16} color="#38bdf8" />
          <span>
            <strong>WebGPU Aktif ({capability.adapterName || 'GPU Terdeteksi'}):</strong>{' '}
            {hasConsented
              ? 'Klik Muat Ulang Model AI untuk mengaktifkan Qwen 2.5 (obrolan bebas & penalaran Bahasa Indonesia).'
              : 'Saat ini di Mode Deterministik (statistik & obrolan dasar). Klik Muat Model AI agar bisa ngobrol bebas & reasoning sehari-hari dalam Bahasa Indonesia.'}
          </span>
        </div>
        <button
          type="button"
          onClick={hasConsented ? onLoadModel : onOpenConsent}
          style={{
            background: '#0284c7',
            color: '#fff',
            border: 'none',
            padding: '5px 12px',
            borderRadius: '6px',
            fontSize: '12px',
            fontWeight: 600,
            whiteSpace: 'nowrap',
          }}
        >
          {hasConsented ? 'Muat Ulang Model AI' : 'Muat Model AI'}
        </button>
      </div>
    );
  }

  return null;
};
