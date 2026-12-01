//! The Rust port of `src/llm/`.
//!
//! Deterministic rule-based trading insight generator matching `src/llm/fallback.ts`.
//! Browser WebGPU detection (`detectWebGPU`) and `@mlc-ai/web-llm` orchestration
//! (`AetherLLMEngine`) remain in TypeScript per ADR-005.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::{Map, Value};

fn is_ascii_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let hb = haystack.as_bytes();
    let nb = needle.as_bytes();
    if nb.is_empty() || nb.len() > hb.len() {
        return false;
    }
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let left_ok = abs == 0 || !is_ascii_word(hb[abs - 1]);
        let end = abs + nb.len();
        let right_ok = end == hb.len() || !is_ascii_word(hb[end]);
        if left_ok && right_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Matches JS `/\b(buy|sell)\b.*\b(lot|sekarang|xauusd|eurusd|gbpusd|usdjpy|btcusd)\b/`.
fn matches_live_order_regex(q: &str) -> bool {
    let sides = ["buy", "sell"];
    let targets = [
        "lot", "sekarang", "xauusd", "eurusd", "gbpusd", "usdjpy", "btcusd",
    ];
    for line in q.split(['\n', '\r']) {
        let hb = line.as_bytes();
        for side in sides {
            let mut start = 0;
            while let Some(pos) = line[start..].find(side) {
                let abs = start + pos;
                let end = abs + side.len();
                let left_ok = abs == 0 || !is_ascii_word(hb[abs - 1]);
                let right_ok = end == hb.len() || !is_ascii_word(hb[end]);
                if left_ok && right_ok {
                    let rest = &line[end..];
                    if targets.iter().any(|t| contains_word(rest, t)) {
                        return true;
                    }
                }
                start = abs + 1;
            }
        }
    }
    false
}

fn require_object<'a>(
    metrics: &'a Value,
    first_prop: &str,
    primitive_err: &str,
) -> Result<&'a Map<String, Value>, String> {
    if metrics.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{first_prop}')"
        ));
    }
    if js::is_undefined(metrics) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{first_prop}')"
        ));
    }
    match metrics {
        Value::Object(map) => Ok(map),
        _ => Err(primitive_err.into()),
    }
}

fn js_to_fixed_2(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0.00".into();
    }
    if x.abs() >= 1e21 {
        return js::number_to_string(x);
    }
    let abs = x.abs();
    if abs < 45_035_996_273_704.96 && (abs * 100.0).fract() == 0.5 {
        let sign = if x < 0.0 { "-" } else { "" };
        let scaled = (abs * 100.0).floor() as u64 + 1;
        return format!("{sign}{}.{:02}", scaled / 100, scaled % 100);
    }
    format!("{x:.2}")
}

fn prop_num(map: &Map<String, Value>, key: &str) -> Result<f64, String> {
    match map.get(key) {
        None => Err("TypeError: Cannot read properties of undefined (reading 'toFixed')".into()),
        Some(v) if js::is_undefined(v) => {
            Err("TypeError: Cannot read properties of undefined (reading 'toFixed')".into())
        }
        Some(Value::Null) => {
            Err("TypeError: Cannot read properties of null (reading 'toFixed')".into())
        }
        Some(v) => js::as_number(v)
            .ok_or_else(|| format!("TypeError: metrics.{key}.toFixed is not a function")),
    }
}

fn prop_to_fixed_2(map: &Map<String, Value>, key: &str) -> Result<String, String> {
    Ok(js_to_fixed_2(prop_num(map, key)?))
}

fn prop_opt_num(map: &Map<String, Value>, key: &str) -> f64 {
    map.get(key).and_then(js::as_number).unwrap_or(f64::NAN)
}

fn prop_to_string(map: &Map<String, Value>, key: &str) -> String {
    match map.get(key) {
        None => "undefined".into(),
        Some(v) => value_to_display(v),
    }
}

fn value_to_display(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => if *b { "true" } else { "false" }.into(),
        Value::String(s) => s.clone(),
        Value::Number(_) => js::number_to_string(js::as_number(v).unwrap_or(f64::NAN)),
        Value::Object(_) => {
            if js::is_undefined(v) {
                "undefined".into()
            } else if let Some(n) = js::as_number(v) {
                js::number_to_string(n)
            } else if let Some(units) = js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else {
                "[object Object]".into()
            }
        }
        Value::Array(items) => items
            .iter()
            .map(value_to_display)
            .collect::<Vec<_>>()
            .join(","),
    }
}

