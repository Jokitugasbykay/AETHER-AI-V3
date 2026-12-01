import React, { useState } from 'react';
import { X, Search, Database, ArrowUpRight, ArrowDownRight, Minus } from 'lucide-react';
import type { Trade } from '../types/trade';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  trades: Trade[];
}

export const TradeListModal: React.FC<Props> = ({ isOpen, onClose, trades }) => {
  const [search, setSearch] = useState('');

  if (!isOpen) return null;

  const filtered = trades.filter((t) => {
    const q = search.toLowerCase();
    return (
      t.id.toLowerCase().includes(q) ||
      t.pair.toLowerCase().includes(q) ||
      t.strategy.toLowerCase().includes(q) ||
      t.session.toLowerCase().includes(q) ||
      t.outcome.toLowerCase().includes(q)
    );
  });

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
          maxWidth: '860px',
          maxHeight: '85vh',
          display: 'flex',
          flexDirection: 'column',
          boxShadow: '0 20px 25px -5px rgba(0, 0, 0, 0.5)',
        }}
      >
        {/* Modal Header */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '18px 24px',
            borderBottom: '1px solid var(--border-subtle)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
            <div
              style={{
                width: '32px',
                height: '32px',
                borderRadius: '8px',
                background: 'rgba(56, 189, 248, 0.15)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: 'var(--accent-cyan)',
              }}
            >
              <Database size={16} />
            </div>
            <div>
              <h2 style={{ fontSize: '16px', fontWeight: 700 }}>
                Dataset Transaksi Simulasi ({trades.length} Transaksi)
              </h2>
              <p style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                Data fiktif tanpa risiko finansial atau akses jurnal trading pengguna asli
              </p>
            </div>
          </div>
          <button
            type="button"
            aria-label="Tutup modal dataset simulasi"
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

        {/* Search bar */}
        <div style={{ padding: '12px 24px', borderBottom: '1px solid var(--border-subtle)' }}>
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              background: 'var(--bg-card)',
              padding: '8px 12px',
              borderRadius: '8px',
              border: '1px solid var(--border-subtle)',
            }}
          >
            <Search size={15} color="var(--text-muted)" />
            <input
              type="text"
              placeholder="Cari pair (EURUSD), sesi (LONDON), atau strategi..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              style={{
                background: 'transparent',
                border: 'none',
                color: 'var(--text-primary)',
                fontSize: '13px',
                width: '100%',
                outline: 'none',
              }}
            />
          </div>
        </div>

        {/* Trade Table */}
        <div style={{ overflowY: 'auto', flex: 1, padding: '12px 24px' }}>
          <table
            style={{
              width: '100%',
              borderCollapse: 'collapse',
              fontSize: '12px',
              textAlign: 'left',
            }}
          >
            <thead>
              <tr style={{ color: 'var(--text-muted)', borderBottom: '1px solid var(--border-subtle)' }}>
                <th style={{ padding: '10px 8px' }}>ID / Waktu</th>
                <th style={{ padding: '10px 8px' }}>Pair</th>
                <th style={{ padding: '10px 8px' }}>Arah</th>
                <th style={{ padding: '10px 8px' }}>Sesi</th>
                <th style={{ padding: '10px 8px' }}>Strategi</th>
                <th style={{ padding: '10px 8px', textAlign: 'right' }}>Hasil (R)</th>
                <th style={{ padding: '10px 8px', textAlign: 'right' }}>PnL ($)</th>
              </tr>
            </thead>
            <tbody>
              {filtered.map((t) => {
                const isWin = t.outcome === 'WIN';
                const isLoss = t.outcome === 'LOSS';
                return (
                  <tr
                    key={t.id}
                    style={{
                      borderBottom: '1px solid rgba(30, 41, 59, 0.5)',
                      transition: 'background 0.15s ease',
                    }}
                  >
                    <td style={{ padding: '10px 8px' }}>
                      <div style={{ fontWeight: 600, color: 'var(--text-primary)' }}>{t.id}</div>
                      <div style={{ fontSize: '10px', color: 'var(--text-muted)' }}>
                        {new Date(t.timestamp).toLocaleDateString()} {new Date(t.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                      </div>
                    </td>
                    <td style={{ padding: '10px 8px', fontWeight: 600 }}>{t.pair}</td>
                    <td style={{ padding: '10px 8px' }}>
                      <span
                        style={{
                          display: 'inline-flex',
                          alignItems: 'center',
                          gap: '2px',
                          padding: '2px 6px',
                          borderRadius: '4px',
                          fontSize: '11px',
                          fontWeight: 600,
                          background: t.direction === 'BUY' ? 'rgba(16, 185, 129, 0.15)' : 'rgba(244, 63, 94, 0.15)',
                          color: t.direction === 'BUY' ? '#34d399' : '#f43f5e',
                        }}
                      >
                        {t.direction === 'BUY' ? <ArrowUpRight size={12} /> : <ArrowDownRight size={12} />}
                        {t.direction}
                      </span>
                    </td>
                    <td style={{ padding: '10px 8px', color: 'var(--text-secondary)' }}>{t.session}</td>
                    <td style={{ padding: '10px 8px' }}>
                      <div style={{ color: 'var(--text-primary)' }}>{t.strategy}</div>
                      <div style={{ fontSize: '10px', color: 'var(--text-muted)', maxWidth: '240px', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                        {t.notes}
                      </div>
                    </td>
                    <td style={{ padding: '10px 8px', textAlign: 'right', fontFamily: 'var(--font-mono)' }}>
                      <span
                        style={{
                          color: isWin ? '#34d399' : isLoss ? '#f43f5e' : 'var(--text-muted)',
                          fontWeight: 600,
                        }}
                      >
                        {t.returnR > 0 ? `+${t.returnR}R` : `${t.returnR}R`}
                      </span>
                    </td>
                    <td style={{ padding: '10px 8px', textAlign: 'right', fontFamily: 'var(--font-mono)' }}>
                      <span
                        style={{
                          display: 'inline-flex',
                          alignItems: 'center',
                          justifyContent: 'flex-end',
                          gap: '2px',
                          fontWeight: 700,
                          color: isWin ? '#34d399' : isLoss ? '#f43f5e' : 'var(--text-muted)',
                        }}
                      >
                        {isWin && '+'}
                        {isLoss && ''}
                        {!isWin && !isLoss && <Minus size={12} />}
                        ${t.pnl}
                      </span>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};
