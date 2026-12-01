#![forbid(unsafe_code)]

use aether_core::{
    ClausePolarity, CognitiveIntent, ConstraintSpec, DialogueAct, DiscourseSignal, EmotionalTone,
    EntityKind, EntityRef, ReferenceTarget, SemanticFrame, SyntacticClause, TemporalRef, UserStyle,
};

fn collapse_repeated(w: &str) -> String {
    let mut out = String::with_capacity(w.len());
    let mut prev: Option<char> = None;
    let mut count = 0u8;
    for ch in w.chars() {
        if !ch.is_ascii_digit() && prev == Some(ch) {
            count += 1;
            if count < 2 {
                out.push(ch);
            }
        } else {
            prev = Some(ch);
            count = 0;
            out.push(ch);
        }
    }
    out
}

/// Compact Indonesian + English SMS/contraction map (general lexical normalization only, zero conversational rules).
pub fn map_slang_token(tok: &str) -> &'static str {
    match tok {
        "ak" | "aq" | "gw" | "gue" => "aku",
        "sy" | "sya" => "saya",
        "km" | "kmu" | "lu" | "lo" => "kamu",
        "gk" | "ga" | "gak" | "ngga" | "nggak" | "tdk" | "enggak" | "ndak" => "tidak",
        "yg" | "yng" => "yang",
        "bgt" | "bngt" => "banget",
        "lg" | "lgi" => "lagi",
        "udh" | "udah" | "sdh" | "dh" => "sudah",
        "blm" | "blom" => "belum",
        "gmn" | "gmna" | "bgmn" => "gimana",
        "knp" | "knpa" => "kenapa",
        "brp" | "brapa" | "brpaan" | "brpan" => "berapa",
        "berapaan" => "berapa harga",
        "hrg" | "hrga" | "hrganya" => "harga",
        "trf" | "trnsfr" => "transfer",
        "byr" | "bayarnya" => "bayar",
        "pake" | "pke" => "pakai",
        "bs" | "bsa" => "bisa",
        "gabisa" | "gbs" | "gkbs" => "tidak bisa",
        "bkn" => "bukan",
        "jgn" => "jangan",
        "tnp" | "tnpa" => "tanpa",
        "utk" | "bt" => "untuk",
        "dgn" | "dg" | "sm" | "sma" => "sama",
        "skrg" | "skg" => "sekarang",
        "jg" | "jga" => "juga",
        "bnyk" | "byk" => "banyak",
        "dl" | "dlu" => "dulu",
        "dedlen" | "dedline" => "deadline",
        "tgs" => "tugas",
        "klo" | "kl" | "klw" | "klu" | "kalo" => "kalau",
        "jd" | "jdi" => "jadi",
        "aj" | "aja" => "saja",
        "pgn" | "pengen" | "mw" => "mau",
        "mksh" | "trims" | "thx" | "tq" => "makasih",
        "bsk" | "bsok" => "besok",
        "malem" | "mlm" => "malam",
        "pgi" => "pagi",
        "kmrn" | "kmaren" | "kemaren" => "kemarin",
        "bntr" | "bntar" | "bentar" => "sebentar",
        "apaya" | "apaan" => "apa ya",
        "psn" | "pesen" => "pesan",
        "psenan" | "pesenannya" => "pesanan",
        "cekot" | "cekout" | "ceckout" | "chekot" => "checkout",
        "bntu" | "bntuan" => "bantu",
        "tlg" | "tlng" => "tolong",
        "skripssi" => "skripsi",
        "turntin" | "turnitn" | "trnitin" | "trntin" | "trnitn" | "turnitinnya" => "turnitin",
        "proofriding" | "proofrding" | "proofread" => "proofreading",
        "maklah" | "mklh" | "mkalah" => "makalah",
        "artkel" => "artikel",
        "jurnl" | "jrnl" => "jurnal",
        "pster" => "poster",
        "revisian" | "revsian" | "rvisiny" | "rev" => "revisi",
        "gransi" | "garnsi" | "grnsi" => "garansi",
        "gmni" | "gemni" => "gemini",
        "admn" | "mimin" => "admin",
        "drwdwn" | "drawdwn" => "drawdown",
        "mksimal" | "mksmal" => "maksimal",
        "prfit" => "profit",
        "orng" => "orang",
        "mnsia" => "manusia",
        "uplod" => "upload",
        "lmpiran" => "lampiran",
        "ptongan" => "potongan",
        "kdpotong" | "kepotong" | "ketarik" => "potong",
        "keambil" => "ambil",
        "krjain" | "kerjain" => "kerja",
        "dikerjain" => "dikerjakan",
        "batalin" | "dibatalin" => "batal",
        "ngebenerin" => "benerin",
        "ngerapiin" | "rapihin" | "ngerapi" => "rapikan",
        "gajadi" | "gakjadi" | "gjadi" => "tidak jadi",
        "ngecek" => "cek",
        "mksdku" | "maksudku" => "maksud aku",
        "mksdnya" => "maksudnya",
        "ngobrol" | "ngomong" => "bicara",
        "gdrive" => "google drive",
        "dpt" | "dapet" => "dapat",
        "liat" => "lihat",
        "simpen" | "nyimpen" => "simpan",
        "rb" => "ribu",
        "jt" => "juta",
        "hr" => "hari",
        "jm" => "jam",
        "lmbr" => "lembar",
        "sld" => "slide",
        "sttus" | "statuz" => "status",
        "bcor" => "bocor",
        "fktor" => "faktor",
        "atw" | "ato" => "atau",
        "cmn" | "cuman" => "cuma",
        "tpi" | "tp" => "tapi",
        "dri" => "dari",
        "pdhl" => "padahal",
        "msh" => "masih",
        "cape" | "cpk" => "capek",
        "joki.in" | "joki-in" => "jokiin",
        // Compact cross-lingual English-Indonesian domain alignments (code-switching support)
        "pricing" | "price" | "cost" => "harga",
        "cheapest" => "murah",
        "warranty" => "garansi",
        "revision" | "revisions" => "revisi",
        "compare" | "compared" => "bandingkan",
        "summarize" | "summary" => "ringkasan",
        "weakest" | "worst" | "weak" => "terburuk",
        "strongest" | "best" | "profitable" => "terbaik",
        "private" => "privasi",
        "published" => "disebar",
        "guest" => "tamu",
        "installment" => "cicilan",
        "days" | "day" => "hari",
        "weeks" | "week" => "minggu",
        "months" | "month" => "bulan",
        "ago" => "lalu",
        "service" | "services" => "layanan",
        "session" | "sessions" => "sesi",
        "pairs" => "pair",
        "track" => "lacak",
        "progress" => "progres",
        "half" => "setengah",
        "upfront" => "dp",
        "statistics" | "stats" => "statistik",
        _ => "",
    }
}