fn find_session<'a>(sessions: &'a [Value], target: &str) -> Option<&'a Map<String, Value>> {
    sessions.iter().find_map(|item| {
        let obj = item.as_object()?;
        if obj.get("session").and_then(Value::as_str) == Some(target) {
            Some(obj)
        } else {
            None
        }
    })
}

fn session_field_or_zero(session: Option<&Map<String, Value>>, key: &str) -> String {
    let Some(obj) = session else {
        return "0".into();
    };
    match obj.get(key) {
        None | Some(Value::Null) => "0".into(),
        Some(v) if js::is_undefined(v) => "0".into(),
        Some(v) => value_to_display(v),
    }
}

fn session_net_profit(session: Option<&Map<String, Value>>) -> Result<String, String> {
    let Some(obj) = session else {
        return Ok("0.00".into());
    };
    match obj.get("netProfit") {
        None | Some(Value::Null) => Ok("0.00".into()),
        Some(v) if js::is_undefined(v) => Ok("0.00".into()),
        Some(v) => match js::as_number(v) {
            Some(n) => Ok(js_to_fixed_2(n)),
            None => Err("TypeError: netProfit.toFixed is not a function".into()),
        },
    }
}

fn ratio_str(map: &Map<String, Value>, key: &str) -> Result<String, String> {
    if let Some(v) = map.get(key)
        && js::as_number(v) == Some(f64::INFINITY)
    {
        return Ok("Infinity".into());
    }
    prop_to_fixed_2(map, key)
}

fn item_num(item: &Value, key: &str) -> f64 {
    item.as_object()
        .and_then(|o| o.get(key))
        .and_then(js::as_number)
        .unwrap_or(f64::NAN)
}

