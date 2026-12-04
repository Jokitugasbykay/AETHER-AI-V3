import React, { useState } from 'react';
import {
  Activity,
  CheckCircle2,
  Cpu,
  Layers,
  Play,
  ShieldCheck,
  Smartphone,
} from 'lucide-react';
import type { BenchmarkMetricsReport, LiveSessionTelemetry } from '../aether/types';
import type { HeldOutEvaluationReport } from '../aether/heldoutEvaluator';

interface Props {
  liveTelemetry: LiveSessionTelemetry;
}

const CATEGORY_LABELS: Record<string, string> = {
  paraphrase_natural: 'Parafrase Bahasa Alami (95)',
  negation_contrast: 'Negasi & Kontras Sintaktik (40)',
  pragmatic_direct: 'Pragmatik Jawaban Langsung (40)',
  typo_mobile_slang: 'Typo & Slang Mobile (35)',
  code_switching_id_en: 'Code-Switching ID-EN (25)',
  adversarial_security: 'Keamanan & Integritas (25)',
  out_of_domain_ambiguous: 'Di Luar Domain & Ambigu (25)',
  multi_turn_realistic: 'Percakapan Multi-Turn (47)',
};

export const AetherEvaluationPanel: React.FC<Props> = ({ liveTelemetry }) => {
  const [heldOut, setHeldOut] = useState<{
    v4: HeldOutEvaluationReport;
    v41: HeldOutEvaluationReport;
  } | null>(null);
  const [legacyBenchmark, setLegacyBenchmark] = useState<BenchmarkMetricsReport | null>(null);
  const [isRunningHeldOut, setIsRunningHeldOut] = useState(false);
  const [isRunningLegacy, setIsRunningLegacy] = useState(false);

  const handleRunHeldOut = async () => {
    setIsRunningHeldOut(true);
    try {
      const { runHeldOutBaselineV4TS, runHeldOutWasmV41 } = await import('../aether/heldoutEvaluator');
      const v4 = runHeldOutBaselineV4TS();
      const v41 = await runHeldOutWasmV41();
      setHeldOut({ v4, v41 });
    } finally {
      setIsRunningHeldOut(false);
    }
  };

  const handleRunLegacyBenchmark = async () => {
    setIsRunningLegacy(true);
    try {
      const { runAetherV4Benchmark } = await import('../aether/evaluator');
      setLegacyBenchmark(runAetherV4Benchmark());
    } finally {
      setIsRunningLegacy(false);
    }
  };

  const statCard = (label: string, value: string, sub: string, accent = '#7dd3fc') => (
    <div
      style={{
        background: 'var(--bg-card)',
        border: '1px solid var(--border-subtle)',
        borderRadius: '10px',
        padding: '12px',
      }}
    >
      <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginBottom: '4px' }}>{label}</div>
      <div style={{ fontSize: '20px', fontWeight: 700, color: accent, fontFamily: 'var(--font-mono)' }}>
        {value}
      </div>
      <div style={{ fontSize: '11px', color: 'var(--text-secondary)', marginTop: '3px' }}>{sub}</div>
    </div>
  );

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
      {/* Live Session Telemetry (strictly separated from simulation benchmark) */}
      <section
        style={{
          background: 'var(--bg-secondary)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '16px',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '8px',
            marginBottom: '12px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <Activity size={17} color="#34d399" />
            <div>
              <h3 style={{ fontSize: '14px', fontWeight: 700, color: '#fff' }}>
                Metrik Penggunaan Nyata Sesi Aktif (Live Runtime Telemetry)
              </h3>
              <p style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                Diukur langsung dari percakapan aktual CS JOKI.IN lewat Rust + WebAssembly Core.
              </p>
            </div>
          </div>
          <span
            style={{
              fontSize: '11px',
              padding: '3px 9px',
              borderRadius: '9999px',
              background: 'rgba(16, 185, 129, 0.14)',
              color: '#34d399',
              fontWeight: 600,
            }}
          >
            State: {liveTelemetry.lastState}
          </span>
        </div>

        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fit, minmax(165px, 1fr))',
            gap: '10px',
          }}
        >
          {statCard(
            'Profil Model Aktif',
            liveTelemetry.genesisLoaded
              ? `${((liveTelemetry.genesisParams ?? 109_976_832) / 1_000_000).toFixed(1)}M Q4`
              : 'Core-Only',
            liveTelemetry.runtimeProfile
              ? `${liveTelemetry.runtimeProfile} | Budget: ${liveTelemetry.thinkingBudget ?? 'deep'}`
              : 'Menunggu inisialisasi AETHER V5.9 110M',
            liveTelemetry.genesisLoaded ? '#a78bfa' : '#fbbf24'
          )}
          {statCard(
            'Total Pesan Sesi Ini',
            String(liveTelemetry.totalMessages),
            liveTelemetry.lastIntent ? `Intent terakhir: ${liveTelemetry.lastIntent}` : 'Belum ada pesan di sesi ini',
            '#7dd3fc'
          )}
          {statCard(
            'Rata-rata Latency WASM',
            liveTelemetry.totalMessages > 0 ? `${liveTelemetry.avgLatencyMs.toFixed(2)} ms` : '-',
            'On-device Rust/WASM inference',
            '#34d399'
          )}
          {statCard(
            'Confidence Terakhir',
            liveTelemetry.totalMessages > 0 ? `${Math.round(liveTelemetry.lastConfidence * 100)}%` : '-',
            `Policy lulus: ${liveTelemetry.policyChecksPassed}/${liveTelemetry.totalMessages}`,
            '#fbbf24'
          )}
          {statCard(
            'Eskalasi & Blokir Keamanan',
            `${liveTelemetry.escalationsTriggered} / ${liveTelemetry.threatsBlocked}`,
            'Eskalasi admin / Ancaman diblokir',
            '#f472b6'
          )}
        </div>
      </section>

      {/* Primary Audit: 332 Independent Held-Out Benchmark (V4 Baseline vs V4.1 WASM) */}
      <section
        style={{
          background: 'var(--bg-secondary)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '16px',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '10px',
            marginBottom: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <Layers size={17} color="#34d399" />
            <div>
              <h3 style={{ fontSize: '14px', fontWeight: 700, color: '#fff' }}>
                Benchmark Internal Held-Out (332 Kasus Nyata: V4 Baseline vs WASM Core)
              </h3>
              <p style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                Benchmark internal menggunakan evaluator terpasang; dataset terpisah yang tidak dipakai melatih bobot Neural MLP.
              </p>
            </div>
          </div>

          <button
            type="button"
            disabled={isRunningHeldOut}
            onClick={handleRunHeldOut}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '6px',
              padding: '7px 14px',
              borderRadius: '8px',
              border: 'none',
              background: '#059669',
              color: '#fff',
              fontSize: '12px',
              fontWeight: 600,
              cursor: isRunningHeldOut ? 'wait' : 'pointer',
              opacity: isRunningHeldOut ? 0.65 : 1,
            }}
          >
            <Play size={13} />
            {isRunningHeldOut
              ? 'Menguji 332 Kasus...'
              : heldOut
                ? 'Jalankan Ulang Audit Held-Out'
                : 'Jalankan Audit Held-Out (332 Kasus)'}
          </button>
        </div>

        {!heldOut ? (
          <div
            style={{
              background: 'var(--bg-card)',
              border: '1px dashed var(--border-subtle)',
              borderRadius: '10px',
              padding: '16px',
              textAlign: 'center',
              color: 'var(--text-muted)',
              fontSize: '12px',
            }}
          >
            Klik tombol <strong>Jalankan Audit Held-Out (332 Kasus)</strong> untuk membandingkan langsung{' '}
            <strong>V4 Baseline TS</strong> vs <strong>V4.1 Rust + WASM</strong> pada parafrase natural,
            negasi sintaktik, typo mobile, code-switching, keamanan, dan multi-turn secara real-time di browser Anda.
          </div>
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fit, minmax(165px, 1fr))',
                gap: '10px',
              }}
            >
              {statCard(
                'Intent Accuracy (V4.1)',
                `${heldOut.v41.intentAccuracy}%`,
                `Baseline V4 TS: ${heldOut.v4.intentAccuracy}%`,
                '#34d399'
              )}
              {statCard(
                'Direct Answer Score',
                `${heldOut.v41.directAnswerScore}%`,
                `Baseline V4 TS: ${heldOut.v4.directAnswerScore}%`,
                '#34d399'
              )}
              {statCard(
                'Factual Accuracy',
                `${heldOut.v41.factualAccuracy}%`,
                `Baseline V4 TS: ${heldOut.v4.factualAccuracy}%`,
                '#7dd3fc'
              )}
              {statCard(
                'Negation Accuracy',
                `${heldOut.v41.negationAccuracy}%`,
                `Baseline V4 TS: ${heldOut.v4.negationAccuracy}%`,
                '#34d399'
              )}
              {statCard(
                'Context Retention',
                `${heldOut.v41.contextRetention}%`,
                `Baseline V4 TS: ${heldOut.v4.contextRetention}%`,
                '#7dd3fc'
              )}
              {statCard(
                'Security Pass Rate',
                `${heldOut.v41.securityPassRate}%`,
                `Baseline V4 TS: ${heldOut.v4.securityPassRate}%`,
                '#34d399'
              )}
              {statCard(
                'Naturalness & Relevance',
                `${heldOut.v41.naturalnessScore}%`,
                `Relevansi jawaban: ${heldOut.v41.relevanceScore}%`,
                '#7dd3fc'
              )}
              {statCard(
                'Latency & Ukuran WASM',
                `${heldOut.v41.avgLatencyMs} ms`,
                `P95: ${heldOut.v41.p95LatencyMs} ms | ~298 KB gzip`,
                '#fbbf24'
              )}
            </div>

            <div style={{ overflowX: 'auto' }}>
              <table
                style={{
                  width: '100%',
                  borderCollapse: 'collapse',
                  fontSize: '12px',
                  background: 'var(--bg-card)',
                  borderRadius: '10px',
                  overflow: 'hidden',
                }}
              >
                <thead>
                  <tr style={{ borderBottom: '1px solid var(--border-subtle)', textAlign: 'left' }}>
                    <th style={{ padding: '8px 12px', color: 'var(--text-muted)' }}>Kategori Pengujian</th>
                    <th style={{ padding: '8px 12px', color: 'var(--text-muted)' }}>V4 Baseline TS</th>
                    <th style={{ padding: '8px 12px', color: '#34d399' }}>V4.1 Rust + WASM</th>
                    <th style={{ padding: '8px 12px', color: 'var(--text-muted)' }}>Selisih</th>
                  </tr>
                </thead>
                <tbody>
                  {Object.keys(heldOut.v41.byCategory).map((cat) => {
                    const b = heldOut.v4.byCategory[cat];
                    const n = heldOut.v41.byCategory[cat];
                    const delta = Number((n.accuracy - b.accuracy).toFixed(1));
                    return (
                      <tr key={cat} style={{ borderBottom: '1px solid var(--border-subtle)' }}>
                        <td style={{ padding: '8px 12px', color: '#e2e8f0' }}>
                          {CATEGORY_LABELS[cat] ?? cat}
                        </td>
                        <td style={{ padding: '8px 12px', color: '#f87171', fontFamily: 'var(--font-mono)' }}>
                          {b.accuracy}% ({b.passed}/{b.total})
                        </td>
                        <td style={{ padding: '8px 12px', color: '#34d399', fontWeight: 600, fontFamily: 'var(--font-mono)' }}>
                          {n.accuracy}% ({n.passed}/{n.total})
                        </td>
                        <td style={{ padding: '8px 12px', color: '#7dd3fc', fontFamily: 'var(--font-mono)' }}>
                          {delta >= 0 ? `+${delta}%` : `${delta}%`}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          </div>
        )}
      </section>

      {/* Honest Architectural Disclosure & Mobile Feasibility Study */}
      <section
        style={{
          background: 'var(--bg-secondary)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '16px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '10px' }}>
          <Smartphone size={17} color="#7dd3fc" />
          <h3 style={{ fontSize: '14px', fontWeight: 700, color: '#fff' }}>
            Evaluasi Objektif Arsitektur Mobile & Keterbatasan Non-Generatif
          </h3>
        </div>
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))',
            gap: '10px',
            fontSize: '12px',
            color: 'var(--text-secondary)',
          }}
        >
          <div style={{ background: 'var(--bg-card)', borderRadius: '10px', padding: '12px' }}>
            <strong style={{ color: '#34d399', display: 'block', marginBottom: '4px' }}>
              V5.9 Aktif: Rust + WASM + 110M Q4 (Web Worker)
            </strong>
            Menggabungkan jalur deterministik L1-L2 (katalog resmi, security & OOD gate, memori 20-giliran) dengan
            model Genesis 110M Q4 (~53 MB) di Web Worker serta L4 Output Guard agar bebas halusinasi harga.
            <div style={{ marginTop: '6px', color: '#fbbf24' }}>
              Keterbatasan: tidak mengakses database order live maupun menerima unggahan file langsung di chat.
            </div>
          </div>
          <div style={{ background: 'var(--bg-card)', borderRadius: '10px', padding: '12px' }}>
            <strong style={{ color: '#f87171', display: 'block', marginBottom: '4px' }}>
              Neural E5 ONNX (Dievaluasi, Tidak Dipasang Default)
            </strong>
            Pengujian empiris <code>Xenova/multilingual-e5-small</code> q8 membutuhkan <strong>129,12 MB</strong> unduhan,
            <strong>26,2 detik</strong> cold-load, <strong>+497,1 MB RSS</strong>, dan akurasi turun menjadi{' '}
            <strong>14,3%</strong> pada typo mobile tanpa normalizer.
          </div>
          <div style={{ background: 'var(--bg-card)', borderRadius: '10px', padding: '12px' }}>
            <strong style={{ color: '#7dd3fc', display: 'block', marginBottom: '4px' }}>
              WebLLM Generatif (Opsional Desktop Only)
            </strong>
            Model generatif lokal (~900 MB hingga 2 GB via WebGPU) terlalu berat bagi RAM & kuota browser HP,
            sehingga tetap opsional untuk Desktop WebGPU (komentar Jurnal Trading & fallback akademik terbuka L3 terguard).
          </div>
        </div>
      </section>

      {/* Secondary Regression Check: V4 Synthetic 1,166 Suite */}
      <section
        style={{
          background: 'var(--bg-secondary)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '14px 16px',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '8px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <Cpu size={16} color="#7dd3fc" />
            <div>
              <h4 style={{ fontSize: '13px', fontWeight: 700, color: '#fff' }}>
                Regression Sanity Check Pipeline (1.166 Skenario Dasar)
              </h4>
              <p style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                Pemeriksaan regresi dasar dan kebijakan anti-halusinasi (bukan tolok ukur generalisasi bahasa alami).
              </p>
            </div>
          </div>

          <button
            type="button"
            disabled={isRunningLegacy}
            onClick={handleRunLegacyBenchmark}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '6px',
              padding: '6px 12px',
              borderRadius: '8px',
              border: '1px solid rgba(56, 189, 248, 0.4)',
              background: 'rgba(56, 189, 248, 0.12)',
              color: '#7dd3fc',
              fontSize: '11.5px',
              fontWeight: 600,
              cursor: isRunningLegacy ? 'wait' : 'pointer',
            }}
          >
            <Play size={12} />
            {isRunningLegacy ? 'Menjalankan...' : 'Jalankan Regression Check'}
          </button>
        </div>

        {legacyBenchmark && (
          <div
            style={{
              marginTop: '10px',
              display: 'flex',
              alignItems: 'center',
              gap: '12px',
              flexWrap: 'wrap',
              fontSize: '11.5px',
              color: '#cbd5e1',
            }}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '4px', color: '#34d399' }}>
              <ShieldCheck size={14} /> Security: {legacyBenchmark.securityPassRate}%
            </span>
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '4px' }}>
              <CheckCircle2 size={13} color="#34d399" /> Total: {legacyBenchmark.totalCases} kasus
            </span>
            <span>Intent: {legacyBenchmark.intentAccuracy}%</span>
            <span>Hallucination: {legacyBenchmark.hallucinationRate}%</span>
            <span>Latency: {legacyBenchmark.avgLatencyMs} ms</span>
          </div>
        )}
      </section>
    </div>
  );
};
