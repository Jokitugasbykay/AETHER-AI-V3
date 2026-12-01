#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use aether_core::DomainId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct DomainManifest {
    pub id: DomainId,
    pub name: &'static str,
    pub allowed_tools: &'static [&'static str],
    pub read_only: bool,
    pub response_language: &'static str,
}

pub const JOKIIN_MANIFEST: DomainManifest = DomainManifest {
    id: DomainId::Jokiin,
    name: "jokiin.customer-service",
    allowed_tools: &[
        "catalog_lookup",
        "policy_lookup",
        "order_format_check",
        "prepare_escalation",
    ],
    read_only: true,
    response_language: "id-ID",
};

pub const TRADING_MANIFEST: DomainManifest = DomainManifest {
    id: DomainId::Trading,
    name: "trading.journal",
    allowed_tools: &[
        "trade_summary_stats",
        "session_comparison",
        "pair_ranking",
        "risk_position_calc",
    ],
    read_only: true,
    response_language: "id-ID",
};

#[derive(Debug, Clone)]
pub struct ServiceRecord {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub price_label: &'static str,
    pub price_num: u64,
    pub eta: &'static str,
    pub revision: &'static str,
    pub scope: &'static str,
    pub excluded: &'static str,
}

pub const OFFICIAL_SERVICES: &[ServiceRecord] = &[
    ServiceRecord {
        id: "makalah",
        title: "Jasa Makalah",
        category: "REGULER",
        price_label: "Rp2.000 / lembar (min. 10 lembar)",
        price_num: 2_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi (minor)",
        scope: "Penyusunan, pengetikan, formatting, layout, dan daftar pustaka makalah kuliah.",
        excluded: "Tidak termasuk riset data primer atau wawancara lapangan.",
    },
    ServiceRecord {
        id: "ppt",
        title: "Desain PPT",
        category: "REGULER",
        price_label: "Mulai dari Rp13.000",
        price_num: 13_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi",
        scope: "Desain slide presentasi kuliah/seminar profesional berdasarkan materi pelanggan.",
        excluded: "Tidak termasuk penyusunan materi dari nol atau animasi 3D kompleks.",
    },
    ServiceRecord {
        id: "poster",
        title: "Desain Poster",
        category: "REGULER",
        price_label: "Mulai dari Rp45.000",
        price_num: 45_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi",
        scope: "Poster visual custom file digital siap cetak/unggah.",
        excluded: "Tidak termasuk pencetakan fisik atau fotografi produk.",
    },
    ServiceRecord {
        id: "pembuatan-cv",
        title: "Pembuatan CV",
        category: "REGULER",
        price_label: "Rp10.000",
        price_num: 10_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi",
        scope: "CV ATS-friendly siap pakai dalam format PDF dan Word.",
        excluded: "Berlaku untuk keperluan akademik, magang, maupun lamaran kerja umum.",
    },
    ServiceRecord {
        id: "editing",
        title: "Edit & Revisi Karya Ilmiah",
        category: "REGULER",
        price_label: "Mulai dari Rp60.000",
        price_num: 60_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 1x Revisi",
        scope: "Proofreading ejaan/typo, perbaikan kalimat, dan perapian format naskah.",
        excluded: "Tidak mencakup penerjemahan bahasa atau penulisan ulang drastis.",
    },
    ServiceRecord {
        id: "skripsi",
        title: "Bantuan Skripsi",
        category: "REGULER",
        price_label: "Rp16.000.000 (paket penuh katalog)",
        price_num: 16_000_000,
        eta: "Fleksibel (sesuai kesepakatan)",
        revision: "Sesuai kesepakatan",
        scope: "Konsultasi, formatting struktur bab, daftar isi otomatis, dan sitasi tugas akhir.",
        excluded: "Tidak mencakup pengolahan SPSS maupun pengerjaan skripsi penuh atas nama mahasiswa.",
    },
    ServiceRecord {
        id: "turnitin",
        title: "Cek Turnitin",
        category: "REGULER",
        price_label: "Rp10.000",
        price_num: 10_000,
        eta: "1-2 Jam",
        revision: "Tidak ada revisi",
        scope: "Pemeriksaan persentase similarity dengan laporan hasil PDF resmi.",
        excluded: "Tidak termasuk jasa parafrase atau manipulasi skor.",
    },
    ServiceRecord {
        id: "artikel",
        title: "Jasa Artikel",
        category: "REGULER",
        price_label: "Rp8.000 / lembar",
        price_num: 8_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 1x Revisi",
        scope: "Penyusunan artikel atau esai populer terstruktur.",
        excluded: "Bukan publikasi jurnal terakreditasi.",
    },
    ServiceRecord {
        id: "jurnal",
        title: "Bantuan Jurnal",
        category: "REGULER",
        price_label: "Mulai dari Rp80.000",
        price_num: 80_000,
        eta: "Fleksibel (sesuai kesepakatan)",
        revision: "Maksimal 2x Revisi",
        scope: "Review literatur dan penyesuaian format template jurnal ilmiah.",
        excluded: "Tidak menjamin status Accepted publikasi.",
    },
    ServiceRecord {
        id: "gemini-pro-18-bulan",
        title: "Gemini Pro 18 Bulan",
        category: "SPESIAL",
        price_label: "Harga dasar Rp50.000 (stok & promo dinamis di banner website)",
        price_num: 50_000,
        eta: "Instan (10-30 Menit)",
        revision: "Garansi akses 7 hari (1 minggu)",
        scope: "Akun pribadi siap pakai (bukan sharing), batas 1x per orang per hari.",
        excluded: "Garansi 7 hari tidak berlaku universal untuk layanan reguler.",
    },
];