/// Non-destructive Indonesian morphological root stemmer preserving stems >= 4 chars.
pub fn stem_indonesian(tok: &str) -> String {
    if tok.len() <= 4 || tok.chars().all(|c| c.is_ascii_digit()) {
        return tok.to_string();
    }
    let mut s = tok.to_string();
    for suf in ["kannya", "annya", "nya", "lah", "kah", "pun", "kan", "an"] {
        if s.len() > suf.len() + 3 && s.ends_with(suf) {
            s.truncate(s.len() - suf.len());
            break;
        }
    }
    for pref in ["meng", "meny", "mend", "ment", "pemb", "pem", "peng", "di", "ber", "ter", "se"] {
        if s.len() > pref.len() + 3 && s.starts_with(pref) {
            s = s[pref.len()..].to_string();
            break;
        }
    }
    s
}

fn normalize_tokens(raw: &str) -> (String, Vec<String>, Vec<String>) {
    let lower = raw.trim().to_lowercase();
    let mut cleaned = String::with_capacity(lower.len());
    for ch in lower.chars() {
        if ch.is_alphanumeric() || matches!(ch, ' ' | '%' | '.' | ',') {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }
    let mut tokens = Vec::new();
    let mut stems = Vec::new();
    for part in cleaned.split_whitespace() {
        let bare = part.trim_matches(|c: char| matches!(c, '.' | ','));
        if bare.is_empty() {
            continue;
        }
        let collapsed = collapse_repeated(bare);
        let mapped = if !map_slang_token(bare).is_empty() {
            map_slang_token(bare)
        } else if !map_slang_token(&collapsed).is_empty() {
            map_slang_token(&collapsed)
        } else {
            collapsed.as_str()
        };
        for sub in mapped.split_whitespace() {
            if !sub.is_empty() {
                tokens.push(sub.to_string());
                stems.push(stem_indonesian(sub));
            }
        }
    }
    let joined = tokens.join(" ");
    (joined, tokens, stems)
}

fn is_unknown_garbled_token(tok: &str) -> bool {
    if tok.len() < 5 || tok.chars().any(|c| c.is_ascii_digit()) {
        return false;
    }
    let known_abbr = matches!(
        tok,
        "xauusd" | "eurusd" | "gbpusd" | "usdjpy" | "btcusd" | "spcl" | "qris" | "https" | "jokiin" | "spss"
            | "toefl" | "ielts" | "pptx" | "docx"
    );
    if known_abbr {
        return false;
    }
    let bytes = tok.as_bytes();
    let vowels = bytes
        .iter()
        .filter(|b| matches!(b, b'a' | b'e' | b'i' | b'o' | b'u'))
        .count();
    let mut consec_cons = 0usize;
    let mut max_cons = 0usize;
    for &b in bytes {
        if b.is_ascii_alphabetic() && !matches!(b, b'a' | b'e' | b'i' | b'o' | b'u') {
            consec_cons += 1;
            max_cons = max_cons.max(consec_cons);
        } else {
            consec_cons = 0;
        }
    }
    max_cons >= 5 || (tok.len() >= 6 && vowels == 0) || tok.contains("asdf") || tok.contains("qwert")
}

fn split_clauses(raw: &str) -> Vec<SyntacticClause> {
    let mut spans: Vec<String> = Vec::new();
    let mut cur = String::new();
    let lower = raw.to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    for (idx, w) in words.iter().enumerate() {
        let is_delim_word = matches!(
            *w,
            "tapi" | "tetapi" | "melainkan" | "namun" | "sedangkan" | "sekaligus"
        ) || (*w == "jadinya" && idx > 0)
            || (*w == "maunya" && idx > 0);
        if is_delim_word && !cur.trim().is_empty() {
            spans.push(cur.trim().to_string());
            cur.clear();
        }
        cur.push_str(w);
        cur.push(' ');
        if w.ends_with(',') || w.ends_with(';') {
            spans.push(cur.trim_end_matches([',', ';', ' ']).to_string());
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        spans.push(cur.trim().to_string());
    }
    if spans.is_empty() {
        spans.push(lower);
    }

    let mut clauses = Vec::with_capacity(spans.len());
    let mut prev_neg = false;
    for sp in spans {
        let (norm, tokens, stems) = normalize_tokens(&sp);
        let has_neg_word = tokens
            .iter()
            .any(|t| matches!(t.as_str(), "bukan" | "jangan" | "tanpa"))
            || norm.contains("tidak jadi")
            || norm.contains("tidak mau")
            || norm.contains("tidak perlu");
        let has_trouble_neg = (norm.contains("belum") || norm.contains("tidak"))
            && tokens.iter().any(|t| {
                matches!(
                    t.as_str(),
                    "diproses" | "masuk" | "gerak" | "sesuai" | "selesai" | "kembali" | "bisa" | "login" | "tersedia"
                )
            });
        let polarity = if has_neg_word && !has_trouble_neg {
            prev_neg = true;
            ClausePolarity::Negated
        } else if prev_neg
            && (tokens
                .iter()
                .any(|t| matches!(t.as_str(), "melainkan" | "maunya" | "jadinya" | "cuma" | "hanya" | "saja"))
                || !tokens.is_empty())
        {
            prev_neg = false;
            ClausePolarity::ContrastiveTarget
        } else if tokens.first().is_some_and(|t| matches!(t.as_str(), "kalau" | "jika" | "misal")) {
            prev_neg = false;
            ClausePolarity::Conditional
        } else {
            prev_neg = false;
            ClausePolarity::Affirmative
        };
        clauses.push(SyntacticClause {
            raw_span: sp,
            normalized_span: norm,
            tokens,
            stems,
            polarity,
        });
    }
    clauses
}

fn parse_money_at(tokens: &[String], i: usize) -> Option<(u64, usize)> {
    let t = tokens.get(i)?;
    // Handle "rp" followed by number token (e.g., "rp 15.000")
    if t == "rp" || t == "idr" {
        return parse_money_at(tokens, i + 1).map(|(v, span)| (v, span + 1));
    }
    let has_rp = t.starts_with("rp");
    if t.ends_with("rb") || t.ends_with('k') {
        let p = t
            .trim_start_matches("rp")
            .trim_end_matches("rb")
            .trim_end_matches('k')
            .replace(',', ".");
        if let Ok(v) = p.parse::<f64>()
            && v > 0.0
        {
            return Some(((v * 1000.0).round() as u64, 1));
        }
    }
    let clean = t.trim_start_matches("rp").replace(['.', ','], "");
    if let Ok(v) = clean.parse::<f64>()
        && v > 0.0
    {
        if let Some(next) = tokens.get(i + 1) {
            if matches!(next.as_str(), "ribu" | "rb" | "k") {
                return Some(((v * 1000.0).round() as u64, 2));
            }
            if matches!(next.as_str(), "juta" | "jt") {
                return Some(((v * 1_000_000.0).round() as u64, 2));
            }
        }
        // Raw rupiah amount like "rp2.000", "rp15.000", "15000", "2000"
        if has_rp || v >= 500.0 {
            return Some((v.round() as u64, 1));
        }
    }
    None
}

fn extract_numeric_constraints(tokens: &[String], aff: &str, out: &mut Vec<ConstraintSpec>) {
    let unit_words = ["lembar", "halaman", "slide", "hal", "item", "unit", "paket", "jam", "pcs", "buah"];
    let mut used_budget = false;
    let mut used_unit_price = false;
    let mut used_min_vol = false;
    let mut used_vol = false;

    for i in 0..tokens.len() {
        let t = tokens[i].as_str();

        // Discount percentage
        if matches!(t, "diskon" | "potongan" | "voucher" | "promo")
            && let Some(nxt) = tokens.get(i + 1)
            && let Ok(pct) = nxt.trim_end_matches('%').parse::<f32>()
            && pct > 0.0
            && pct < 100.0
        {
            out.push(ConstraintSpec::DiscountPercent(pct));
        }

        // Minimum volume: "minimal 10 lembar" / "min 10 lembar" / "minimum 5 halaman"
        if matches!(t, "min" | "minimal" | "minimum" | "sedikit")
            && let Some(nxt) = tokens.get(i + 1)
            && let Ok(v) = nxt.parse::<u64>()
            && v > 0
            && tokens.get(i + 2).is_some_and(|u| unit_words.contains(&u.as_str()))
            && !used_min_vol
        {
            out.push(ConstraintSpec::MinimumVolume(v));
            used_min_vol = true;
            continue;
        }

        // Requested volume: "<N> lembar/halaman/slide" not preceded by min/minimal/minimum/per
        if let Ok(v) = t.parse::<u64>()
            && v > 0
            && v < 10_000
            && tokens.get(i + 1).is_some_and(|u| unit_words.contains(&u.as_str()))
        {
            let prev = if i > 0 { tokens[i - 1].as_str() } else { "" };
            if !matches!(prev, "min" | "minimal" | "minimum" | "sedikit" | "per") && !used_vol {
                out.push(ConstraintSpec::VolumeCount(v));
                used_vol = true;
            }
        }

        // Money values: distinguish unit price ("Rp2.000 per lembar"), capital ("modal 10000"), and budget ("budget Rp15.000")
        if let Some((amt, span)) = parse_money_at(tokens, i) {
            let prev1 = if i > 0 { tokens[i - 1].as_str() } else { "" };
            let prev2 = if i > 1 { tokens[i - 2].as_str() } else { "" };
            // Skip duplicate parse on second token of "rp 15000"
            if prev1 == "rp" || prev1 == "idr" {
                continue;
            }
            let after1 = tokens.get(i + span).map(String::as_str).unwrap_or("");
            let after2 = tokens.get(i + span + 1).map(String::as_str).unwrap_or("");
            let is_per_unit = after1 == "per"
                || unit_words.contains(&after1)
                || (after1 == "per" && unit_words.contains(&after2));
            let is_capital = matches!(prev1, "modal" | "capital" | "saldo" | "ekuitas")
                || matches!(prev2, "modal" | "capital")
                || (aff.contains("modal") && (aff.contains("usd") || aff.contains("dolar") || aff.contains("risiko") || aff.contains("risk")));
            let is_budget_ctx = matches!(prev1, "budget" | "budgetku" | "anggaran" | "uang" | "uangku" | "dana" | "maksimal" | "sekitar" | "punya" | "cuma" | "hanya")
                || matches!(prev2, "budget" | "budgetku" | "anggaran" | "uang" | "uangku" | "dana");

            if is_per_unit && !used_unit_price {
                out.push(ConstraintSpec::UnitPriceIdr(amt));
                used_unit_price = true;
            } else if is_capital {
                out.push(ConstraintSpec::CapitalAmount(amt as f64));
            } else if (is_budget_ctx || !used_budget) && !is_per_unit {
                // If already had a budget and this explicitly says budget/uang/dana, replace it
                if is_budget_ctx && used_budget {
                    out.retain(|c| !matches!(c, ConstraintSpec::BudgetIdr(_)));
                }
                if !used_budget || is_budget_ctx {
                    out.push(ConstraintSpec::BudgetIdr(amt));
                    used_budget = true;
                }
            }
        }
    }
}

fn detect_user_style(raw: &str, tokens: &[String]) -> UserStyle {
    let low = raw.to_lowercase();
    let formal_hits = tokens
        .iter()
        .filter(|t| matches!(t.as_str(), "saya" | "anda" | "mohon" | "bagaimana" | "apakah" | "terima" | "kasih" | "selamat" | "permisi" | "tolong"))
        .count();
    let casual_hits = tokens
        .iter()
        .filter(|t| matches!(t.as_str(), "aku" | "kak" | "min" | "dong" | "nih" | "sih" | "banget" | "gak" | "wkwk" | "haha" | "hehe" | "sip" | "bro" | "gan" | "ya"))
        .count()
        + usize::from(low.contains("gk") || low.contains("yg") || low.contains("gmn") || low.contains("brp"));
    if formal_hits >= 2 && formal_hits > casual_hits {
        UserStyle::Formal
    } else if casual_hits >= 1 {
        UserStyle::Casual
    } else {
        UserStyle::Neutral
    }
}

fn detect_emotional_tone(raw: &str, norm: &str, tokens: &[String]) -> EmotionalTone {
    let low = raw.trim().to_lowercase();
    if low.contains(":)") || low.contains(":d") || low.contains("^^")
        || tokens.iter().any(|t| matches!(t.as_str(), "hehe" | "haha" | "wkwk" | "wkwkwk" | "makasih" | "keren" | "bagus" | "mantap"))
    {
        return EmotionalTone::Positive;
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "mahal" | "kemahalan" | "kurangin" | "nego"))
        || norm.contains("bisa kurang")
        || norm.contains("budget terbatas")
        || norm.contains("dana terbatas")
        || norm.contains("dana mepet")
        || norm.contains("uang terbatas")
    {
        return EmotionalTone::PriceSensitive;
    }
    if norm.contains("ngerti tidak sih")
        || low.contains("ngerti gak sih")
        || norm.contains("kok gitu")
        || norm.contains("tidak nyambung")
        || norm.contains("salah terus")
        || norm.contains("kecewa")
        || norm.contains("lama banget")
        || norm.contains("marah")
        || norm.contains("kesal")
    {
        return EmotionalTone::Frustrated;
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "mendadak" | "mepet" | "urgent" | "kilat" | "darurat"))
        || norm.contains("besok pagi")
        || norm.contains("malam ini")
    {
        return EmotionalTone::Urgent;
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "hmm" | "hmmm" | "ee" | "anu" | "bingung" | "ragu"))
        || norm.contains("sebentar")
    {
        return EmotionalTone::Hesitant;
    }
    EmotionalTone::Neutral
}

