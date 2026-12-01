import React, { useState } from 'react';
import {
  TrendingUp,
  TrendingDown,
  Target,
  BarChart3,
  Scale,
  Calendar,
  Layers,
  Info,
  MessageSquare,
  RotateCcw,
} from 'lucide-react';
import type { TradeMetrics, TradingSession } from '../types/trade';

interface Props {
  metrics: TradeMetrics;
  availablePairs: string[];
  selectedSession: 'ALL' | TradingSession;
  selectedPair: 'ALL' | string;
  onSelectSession: (session: 'ALL' | TradingSession) => void;
  onSelectPair: (pair: 'ALL' | string) => void;
  onAskAboutFilter: () => void;
}

const SESSION_OPTIONS: Array<{ value: 'ALL' | TradingSession; label: string }> = [
  { value: 'ALL', label: 'Semua Sesi' },
  { value: 'LONDON', label: 'London' },
  { value: 'NEW_YORK', label: 'New York' },
  { value: 'ASIA', label: 'Asia' },
];

export const AnalyticsOverview: React.FC<Props> = ({
  metrics,
  availablePairs,
  selectedSession,
  selectedPair,
  onSelectSession,
  onSelectPair,
  onAskAboutFilter,
}) => {
  const [hoveredIdx, setHoveredIdx] = useState<number | null>(null);
  const hasFilter = selectedSession !== 'ALL' || selectedPair !== 'ALL';

  const renderEquityChart = () => {
    const points = metrics.equityCurve;
    if (points.length < 2) {
      return (
        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '12px',
            padding: '24px',
            textAlign: 'center',
            color: 'var(--text-muted)',
            fontSize: '13px',
          }}
        >
          Belum ada transaksi yang cocok dengan kombinasi filter saat ini. Klik Reset Filter untuk
          melihat seluruh 20 transaksi simulasi.
        </div>
      );
    }

    const width = 640;
    const height = 180;
    const padding = 20;

    const equities = points.map((p) => p.equity);
    const rawMin = Math.min(...equities);
    const rawMax = Math.max(...equities);
    const span = rawMax - rawMin || 100;
    const minEquity = rawMin - span * 0.1;
    const maxEquity = rawMax + span * 0.1;

    const scaleX = (index: number) =>
      padding + (index / (points.length - 1)) * (width - padding * 2);
    const scaleY = (val: number) =>
      height - padding - ((val - minEquity) / (maxEquity - minEquity)) * (height - padding * 2);

    const pathD = points
      .map(
        (p, idx) =>
          `${idx === 0 ? 'M' : 'L'} ${scaleX(idx).toFixed(1)} ${scaleY(p.equity).toFixed(1)}`
      )
      .join(' ');

    const areaD = `${pathD} L ${scaleX(points.length - 1)} ${height - padding} L ${scaleX(0)} ${height - padding} Z`;
    const activePoint =
      hoveredIdx !== null && points[hoveredIdx] ? points[hoveredIdx] : points[points.length - 1];
    const roiPct =
      metrics.initialCapital > 0
        ? ((metrics.finalEquity - metrics.initialCapital) / metrics.initialCapital) * 100
        : 0;

    return (
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '18px',
        }}
      >
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'flex-start',
            gap: '12px',
            flexWrap: 'wrap',
            marginBottom: '12px',
          }}
        >
          <div>
            <h3 style={{ fontSize: '14px', fontWeight: 600, color: 'var(--text-primary)' }}>
              Kurva Pertumbuhan Ekuitas Interaktif (Deterministik)
            </h3>
            <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
              Arahkan kursor atau klik titik transaksi pada grafik untuk melihat detail PnL dan drawdown
            </span>
          </div>
          <div style={{ textAlign: 'right' }}>
            <span
              style={{
                fontSize: '15px',
                fontWeight: 700,
                color: metrics.netProfit >= 0 ? 'var(--accent-emerald)' : 'var(--accent-rose)',
                fontFamily: 'var(--font-mono)',
              }}
            >
              ${metrics.finalEquity.toLocaleString()}
            </span>
            <div style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
              {roiPct >= 0 ? '+' : ''}
              {roiPct.toFixed(1)}% ROI
            </div>
          </div>
        </div>

        {/* Interactive Point Readout Bar */}
        <div
          style={{
            display: 'flex',
            flexWrap: 'wrap',
            gap: '14px',
            padding: '8px 12px',
            marginBottom: '10px',
            borderRadius: '8px',
            background: 'var(--bg-primary)',
            border: '1px solid var(--border-subtle)',
            fontSize: '12px',
            fontFamily: 'var(--font-mono)',
          }}
        >
          <span style={{ color: '#7dd3fc' }}>
            {activePoint.tradeIndex === 0 ? 'Modal Awal' : `Trade #${activePoint.tradeIndex}`}
          </span>
          <span style={{ color: 'var(--text-secondary)' }}>
            Ekuitas: <strong style={{ color: '#fff' }}>${activePoint.equity.toLocaleString()}</strong>
          </span>
          <span style={{ color: activePoint.pnl >= 0 ? '#34d399' : '#f43f5e' }}>
            PnL: {activePoint.pnl >= 0 ? '+' : ''}${activePoint.pnl}
          </span>
          <span style={{ color: 'var(--text-muted)' }}>
            DD: ${activePoint.drawdown} ({activePoint.drawdownPercent}%)
          </span>
        </div>

        <svg
          viewBox={`0 0 ${width} ${height}`}
          style={{ width: '100%', height: 'auto', display: 'block', overflow: 'visible' }}
          onMouseLeave={() => setHoveredIdx(null)}
        >
          <defs>
            <linearGradient id="equityGrad" x1="0" y1="0" x2="0" y2="1">
              <stop
                offset="0%"
                stopColor={metrics.netProfit >= 0 ? '#10b981' : '#f43f5e'}
                stopOpacity="0.25"
              />
              <stop
                offset="100%"
                stopColor={metrics.netProfit >= 0 ? '#10b981' : '#f43f5e'}
                stopOpacity="0.0"
              />
            </linearGradient>
          </defs>

          <line
            x1={padding}
            y1={scaleY(metrics.initialCapital)}
            x2={width - padding}
            y2={scaleY(metrics.initialCapital)}
            stroke="#334155"
            strokeDasharray="4 4"
            strokeWidth="1"
          />

          <path d={areaD} fill="url(#equityGrad)" />

          <path
            d={pathD}
            fill="none"
            stroke={metrics.netProfit >= 0 ? '#10b981' : '#f43f5e'}
            strokeWidth="2.5"
            strokeLinecap="round"
          />

          {points.map((p, idx) => {
            const isSelected = hoveredIdx === idx;
            return (
              <g
                key={p.tradeIndex}
                style={{ cursor: 'pointer' }}
                onMouseEnter={() => setHoveredIdx(idx)}
                onClick={() => setHoveredIdx(idx)}
              >
                <circle cx={scaleX(idx)} cy={scaleY(p.equity)} r="10" fill="transparent" />
                <circle
                  cx={scaleX(idx)}
                  cy={scaleY(p.equity)}
                  r={isSelected ? '5.5' : '3.5'}
                  fill={p.pnl >= 0 ? '#10b981' : '#f43f5e'}
                  stroke={isSelected ? '#ffffff' : 'none'}
                  strokeWidth={isSelected ? '2' : '0'}
                />
              </g>
            );
          })}
        </svg>
      </div>
    );
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '14px', paddingBottom: '20px' }}>
      {/* Interactive Filter Toolbar */}
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '14px 16px',
          display: 'flex',
          flexDirection: 'column',
          gap: '10px',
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
          <span style={{ fontSize: '12px', fontWeight: 600, color: '#fff' }}>
            Filter Interaktif Live ({metrics.totalTrades} transaksi aktif)
          </span>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
            {hasFilter && (
              <button
                type="button"
                onClick={() => {
                  onSelectSession('ALL');
                  onSelectPair('ALL');
                }}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: '5px',
                  padding: '5px 10px',
                  borderRadius: '6px',
                  background: 'transparent',
                  border: '1px solid var(--border-subtle)',
                  color: 'var(--text-secondary)',
                  fontSize: '12px',
                }}
              >
                <RotateCcw size={12} />
                Reset Filter
              </button>
            )}
            <button
              type="button"
              onClick={onAskAboutFilter}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '5px 12px',
                borderRadius: '6px',
                background: '#0284c7',
                border: 'none',
                color: '#fff',
                fontSize: '12px',
                fontWeight: 600,
              }}
            >
              <MessageSquare size={13} />
              Analisis Data Ini di Chat
            </button>
          </div>
        </div>

        <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px', alignItems: 'center' }}>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)', marginRight: '4px' }}>
            Sesi:
          </span>
          {SESSION_OPTIONS.map((opt) => {
            const active = selectedSession === opt.value;
            return (
              <button
                key={opt.value}
                type="button"
                onClick={() => onSelectSession(opt.value)}
                style={{
                  padding: '4px 10px',
                  borderRadius: '9999px',
                  fontSize: '11px',
                  fontWeight: 600,
                  border: active ? '1px solid #38bdf8' : '1px solid var(--border-subtle)',
                  background: active ? 'rgba(56, 189, 248, 0.2)' : 'var(--bg-primary)',
                  color: active ? '#7dd3fc' : 'var(--text-secondary)',
                }}
              >
                {opt.label}
              </button>
            );
          })}

          <span style={{ fontSize: '11px', color: 'var(--text-muted)', margin: '0 4px 0 10px' }}>
            Pair:
          </span>
          {['ALL', ...availablePairs].map((pair) => {
            const active = selectedPair === pair;
            return (
              <button
                key={pair}
                type="button"
                onClick={() => onSelectPair(pair)}
                style={{
                  padding: '4px 10px',
                  borderRadius: '9999px',
                  fontSize: '11px',
                  fontWeight: 600,
                  border: active ? '1px solid #10b981' : '1px solid var(--border-subtle)',
                  background: active ? 'rgba(16, 185, 129, 0.2)' : 'var(--bg-primary)',
                  color: active ? '#34d399' : 'var(--text-secondary)',
                }}
              >
                {pair === 'ALL' ? 'Semua Pair' : pair}
              </button>
            );
          })}
        </div>
      </div>

      {/* Simulation Banner Notice */}
      <div
        style={{
          background: 'rgba(56, 189, 248, 0.06)',
          border: '1px solid rgba(56, 189, 248, 0.2)',
          borderRadius: '10px',
          padding: '10px 14px',
          display: 'flex',
          alignItems: 'center',
          gap: '10px',
          fontSize: '12px',
          color: 'var(--text-secondary)',
        }}
      >
        <Info size={15} color="var(--accent-cyan)" style={{ flexShrink: 0 }} />
        <span>
          <strong>Data Simulasi Fiktif:</strong> Semua metrik dihitung deterministik secara real-time
          saat filter diubah. Tidak ada data jurnal nyata atau koneksi broker live.
        </span>
      </div>

      {/* KPI Grid */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))',
          gap: '12px',
        }}
      >
        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '10px',
            padding: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
            <span style={{ fontSize: '11px', fontWeight: 600, textTransform: 'uppercase' }}>Win Rate</span>
            <Target size={15} color="var(--accent-cyan)" />
          </div>
          <div style={{ fontSize: '22px', fontWeight: 700, marginTop: '6px', fontFamily: 'var(--font-mono)' }}>
            {metrics.winRate}%
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            {metrics.winningTrades} Menang / {metrics.losingTrades} Kalah / {metrics.breakevenTrades} BE
          </div>
        </div>

        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '10px',
            padding: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
            <span style={{ fontSize: '11px', fontWeight: 600, textTransform: 'uppercase' }}>Net Profit</span>
            <TrendingUp size={15} color={metrics.netProfit >= 0 ? 'var(--accent-emerald)' : 'var(--accent-rose)'} />
          </div>
          <div
            style={{
              fontSize: '22px',
              fontWeight: 700,
              marginTop: '6px',
              fontFamily: 'var(--font-mono)',
              color: metrics.netProfit >= 0 ? 'var(--accent-emerald)' : 'var(--accent-rose)',
            }}
          >
            {metrics.netProfit >= 0 ? '+' : ''}${metrics.netProfit.toLocaleString()}
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            Gross: +${metrics.grossProfit} | Loss: -${metrics.grossLoss}
          </div>
        </div>

        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '10px',
            padding: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
            <span style={{ fontSize: '11px', fontWeight: 600, textTransform: 'uppercase' }}>Profit Factor</span>
            <Scale size={15} color="#a855f7" />
          </div>
          <div style={{ fontSize: '22px', fontWeight: 700, marginTop: '6px', fontFamily: 'var(--font-mono)' }}>
            {metrics.profitFactor === Infinity ? 'Infinity' : metrics.profitFactor.toFixed(2)}
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            Payoff Ratio: {metrics.winLossRatio === Infinity ? 'Infinity' : metrics.winLossRatio.toFixed(2)}x
          </div>
        </div>

        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '10px',
            padding: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
            <span style={{ fontSize: '11px', fontWeight: 600, textTransform: 'uppercase' }}>Expectancy</span>
            <BarChart3 size={15} color="var(--accent-cyan)" />
          </div>
          <div style={{ fontSize: '22px', fontWeight: 700, marginTop: '6px', fontFamily: 'var(--font-mono)' }}>
            {metrics.expectancy >= 0 ? '+' : ''}${metrics.expectancy}
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            {metrics.expectancyR >= 0 ? '+' : ''}{metrics.expectancyR.toFixed(2)}R per transaksi
          </div>
        </div>

        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '10px',
            padding: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
            <span style={{ fontSize: '11px', fontWeight: 600, textTransform: 'uppercase' }}>Max Drawdown</span>
            <TrendingDown size={15} color="var(--accent-rose)" />
          </div>
          <div
            style={{
              fontSize: '22px',
              fontWeight: 700,
              marginTop: '6px',
              fontFamily: 'var(--font-mono)',
              color: 'var(--accent-rose)',
            }}
          >
            ${metrics.maxDrawdown}
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            -{metrics.maxDrawdownPercent}% dari puncak saldo
          </div>
        </div>

        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '10px',
            padding: '14px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
            <span style={{ fontSize: '11px', fontWeight: 600, textTransform: 'uppercase' }}>Max Streaks</span>
            <Layers size={15} color="var(--accent-amber)" />
          </div>
          <div style={{ fontSize: '22px', fontWeight: 700, marginTop: '6px', fontFamily: 'var(--font-mono)' }}>
            {metrics.maxConsecutiveWins}W / {metrics.maxConsecutiveLosses}L
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            Rekor Menang vs Kalah Beruntun
          </div>
        </div>
      </div>

      {/* Equity Chart */}
      {renderEquityChart()}

      {/* Detailed Breakdown: Session & Pair Stats (clickable to filter!) */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fit, minmax(280px, 1fr))',
          gap: '14px',
        }}
      >
        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '12px',
            padding: '16px',
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              marginBottom: '12px',
              fontSize: '13px',
              fontWeight: 600,
            }}
          >
            <Calendar size={16} color="var(--accent-cyan)" />
            <span>Performa Berdasarkan Sesi (Klik untuk Filter)</span>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            {metrics.sessionStats.map((s) => {
              const isActive = selectedSession === s.session;
              return (
                <button
                  key={s.session}
                  type="button"
                  onClick={() => onSelectSession(isActive ? 'ALL' : s.session)}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    padding: '10px 12px',
                    background: isActive ? 'rgba(56, 189, 248, 0.14)' : 'var(--bg-primary)',
                    border: isActive ? '1px solid #38bdf8' : '1px solid transparent',
                    borderRadius: '8px',
                    fontSize: '12px',
                    width: '100%',
                    textAlign: 'left',
                  }}
                >
                  <div>
                    <div style={{ fontWeight: 600, color: '#fff' }}>Sesi {s.session}</div>
                    <div style={{ color: 'var(--text-muted)', fontSize: '11px' }}>
                      {s.tradeCount} trade ({s.winningTrades} Menang)
                    </div>
                  </div>
                  <div style={{ textAlign: 'right' }}>
                    <div style={{ fontWeight: 600, color: s.netProfit >= 0 ? '#34d399' : '#f43f5e' }}>
                      {s.netProfit >= 0 ? '+' : ''}${s.netProfit.toFixed(2)}
                    </div>
                    <div style={{ color: 'var(--text-muted)', fontSize: '11px' }}>
                      Win Rate: {s.winRate}%
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: '12px',
            padding: '16px',
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              marginBottom: '12px',
              fontSize: '13px',
              fontWeight: 600,
            }}
          >
            <Layers size={16} color="var(--accent-emerald)" />
            <span>Distribusi Aset / Pair (Klik untuk Filter)</span>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            {metrics.pairStats.slice(0, 5).map((p) => {
              const isActive = selectedPair === p.pair;
              return (
                <button
                  key={p.pair}
                  type="button"
                  onClick={() => onSelectPair(isActive ? 'ALL' : p.pair)}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    padding: '10px 12px',
                    background: isActive ? 'rgba(16, 185, 129, 0.14)' : 'var(--bg-primary)',
                    border: isActive ? '1px solid #10b981' : '1px solid transparent',
                    borderRadius: '8px',
                    fontSize: '12px',
                    width: '100%',
                    textAlign: 'left',
                  }}
                >
                  <div>
                    <div style={{ fontWeight: 600, color: '#fff' }}>{p.pair}</div>
                    <div style={{ color: 'var(--text-muted)', fontSize: '11px' }}>
                      {p.tradeCount} trade ({p.winningTrades} Menang)
                    </div>
                  </div>
                  <div style={{ textAlign: 'right' }}>
                    <div style={{ fontWeight: 600, color: p.netProfit >= 0 ? '#34d399' : '#f43f5e' }}>
                      {p.netProfit >= 0 ? '+' : ''}${p.netProfit.toFixed(2)}
                    </div>
                    <div style={{ color: 'var(--text-muted)', fontSize: '11px' }}>
                      Win Rate: {p.winRate}%
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        </div>
      </div>
    </div>
  );
};