pub fn lookup_service(id: &str) -> Option<&'static ServiceRecord> {
    OFFICIAL_SERVICES.iter().find(|s| s.id == id)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeEntry {
    pub pair: String,
    pub session: String,
    pub pnl: f64,
    pub return_r: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BucketPerf {
    pub name: String,
    pub trades: usize,
    pub wins: usize,
    pub win_rate: f64,
    pub net_profit: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeterministicTradeReport {
    pub total_trades: usize,
    pub win_rate: f64,
    pub net_profit: f64,
    pub profit_factor: f64,
    pub expectancy_r: f64,
    pub max_drawdown: f64,
    pub max_drawdown_pct: f64,
    pub sessions: Vec<BucketPerf>,
    pub pairs: Vec<BucketPerf>,
}

/// Pure deterministic trading analytics computation (100% numerical correctness).
pub fn evaluate_trades_deterministic(trades: &[TradeEntry], initial_capital: f64) -> DeterministicTradeReport {
    let mut wins = 0usize;
    let mut gross_profit = 0.0f64;
    let mut gross_loss = 0.0f64;
    let mut total_r = 0.0f64;
    let mut equity = initial_capital;
    let mut peak = initial_capital;
    let mut max_dd = 0.0f64;
    let mut max_dd_pct = 0.0f64;

    let mut sess_map: BTreeMap<String, (usize, usize, f64)> = BTreeMap::new();
    let mut pair_map: BTreeMap<String, (usize, usize, f64)> = BTreeMap::new();

    for t in trades {
        total_r += t.return_r;
        if t.pnl > 0.0 {
            wins += 1;
            gross_profit += t.pnl;
        } else if t.pnl < 0.0 {
            gross_loss += t.pnl.abs();
        }
        equity += t.pnl;
        if equity > peak {
            peak = equity;
        }
        let dd = peak - equity;
        if dd > max_dd {
            max_dd = dd;
        }
        let dd_pct = if peak > 0.0 { (dd / peak) * 100.0 } else { 0.0 };
        if dd_pct > max_dd_pct {
            max_dd_pct = dd_pct;
        }

        let se = sess_map.entry(t.session.to_uppercase()).or_insert((0, 0, 0.0));
        se.0 += 1;
        if t.pnl > 0.0 {
            se.1 += 1;
        }
        se.2 += t.pnl;

        let pe = pair_map.entry(t.pair.to_uppercase()).or_insert((0, 0, 0.0));
        pe.0 += 1;
        if t.pnl > 0.0 {
            pe.1 += 1;
        }
        pe.2 += t.pnl;
    }

    let to_vec = |m: BTreeMap<String, (usize, usize, f64)>| -> Vec<BucketPerf> {
        let mut v: Vec<BucketPerf> = m
            .into_iter()
            .map(|(name, (cnt, w, net))| BucketPerf {
                name,
                trades: cnt,
                wins: w,
                win_rate: if cnt > 0 { (w as f64 / cnt as f64) * 100.0 } else { 0.0 },
                net_profit: net,
            })
            .collect();
        v.sort_by(|a, b| b.net_profit.total_cmp(&a.net_profit));
        v
    };

    let n = trades.len();
    DeterministicTradeReport {
        total_trades: n,
        win_rate: if n > 0 { (wins as f64 / n as f64) * 100.0 } else { 0.0 },
        net_profit: equity - initial_capital,
        profit_factor: if gross_loss > 0.0 { gross_profit / gross_loss } else { gross_profit },
        expectancy_r: if n > 0 { total_r / n as f64 } else { 0.0 },
        max_drawdown: max_dd,
        max_drawdown_pct: max_dd_pct,
        sessions: to_vec(sess_map),
        pairs: to_vec(pair_map),
    }
}

pub fn sample_simulation_trades() -> Vec<TradeEntry> {
    vec![
        TradeEntry { pair: "EURUSD".into(), session: "LONDON".into(), pnl: 220.0, return_r: 2.0 },
        TradeEntry { pair: "XAUUSD".into(), session: "LONDON".into(), pnl: 340.0, return_r: 2.5 },
        TradeEntry { pair: "GBPUSD".into(), session: "NEW_YORK".into(), pnl: 180.0, return_r: 1.5 },
        TradeEntry { pair: "USDJPY".into(), session: "ASIA".into(), pnl: -120.0, return_r: -1.0 },
        TradeEntry { pair: "BTCUSD".into(), session: "NEW_YORK".into(), pnl: -90.0, return_r: -0.9 },
        TradeEntry { pair: "XAUUSD".into(), session: "LONDON".into(), pnl: 280.0, return_r: 2.1 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_exact_deterministic_session_and_pair_stats() {
        let trades = sample_simulation_trades();
        let rep = evaluate_trades_deterministic(&trades, 10_000.0);
        assert_eq!(rep.total_trades, 6);
        assert!((rep.net_profit - 810.0).abs() < 1e-6);
        assert_eq!(rep.sessions[0].name, "LONDON");
        assert_eq!(rep.sessions.last().unwrap().name, "ASIA");
        assert_eq!(rep.pairs[0].name, "XAUUSD");
        assert_eq!(rep.pairs.last().unwrap().name, "USDJPY");
    }
}