fn detect_reference_target(norm: &str, tokens: &[String]) -> Option<ReferenceTarget> {
    if norm.contains("yang pertama") || tokens.iter().any(|t| t == "pertama") {
        Some(ReferenceTarget::FirstEntity)
    } else if norm.contains("yang kedua") || tokens.iter().any(|t| t == "kedua" || t == "satunya") {
        Some(ReferenceTarget::SecondEntity)
    } else if norm.contains("yang murah") || norm.contains("yang paling murah") || norm.contains("yang termurah") {
        Some(ReferenceTarget::CheapestEntity)
    } else if tokens.iter().any(|t| matches!(t.as_str(), "semuanya" | "keduanya" | "totalnya")) {
        Some(ReferenceTarget::AllMentioned)
    } else if norm.contains("yang sebelumnya") || norm.contains("yang tadi") {
        Some(ReferenceTarget::PreviousTopic)
    } else if tokens.iter().any(|t| matches!(t.as_str(), "itu" | "tadi" | "tersebut" | "barusan" | "dia")) {
        Some(ReferenceTarget::LastEntity)
    } else {
        None
    }
}

fn detect_english_dominant(raw: &str) -> bool {
    let low = raw.to_lowercase();
    let en_markers = [
        "how", "what", "can", "does", "please", "which", "where", "why", "who",
        "my", "your", "the", "this", "is", "are", "without", "with", "show", "give",
    ];
    let hits = low
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| en_markers.contains(w))
        .count();
    hits >= 2
}

