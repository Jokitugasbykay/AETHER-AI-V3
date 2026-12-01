//! The Rust port of `src/llm/`.
//!
//! Deterministic rule-based fallback engine (locked to Bahasa Indonesia) matching
//! `src/llm/fallback.ts`. Browser WebGPU detection (`detectWebGPU`) and `@mlc-ai/web-llm`
//! orchestration (`AetherLLMEngine`) remain in TypeScript per ADR-005.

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

fn parse_signed_decimal(s: &str) -> Option<(&str, &str)> {
    let b = s.as_bytes();
    let mut i = 0;
    if b.get(i) == Some(&b'-') {
        i += 1;
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == int_start {
        return None;
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        let frac_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == frac_start {
            return None;
        }
    }
    Some((&s[..i], &s[i..]))
}

fn try_simple_math(q: &str) -> Option<String> {
    let mut rest = q;
    for prefix in ["berapa", "hitung"] {
        if let Some(after) = rest.strip_prefix(prefix) {
            let trimmed = after.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if trimmed.len() < after.len() {
                rest = trimmed;
                break;
            }
        }
    }
    let (lhs_str, after_lhs) = parse_signed_decimal(rest)?;
    let after_ws1 = after_lhs.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');

    // Percentage calculation: e.g. "10% dari 500000" or "2.5% of 10000"
    if let Some(after_pct) = after_ws1.strip_prefix('%') {
        let after_pct_ws =
            after_pct.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
        let after_kw = after_pct_ws
            .strip_prefix("dari")
            .or_else(|| after_pct_ws.strip_prefix("of"));
        if let Some(after_kw) = after_kw {
            let after_kw_ws =
                after_kw.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if let Some((base_str, after_base)) = parse_signed_decimal(after_kw_ws) {
                let tail =
                    after_base.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
                if tail.is_empty() || tail == "?" {
                    let pct = lhs_str.parse::<f64>().ok()?;
                    let base = base_str.parse::<f64>().ok()?;
                    if pct.is_finite() && base.is_finite() {
                        let res = (pct / 100.0) * base;
                        let formatted = if res.is_finite() && res.fract() == 0.0 {
                            js::number_to_string(res)
                        } else {
                            js::number_to_string(js::math_round(res * 10000.0) / 10000.0)
                        };
                        return Some(format!(
                            "**{lhs_str}% dari {base_str}** adalah **{formatted}**. Mau hitung angka lain?"
                        ));
                    }
                }
            }
        }
        return None;
    }

    let op_char = after_ws1.chars().next()?;
    if !matches!(op_char, '+' | '-' | '*' | '/' | 'x' | '×' | ':') {
        return None;
    }
    let after_op = &after_ws1[op_char.len_utf8()..];
    let after_ws2 = after_op.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let (rhs_str, after_rhs) = parse_signed_decimal(after_ws2)?;
    let tail = after_rhs.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    if !tail.is_empty() && tail != "?" {
        return None;
    }

    let a = lhs_str.parse::<f64>().ok()?;
    let b = rhs_str.parse::<f64>().ok()?;
    if !a.is_finite() || !b.is_finite() {
        return None;
    }

    let res = match op_char {
        '+' => a + b,
        '-' => a - b,
        '*' | 'x' | '×' => a * b,
        _ => {
            if b == 0.0 {
                return Some(
                    "Pembagian dengan nol tidak terdefinisi ya. Coba gunakan angka pembagi selain 0."
                        .into(),
                );
            }
            a / b
        }
    };

    let formatted = if res.is_finite() && res.fract() == 0.0 {
        js::number_to_string(res)
    } else {
        js::number_to_string(js::math_round(res * 10000.0) / 10000.0)
    };
    Some(format!(
        "Hasil dari **{lhs_str} {op_char} {rhs_str}** adalah **{formatted}**. Ada lagi yang ingin dihitung atau ditanyakan?"
    ))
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

fn read_total_trades(metrics: &Value) -> Result<String, String> {
    match metrics {
        Value::Null => {
            Err("TypeError: Cannot read properties of null (reading 'totalTrades')".into())
        }
        v if js::is_undefined(v) => {
            Err("TypeError: Cannot read properties of undefined (reading 'totalTrades')".into())
        }
        Value::Object(map) => Ok(prop_to_string(map, "totalTrades")),
        _ => Ok("undefined".into()),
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

fn is_pair_repeat_plus(s: &str, pair: &[u8; 2], tail: u8) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let mut count = 0;
    while i + 1 < b.len() && b[i] == pair[0] && b[i + 1] == pair[1] {
        i += 2;
        count += 1;
    }
    if count < 2 {
        return false;
    }
    while i < b.len() && b[i] == tail {
        i += 1;
    }
    i == b.len()
}

fn is_laughter_query(q: &str) -> bool {
    let core = q.trim_end_matches(['!', '?', '.', ' ']);
    if core.is_empty() {
        return false;
    }
    is_pair_repeat_plus(core, b"wk", b'k')
        || is_pair_repeat_plus(core, b"ha", b'a')
        || is_pair_repeat_plus(core, b"he", b'e')
        || is_pair_repeat_plus(core, b"hi", b'i')
        || is_pair_repeat_plus(core, b"kw", b'w')
        || is_pair_repeat_plus(core, b"xi", b'i')
        || is_prefix_plus(core, "lo", b'l')
        || is_prefix_plus(core, "awo", b'k')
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
        || is_prefix_plus(core, "iy", b'a')
        || is_prefix_plus(core, "y", b'a')
}

/// Port of `generateDeterministicInsight` (`src/llm/fallback.ts:42`).
pub fn generate_deterministic_insight(
    user_query: String,
    metrics: Value,
) -> Result<String, String> {
    let raw_trimmed = user_query.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let q = raw_trimmed.to_lowercase();

    // 0a. Simple arithmetic & percentage helper
    if let Some(reply) = try_simple_math(&q) {
        return Ok(reply);
    }

    // 0b. Casual greetings
    if is_greeting_query(&q) {
        let map = require_object(
            &metrics,
            "totalTrades",
            "TypeError: Cannot read properties of undefined (reading 'toFixed')",
        )?;
        let total_trades = prop_to_string(map, "totalTrades");
        let win_rate = prop_to_fixed_2(map, "winRate")?;
        let net_profit = prop_to_fixed_2(map, "netProfit")?;
        return Ok(format!(
            "Halo! Ada yang bisa saya bantu hari ini?\n\n\
Kamu bisa langsung ngobrol santai, cerita aktivitasmu, hitung cepat, atau cek performa **{total_trades} transaksi simulasi** yang aktif (Win Rate **{win_rate}%**, Net Profit **${net_profit}**)."
        ));
    }

    // 0c. Laughter / casual reactions
    if is_laughter_query(&q) {
        return Ok(
            "Haha, senang suasananya santai begini! Ada topik seru apa lagi yang mau kita obrolin sekarang?"
                .into(),
        );
    }

    // 0d. Everyday openers & small talk
    if q.contains("apa kabar")
        || q.contains("gimana kabar")
        || q.contains("kabarnya")
        || q.contains("lagi apa")
        || q.contains("lagi ngapain")
        || q.contains("sedang apa")
    {
        return Ok(
            "Kabar baik, terima kasih sudah menyapa! Saya selalu siaga di sini buat nemenin ngobrol atau bantu analisis data kamu. Kamu sendiri lagi sibuk apa hari ini?"
                .into(),
        );
    }

    if q.contains("mau tanya")
        || q.contains("boleh tanya")
        || q.contains("tanya dong")
        || q.contains("nanya dong")
        || q.contains("mau nanya")
        || q.contains("ada pertanyaan")
        || q.contains("mau curhat")
        || q.contains("ngobrol yuk")
        || q.contains("temenin ngobrol")
    {
        return Ok(
            "Silakan, langsung tulis saja pertanyaan atau cerita kamu di sini! Mau bahas hal sehari-hari, tanya konsep trading, hitung cepat, atau cek statistik simulasi juga boleh."
                .into(),
        );
    }

    // 0e. Everyday activities: eating, drinking, cooking
    if q.contains("makan")
        || q.contains("lapar")
        || q.contains("laper")
        || q.contains("sarapan")
        || q.contains("jajan")
        || q.contains("ngemil")
        || q.contains("cemilan")
        || q.contains("masak")
        || q.contains("kopi")
        || q.contains("ngopi")
        || q.contains("minum")
        || q.contains("haus")
    {
        if q.contains("rekomendasi") || q.contains("makan apa") || q.contains("bingung") {
            return Ok(
                "Kalau lagi bingung mau makan apa, ini beberapa pilihan yang aman dan enak:\n\
- **Gurih & hangat:** Soto ayam, nasi goreng, atau mie kuah.\n\
- **Praktis & mengenyangkan:** Ayam bakar/geprek, nasi padang, atau rice bowl teriyaki.\n\
- **Ringan:** Roti bakar, dimsum, atau buah potong plus air putih.\n\n\
Kamu lagi pengen yang berkuah, pedas, atau yang praktis saja?"
                    .into(),
            );
        }
        if q.contains("kopi") || q.contains("ngopi") || q.contains("minum") || q.contains("haus") {
            return Ok(
                "Enak banget tuh! Jangan lupa imbangi juga dengan air putih yang cukup ya supaya badan tetap segar dan fokus tidak turun."
                    .into(),
            );
        }
        return Ok(
            "Selamat makan ya! Mau makan menu apa hari ini? Jangan lupa makan pelan-pelan dan minum air putih yang cukup supaya energimu balik lagi. Kalau sudah selesai makan, kita bisa lanjut ngobrol lagi di sini."
                .into(),
        );
    }

    // 0f. Everyday activities: sleep, rest, tired, stress
    if q.contains("tidur")
        || q.contains("bobok")
        || q.contains("bobo")
        || q.contains("ngantuk")
        || q.contains("begadang")
        || q.contains("rebahan")
        || q.contains("istirahat")
    {
        return Ok(
            "Kalau sudah ngantuk atau butuh istirahat, jangan dipaksakan ya. Tidur yang cukup jauh lebih penting supaya besok pikiran segar dan keputusan tetap jernih. Selamat istirahat, nanti kita lanjut ngobrol lagi kapan saja!"
                .into(),
        );
    }

    if q.contains("capek")
        || q.contains("lelah")
        || q.contains("stres")
        || q.contains("stress")
        || q.contains("pusing")
        || q.contains("burnout")
        || q.contains("overthinking")
    {
        return Ok(
            "Kedengarannya hari ini lumayan menguras tenaga ya. Coba tarik napas pelan, minum air putih, dan istirahat sebentar dari layar 10 sampai 15 menit dulu.\n\n\
Tidak semua hal harus selesai detik ini juga. Kalau mau cerita apa yang bikin pusing atau sekadar ngobrol santai biar lega, tulis saja di sini."
                .into(),
        );
    }

    // 0g. Mood & empathy
    if q.contains("bosan")
        || q.contains("gabut")
        || q.contains("mager")
        || q.contains("malas")
        || q.contains("sepi")
    {
        return Ok(
            "Kalau lagi bosan atau mager, coba pilih satu hal ringan dulu: dengar lagu favorit, jalan sebentar 5 menit, atau ngobrol santai di sini. Mau bahas topik santai, tanya konsep baru, atau utak-atik filter di Dashboard Metrik?"
                .into(),
        );
    }

    if q.contains("sedih")
        || q.contains("galau")
        || q.contains("kecewa")
        || q.contains("badmood")
        || q.contains("marah")
        || q.contains("kesel")
        || q.contains("kesal")
    {
        return Ok(
            "Wajar kok merasa seperti itu, tidak perlu dipendam sendirian. Tarik napas dulu, beri ruang buat dirimu sendiri, dan jangan ambil keputusan besar saat emosi masih tinggi. Kalau mau cerita pelan-pelan, saya siap dengerin di sini."
                .into(),
        );
    }

    if q.contains("senang")
        || q.contains("bahagia")
        || q.contains("semangat")
        || q.contains("alhamdulillah")
        || q.contains("excited")
    {
        return Ok(
            "Ikut senang mendengarnya! Semoga suasana positifnya bertahan seharian penuh. Ada hal seru apa yang lagi terjadi hari ini?"
                .into(),
        );
    }

    // 0h. Study, work, coding, productivity
    if q.contains("kuliah")
        || q.contains("tugas")
        || q.contains("skripsi")
        || q.contains("belajar")
        || q.contains("ujian")
        || q.contains("kerja")
        || q.contains("kantor")
        || q.contains("coding")
        || q.contains("ngoding")
        || q.contains("produktif")
        || q.contains("fokus")
    {
        return Ok(
            "Semangat ya! Tips cepat biar tidak kewalahan saat mengerjakan tugas atau kerjaan:\n\
- Pecah jadi 1 langkah paling kecil yang bisa selesai dalam 15 menit.\n\
- Pakai ritme **25 menit fokus + 5 menit jeda** (Pomodoro) tanpa buka media sosial.\n\
- Kerjakan yang paling penting dulu, baru rapikan detail kecil belakangan.\n\n\
Lagi ngerjain bagian apa sekarang?"
                .into(),
        );
    }

    // 0i. Hangout, weather, entertainment, health
    if q.contains("hujan")
        || q.contains("panas")
        || q.contains("cuaca")
        || q.contains("jalan")
        || q.contains("nongkrong")
        || q.contains("liburan")
        || q.contains("pulang")
        || q.contains("pergi")
    {
        return Ok(
            "Hati-hati di jalan dan jaga kesehatan ya! Pastikan bawa barang penting dan tetap nyaman dengan kondisi cuacanya. Mau ke mana atau lagi ada agenda seru apa hari ini?"
                .into(),
        );
    }

    if q.contains("nonton")
        || q.contains("film")
        || q.contains("drakor")
        || q.contains("anime")
        || q.contains("musik")
        || q.contains("lagu")
        || q.contains("game")
    {
        return Ok(
            "Seru banget buat recharge pikiran! Menyeimbangkan waktu istirahat dengan hiburan yang kamu suka bikin fokus tetap terjaga. Lagi suka genre apa nih?"
                .into(),
        );
    }

    if q.contains("olahraga")
        || q.contains("gym")
        || q.contains("lari")
        || q.contains("sakit")
        || q.contains("flu")
        || q.contains("demam")
    {
        if q.contains("sakit") || q.contains("flu") || q.contains("demam") {
            return Ok(
                "Semoga cepat sembuh ya! Perbanyak minum air hangat, makan makanan bergizi, dan istirahat cukup. Jangan memaksakan aktivitas berat dulu, dan kalau keluhannya berlanjut sebaiknya periksa ke dokter."
                    .into(),
            );
        }
        return Ok(
            "Keren banget rutin jaga kebugaran! Jangan lupa pemanasan sebelum mulai dan cukupi minum air setelah selesai olahraga ya."
                .into(),
        );
    }

    // 0j. Thanks / brief acknowledgments
    if is_ack_query(&q) {
        return Ok(
            "Sama-sama! Kalau ada hal lain yang mau diobrolin atau ditanyakan, langsung ketik saja ya."
                .into(),
        );
    }

    // 0k. Language / meta feedback
    if q.contains("bahasa indonesia")
        || q.contains("pakai bahasa")
        || q.contains("kok gini")
        || q.contains("lebih pintar")
        || q.contains("nggak nyambung")
        || q.contains("gak nyambung")
    {
        return Ok(
            "Semua jawaban saya sudah dikunci ke **Bahasa Indonesia** ya!\n\n\
Supaya penalaran saya jauh lebih luas dan bisa menjawab **semua pertanyaan bebas sehari-hari** (bukan hanya pola cepat Mode Deterministik), klik tombol **Aktifkan AI Penuh (Qwen 2.5)** di bagian atas jendela chat ini. Setelah model **Qwen 2.5 (1.5B atau 3B)** aktif di GPU perangkatmu, kita bisa berdiskusi bebas topik apa pun secara cerdas!"
                .into(),
        );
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
        let total_trades = read_total_trades(&metrics)?;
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

    // 2. Trading Concept Education
    if q.contains("apa itu")
        || q.contains("pengertian")
        || q.contains("maksudnya")
        || q.contains("jelasin konsep")
    {
        if q.contains("drawdown") {
            let map = require_object(
                &metrics,
                "maxDrawdown",
                "TypeError: Cannot read properties of undefined (reading 'toFixed')",
            )?;
            let max_dd = prop_to_fixed_2(map, "maxDrawdown")?;
            let max_dd_pct = prop_to_fixed_2(map, "maxDrawdownPercent")?;
            return Ok(format!(
                "**Drawdown** adalah penurunan saldo akun dari titik puncak tertinggi (peak) ke titik terendah berikutnya sebelum mencetak puncak baru. Metrik ini mengukur seberapa dalam tekanan risiko yang dialami akun. Pada data simulasi aktif, Max Drawdown kamu sebesar **${max_dd} ({max_dd_pct}%)**."
            ));
        }
        if q.contains("profit factor") || contains_word(&q, "pf") {
            let map = require_object(
                &metrics,
                "profitFactor",
                "TypeError: Cannot read properties of undefined (reading 'toFixed')",
            )?;
            let pf_display = ratio_str(map, "profitFactor")?;
            return Ok(format!(
                "**Profit Factor** adalah rasio total keuntungan kotor (Gross Profit) dibagi total kerugian kotor (Gross Loss). Nilai di atas **1.0** berarti untung bersih, dan di atas **2.0** tergolong sangat kuat. Pada data simulasi aktif, Profit Factor kamu **{pf_display}**."
            ));
        }
        if q.contains("expectancy") || q.contains("ekspektasi") {
            let map = require_object(
                &metrics,
                "expectancy",
                "TypeError: Cannot read properties of undefined (reading 'toFixed')",
            )?;
            let exp = prop_to_fixed_2(map, "expectancy")?;
            let exp_r = prop_to_fixed_2(map, "expectancyR")?;
            return Ok(format!(
                "**Expectancy** adalah rata-rata keuntungan atau kerugian yang secara matematis diharapkan per 1 kali transaksi dalam jangka panjang. Pada data simulasi aktif, Expectancy kamu sebesar **${exp} ({exp_r}R)** per trade."
            ));
        }
        if q.contains("win rate") || q.contains("winrate") {
            let map = require_object(
                &metrics,
                "winRate",
                "TypeError: Cannot read properties of undefined (reading 'toFixed')",
            )?;
            let wr = prop_to_fixed_2(map, "winRate")?;
            return Ok(format!(
                "**Win Rate** adalah persentase jumlah transaksi yang berakhir profit dibanding total seluruh transaksi. Win Rate tinggi belum tentu profit jika rata-rata rugi lebih besar dari rata-rata untung, sehingga harus selalu dilihat bersama Payoff Ratio. Pada data simulasi aktif, Win Rate kamu **{wr}%**."
            ));
        }
        if q.contains("risk reward") || q.contains("payoff") || q.contains("rr") {
            let map = require_object(
                &metrics,
                "winLossRatio",
                "TypeError: Cannot read properties of undefined (reading 'toFixed')",
            )?;
            let wlr = ratio_str(map, "winLossRatio")?;
            let avg_win = prop_to_fixed_2(map, "averageWin")?;
            let avg_loss = prop_to_fixed_2(map, "averageLoss")?;
            return Ok(format!(
                "**Risk-to-Reward / Payoff Ratio** membandingkan rata-rata keuntungan saat menang terhadap rata-rata kerugian saat kalah. Pada data simulasi aktif, rata-rata menang kamu **${avg_win}** vs rata-rata kalah **${avg_loss}** (rasio **{wlr}x**)."
            ));
        }
    }

    // 3. Identity & Help
    if q.contains("siapa kamu")
        || q.contains("kamu siapa")
        || q.contains("apa itu aether")
        || q.contains("fitur aether")
        || q.contains("bisa kamu analisis")
        || q.contains("kamu bisa apa")
        || q.contains("cara pakai")
        || q.contains("bantuan")
        || q.contains("help")
    {
        let total_trades = read_total_trades(&metrics)?;
        return Ok(format!(
            "### Tentang AETHER AI V3 (Deterministik)\n\n\
Saya adalah **AETHER AI V3**, asisten AI lokal berbahasa Indonesia yang berjalan sepenuhnya di peramban Anda tanpa server cloud atau API key.\n\n\
**Yang Bisa Saya Lakukan Saat Ini ({total_trades} Transaksi Simulasi):**\n\
- **Obrolan Sehari-hari & Hitung Cepat:** Ngobrol santai, bahas aktivitas harian, hitung matematika/persen (aktifkan **AI Penuh Qwen 2.5** untuk penalaran bebas penuh di GPU).\n\
- **Edukasi Konsep Trading:** Tanya *\"apa itu drawdown\"*, *\"apa itu profit factor\"*, *\"apa itu expectancy\"*, dll.\n\
- **Analisis Sesi & Pair:** Perbandingan London/New York/Asia serta peringkat instrumen terbaik dan terlemah.\n\
- **Manajemen Risiko & Ekuitas:** Drawdown, Payoff Ratio, Profit Factor, ROI, dan disiplin streak."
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

    // 9. Explicit Trading Summary request
    if q.contains("ringkas")
        || q.contains("rangkum")
        || q.contains("evaluasi")
        || q.contains("performa")
        || q.contains("statistik")
        || q.contains("kinerja")
        || q.contains("laporan")
        || q.contains("report")
        || q.contains("trading")
        || q.contains("trade")
        || q.contains("jurnal")
        || q.contains("profit")
        || q.contains("hasil")
    {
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

        return Ok(format!(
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
        ));
    }

    // 11. Smart open-ended fallback referencing the user's message naturally
    let total_trades = read_total_trades(&metrics)?;
    Ok(format!(
        "Saya tangkap kamu membahas soal \"{raw_trimmed}\". Karena sekarang masih di **Mode Deterministik** (tanpa bobot model AI), saya belum bisa melakukan penalaran bebas di luar topik obrolan dasar dan statistik trading ({total_trades} trade).\n\n\
Klik tombol **Aktifkan AI Penuh (Qwen 2.5)** di bagian atas chat untuk menyalakan otak AI lokal di GPU kamu agar kita bisa ngobrol dan berdiskusi bebas tentang topik apa saja dalam Bahasa Indonesia!"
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
    fn handles_everyday_indonesian_chat_and_math() {
        let m = sample_metrics();
        assert!(
            generate_deterministic_insight("aku mau tanya".into(), m.clone())
                .unwrap()
                .contains("Silakan")
        );
        assert!(
            generate_deterministic_insight("ak mau makan".into(), m.clone())
                .unwrap()
                .contains("Selamat makan")
        );
        assert!(
            generate_deterministic_insight("15 * 4".into(), m.clone())
                .unwrap()
                .contains("60")
        );
        assert!(
            generate_deterministic_insight("10% dari 500000".into(), m.clone())
                .unwrap()
                .contains("50000")
        );
        assert!(
            generate_deterministic_insight("apa itu drawdown?".into(), m.clone())
                .unwrap()
                .contains("Drawdown")
        );
        assert!(
            generate_deterministic_insight("wkwkwk".into(), m.clone())
                .unwrap()
                .contains("Haha")
        );
        assert!(
            generate_deterministic_insight("lagi capek banget".into(), m)
                .unwrap()
                .contains("istirahat")
        );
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
}