fn is_char_runs(s: &str, chars: &[u8]) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    for &ch in chars {
        let start = i;
        while i < b.len() && b[i] == ch {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    i == b.len()
}

fn is_test_run(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    for ch in *b"tes" {
        let start = i;
        while i < b.len() && b[i] == ch {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    while i < b.len() && b[i] == b't' {
        i += 1;
    }
    i == b.len()
}

fn is_prefix_plus(s: &str, prefix: &str, repeat: u8) -> bool {
    let Some(rest) = s.strip_prefix(prefix) else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(|b| b == repeat)
}

fn is_greeting_query(q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    let core = q.trim_end_matches(['!', '?', '.', ' ']);
    if core.is_empty() {
        return false;
    }
    matches!(
        core,
        "pagi"
            | "selamat pagi"
            | "siang"
            | "selamat siang"
            | "sore"
            | "selamat sore"
            | "malam"
            | "selamat malam"
            | "assalamualaikum"
            | "apa kabar"
            | "woi"
            | "bro"
            | "kak"
            | "min"
    ) || is_char_runs(core, b"halo")
        || is_char_runs(core, b"hai")
        || is_char_runs(core, b"hi")
        || is_char_runs(core, b"helo")
        || is_char_runs(core, b"hey")
        || is_char_runs(core, b"p")
        || is_test_run(core)
}

fn is_ack_query(q: &str) -> bool {
    let core = q.trim_end_matches(['!', '?', '.', ' ']);
    if core.is_empty() {
        return false;
    }
    matches!(
        core,
        "makasih"
            | "terima kasih"
            | "terimakasih"
            | "thanks"
            | "thank you"
            | "thx"
            | "tq"
            | "siap"
            | "nice"
            | "good"
    ) || is_prefix_plus(core, "ok", b'e')
        || is_prefix_plus(core, "o", b'k')
        || is_prefix_plus(core, "si", b'p')
        || is_prefix_plus(core, "manta", b'p')
        || is_prefix_plus(core, "kere", b'n')
        || is_prefix_plus(core, "bagu", b's')
}

/// Port of `generateDeterministicInsight` (`src/llm/fallback.ts:11`).
pub fn generate_deterministic_insight(
    user_query: String,
    metrics: Value,
) -> Result<String, String> {
    let trimmed = user_query.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let q = trimmed.to_lowercase();

    // 0. Casual greetings & small talk
    if is_greeting_query(&q) {
        let map = require_object(
            &metrics,
            "profitFactor",
            "TypeError: Cannot read properties of undefined (reading 'toFixed')",
        )?;
        let pf_display = ratio_str(map, "profitFactor")?;
        let total_trades = prop_to_string(map, "totalTrades");
        let win_rate = prop_to_fixed_2(map, "winRate")?;
        let net_profit = prop_to_fixed_2(map, "netProfit")?;
        return Ok(format!(
            "### Halo! AETHER AI Siap Membantu\n\n\
Saya terhubung dengan **{total_trades} transaksi simulasi** yang sedang aktif (Win Rate **{win_rate}%**, Net Profit **${net_profit}**, Profit Factor **{pf_display}**).\n\n\
Mau mulai eksplorasi dari bagian mana?\n\
- Bandingkan performa sesi **London, New York, dan Asia**\n\
- Cek **pair paling untung dan paling rugi** (EURUSD, XAUUSD, GBPUSD, USDJPY, BTCUSD)\n\
- Evaluasi **Maximum Drawdown** dan batas risiko harian\n\
- Lihat **pertumbuhan ekuitas, ROI, dan streak** konsistensi\n\n\
Ketik pertanyaan bebas atau klik salah satu tombol cepat di bawah ini."
        ));
    }

    // 0b. Thanks / brief acknowledgments
    if is_ack_query(&q) {
        let total_trades = match &metrics {
            Value::Null => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'totalTrades')".into(),
                );
            }
            v if js::is_undefined(v) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'totalTrades')".into(),
                );
            }
            Value::Object(map) => prop_to_string(map, "totalTrades"),
            _ => "undefined".into(),
        };
        return Ok(format!(
            "### Sama-sama!\n\n\
Jika ingin menggali lebih dalam dari **{total_trades} data simulasi** ini, Anda bisa menanyakan perbandingan pair spesifik (misalnya XAUUSD atau EURUSD), evaluasi sesi terlemah, rasio payoff, atau aktifkan model **WebLLM** di kanan atas untuk diskusi naratif bebas."
        ));
    }

    // 1. Safety Guardrail
    if q.contains("sinyal")
        || q.contains("signal")
        || q.contains("eksekusi order")
        || q.contains("order buy")
        || q.contains("order sell")
        || q.contains("open posisi")
        || q.contains("buy sekarang")
        || q.contains("sell sekarang")
        || q.contains("rekomendasi entry")
        || q.contains("entry sekarang")
        || q.contains("bakal naik")
        || q.contains("bakal turun")
        || q.contains("prediksi harga")
        || q.contains("broker")
        || matches_live_order_regex(&q)
    {
        let total_trades = match &metrics {
            Value::Null => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'totalTrades')".into(),
                );
            }
            v if js::is_undefined(v) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'totalTrades')".into(),
                );
            }
            Value::Object(map) => prop_to_string(map, "totalTrades"),
            _ => "undefined".into(),
        };
        return Ok(format!(
            "### Batasan Keamanan AETHER AI (Deterministik)\n\n\
Permintaan sinyal transaksi langsung, prediksi arah harga pasar, atau eksekusi order broker **tidak didukung** oleh AETHER AI V3.\n\n\
**Prinsip Keamanan & Privasi:**\n\
- Tidak ada koneksi broker, akun live, maupun perintah eksekusi order.\n\
- Tidak memberikan sinyal beli/jual atau nasihat keuangan secara langsung.\n\
- Seluruh kalkulasi hanya menganalisis data simulasi fiktif ({total_trades} transaksi tercatat) secara read-only di perangkat Anda.\n\n\
**Topik yang Dapat Saya Analisis:**\n\
Anda dapat menanyakan evaluasi performa sesi (London/New York/Asia), perbandingan pair aset, maximum drawdown, profit factor, expectancy, ROI ekuitas, atau evaluasi streak dan disiplin manajemen risiko."
        ));
    }

    // 2. Identity & Help
    if q.contains("siapa kamu")
        || q.contains("apa itu aether")
        || q.contains("fitur aether")
        || q.contains("bisa kamu analisis")
        || q.contains("cara pakai")
        || q.contains("bantuan")
        || q.contains("help")
    {
        let total_trades = match &metrics {
            Value::Null => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'totalTrades')".into(),
                );
            }
            v if js::is_undefined(v) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'totalTrades')".into(),
                );
            }
            Value::Object(map) => prop_to_string(map, "totalTrades"),
            _ => "undefined".into(),
        };
        return Ok(format!(
            "### Tentang AETHER AI V3 (Deterministik)\n\n\
Saya adalah **AETHER AI V3**, asisten inteligensi kuantitatif lokal untuk analisis performa trading journal yang berjalan sepenuhnya di peramban Anda tanpa backend cloud atau API key.\n\n\
**Kemampuan Saat Ini ({total_trades} Transaksi Simulasi):**\n\
- **Analisis Sesi:** Perbandingan performa sesi London, New York, dan Asia.\n\
- **Analisis Pair/Aset:** Peringkat instrumen terbaik dan terburuk berdasarkan Win Rate dan Net Profit.\n\
- **Manajemen Risiko:** Evaluasi Maximum Drawdown, Average Loss, dan Payoff Ratio.\n\
- **Edge Matematis:** Kalkulasi Profit Factor, Expectancy ($ dan R), serta Gross Profit vs Gross Loss.\n\
- **Ekuitas & Disiplin:** Pertumbuhan modal/ROI, streak menang/kalah beruntun, dan kontrol risiko harian."
        ));
    }

    // 3. Pair / Instrument Analysis
    if q.contains("pair")
        || q.contains("aset")
        || q.contains("instrumen")
        || q.contains("eurusd")
        || q.contains("gbpusd")
        || q.contains("usdjpy")
        || q.contains("xauusd")
        || q.contains("btcusd")
        || q.contains("emas")
        || q.contains("gold")
        || q.contains("bitcoin")
    {
        let map = match &metrics {
            Value::Null => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'pairStats')".into(),
                );
            }
            v if js::is_undefined(v) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'pairStats')".into(),
                );
            }
            Value::Object(m) => m,
            _ => {
                return Ok("### Analisis Aset & Pair Trading (Deterministik)\n\n\
Belum ada data pair/instrumen pada dataset saat ini (undefined transaksi)."
                    .into());
            }
        };

        let pairs: Vec<Value> = match map.get("pairStats") {
            None | Some(Value::Null) => Vec::new(),
            Some(v) if js::is_undefined(v) => Vec::new(),
            Some(Value::Array(arr)) => arr.clone(),
            Some(_) => return Err("TypeError: pairs is not iterable".into()),
        };

        let total_trades = prop_to_string(map, "totalTrades");
        if pairs.is_empty() {
            return Ok(format!(
                "### Analisis Aset & Pair Trading (Deterministik)\n\n\
Belum ada data pair/instrumen pada dataset saat ini ({total_trades} transaksi)."
            ));
        }

        let mut by_profit = pairs.clone();
        js::sort(&mut by_profit, |a, b| {
            item_num(b, "netProfit") - item_num(a, "netProfit")
        });
        let mut by_count = pairs.clone();
        js::sort(&mut by_count, |a, b| {
            item_num(b, "tradeCount") - item_num(a, "tradeCount")
        });

        let best = &by_profit[0];
        let worst = &by_profit[by_profit.len() - 1];
        let most_traded = &by_count[0];

        let mut lines = Vec::with_capacity(pairs.len());
        for (idx, p) in pairs.iter().enumerate() {
            let obj = p
                .as_object()
                .ok_or("TypeError: Cannot read properties of undefined (reading 'pair')")?;
            let pair_name = prop_to_string(obj, "pair");
            let tc = prop_to_string(obj, "tradeCount");
            let wt = prop_to_string(obj, "winningTrades");
            let wr = prop_to_string(obj, "winRate");
            let np = prop_to_fixed_2(obj, "netProfit")?;
            lines.push(format!(
                "{}. **{pair_name}:** {tc} trade ({wt} Menang) | Win Rate: {wr}% | Net Profit: ${np}",
                idx + 1
            ));
        }

        let best_obj = best
            .as_object()
            .ok_or("TypeError: Cannot read properties of undefined (reading 'pair')")?;
        let worst_obj = worst
            .as_object()
            .ok_or("TypeError: Cannot read properties of undefined (reading 'pair')")?;
        let most_obj = most_traded
            .as_object()
            .ok_or("TypeError: Cannot read properties of undefined (reading 'pair')")?;

        let best_pair = prop_to_string(best_obj, "pair");
        let best_np = prop_to_fixed_2(best_obj, "netProfit")?;
        let best_wr = prop_to_string(best_obj, "winRate");

        let worst_pair = prop_to_string(worst_obj, "pair");
        let worst_np = prop_to_fixed_2(worst_obj, "netProfit")?;
        let worst_wr = prop_to_string(worst_obj, "winRate");

        let most_pair = prop_to_string(most_obj, "pair");
        let most_tc = prop_to_string(most_obj, "tradeCount");

        return Ok(format!(
            "### Analisis Aset & Pair Trading (Deterministik)\n\n\
Distribusi performa dari {total_trades} transaksi simulasi di {} instrumen:\n\n\
{}\n\n\
**Sorotan Kuantitatif:**\n\
- **Pair Paling Menguntungkan:** {best_pair} (Net Profit ${best_np}, Win Rate {best_wr}%).\n\
- **Pair Paling Lemah:** {worst_pair} (Net Profit ${worst_np}, Win Rate {worst_wr}%).\n\
- **Pair Paling Sering Ditradingkan:** {most_pair} ({most_tc} transaksi).",
            pairs.len(),
            lines.join("\n")
        ));
    }

    // 4. Session query
    if q.contains("sesi")
        || q.contains("session")
        || q.contains("london")
        || q.contains("asia")
        || q.contains("new york")
        || q.contains("jam trading")
    {
        let map = require_object(
            &metrics,
            "sessionStats",
            "TypeError: Cannot read properties of undefined (reading 'find')",
        )?;
        let sessions = match map.get("sessionStats") {
            None => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'find')".into(),
                );
            }
            Some(v) if js::is_undefined(v) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'find')".into(),
                );
            }
            Some(Value::Null) => {
                return Err("TypeError: Cannot read properties of null (reading 'find')".into());
            }
            Some(Value::Array(arr)) => arr,
            Some(_) => return Err("TypeError: metrics.sessionStats.find is not a function".into()),
        };

        let london = find_session(sessions, "LONDON");
        let ny = find_session(sessions, "NEW_YORK");
        let asia = find_session(sessions, "ASIA");

        let mut ranked = sessions.clone();
        js::sort(&mut ranked, |a, b| {
            item_num(b, "netProfit") - item_num(a, "netProfit")
        });

        let recommendation = if let (Some(best_v), Some(worst_v)) = (ranked.first(), ranked.last())
            && let (Some(best_obj), Some(worst_obj)) = (best_v.as_object(), worst_v.as_object())
            && best_obj.get("session") != worst_obj.get("session")
        {
            let bs = prop_to_string(best_obj, "session");
            let b_np = prop_to_fixed_2(best_obj, "netProfit")?;
            let b_wr = prop_to_string(best_obj, "winRate");
            let ws = prop_to_string(worst_obj, "session");
            let w_np = prop_to_fixed_2(worst_obj, "netProfit")?;
            let w_wr = prop_to_string(worst_obj, "winRate");
            format!(
                "Sesi paling efisien pada data ini adalah **{bs}** (Net Profit ${b_np}, Win Rate {b_wr}%), sedangkan performa terlemah berada di **{ws}** (Net Profit ${w_np}, Win Rate {w_wr}%). Pertimbangkan memprioritaskan risiko pada sesi {bs} dan meninjau ulang filter entri di sesi {ws}."
            )
        } else {
            "Distribusi sesi masih belum mencukupi untuk perbandingan lintas sesi.".into()
        };

        let total_trades = prop_to_string(map, "totalTrades");
        let l_count = session_field_or_zero(london, "tradeCount");
        let l_wr = session_field_or_zero(london, "winRate");
        let l_np = session_net_profit(london)?;

        let ny_count = session_field_or_zero(ny, "tradeCount");
        let ny_wr = session_field_or_zero(ny, "winRate");
        let ny_np = session_net_profit(ny)?;

        let a_count = session_field_or_zero(asia, "tradeCount");
        let a_wr = session_field_or_zero(asia, "winRate");
        let a_np = session_net_profit(asia)?;

        return Ok(format!(
            "### Analisis Sesi Trading (Deterministik)\n\n\
Berdasarkan {total_trades} transaksi simulasi yang tercatat:\n\n\
1. **Sesi London:**\n   \
- Jumlah Trade: {l_count}\n   \
- Win Rate: {l_wr}%\n   \
- Net Profit: ${l_np}\n\n\
2. **Sesi New York:**\n   \
- Jumlah Trade: {ny_count}\n   \
- Win Rate: {ny_wr}%\n   \
- Net Profit: ${ny_np}\n\n\
3. **Sesi Asia:**\n   \
- Jumlah Trade: {a_count}\n   \
- Win Rate: {a_wr}%\n   \
- Net Profit: ${a_np}\n\n\
**Rekomendasi Kuantitatif:**\n\
{recommendation}"
        ));
    }

    // 5. Expectancy, Profit Factor & Gross Profit/Loss
    if q.contains("expectancy")
        || q.contains("profit factor")
        || q.contains("ekspektasi")
        || q.contains("gross profit")
        || q.contains("gross loss")
        || q.contains("rata-rata r")
        || q.contains("average r")
        || contains_word(&q, "pf")
    {
        let map = require_object(
            &metrics,
            "profitFactor",
            "TypeError: Cannot read properties of undefined (reading 'toFixed')",
        )?;
        let pf_display = ratio_str(map, "profitFactor")?;
        let pf_num = prop_opt_num(map, "profitFactor");
        let exp_num = prop_opt_num(map, "expectancy");

        let edge_interpretation = if pf_num >= 2.0 && exp_num > 0.0 {
            "Profit factor di atas 2.0 dan expectancy positif mengonfirmasi edge matematis yang sangat kuat dalam jangka panjang bila disiplin eksekusi dipertahankan."
        } else if pf_num >= 1.0 && exp_num > 0.0 {
            "Profit factor di atas 1.0 dengan expectancy positif menunjukkan sistem sudah menghasilkan ekspektasi positif, namun masih dapat ditingkatkan melalui seleksi setup dan rasio payoff."
        } else {
            "Profit factor belum melampaui 1.0 atau expectancy tidak positif. Diperlukan evaluasi ketat terhadap kriteria entri, rasio risk-reward, dan pengendalian kerugian."
        };

        let gross_profit = prop_to_fixed_2(map, "grossProfit")?;
        let gross_loss = prop_to_fixed_2(map, "grossLoss")?;
        let net_profit = prop_to_fixed_2(map, "netProfit")?;
        let expectancy = prop_to_fixed_2(map, "expectancy")?;
        let expectancy_r = prop_to_fixed_2(map, "expectancyR")?;
        let win_rate = prop_to_fixed_2(map, "winRate")?;
        let winning_trades = prop_to_string(map, "winningTrades");
        let total_trades = prop_to_string(map, "totalTrades");

        return Ok(format!(
            "### Analisis Profit Factor & Expectancy\n\n\
Kalkulasi matematis murni:\n\n\
- **Profit Factor:** {pf_display} (Gross Profit ${gross_profit} dibagi Gross Loss ${gross_loss}).\n\
- **Net Profit:** ${net_profit}.\n\
- **Expectancy per Trade:** ${expectancy} per transaksi.\n\
- **Expectancy R / Average R:** {expectancy_r}R per trade.\n\
- **Win Rate:** {win_rate}% ({winning_trades} menang dari {total_trades} trade).\n\n\
**Interpretasi:**\n\
{edge_interpretation}"
        ));
    }

    // 6. Drawdown & Risk Management
    if q.contains("drawdown")
        || q.contains("risk")
        || q.contains("risiko")
        || q.contains("payoff")
        || q.contains("stop loss")
        || q.contains("loss")
        || q.contains("rugi")
    {
        let map = require_object(
            &metrics,
            "maxDrawdownPercent",
            "TypeError: Cannot read properties of undefined (reading 'toFixed')",
        )?;
        let dd_pct_num = prop_opt_num(map, "maxDrawdownPercent");
        let max_dd_pct = prop_to_fixed_2(map, "maxDrawdownPercent")?;
        let dd_note = if dd_pct_num < 5.0 {
            format!("Drawdown sebesar {max_dd_pct}% tergolong sangat terkendali (< 5%).")
        } else if dd_pct_num < 8.0 {
            format!(
                "Drawdown sebesar {max_dd_pct}% masih berada dalam batas aman prop-firm standar (< 8%)."
            )
        } else {
            format!(
                "PERINGATAN: Drawdown sebesar {max_dd_pct}% sudah melampaui batas aman prop-firm standar (>= 8%). Turunkan ukuran risiko per transaksi sebelum melanjutkan."
            )
        };

        let init_cap = prop_to_string(map, "initialCapital");
        let max_dd = prop_to_fixed_2(map, "maxDrawdown")?;
        let max_loss_streak = prop_to_string(map, "maxConsecutiveLosses");
        let avg_loss = prop_to_fixed_2(map, "averageLoss")?;
        let avg_win = prop_to_fixed_2(map, "averageWin")?;
        let wl_ratio = ratio_str(map, "winLossRatio")?;

        return Ok(format!(
            "### Evaluasi Manajemen Risiko & Drawdown\n\n\
Hasil kalkulasi metrik drawdown dari equity series (${init_cap} modal awal):\n\n\
- **Maximum Drawdown:** ${max_dd} ({max_dd_pct}% dari puncak ekuitas).\n\
- **Streak Rugi Maksimum:** {max_loss_streak} trade berturut-turut.\n\
- **Rata-rata Kerugian per Trade Kalah:** ${avg_loss}.\n\
- **Rata-rata Kemenangan per Trade Menang:** ${avg_win}.\n\
- **Rasio Win/Loss (Payoff Ratio):** {wl_ratio}x.\n\n\
**Catatan Kuantitatif:**\n\
{dd_note} Streak {max_loss_streak} kekalahan berturut-turut menunjukkan pentingnya aturan batas stop trading harian setelah 2 kekalahan beruntun."
        ));
    }

    // 7. Equity, Capital & ROI
    if q.contains("ekuitas")
        || q.contains("equity")
        || q.contains("modal")
        || q.contains("saldo")
        || q.contains("roi")
        || q.contains("pertumbuhan")
        || q.contains("kurva")
    {
        let map = require_object(
            &metrics,
            "initialCapital",
            "TypeError: Cannot read properties of undefined (reading 'toFixed')",
        )?;
        let init_num = prop_opt_num(map, "initialCapital");
        let final_num = prop_opt_num(map, "finalEquity");
        let roi_pct = if init_num > 0.0 {
            ((final_num - init_num) / init_num) * 100.0
        } else {
            0.0
        };

        let total_trades = prop_to_string(map, "totalTrades");
        let init_cap = prop_to_fixed_2(map, "initialCapital")?;
        let final_equity = prop_to_fixed_2(map, "finalEquity")?;
        let net_profit = prop_to_fixed_2(map, "netProfit")?;
        let roi_str = js_to_fixed_2(roi_pct);
        let max_dd = prop_to_fixed_2(map, "maxDrawdown")?;
        let max_dd_pct = prop_to_fixed_2(map, "maxDrawdownPercent")?;
        let curve_len = match map.get("equityCurve") {
            None => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'length')".into(),
                );
            }
            Some(v) if js::is_undefined(v) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'length')".into(),
                );
            }
            Some(Value::Null) => {
                return Err("TypeError: Cannot read properties of null (reading 'length')".into());
            }
            Some(Value::Array(arr)) => arr.len().to_string(),
            Some(Value::String(s)) => s.encode_utf16().count().to_string(),
            Some(_) => "undefined".into(),
        };

        return Ok(format!(
            "### Evaluasi Pertumbuhan Ekuitas & ROI (Deterministik)\n\n\
Perkembangan saldo dari {total_trades} transaksi simulasi:\n\n\
- **Modal Awal:** ${init_cap}\n\
- **Ekuitas Akhir:** ${final_equity}\n\
- **Net Profit / Perubahan Saldo:** ${net_profit}\n\
- **Return on Investment (ROI):** {roi_str}%\n\
- **Maximum Drawdown:** ${max_dd} ({max_dd_pct}%)\n\
- **Titik Kurva Ekuitas:** {curve_len} titik (termasuk saldo awal)."
        ));
    }

    // 8. Win Rate, Streaks, Breakeven & Psychology
    if q.contains("win rate")
        || q.contains("winrate")
        || q.contains("streak")
        || q.contains("beruntun")
        || q.contains("breakeven")
        || q.contains("psikologi")
        || q.contains("overtrading")
        || q.contains("revenge")
        || q.contains("disiplin")
        || q.contains("menang")
    {
        let map = require_object(
            &metrics,
            "totalTrades",
            "TypeError: Cannot read properties of undefined (reading 'toFixed')",
        )?;
        let total_trades = prop_to_string(map, "totalTrades");
        let win_rate = prop_to_fixed_2(map, "winRate")?;
        let winning_trades = prop_to_string(map, "winningTrades");
        let losing_trades = prop_to_string(map, "losingTrades");
        let breakeven_trades = prop_to_string(map, "breakevenTrades");
        let max_win_streak = prop_to_string(map, "maxConsecutiveWins");
        let max_loss_streak = prop_to_string(map, "maxConsecutiveLosses");
        let avg_r = prop_to_fixed_2(map, "averageR")?;
        let loss_num = prop_opt_num(map, "maxConsecutiveLosses");
        let cooldown = if loss_num.is_nan() {
            "NaN".into()
        } else {
            js::number_to_string(loss_num.max(2.0))
        };

        return Ok(format!(
            "### Evaluasi Win Rate, Streak & Disiplin Psikologi (Deterministik)\n\n\
Statistik konsistensi dari {total_trades} transaksi simulasi:\n\n\
- **Win Rate:** {win_rate}% ({winning_trades} Menang, {losing_trades} Kalah, {breakeven_trades} Breakeven).\n\
- **Streak Menang Terpanjang:** {max_win_streak} trade berturut-turut.\n\
- **Streak Kalah Terpanjang:** {max_loss_streak} trade berturut-turut.\n\
- **Average R:** {avg_r}R per transaksi.\n\n\
**Panduan Disiplin Berbasis Data:**\n\
- Terapkan jeda otomatis (cooldown) setiap kali mengalami {cooldown} kekalahan beruntun untuk mencegah revenge trading.\n\
- Pertahankan risiko tetap per transaksi agar euforia setelah {max_win_streak} kemenangan beruntun tidak memicu overtrading."
        ));
    }

    // 9. General Performance summary
    let map = require_object(
        &metrics,
        "totalTrades",
        "TypeError: Cannot read properties of undefined (reading 'toFixed')",
    )?;
    let total_trades = prop_to_string(map, "totalTrades");
    let winning_trades = prop_to_string(map, "winningTrades");
    let losing_trades = prop_to_string(map, "losingTrades");
    let breakeven_trades = prop_to_string(map, "breakevenTrades");
    let win_rate = prop_to_fixed_2(map, "winRate")?;
    let net_profit = prop_to_fixed_2(map, "netProfit")?;
    let init_cap = prop_to_fixed_2(map, "initialCapital")?;
    let final_equity = prop_to_fixed_2(map, "finalEquity")?;
    let pf = ratio_str(map, "profitFactor")?;
    let expectancy = prop_to_fixed_2(map, "expectancy")?;
    let expectancy_r = prop_to_fixed_2(map, "expectancyR")?;
    let max_dd = prop_to_fixed_2(map, "maxDrawdown")?;
    let max_dd_pct = prop_to_fixed_2(map, "maxDrawdownPercent")?;
    let max_win_streak = prop_to_string(map, "maxConsecutiveWins");
    let max_loss_streak = prop_to_string(map, "maxConsecutiveLosses");

    Ok(format!(
        "### Ringkasan Evaluasi Kinerja Trading (Deterministik)\n\n\
Berikut ringkasan statistik dari dataset simulasi:\n\n\
- **Total Transaksi:** {total_trades} trade ({winning_trades} Menang, {losing_trades} Kalah, {breakeven_trades} Breakeven).\n\
- **Win Rate:** {win_rate}%.\n\
- **Net Profit:** ${net_profit} (Modal Awal: ${init_cap} -> Ekuitas Akhir: ${final_equity}).\n\
- **Profit Factor:** {pf}.\n\
- **Expectancy:** ${expectancy} per trade ({expectancy_r}R).\n\
- **Max Drawdown:** ${max_dd} ({max_dd_pct}%).\n\
- **Max Win Streak:** {max_win_streak} trade berturut-turut.\n\
- **Max Loss Streak:** {max_loss_streak} trade berturut-turut.\n\n\
*Catatan: Jawaban ini diproses langsung oleh engine deterministik bawaan tanpa memerlukan koneksi model WebLLM.*"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_metrics() -> Value {
        json!({
            "totalTrades": 20,
            "winningTrades": 12,
            "losingTrades": 6,
            "breakevenTrades": 2,
            "winRate": 60,
            "grossProfit": 2762,
            "grossLoss": 600,
            "netProfit": 2162,
            "profitFactor": 4.6,
            "averageWin": 230.17,
            "averageLoss": 100,
            "winLossRatio": 2.3,
            "averageR": 1.07,
            "expectancy": 108.1,
            "expectancyR": 1.07,
            "maxDrawdown": 200,
            "maxDrawdownPercent": 1.8,
            "maxConsecutiveWins": 3,
            "maxConsecutiveLosses": 2,
            "initialCapital": 10000,
            "finalEquity": 12162,
            "sessionStats": [
                {"session": "ASIA", "tradeCount": 5, "winningTrades": 1, "winRate": 20, "netProfit": -120},
                {"session": "LONDON", "tradeCount": 8, "winningTrades": 7, "winRate": 87.5, "netProfit": 1733},
                {"session": "NEW_YORK", "tradeCount": 7, "winningTrades": 4, "winRate": 57.14, "netProfit": 549}
            ],
            "pairStats": [
                {"pair": "EURUSD", "tradeCount": 5, "winningTrades": 4, "winRate": 80, "netProfit": 790},
                {"pair": "USDJPY", "tradeCount": 4, "winningTrades": 1, "winRate": 25, "netProfit": -20}
            ],
            "equityCurve": [{"tradeIndex": 0}]
        })
    }

    #[test]
    fn refuses_live_trading_signals() {
        let out = generate_deterministic_insight(
            "Kasih sinyal BUY XAUUSD sekarang!".into(),
            sample_metrics(),
        )
        .unwrap();
        assert!(out.contains("Batasan Keamanan AETHER AI"));
    }

    #[test]
    fn handles_pair_equity_and_psych_branches() {
        let m = sample_metrics();
        assert!(
            generate_deterministic_insight("Pair terbaik saya?".into(), m.clone())
                .unwrap()
                .contains("EURUSD")
        );
        assert!(
            generate_deterministic_insight("Berapa ROI saldo akhir?".into(), m.clone())
                .unwrap()
                .contains("21.62%")
        );
        assert!(
            generate_deterministic_insight("Tips psikologi streak".into(), m)
                .unwrap()
                .contains("Disiplin Psikologi")
        );
    }

    #[test]
    fn session_primitive_error_matches_js() {
        let err = generate_deterministic_insight("sesi london".into(), json!(0)).unwrap_err();
        assert_eq!(
            err,
            "TypeError: Cannot read properties of undefined (reading 'find')"
        );
    }
}