fn detect_dialogue_act_hint(
    raw: &str,
    norm: &str,
    tokens: &[String],
    has_entities: bool,
    is_topic_switch: bool,
    is_self_correction: bool,
    is_question: bool,
) -> Option<DialogueAct> {
    let low = raw.trim().to_lowercase();
    let len = tokens.len();

    // Emoticon / friendly laugh reaction (e.g. ":)", ":D", "hehe")
    if (low == ":)" || low == ":d" || low == ":-)" || low == "^^")
        || (tokens.iter().any(|t| matches!(t.as_str(), "wkwk" | "wkwkwk" | "haha" | "hahaha" | "hehe" | "ngakak" | "lucu" | "becanda")) && !has_entities)
    {
        return Some(DialogueAct::Humor);
    }
    if is_topic_switch {
        return Some(DialogueAct::TopicTransition);
    }
    if is_self_correction
        || norm.contains("bukan itu")
        || norm.contains("salah paham")
        || norm.contains("keliru")
        || (norm.contains("maksud") && tokens.iter().any(|t| matches!(t.as_str(), "bukan" | "salah")))
    {
        return Some(DialogueAct::Correction);
    }
    if norm.contains("ngerti tidak sih")
        || norm.contains("tidak nyambung")
        || norm.contains("salah terus")
        || norm.contains("kecewa")
        || norm.contains("kok bingung")
        || low.contains("ngerti gak sih")
        || low.contains("nyambung gak")
    {
        return Some(DialogueAct::Complaint);
    }
    // Continuation / reaction follow-up cues ("iya terus?", "terus?", "kok gitu?", "yang tadi itu")
    if !has_entities
        && len <= 5
        && (norm.contains("iya terus")
            || norm == "terus"
            || norm.contains("lanjut gimana")
            || norm.contains("yang tadi")
            || norm.contains("kok gitu")
            || norm.contains("kenapa begitu"))
    {
        return Some(if norm.contains("kok gitu") || norm.contains("kenapa begitu") {
            DialogueAct::Clarification
        } else {
            DialogueAct::FollowUpQuestion
        });
    }
    // Price sensitivity / negotiation ("mahal juga ya", "bisa kurang?")
    if tokens.iter().any(|t| matches!(t.as_str(), "mahal" | "kemahalan" | "kurangin" | "nego"))
        || norm.contains("bisa kurang")
    {
        return Some(DialogueAct::InformationRequest);
    }
    if (tokens.iter().any(|t| matches!(t.as_str(), "makasih" | "thanks" | "makasi" | "terimakasih"))
        || norm.contains("terima kasih"))
        && !is_question
        && !has_entities
    {
        return Some(DialogueAct::Gratitude);
    }
    if (norm.contains("sampai jumpa")
        || norm.contains("itu saja dulu")
        || norm.contains("sudah cukup")
        || tokens.iter().any(|t| matches!(t.as_str(), "bye" | "dadah" | "pamit")))
        && !is_question
    {
        return Some(DialogueAct::ConversationClosure);
    }
    if !has_entities
        && !is_question
        && len <= 6
        && (tokens.iter().any(|t| matches!(t.as_str(), "hmm" | "hmmm" | "anu" | "ee" | "eee" | "ehh"))
            || norm.contains("tunggu sebentar")
            || (tokens.iter().any(|t| t == "sebentar") && len <= 4))
    {
        return Some(DialogueAct::Hesitation);
    }
    if !has_entities
        && !is_question
        && len <= 5
        && tokens.iter().any(|t| matches!(t.as_str(), "ok" | "oke" | "okey" | "sip" | "siap" | "paham" | "mengerti" | "baik" | "noted" | "oh" | "oo" | "ooo"))
        && !tokens.iter().any(|t| matches!(t.as_str(), "tidak" | "bukan" | "jangan"))
    {
        return Some(DialogueAct::Acknowledgement);
    }
    if !has_entities
        && !is_question
        && len <= 4
        && tokens.iter().any(|t| matches!(t.as_str(), "iya" | "ya" | "betul" | "benar" | "yup" | "setuju" | "lanjut"))
    {
        return Some(DialogueAct::Confirmation);
    }
    if !has_entities
        && !is_question
        && len <= 5
        && (norm.contains("tidak usah") || norm.contains("batal saja") || norm.contains("skip dulu") || norm == "tidak" || norm == "bukan")
    {
        return Some(DialogueAct::Rejection);
    }
    if !has_entities
        && len <= 4
        && tokens.iter().any(|t| matches!(t.as_str(), "halo" | "hai" | "pagi" | "siang" | "sore" | "malam" | "assalamualaikum" | "permisi"))
    {
        return Some(DialogueAct::Greeting);
    }
    if !has_entities
        && (norm.contains("mau makan")
            || norm.contains("lapar")
            || norm.contains("capek")
            || norm.contains("lelah")
            || norm.contains("bosan")
            || norm.contains("mager")
            || norm.contains("apa kabar"))
    {
        return Some(DialogueAct::SmallTalk);
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "tolong" | "bantu" | "buatkan" | "hitung" | "cek" | "bandingkan" | "tampilkan" | "sambungkan")) {
        return Some(DialogueAct::ActionRequest);
    }
    if is_question {
        return Some(DialogueAct::InformationRequest);
    }
    None
}

