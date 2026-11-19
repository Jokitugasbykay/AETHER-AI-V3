import React from 'react';
import {
  TrendingUp,
  TrendingDown,
  Target,
  BarChart3,
  Scale,
  Calendar,
  Layers,
  Info,
} from 'lucide-react';
import type { TradeMetrics } from '../types/trade';

interface Props {
  metrics: TradeMetrics;
}

export const AnalyticsOverview: React.FC<Props> = ({ metrics }) => {
  // SVG Equity curve rendering
  const renderEquityChart = () => {
    const points = metrics.equityCurve;
    if (points.length < 2) return null;

    const width = 640;
    const height = 180;
    const padding = 20;

    const equities = points.map((p) => p.equity);
    const minEquity = Math.min(...equities) * 0.99;
    const maxEquity = Math.max(...equities) * 1.01;

    const scaleX = (index: number) =>
      padding + (index / (points.length - 1)) * (width - padding * 2);
    const scaleY = (val: number) =>
      height - padding - ((val - minEquity) / (maxEquity - minEquity)) * (height - padding * 2);

    const pathD = points
      .map((p, idx) => `${idx === 0 ? 'M' : 'L'} ${scaleX(idx).toFixed(1)} ${scaleY(p.equity).toFixed(1)}`)
      .join(' ');

    const areaD = `${pathD} L ${scaleX(points.length - 1)} ${height - padding} L ${scaleX(0)} ${height - padding} Z`;

    return (
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: '12px',
          padding: '18px',
          marginTop: '16px',
        }}
      >
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginBottom: '12px',
          }}
        >
          <div>
            <h3 style={{ fontSize: '14px', fontWeight: 600, color: 'var(--text-primary)' }}>
              Kurva Pertumbuhan Ekuitas (Deterministik)
            </h3>
            <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
              Perkembangan saldo modal $10,000 sepanjang 20 trade simulasi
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
              +{(((metrics.finalEquity - metrics.initialCapital) / metrics.initialCapital) * 100).toFixed(1)}% ROI
            </div>
          </div>
        </div>

        <svg
          viewBox={`0 0 ${width} ${height}`}
          style={{ width: '100%', height: 'auto', display: 'block', overflow: 'visible' }}
        >
          <defs>
            <linearGradient id="equityGrad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#10b981" stopOpacity="0.25" />
              <stop offset="100%" stopColor="#10b981" stopOpacity="0.0" />
            </linearGradient>
          </defs>

          {/* Grid lines */}
          <line
            x1={padding}
            y1={scaleY(metrics.initialCapital)}
            x2={width - padding}
            y2={scaleY(metrics.initialCapital)}
            stroke="#334155"
            strokeDasharray="4 4"
            strokeWidth="1"
          />

          {/* Filled Area */}
          <path d={areaD} fill="url(#equityGrad)" />

          {/* Main Equity Line */}
          <path d={pathD} fill="none" stroke="#10b981" strokeWidth="2.5" strokeLinecap="round" />

          {/* Data Points */}
          {points.map((p, idx) => (
            <circle
              key={p.tradeIndex}
              cx={scaleX(idx)}
              cy={scaleY(p.equity)}
              r="3"
              fill={p.pnl >= 0 ? '#10b981' : '#f43f5e'}
            />
          ))}
        </svg>
      </div>
    );
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
      {/* Simulation Banner Notice */}
      <div
        style={{
          background: 'rgba(56, 189, 248, 0.06)',
          border: '1px solid rgba(56, 189, 248, 0.2)',
          borderRadius: '10px',
          padding: '12px 16px',
          display: 'flex',
          alignItems: 'center',
          gap: '10px',
          fontSize: '12px',
          color: 'var(--text-secondary)',
        }}
      >
        <Info size={16} color="var(--accent-cyan)" style={{ flexShrink: 0 }} />
        <span>
          <strong>Data Simulasi Fiktif:</strong> Statistik di bawah ini dihitung dari 20 transaksi uji coba
          standar untuk kalibrasi agent AETHER AI V3. Tidak ada data jurnal nyata atau eksekusi broker live.
        </span>
      </div>

      {/* KPI Grid */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))',
          gap: '12px',
        }}
      >
        {/* Win Rate */}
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

        {/* Net Profit */}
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
            <TrendingUp size={15} color="var(--accent-emerald)" />
          </div>
          <div
            style={{
              fontSize: '22px',
              fontWeight: 700,
              marginTop: '6px',
              fontFamily: 'var(--font-mono)',
              color: 'var(--accent-emerald)',
            }}
          >
            +${metrics.netProfit.toLocaleString()}
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            Gross: +${metrics.grossProfit} | Loss: -${metrics.grossLoss}
          </div>
        </div>

        {/* Profit Factor */}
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

        {/* Expectancy */}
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
            +${metrics.expectancy}
          </div>
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '4px' }}>
            +{metrics.expectancyR.toFixed(2)}R per transaksi
          </div>
        </div>

        {/* Max Drawdown */}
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

        {/* Consecutive Streaks */}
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

      {/* Detailed Breakdown: Session & Pair Stats */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fit, minmax(300px, 1fr))',
          gap: '14px',
          marginTop: '6px',
        }}
      >
        {/* Session Stats */}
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
            <span>Performa Berdasarkan Sesi Trading</span>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            {metrics.sessionStats.map((s) => (
              <div
                key={s.session}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '10px 12px',
                  background: 'var(--bg-primary)',
                  borderRadius: '8px',
                  fontSize: '12px',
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
              </div>
            ))}
          </div>
        </div>

        {/* Pair Stats */}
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
            <span>Distribusi Aset / Instrumen</span>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            {metrics.pairStats.slice(0, 5).map((p) => (
              <div
                key={p.pair}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '10px 12px',
                  background: 'var(--bg-primary)',
                  borderRadius: '8px',
                  fontSize: '12px',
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
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};