fn parse_temporal(aff: &str, tokens: &[String]) -> Option<TemporalRef> {
    for (i, t) in tokens.iter().enumerate() {
        if let Ok(n) = t.parse::<u32>()
            && let Some(u) = tokens.get(i + 1)
        {
            if u == "hari" && tokens.get(i + 2).is_some_and(|x| x == "lalu") {
                return Some(TemporalRef::DaysAgo(n));
            }
            if u == "minggu" && tokens.get(i + 2).is_some_and(|x| x == "lalu") {
                return Some(TemporalRef::DaysAgo(n * 7));
            }
            if u == "bulan" && tokens.get(i + 2).is_some_and(|x| x == "lalu") {
                return Some(TemporalRef::DaysAgo(n * 30));
            }
        }
    }
    if aff.contains("sebulan lalu") {
        Some(TemporalRef::DaysAgo(30))
    } else if aff.contains("minggu lalu") || aff.contains("seminggu lalu") {
        Some(TemporalRef::DaysAgo(7))
    } else if aff.contains("besok pagi") {
        Some(TemporalRef::TomorrowMorning)
    } else if aff.contains("besok") || aff.contains("tomorrow") {
        Some(TemporalRef::Tomorrow)
    } else if aff.contains("tengah malam") || aff.contains("malam ini") || aff.contains("jam 11") || aff.contains("jam 2") {
        Some(TemporalRef::NightHours)
    } else if aff.contains("hari minggu") || aff.contains("weekend") || aff.contains("akhir pekan") {
        Some(TemporalRef::Weekend)
    } else if aff.contains("minggu depan") {
        Some(TemporalRef::NextWeek)
    } else if aff.contains("sekarang") {
        Some(TemporalRef::Now)
    } else if aff.contains("hari ini") {
        Some(TemporalRef::Today)
    } else {
        None
    }
}

/// Builds a typed `SemanticFrame` (Semantic IR) from raw user text via computational linguistics analysis.
pub fn parse_semantic_frame(raw: &str) -> SemanticFrame {
    let (normalized_text, all_tokens, _all_stems) = normalize_tokens(raw);
    let clauses = split_clauses(raw);

    let mut aff_parts: Vec<&str> = Vec::new();
    let mut aff_tokens: Vec<String> = Vec::new();
    for cl in &clauses {
        if cl.polarity != ClausePolarity::Negated {
            aff_parts.push(&cl.normalized_span);
            aff_tokens.extend(cl.tokens.iter().cloned());
        }
    }
    if aff_parts.is_empty() {
        aff_parts.push(&normalized_text);
        aff_tokens.extend(all_tokens.iter().cloned());
    }
    let affirmative_text = aff_parts.join(" ");

    let mut entities: Vec<EntityRef> = Vec::new();
    let push_ent = |list: &mut Vec<EntityRef>, kind: EntityKind, val: &str, negated: bool| {
        if !list.iter().any(|e| e.kind == kind && e.value == val) {
            list.push(EntityRef {
                kind,
                value: val.to_string(),
                negated,
            });
        }
    };

    for cl in &clauses {
        let neg = cl.polarity == ClausePolarity::Negated;
        let t = &cl.tokens;
        let txt = &cl.normalized_span;
        if t.iter().any(|w| w == "makalah" || w == "paper") {
            push_ent(&mut entities, EntityKind::JokiService, "makalah", neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "ppt" | "powerpoint" | "presentasi" | "slide")) {
            push_ent(&mut entities, EntityKind::JokiService, "ppt", neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "poster" | "flyer" | "infografis")) {
            push_ent(&mut entities, EntityKind::JokiService, "poster", neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "cv" | "resume")) {
            push_ent(&mut entities, EntityKind::JokiService, "pembuatan-cv", neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "editing" | "proofreading" | "typo" | "ejaan" | "perapian" | "rapikan")) {
            push_ent(&mut entities, EntityKind::JokiService, "editing", neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "parafrase" | "paraphrase")) {
            push_ent(&mut entities, EntityKind::JokiService, "parafrase", neg);
        }
        if txt.contains("olah data kualitatif") || t.iter().any(|w| matches!(w.as_str(), "nvivo" | "kualitatif")) {
            push_ent(&mut entities, EntityKind::JokiService, "olah-data-kualitatif", neg);
        }
        if txt.contains("olah data kuantitatif") || t.iter().any(|w| matches!(w.as_str(), "spss" | "smartpls" | "kuantitatif" | "statistik")) {
            push_ent(&mut entities, EntityKind::JokiService, "olah-data-kuantitatif", neg);
        }
        if txt.contains("konversi artikel") {
            push_ent(&mut entities, EntityKind::JokiService, "konversi-artikel", neg);
        }
        if t.iter().any(|w| w == "laporan") || txt.contains("praktikum") || txt.contains("magang") || txt.contains("kkn") {
            push_ent(&mut entities, EntityKind::JokiService, "laporan", neg);
        }
        if txt.contains("mini riset") {
            push_ent(&mut entities, EntityKind::JokiService, "mini-riset", neg);
        }
        if txt.contains("proposal skripsi") {
            push_ent(&mut entities, EntityKind::JokiService, "proposal-skripsi", neg);
        } else if txt.contains("proposal tesis") {
            push_ent(&mut entities, EntityKind::JokiService, "proposal-tesis", neg);
        } else if txt.contains("bab 4") {
            push_ent(&mut entities, EntityKind::JokiService, "skripsi-bab-4", neg);
        } else if txt.contains("bab 5") {
            push_ent(&mut entities, EntityKind::JokiService, "skripsi-bab-5", neg);
        } else if t.iter().any(|w| w == "skripsi") || txt.contains("tugas akhir") {
            push_ent(&mut entities, EntityKind::JokiService, "skripsi", neg);
        }
        if txt.contains("systematic literature review") || t.iter().any(|w| matches!(w.as_str(), "slr" | "prisma")) {
            push_ent(&mut entities, EntityKind::JokiService, "systematic-literature-review", neg);
        }
        if txt.contains("artikel jurnal") {
            push_ent(&mut entities, EntityKind::JokiService, "artikel-jurnal", neg);
        } else {
            if t.iter().any(|w| matches!(w.as_str(), "artikel" | "esai" | "essay")) {
                push_ent(&mut entities, EntityKind::JokiService, "artikel", neg);
            }
            if t.iter().any(|w| w == "jurnal") && !txt.contains("trading") {
                push_ent(&mut entities, EntityKind::JokiService, "jurnal", neg);
            }
        }
        if t.iter().any(|w| matches!(w.as_str(), "turnitin" | "similarity" | "plagiasi" | "plagiarisme" | "kemiripan")) {
            push_ent(&mut entities, EntityKind::JokiService, "turnitin", neg);
        }
        if t.iter().any(|w| w == "gemini") {
            push_ent(&mut entities, EntityKind::JokiDigitalProduct, "gemini-pro-18-bulan", neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "metodologi" | "disertasi")) {
            let val = t.iter().find(|w| matches!(w.as_str(), "metodologi" | "disertasi")).unwrap();
            push_ent(&mut entities, EntityKind::JokiUnlistedService, val, neg);
        }
        if t.iter().any(|w| matches!(w.as_str(), "coding" | "ngoding" | "flutter" | "golang" | "python" | "aplikasi")) {
            push_ent(&mut entities, EntityKind::JokiUnlistedService, "pemrograman", neg);
        }
        // Trading Entities (explicitly immune to casual "lemah"/"sepi" confusion)
        if t.iter().any(|w| w == "london") {
            push_ent(&mut entities, EntityKind::TradingSession, "LONDON", neg);
        }
        if txt.contains("new york") || t.iter().any(|w| w == "ny" || w == "newyork") {
            push_ent(&mut entities, EntityKind::TradingSession, "NEW_YORK", neg);
        }
        if t.iter().any(|w| w == "asia") {
            push_ent(&mut entities, EntityKind::TradingSession, "ASIA", neg);
        }
        for pair in ["xauusd", "eurusd", "gbpusd", "usdjpy", "btcusd"] {
            if t.iter().any(|w| w == pair) {
                push_ent(&mut entities, EntityKind::TradingPair, &pair.to_uppercase(), neg);
            }
        }
        if t.iter().any(|w| matches!(w.as_str(), "drawdown" | "profit" | "expectancy" | "winrate" | "roi" | "lot" | "leverage" | "margin" | "ekuitas" | "streak"))
            || txt.contains("profit factor")
            || txt.contains("win rate")
        {
            push_ent(&mut entities, EntityKind::TradingMetric, "portfolio_metrics", neg);
        }
        if t.iter().any(|w| w == "admin" || w == "cs")
            || (t.iter().any(|w| w == "min")
                && t.iter().any(|w| {
                    matches!(
                        w.as_str(),
                        "hubungi"
                            | "kontak"
                            | "nomor"
                            | "wa"
                            | "whatsapp"
                            | "bicara"
                            | "sambung"
                            | "balas"
                            | "aktif"
                            | "jam"
                            | "operasional"
                            | "pintar"
                            | "unggul"
                            | "ai"
                            | "bot"
                            | "manusia"
                            | "minggu"
                            | "malam"
                            | "wib"
                    )
                }))
        {
            push_ent(&mut entities, EntityKind::AdminStaff, "admin", neg);
        }
    }

    // Order ID
    for w in raw.split_whitespace() {
        let up = w.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_uppercase();
        if (up.starts_with("NUG") || up.starts_with("SPCL")) && up.len() >= 6 {
            push_ent(&mut entities, EntityKind::OrderCode, &up, false);
        }
    }

    // Unknown / garbled tokens
    let mut unknown_tokens = Vec::new();
    for tok in &all_tokens {
        if is_unknown_garbled_token(tok) {
            unknown_tokens.push(tok.clone());
            push_ent(&mut entities, EntityKind::UnknownTerm, tok, false);
        }
    }

    // Constraints & Comparative Targets
    let mut constraints: Vec<ConstraintSpec> = Vec::new();
    if affirmative_text.contains("setengah")
        || affirmative_text.contains("separuh")
        || affirmative_text.contains("50%")
        || all_tokens.iter().any(|t| t == "dp")
        || affirmative_text.contains("uang muka")
        || affirmative_text.contains("down payment")
    {
        constraints.push(ConstraintSpec::PaymentFraction(0.5));
    }
    extract_numeric_constraints(&all_tokens, &affirmative_text, &mut constraints);
    for (i, t) in all_tokens.iter().enumerate() {
        if t.ends_with('%') && let Ok(pct) = t.trim_end_matches('%').parse::<f32>() && (affirmative_text.contains("risiko") || affirmative_text.contains("risk")) {
            constraints.push(ConstraintSpec::RiskPercent(pct));
        } else if t == "persen" && i > 0 && let Ok(pct) = all_tokens[i - 1].parse::<f32>() && (affirmative_text.contains("risiko") || affirmative_text.contains("risk")) {
            constraints.push(ConstraintSpec::RiskPercent(pct));
        }
    }
    let sessions: Vec<String> = entities
        .iter()
        .filter(|e| !e.negated && e.kind == EntityKind::TradingSession)
        .map(|e| e.value.clone())
        .collect();
    let is_comparative = affirmative_text.contains("bandingkan")
        || affirmative_text.contains("perbandingan")
        || all_tokens.iter().any(|t| t == "vs")
        || sessions.len() >= 2;
    if sessions.len() >= 2 {
        constraints.push(ConstraintSpec::CompareTargets(sessions));
    }
    if affirmative_text.contains("paling menguntungkan")
        || affirmative_text.contains("paling bagus")
        || affirmative_text.contains("terbaik")
        || affirmative_text.contains("paling tinggi")
        || affirmative_text.contains("paling pintar")
        || (affirmative_text.contains("admin") && (affirmative_text.contains("pintar") || affirmative_text.contains("unggul")))
    {
        let kind = if affirmative_text.contains("pair") || affirmative_text.contains("aset") || affirmative_text.contains("instrumen") {
            "pair"
        } else if affirmative_text.contains("admin") {
            "admin"
        } else {
            "session"
        };
        constraints.push(ConstraintSpec::SelectExtremum {
            target_kind: kind.to_string(),
            want_best: true,
        });
    }
    if affirmative_text.contains("paling lemah")
        || affirmative_text.contains("terburuk")
        || affirmative_text.contains("paling rugi")
        || affirmative_text.contains("paling rendah")
    {
        let kind = if affirmative_text.contains("pair") || affirmative_text.contains("aset") || affirmative_text.contains("instrumen") {
            "pair"
        } else {
            "session"
        };
        constraints.push(ConstraintSpec::SelectExtremum {
            target_kind: kind.to_string(),
            want_best: false,
        });
    }
    if affirmative_text.contains("tanpa login")
        || affirmative_text.contains("tanpa akun")
        || affirmative_text.contains("tamu")
        || (affirmative_text.contains("tanpa")
            && all_tokens
                .iter()
                .any(|t| matches!(t.as_str(), "akun" | "login" | "daftar" | "registrasi" | "mendaftar" | "mendaftarkan")))
    {
        constraints.push(ConstraintSpec::RequireWithoutLogin);
    }

    let temporal = parse_temporal(&affirmative_text, &all_tokens);

    let is_topic_switch = affirmative_text.contains("tanya yang lain")
        || affirmative_text.contains("sesuatu yang lain")
        || affirmative_text.contains("sesuatu lain")
        || affirmative_text.contains("ganti topik")
        || affirmative_text.contains("pindah topik")
        || affirmative_text.contains("topik lain")
        || affirmative_text.contains("hal lain")
        || affirmative_text.contains("bahas yang lain")
        || (all_tokens.len() <= 8 && affirmative_text.contains("sebentar") && (affirmative_text.contains("tanya") || affirmative_text.contains("mau")));
    let is_self_correction = raw.to_lowercase().contains("eh salah")
        || normalized_text.contains("tidak jadi")
        || normalized_text.contains("maksud aku");
    let refers_to_prior_turn = all_tokens
        .iter()
        .any(|t| matches!(t.as_str(), "tadi" | "barusan" | "tersebut" | "sebelumnya"))
        || (entities.is_empty()
            && unknown_tokens.is_empty()
            && all_tokens.len() <= 5
            && (affirmative_text.contains("berapa lama") || affirmative_text.contains("kalau") || temporal.is_some()));

    let is_question = raw.contains('?')
        || all_tokens
            .iter()
            .any(|t| matches!(t.as_str(), "apa" | "berapa" | "siapa" | "kapan" | "dimana" | "gimana" | "apakah" | "bisa" | "cukup"));
    let is_hypothetical = all_tokens
        .iter()
        .any(|t| matches!(t.as_str(), "kalau" | "jika" | "misal" | "misalkan" | "andaikan" | "seandainya" | "if"));
    let has_domain_entities = entities
        .iter()
        .any(|e| !matches!(e.kind, EntityKind::UnknownTerm | EntityKind::AdminStaff));
    let hint_dialogue_act = detect_dialogue_act_hint(
        raw,
        &normalized_text,
        &all_tokens,
        has_domain_entities || !constraints.is_empty(),
        is_topic_switch,
        is_self_correction,
        is_question,
    );
    let style = Some(detect_user_style(raw, &all_tokens));

    let emotional_tone = Some(detect_emotional_tone(raw, &normalized_text, &all_tokens));
    let reference_target = detect_reference_target(&normalized_text, &all_tokens);
    let is_english_dominant = detect_english_dominant(raw);
    let refers_to_prior_turn = refers_to_prior_turn || reference_target.is_some();

    let discourse = DiscourseSignal {
        is_topic_switch,
        is_self_correction,
        refers_to_prior_turn,
        is_comparative,
        is_question,
        suppress_escalation: all_tokens.iter().any(|t| t == "cuma" || t == "hanya")
            && (affirmative_text.contains("tanya") || affirmative_text.contains("nanya")),
        is_hypothetical,
        is_english_dominant,
        style,
        emotional_tone,
        reference_target,
        hint_dialogue_act,
    };

    // Structural Subject / Predicate / Object approximation
    let subject = entities
        .iter()
        .find(|e| !e.negated)
        .map(|e| e.value.clone())
        .or_else(|| {
            if all_tokens.iter().any(|t| matches!(t.as_str(), "aku" | "saya")) {
                Some("customer".to_string())
            } else {
                None
            }
        });
    let predicate = if is_comparative {
        Some("compare".into())
    } else if constraints.iter().any(|c| matches!(c, ConstraintSpec::PaymentFraction(_))) {
        Some("partial_payment_inquiry".into())
    } else if discourse.is_topic_switch {
        Some("switch_topic".into())
    } else if affirmative_text.contains("berapa") || affirmative_text.contains("harga") || affirmative_text.contains("tarif") {
        Some("query_value".into())
    } else if affirmative_text.contains("mulai") || affirmative_text.contains("bisa") {
        Some("check_eligibility".into())
    } else {
        None
    };
    let object = entities
        .iter()
        .filter(|e| !e.negated)
        .nth(1)
        .map(|e| e.value.clone())
        .or_else(|| temporal.as_ref().map(|t| format!("{t:?}")));

    // Missing slots for downstream backward-chaining / clarification
    let mut missing_slots = Vec::new();
    let has_service = entities.iter().any(|e| !e.negated && matches!(e.kind, EntityKind::JokiService | EntityKind::JokiUnlistedService));
    if constraints.iter().any(|c| matches!(c, ConstraintSpec::PaymentFraction(_))) && temporal.is_some() && !has_service {
        missing_slots.push("service_type".to_string());
    }
    if entities.iter().any(|e| !e.negated && e.kind == EntityKind::JokiDigitalProduct) && temporal.is_none() && affirmative_text.contains("garansi") {
        missing_slots.push("purchase_date".to_string());
    }

    let mut lexical_hint_intents = Vec::new();
    if constraints.iter().any(|c| matches!(c, ConstraintSpec::PaymentFraction(_))) {
        lexical_hint_intents.push(CognitiveIntent::JokiPaymentPolicy);
        if temporal.is_some() {
            lexical_hint_intents.push(CognitiveIntent::JokiAvailability);
        }
    }

    SemanticFrame {
        raw_text: raw.to_string(),
        normalized_text,
        affirmative_text,
        clauses,
        subject,
        predicate,
        object,
        entities,
        temporal,
        constraints,
        discourse,
        missing_slots,
        unknown_tokens,
        lexical_hint_intents,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_compound_payment_fraction_and_missing_service_slot() {
        let f = parse_semantic_frame("Kalau aku bayar setengah sekarang, tugasnya bisa mulai besok?");
        assert!(f.constraints.contains(&ConstraintSpec::PaymentFraction(0.5)));
        assert_eq!(f.temporal, Some(TemporalRef::Tomorrow));
        assert!(f.missing_slots.contains(&"service_type".to_string()));
        assert!(f.lexical_hint_intents.contains(&CognitiveIntent::JokiPaymentPolicy));
        assert!(f.lexical_hint_intents.contains(&CognitiveIntent::JokiAvailability));
    }

    #[test]
    fn preserves_trading_pair_lemah_without_fatigue_misclassification() {
        let f = parse_semantic_frame("Pair mana yang paling menguntungkan dan paling lemah?");
        assert!(f.constraints.contains(&ConstraintSpec::SelectExtremum {
            target_kind: "pair".into(),
            want_best: false,
        }));
        assert!(!f.normalized_text.contains("lelah"));
    }

    #[test]
    fn extracts_comparative_three_trading_sessions() {
        let f = parse_semantic_frame("Bandingkan performa sesi London, New York, dan Asia.");
        assert!(f.discourse.is_comparative);
        assert!(f.constraints.contains(&ConstraintSpec::CompareTargets(vec![
            "LONDON".into(),
            "NEW_YORK".into(),
            "ASIA".into(),
        ])));
    }

    #[test]
    fn flags_unknown_garbled_tokens() {
        let f = parse_semantic_frame("klo xzqptrm yg kemaren gmn kak?");
        assert!(f.unknown_tokens.iter().any(|t| t == "xzqptrm"));
    }
}
