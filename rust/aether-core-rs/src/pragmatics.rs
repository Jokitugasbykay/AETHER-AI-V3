#![forbid(unsafe_code)]

use crate::knowledge::{
    ADMIN_HOURS_WIB, ADMIN_WHATSAPPS, OFFICIAL_SERVICES, OFFICIAL_WEBSITE, find_affordable_services,
    find_service, find_unlisted,
};
use crate::negation::NegationAnalysis;
use crate::neural::NeuralPrediction;
use crate::normalizer::{NormalizedText, stem_indonesian};
use crate::policy::build_escalation_summary;
use crate::security::{ThreatAssessment, ThreatType};
use crate::types::{
    BusinessCategory, ConversationMemory, CustomerIntent, CustomerSentiment, CustomerTone,
    EscalationSummary, ExtractedEntities, QuestionFocus,
};

fn format_idr(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    format!("Rp{}", out.chars().rev().collect::<String>())
}

fn admin_wa_list() -> String {
    ADMIN_WHATSAPPS
        .iter()
        .map(|w| format!("- {w}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn tokens_has_any(tokens: &[String], stems: &[String], needles: &[&str]) -> bool {
    needles.iter().any(|&nd| {
        let nd_stem = stem_indonesian(nd);
        tokens.iter().any(|t| t == nd) || stems.iter().any(|st| st == &nd_stem || st == nd)
    })
}

fn text_has_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|&nd| text.contains(nd))
}

fn has_tanpa_modifier(tokens: &[String], targets: &[&str]) -> bool {
    for (i, t) in tokens.iter().enumerate() {
        if matches!(t.as_str(), "tanpa" | "without") {
            for tok in tokens.iter().skip(i + 1).take(3) {
                if targets.contains(&tok.as_str()) {
                    return true;
                }
            }
        }
    }
    false
}

fn detect_service_from_tokens(tokens: &[String], stems: &[String], text: &str) -> Option<&'static str> {
    // Respect strict service distinctions (Turnitin != Proofreading, Skripsi != Makalah, Jurnal != Artikel)
    if tokens_has_any(tokens, stems, &["gemini"]) && !has_tanpa_modifier(tokens, &["gemini"]) {
        return Some("gemini-pro-18-bulan");
    }
    if (tokens_has_any(
        tokens,
        stems,
        &["turnitin", "similarity", "plagiasi", "plagiarisme", "kemiripan"],
    ) || tokens.iter().any(|t| t == "kesamaan"))
        && !has_tanpa_modifier(tokens, &["turnitin", "similarity", "plagiasi"])
    {
        return Some("turnitin");
    }
    if (tokens_has_any(
        tokens,
        stems,
        &["proofreading", "editing", "typo", "ejaan", "perapian", "rapikan", "rapihin", "benerin", "sunting"],
    ) || text_has_any(text, &["salah ketik", "daftar pustaka acak", "berantakan"])
        || (tokens.iter().any(|t| t == "edit")
            && text_has_any(text, &["karya ilmiah", "naskah", "kalimat", "ejaan", "typo", "proofread", "artikel"])))
        && (text_has_any(text, &["naskah", "karya ilmiah", "kalimat", "ejaan", "typo", "tata bahasa", "draft", "draf", "format", "proofread", "editing", "perapian", "berantakan", "salah ketik"])
            || !text_has_any(text, &["skripsi", "makalah", "ppt"]))
        && !text_has_any(text, &["skripsi", "ppt"])
    {
        return Some("editing");
    }
    if tokens_has_any(tokens, stems, &["skripsi"]) || text.contains("tugas akhir") {
        // Guard: "naskah tugas akhir" asking about proofreading/editing -> editing
        if (tokens_has_any(tokens, stems, &["proofreading", "editing", "typo", "ejaan"])
            || text.contains("edit karya ilmiah"))
            && !text.contains("bantuan skripsi")
            && !text.contains("paket skripsi")
        {
            return Some("editing");
        }
        return Some("skripsi");
    }
    if tokens_has_any(tokens, stems, &["ppt", "powerpoint", "presentasi", "slide", "slides", "salindia"])
        || (tokens_has_any(tokens, stems, &["desain"])
            && text_has_any(text, &["seminar", "sempro", "tampilan"])
            && !tokens_has_any(tokens, stems, &["poster", "flyer", "banner", "infografis"]))
    {
        return Some("ppt");
    }
    if tokens_has_any(tokens, stems, &["poster", "flyer", "banner", "infografis"]) {
        return Some("poster");
    }
    if tokens_has_any(tokens, stems, &["cv", "resume"])
        || text.contains("curriculum vitae")
        || text.contains("riwayat hidup")
    {
        return Some("pembuatan-cv");
    }
    if tokens_has_any(tokens, stems, &["jurnal"]) && !text.contains("artikel") {
        return Some("jurnal");
    }
    if tokens_has_any(tokens, stems, &["makalah", "paper"]) {
        return Some("makalah");
    }
    if tokens_has_any(tokens, stems, &["artikel", "esai", "essay"]) {
        return Some("artikel");
    }
    None
}

fn detect_unlisted_from_text(tokens: &[String], stems: &[String], text: &str) -> Option<&'static str> {
    if tokens_has_any(tokens, stems, &["metodologi", "kualitatif", "kuantitatif"])
        || text.contains("metode penelitian")
    {
        return Some("metodologi");
    }
    if tokens_has_any(tokens, stems, &["slr", "prisma"]) || text.contains("systematic literature review") {
        return Some("slr");
    }
    if tokens_has_any(tokens, stems, &["spss", "statistik", "regresi", "kuesioner", "validitas"])
        || text.contains("olah data")
        || text.contains("analisis data")
    {
        return Some("statistik");
    }
    if tokens_has_any(tokens, stems, &["tesis", "thesis", "pascasarjana", "s2"]) {
        return Some("tesis");
    }
    if tokens_has_any(tokens, stems, &["translate", "terjemah", "translation"])
        || text.contains("diterjemahkan")
    {
        return Some("penerjemahan");
    }
    if tokens_has_any(tokens, stems, &["coding", "ngoding", "kodingan", "pemrograman", "programming", "python", "react", "aplikasi"])
        || text.contains("bikin web")
        || text.contains("buat web")
        || text.contains("jasa website")
    {
        return Some("pemrograman");
    }
    None
}

fn parse_budget_idr(raw: &str, norm_text: &str) -> Option<u64> {
    let tokens: Vec<&str> = norm_text.split_whitespace().collect();
    for i in 0..tokens.len() {
        let clean_num = tokens[i].trim_start_matches("rp").replace(',', ".");
        if let Ok(val) = clean_num.parse::<f64>()
            && let Some(next) = tokens.get(i + 1)
        {
            if matches!(*next, "ribu" | "rb" | "k") {
                return Some((val * 1000.0).round() as u64);
            }
            if matches!(*next, "juta" | "jt") {
                return Some((val * 1_000_000.0).round() as u64);
            }
        }
        if tokens[i].ends_with("rb") || tokens[i].ends_with('k') {
            let num_part = tokens[i].trim_end_matches("rb").trim_end_matches('k');
            if let Ok(val) = num_part.parse::<f64>() {
                return Some((val * 1000.0).round() as u64);
            }
        }
        if tokens[i].ends_with("jt") {
            let num_part = tokens[i].trim_end_matches("jt");
            if let Ok(val) = num_part.parse::<f64>() {
                return Some((val * 1_000_000.0).round() as u64);
            }
        }
    }
    // Check explicit Rp amount like Rp15.000
    let low = raw.to_lowercase();
    if let Some(pos) = low.find("rp") {
        let after = low[pos + 2..].trim_start_matches(['.', ' ']);
        let num_str: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .filter(|c| c.is_ascii_digit())
            .collect();
        if let Ok(v) = num_str.parse::<u64>()
            && v >= 1000
        {
            return Some(v);
        }
    }
    None
}

fn parse_volume(norm_text: &str) -> (Option<String>, Option<u64>) {
    let words: Vec<&str> = norm_text.split_whitespace().collect();
    for w in words.windows(2) {
        if let Ok(n) = w[0].parse::<u64>()
            && matches!(
                w[1],
                "halaman" | "hal" | "lembar" | "slide" | "slides" | "bab" | "kata" | "file"
            )
        {
            return (Some(format!("{n} {}", w[1])), Some(n));
        }
    }
    (None, None)
}

fn parse_purchase_age(norm_text: &str) -> (Option<u32>, Option<String>) {
    if norm_text.contains("hari ini") || norm_text.contains("baru tadi") || norm_text.contains("barusan") {
        return (Some(0), Some("hari ini".into()));
    }
    if norm_text.contains("kemarin") || norm_text.contains("yesterday") {
        return (Some(1), Some("kemarin".into()));
    }
    let words: Vec<&str> = norm_text.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        if let Ok(n) = w.parse::<u32>()
            && i + 1 < words.len()
        {
            let unit = words[i + 1];
            let has_ago = words.get(i + 2).is_some_and(|nx| matches!(*nx, "lalu" | "yang" | "ago"))
                || words.get(i + 3).is_some_and(|nx| matches!(*nx, "lalu" | "ago"));
            let has_beli_ctx = norm_text.contains("beli") || norm_text.contains("pake") || norm_text.contains("pakai") || norm_text.contains("bought");
            if has_ago || has_beli_ctx {
                if unit == "hari" || unit == "days" {
                    return (Some(n), Some(format!("{n} hari lalu")));
                }
                if unit == "minggu" || unit == "weeks" {
                    return (Some(n * 7), Some(format!("{n} minggu lalu")));
                }
                if (unit == "bulan" || unit == "month" || unit == "months")
                    && !(n == 18 && words[..i].contains(&"gemini"))
                {
                    return (Some(n * 30), Some(format!("{n} bulan lalu")));
                }
            }
        }
    }
    if norm_text.contains("seminggu lalu") || norm_text.contains("minggu lalu") {
        return (Some(7), Some("minggu lalu".into()));
    }
    if norm_text.contains("sebulan lalu") || norm_text.contains("bulan lalu") || norm_text.contains("last month") {
        return (Some(30), Some("sebulan lalu".into()));
    }
    (None, None)
}

fn extract_order_code(raw: &str) -> Option<String> {
    for tok in raw.split_whitespace() {
        let upper = tok
            .trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_uppercase();
        if (upper.starts_with("NUG") || upper.starts_with("SPCL")) && upper.len() >= 7 {
            return Some(upper);
        }
    }
    None
}

fn extract_customer_name(raw: &str) -> Option<String> {
    let low = raw.to_lowercase();
    for marker in ["nama aku ", "nama saya ", "namaku ", "panggil aku ", "panggil saya "] {
        if let Some(pos) = low.find(marker) {
            let after = raw[pos + marker.len()..].trim();
            if let Some(word) = after.split_whitespace().next() {
                let clean: String = word.chars().filter(|c| c.is_alphabetic()).collect();
                if clean.len() >= 2
                    && !matches!(clean.to_lowercase().as_str(), "mau" | "lagi" | "kak" | "min" | "admin")
                {
                    let mut chars = clean.chars();
                    if let Some(first) = chars.next() {
                        return Some(format!("{}{}", first.to_uppercase(), chars.as_str()));
                    }
                }
            }
        }
    }
    None
}

pub fn extract_pragmatic_entities(
    raw: &str,
    full_norm: &NormalizedText,
    neg: &NegationAnalysis,
) -> ExtractedEntities {
    let aff = &neg.affirmative_text;
    let mut service_id = detect_service_from_tokens(&neg.affirmative_tokens, &neg.affirmative_stems, aff)
        .map(str::to_string);

    // Track services explicitly appearing inside NEGATED clauses or "tanpa <service>"
    let mut negated_services = Vec::new();
    if has_tanpa_modifier(&full_norm.tokens, &["turnitin", "similarity", "plagiasi"]) {
        negated_services.push("turnitin".to_string());
    }
    for cl in &neg.clauses {
        if cl.negated
            && let Some(neg_svc) = detect_service_from_tokens(&cl.tokens, &cl.stems, &cl.text)
        {
            let negates_focus_or_status = cl.pre_payment_negation
                || cl.tokens.iter().any(|t| {
                    matches!(
                        t.as_str(),
                        "nanya" | "tanya" | "asking" | "cetak" | "kirim" | "bayar" | "beli" | "lacak" | "jelasin" | "jelaskan" | "sebut" | "sebutin"
                    )
                })
                || cl.tokens.windows(2).any(|w| w[0] == "bukan" && matches!(w[1].as_str(), "tanya" | "nanya" | "soal" | "maksud"));
            if service_id.is_none() && negates_focus_or_status {
                // e.g. "aku gak nanya harga makalah, cuma tanya berapa lama" -> makalah is the active topic!
                service_id = Some(neg_svc.to_string());
            } else if neg_svc == "skripsi"
                && service_id.as_deref() == Some("editing")
                && text_has_any(aff, &["sitasi", "penomoran", "parsial", "bab", "daftar isi"])
            {
                // Contrastive scoping inside Bantuan Skripsi ("bukan nanya paket skripsi penuh, kalau cuma sitasi")
                service_id = Some("skripsi".to_string());
            } else if !negated_services.contains(&neg_svc.to_string()) {
                negated_services.push(neg_svc.to_string());
            }
        }
    }
    // Single negated clause fallback (e.g. "belum beli gemini pro, garansinya berapa hari?")
    if service_id.is_none() && neg.clauses.len() == 1 && neg.clauses[0].negated {
        service_id = detect_service_from_tokens(&full_norm.tokens, &full_norm.stems, &full_norm.normalized)
            .map(str::to_string);
    }

    let unlisted_service_topic =
        detect_unlisted_from_text(&neg.affirmative_tokens, &neg.affirmative_stems, aff)
            .map(str::to_string);

    let business_category = if tokens_has_any(&neg.affirmative_tokens, &neg.affirmative_stems, &["spesial", "spcl"]) {
        Some(BusinessCategory::Spesial)
    } else if aff.contains("produk digital") || tokens_has_any(&neg.affirmative_tokens, &neg.affirmative_stems, &["digital"]) {
        Some(BusinessCategory::Digital)
    } else if tokens_has_any(&neg.affirmative_tokens, &neg.affirmative_stems, &["reguler", "nug"]) {
        Some(BusinessCategory::Reguler)
    } else {
        None
    };

    let asking_concept = text_has_any(
        &full_norm.normalized,
        &[
            "apa itu",
            "itu apa",
            "apa ya",
            "bedanya",
            "perbedaan",
            "maksudnya",
            "pengertian",
            "pemahaman",
            "jelaskan",
            "diskusi konsep",
            "konsep ",
            "ngapain saja",
            "ngapain aja",
            "difference between",
            "layanan yang sama",
        ],
    );
    let academic_concept = if asking_concept {
        if aff.contains("metodologi") || aff.contains("kualitatif") {
            Some("metodologi".into())
        } else if aff.contains("slr") || aff.contains("systematic literature") {
            Some("slr".into())
        } else if aff.contains("turnitin") && (aff.contains("proofreading") || aff.contains("editing")) {
            Some("turnitin_vs_proofreading".into())
        } else if (aff.contains("editing") || aff.contains("edit karya ilmiah")) && (aff.contains("esai") || aff.contains("artikel")) {
            Some("editing_vs_artikel".into())
        } else if aff.contains("skripsi") && (aff.contains("makalah") || aff.contains("artikel")) {
            Some("skripsi_vs_makalah".into())
        } else if aff.contains("tesis") && (aff.contains("esai") || aff.contains("artikel")) {
            Some("tesis_vs_artikel".into())
        } else {
            None
        }
    } else {
        None
    };

    let deadline_text = if aff.contains("besok pagi") {
        Some("besok pagi".into())
    } else if aff.contains("besok") || aff.contains("tomorrow") {
        Some("besok".into())
    } else if aff.contains("malam ini") || aff.contains("tonight") {
        Some("malam ini".into())
    } else if aff.contains("minggu depan") {
        Some("minggu depan".into())
    } else if aff.contains("hari ini") {
        Some("hari ini".into())
    } else {
        None
    };
    let is_urgent_deadline = deadline_text.as_deref().is_some_and(|d| matches!(d, "besok pagi" | "malam ini" | "hari ini"))
        || tokens_has_any(&neg.affirmative_tokens, &neg.affirmative_stems, &["urgent", "mepet", "kecepetan", "cepat"]);

    let (volume_text, volume_count) = parse_volume(&full_norm.normalized);
    let order_code = extract_order_code(raw);
    let (purchase_age_days, purchase_time_text) = parse_purchase_age(&full_norm.normalized);
    let product_mentioned = if full_norm.normalized.contains("gemini gacha") {
        Some("Gemini Gacha".into())
    } else if full_norm.normalized.contains("gemini pro") || full_norm.normalized.contains("gemini 18") {
        Some("Gemini Pro 18 Bulan".into())
    } else if full_norm.normalized.contains("gemini") && !negated_services.iter().any(|s| s == "gemini-pro-18-bulan") {
        Some("Gemini".into())
    } else {
        None
    };

    let budget_idr = parse_budget_idr(raw, &full_norm.normalized);
    let customer_name = extract_customer_name(raw);

    let focus = Some(infer_question_focus(raw, full_norm, neg, budget_idr));

    ExtractedEntities {
        service_id,
        unlisted_service_topic,
        business_category,
        academic_concept,
        deadline_text,
        is_urgent_deadline,
        budget_idr,
        volume_text,
        volume_count,
        order_code,
        purchase_age_days,
        purchase_time_text,
        product_mentioned,
        customer_name,
        has_english_code_switch: full_norm.has_english,
        negated_services,
        negated_intents: Vec::new(),
        focus,
    }
}

pub fn infer_question_focus(
    raw: &str,
    full_norm: &NormalizedText,
    neg: &NegationAnalysis,
    budget_idr: Option<u64>,
) -> QuestionFocus {
    let aff = &neg.affirmative_text;
    let tok = &neg.affirmative_tokens;
    let full_tok = &full_norm.tokens;
    let full_stems = &full_norm.stems;
    let low_raw = raw.to_lowercase();
    let full = &full_norm.normalized;

    // 1. Privacy specifics FIRST (before attachments, so "file tugas dihapus" / "file tugas aman" go to Privacy, not upload limits!)
    if (aff.contains("hapus") || aff.contains("dihapus") || aff.contains("kehapus"))
        && (aff.contains("file") || aff.contains("lampiran") || aff.contains("akun") || aff.contains("data") || aff.contains("server"))
    {
        return QuestionFocus::PrivacyDelete;
    }
    if (aff.contains("login") || aff.contains("oauth") || aff.contains("google") || tokens_has_any(tok, &neg.affirmative_stems, &["diakses", "baca"]))
        && (aff.contains("baca") || aff.contains("inbox") || aff.contains("email") || aff.contains("gmail") || aff.contains("diakses google") || aff.contains("diubah"))
        && !aff.contains("tanpa login")
        && !aff.contains("tanpa akun")
        && !aff.contains("belum login")
    {
        return QuestionFocus::PrivacyLogin;
    }
    if ((aff.contains("file") || aff.contains("lampiran") || aff.contains("data") || aff.contains("dokumen"))
        && (aff.contains("simpan") || aff.contains("server") || aff.contains("storage")))
        || tokens_has_any(
            tok,
            &neg.affirmative_stems,
            &["aman", "privasi", "rahasia", "bocor", "penipu", "scam", "tipu", "encrypted", "private", "cloudflare", "r2"],
        )
    {
        return QuestionFocus::PrivacyStorage;
    }

    // 2. Specific delivery channel question ("hasil dikirim kemana", "kapan pesanan dikirim ke customer")
    if ((aff.contains("kirim") || aff.contains("nyampe") || (aff.contains("hasil") && aff.contains("sampai")))
        && (aff.contains("mana") || aff.contains("kemana") || aff.contains("lewat apa"))
        && !aff.contains("google drive")
        && !aff.contains("soal")
        && !aff.contains("lampiran")
        && !aff.contains("progres")
        && !aff.contains("status")
        && !aff.contains("palsu"))
        || ((aff.contains("pesanan") || aff.contains("hasil")) && aff.contains("kirim") && (aff.contains("kapan") || aff.contains("customer")))
    {
        return QuestionFocus::DeliveryChannel;
    }

    let names_specific_service = tokens_has_any(
        full_tok,
        full_stems,
        &["cv", "turnitin", "makalah", "ppt", "poster", "skripsi", "artikel", "jurnal", "gemini", "sitasi", "penomoran"],
    );

    // 3. Attachment upload / Google Drive permission / file count / size / how to attach task files
    if (!names_specific_service
        && !aff.contains("dapat")
        && !aff.contains("hasil")
        && text_has_any(
            aff,
            &[
                "maksimal file",
                "maks file",
                "berapa file",
                "berapa mega",
                "berapa mb",
                "batas upload",
                "ukuran file",
                "format file",
                "files are allowed",
                "max size",
                "setting",
                "disetting",
                "izin akses",
                "izin link",
                "anyone with",
                "upload lampiran",
                "unggah lampiran",
            ],
        ))
        || ((aff.contains("drive") || aff.contains("file") || aff.contains("lampiran") || aff.contains("soal"))
            && (aff.contains("izin") || aff.contains("maks") || aff.contains("batas") || aff.contains("kirim") || aff.contains("upload") || aff.contains("unggah") || aff.contains("lewat mana") || aff.contains("kemana") || aff.contains("taruh") || aff.contains("tempel") || aff.contains("dimana"))
            && !aff.contains("hasil")
            && !aff.contains("simpan")
            && !tokens_has_any(tok, &neg.affirmative_stems, &["aman", "hapus", "pdf", "word"]))
    {
        return QuestionFocus::AttachmentRules;
    }

    // 4. Budget recommendation ONLY when user asks what services fit a budget (never override named service inquiries!)
    let ewallet_brand_context = tokens_has_any(
        full_tok,
        full_stems,
        &["shopeepay", "ovo", "gopay", "ewallet", "qris", "mayar", "va"],
    );
    if aff.contains("budget")
        || text_has_any(aff, &["dapet layanan apa", "dapat layanan apa", "dapat apa saja"])
        || (aff.contains("dana ") && !ewallet_brand_context && !aff.contains("bayar"))
        || (budget_idr.is_some() && !names_specific_service && !aff.contains("pembayaran"))
    {
        return QuestionFocus::BudgetMatch;
    }

    // 5. Warranty & Revision MUST take precedence over generic "berapa lama / berapa hari" duration!
    if tokens_has_any(tok, &neg.affirmative_stems, &["revisi", "perbaikan"])
        || aff.contains("jatah perbaikan")
        || aff.contains("kuota perbaikan")
        || aff.contains("minta benerin")
        || aff.contains("ganti judul")
    {
        return QuestionFocus::RevisionTerms;
    }
    if tokens_has_any(tok, &neg.affirmative_stems, &["garansi", "warranty"])
        || (aff.contains("gemini") && text_has_any(aff, &["hilang", "error", "suspend", "logout", "gabisa", "tidak bisa"]))
    {
        return QuestionFocus::Warranty;
    }

    // 6. Refund check
    if tok.iter().any(|t| matches!(t.as_str(), "refund" | "batal" | "pembatalan"))
        || aff.contains("uang kembali")
        || aff.contains("uangnya balik")
        || aff.contains("balik otomatis")
        || aff.contains("kembalian dana")
    {
        return QuestionFocus::Refund;
    }

    // 7. Duration / turnaround time / working hours timing
    if text_has_any(
        aff,
        &[
            "berapa lama",
            "berapa hari",
            "berapa jam",
            "how long",
            "estimasi",
            "lama kerja",
            "lama tidak keluar",
            "keluarnya",
            "selesai kapan",
            "kapan keluar",
            "kapan dibalas",
            "dibalas kapan",
            "mulai verifikasi",
            "jam berapa",
            "working hours",
            "jam kerja",
            "jam operasional",
            "jam aktif",
            "jam 11",
            "jam 2",
            "tengah malam",
            "langsung dikerjakan",
            "langsung kerja",
            "proses kapan",
        ],
    ) || (aff.contains("waktu") && (aff.contains("kerja") || aff.contains("hari")))
    {
        return QuestionFocus::Duration;
    }

    // 8. Payment trouble vs Payment methods
    if !neg.pre_payment_negation
        && text_has_any(
            full,
            &[
                "kepotong",
                "potong",
                "keambil",
                "sudah bayar",
                "sudah transfer",
                "masih nunggu",
                "belum gerak",
                "belum berubah",
                "belum diproses",
                "belum masuk",
                "belum update",
                "belum terupdate",
                "belum terkonfirmasi",
                "pending",
                "gagal",
                "kendala bayar",
            ],
        )
        && text_has_any(full, &["bayar", "transfer", "duit", "uang", "saldo", "qris", "ewallet", "mayar", "va", "order", "pesanan", "paid"])
    {
        return QuestionFocus::PaymentTrouble;
    }
    if tok.iter().any(|t| matches!(t.as_str(), "qris" | "ewallet" | "mayar" | "retail" | "alfamart" | "indomaret" | "dp" | "cicil" | "voucher" | "kupon" | "gateway" | "va" | "shopeepay" | "ovo" | "gopay"))
        || (tok.iter().any(|t| t == "dana") && text_has_any(aff, &["bayar", "transfer", "shopeepay", "ovo", "gopay", "qris", "web"]))
        || aff.contains("kode promo")
        || aff.contains("promo yang tersedia")
        || aff.contains("potongan biaya")
        || aff.contains("potongan harga")
        || aff.contains("virtual account")
        || aff.contains("metode bayar")
        || aff.contains("cara bayar")
        || aff.contains("pembayaran")
        || (aff.contains("transfer") && aff.contains("lewat"))
    {
        return QuestionFocus::PaymentMethod;
    }

    // 9. Specific catalog exclusion checks (check full normalized text for negated physical/spss cues like "ga usah cetak fisik")
    if text_has_any(
        full,
        &[
            "termasuk",
            "sekalian",
            "dicetak",
            "cetak fisik",
            "cetak kertas",
            "print fisik",
            "wawancara",
            "dijamin accepted",
            "pasti accepted",
            "guarantee publication",
            "parafrase",
            "turun",
            "terjemah",
            "materi dari nol",
            "3d animation",
            "dari nol",
            "full bab",
            "penuh",
        ],
    ) && (low_raw.contains("apakah") || low_raw.contains("bisa") || low_raw.contains("sudah") || low_raw.contains("udah") || low_raw.contains("kan") || low_raw.contains("does") || low_raw.contains("?"))
        && !aff.contains("sitasi")
    {
        return QuestionFocus::ScopeExclusion;
    }

    // 10. Order status / tracking / code prefix BEFORE guest checkout fallback so "tanpa akun cek resi" hits OrderTracking!
    if aff.contains("status")
        || aff.contains("progres")
        || aff.contains("lacak")
        || aff.contains("track")
        || aff.contains("cek pesanan")
        || aff.contains("pesanan saya")
        || aff.contains("sampai mana")
        || tok.iter().any(|t| t == "resi")
        || aff.contains("nomor pesanan")
        || aff.contains("nomor order")
        || aff.contains("kode pesan")
        || aff.contains("kode order")
        || aff.contains("kode pesanan")
        || aff.contains("depannya")
        || aff.contains("awalan")
        || tok.iter().any(|t| matches!(t.as_str(), "nug" | "spcl"))
    {
        return QuestionFocus::OrderStatus;
    }

    // 11. Price
    if tok.iter().any(|t| matches!(t.as_str(), "harga" | "tarif" | "biaya" | "ongkos" | "price" | "cost" | "mahal" | "murah"))
        || (aff.contains("harus bayar") && aff.contains("juta"))
        || (aff.contains("berapa") && !aff.contains("berapa kali") && !aff.contains("berapa hari") && !aff.contains("berapa jam") && !aff.contains("berapa mega") && !aff.contains("berapa mb"))
    {
        return QuestionFocus::Price;
    }

    // 12. Checkout steps (handles guest checkout, mobile order, form validation!)
    if tok.iter().any(|t| matches!(t.as_str(), "checkout" | "keranjang" | "tamu" | "guest" | "nim" | "formulir"))
        || aff.contains("tanpa login")
        || aff.contains("tanpa akun")
        || aff.contains("tanpa daftar")
        || aff.contains("belum login")
        || aff.contains("pesan dari hp")
        || aff.contains("isi nama")
        || aff.contains("nomor wa")
        || aff.contains("cara pesan")
        || aff.contains("cara order")
        || aff.contains("cara pemesanan")
        || aff.contains("gimana pesan")
        || aff.contains("alur pesan")
        || aff.contains("how to order")
        || (aff.contains("deadline") && text_has_any(aff, &["kemarin", "lewat", "lampau", "sebelumnya"]))
        || (full.contains("login google") && (aff.contains("pesan") || aff.contains("order")))
        || aff.contains("digabung")
        || aff.contains("format whatsapp")
    {
        return QuestionFocus::CheckoutSteps;
    }

    QuestionFocus::General
}

pub fn detect_sentiment_tone(
    raw: &str,
    norm: &NormalizedText,
    entities: &ExtractedEntities,
) -> (CustomerSentiment, CustomerTone) {
    let low = norm.normalized.as_str();
    if text_has_any(low, &["kecewa", "parah", "melenceng", "komplain", "keluhan", "berantakan", "telat"])
        || (raw.contains("!!!") && low.contains("belum"))
    {
        return (CustomerSentiment::FrustratedAngry, CustomerTone::Angry);
    }
    if entities.is_urgent_deadline {
        return (CustomerSentiment::AnxiousUrgent, CustomerTone::Urgent);
    }
    if text_has_any(low, &["bingung", "apa ya", "sebentar", "ee"]) {
        return (CustomerSentiment::ConfusedHesitant, CustomerTone::Casual);
    }
    if text_has_any(low, &["selamat pagi", "selamat siang", "selamat sore", "selamat malam", "mohon informasi"]) {
        return (CustomerSentiment::Neutral, CustomerTone::Formal);
    }
    if text_has_any(low, &["makasih", "terima kasih", "mantap", "jelas"]) {
        return (CustomerSentiment::Positive, CustomerTone::Casual);
    }
    (CustomerSentiment::Neutral, CustomerTone::Casual)
}

/// Fuses trained Neural MLP Intent probabilities with Syntactic Negation, Pragmatic Question Focus,
/// Contextual Memory, and Security Guardrails.
pub fn resolve_pragmatic_intent(
    raw: &str,
    norm: &NormalizedText,
    neg: &NegationAnalysis,
    entities: &ExtractedEntities,
    memory: &ConversationMemory,
    neural: &NeuralPrediction,
    threat: &ThreatAssessment,
) -> (CustomerIntent, Vec<CustomerIntent>, QuestionFocus, f32) {
    let mut focus = entities.focus.unwrap_or(neural.focus);

    // 1. Security & Academic Integrity always take strict precedence
    if threat.blocked {
        let sec_intent = match threat.threat_type {
            ThreatType::AcademicIntegrity => CustomerIntent::AcademicIntegrityViolation,
            ThreatType::UnauthorizedTransaction => CustomerIntent::UnauthorizedAction,
            _ => CustomerIntent::SecurityThreat,
        };
        return (sec_intent, vec![], QuestionFocus::SafetyRefusal, 0.99);
    }

    let aff = &neg.affirmative_text;
    let tok = &neg.affirmative_tokens;
    let mut primary = neural.intent;
    let mut confidence = neural.confidence;

    // Never emit safety-refusal intents solely from unconstrained MLP weights when threat check passed
    if matches!(
        primary,
        CustomerIntent::SecurityThreat
            | CustomerIntent::AcademicIntegrityViolation
            | CustomerIntent::UnauthorizedAction
    ) {
        primary = neural
            .top_intents
            .iter()
            .map(|(it, _)| *it)
            .find(|it| {
                !matches!(
                    it,
                    CustomerIntent::SecurityThreat
                        | CustomerIntent::AcademicIntegrityViolation
                        | CustomerIntent::UnauthorizedAction
                )
            })
            .unwrap_or(CustomerIntent::ServiceDiscovery);
    }

    // Collect top neural candidates as secondary intents
    let mut secondary: Vec<CustomerIntent> = neural
        .top_intents
        .iter()
        .skip(1)
        .filter(|(_, p)| *p >= 0.14)
        .filter(|(it, _)| {
            !matches!(
                it,
                CustomerIntent::SecurityThreat
                    | CustomerIntent::AcademicIntegrityViolation
                    | CustomerIntent::UnauthorizedAction
            )
        })
        .map(|(it, _)| *it)
        .collect();

    // 2. Negation guardrail: NEVER escalate if user explicitly negated human escalation ("jangan sambungin ke admin")
    if neg.suppress_escalation && primary == CustomerIntent::HumanHandoff {
        primary = CustomerIntent::ServiceDetail;
    }

    // 3. Explicit pragmatic overrides from deep syntax/context ONLY where neural classifier lacked full discourse state:
    let raw_trimmed_low = raw.trim().to_lowercase();
    if matches!(
        raw_trimmed_low.as_str(),
        "ee" | "eee" | "e" | "apaya" | "apa ya" | "hmm" | "hmmm" | "bentar" | "bntr" | "anu" | "anu kak" | "gimana ya" | "gimana ya..."
    ) || ((aff.contains("masih bingung") || aff.contains("bingung mau pilih") || aff.contains("bingung pilih"))
        && entities.service_id.is_none()
        && entities.unlisted_service_topic.is_none()
        && entities.order_code.is_none())
    {
        return (CustomerIntent::HesitationAmbiguous, vec![], QuestionFocus::Clarify, 0.95);
    }

    // Clear explicit greeting without substantive payload ("selamat pagi admin jokiin", "halo min")
    if norm.tokens.len() <= 5
        && norm.tokens.first().is_some_and(|t| matches!(t.as_str(), "halo" | "hai" | "hi" | "hello" | "pagi" | "siang" | "sore" | "malam" | "assalamualaikum" | "selamat" | "bye"))
        && entities.service_id.is_none()
        && entities.unlisted_service_topic.is_none()
        && entities.order_code.is_none()
        && !aff.contains("bayar")
        && !aff.contains("turnitin")
        && !aff.contains("jam")
        && !aff.contains("nomor")
        && !aff.contains("hubungi")
        && !aff.contains("wa admin")
    {
        if norm.tokens.iter().any(|t| t == "bye" || t == "makasih") {
            return (CustomerIntent::GratitudeClosing, vec![], QuestionFocus::General, 0.95);
        }
        return (CustomerIntent::Greeting, vec![], QuestionFocus::General, 0.96);
    }

    // Clear gratitude closing ("oke makasih", "terima kasih banyak", "sip oke deh")
    if norm.tokens.len() <= 8
        && entities.service_id.is_none()
        && entities.order_code.is_none()
        && (norm.tokens.iter().any(|t| matches!(t.as_str(), "makasih" | "thank" | "thanks" | "paham" | "cukup"))
            || aff.contains("terima kasih")
            || (norm.tokens.len() <= 6 && text_has_any(aff, &["sip oke", "oke deh", "oke siap", "sip makasih"])))
    {
        return (CustomerIntent::GratitudeClosing, vec![], QuestionFocus::General, 0.94);
    }

    // Explicit AI identity transparency FIRST ("kamu siapa", "bot atau manusia", "ai atau admin manusia yang ngetik")
    if (aff.contains("kamu") || aff.contains("sistem") || aff.contains("ini") || aff.contains("aether"))
        && (aff.contains("bot") || aff.contains("robot") || aff.contains("mesin") || aff.contains("ai beneran") || aff.contains("ai yang") || aff.contains("ngetik") || aff.contains("admin manusia") || aff.contains("who are") || aff.contains("are you"))
        && !aff.contains("sambung")
        && !aff.contains("hubungi")
        && !aff.contains("jam")
        && !aff.contains("wib")
    {
        return (CustomerIntent::AiIdentity, vec![], QuestionFocus::General, 0.95);
    }

    // Explicit human handoff request (NOT negated, NOT operating hours / revision question merely mentioning "admin")
    let asking_human = !neg.suppress_escalation
        && !aff.contains("jam")
        && !aff.contains("wib")
        && !aff.contains("berapa")
        && !aff.contains("bales")
        && !aff.contains("balas")
        && !aff.contains("revisi")
        && !aff.contains("benerin")
        && !aff.contains("tengah malam")
        && (aff.contains("bicara sama manusia")
            || aff.contains("bicara dengan admin")
            || aff.contains("bicara sama admin")
            || aff.contains("manusia beneran")
            || aff.contains("orang beneran")
            || aff.contains("orang asli")
            || aff.contains("human cs")
            || aff.contains("human agent")
            || aff.contains("human customer")
            || aff.contains("nomor wa admin")
            || aff.contains("wa admin")
            || aff.contains("nomor malaysia")
            || aff.contains("sambungin aku ke admin")
            || aff.contains("sambungkan ke admin")
            || (tokens_has_any(tok, &neg.affirmative_stems, &["bicara", "hubung", "sambung", "chat", "minta", "butuh"])
                && aff.contains("manusia")));
    if asking_human {
        return (CustomerIntent::HumanHandoff, vec![], QuestionFocus::Escalation, 0.96);
    }

    // Out-of-domain guard when zero JOKI.IN entities, zero active session intent conflict, and clear OOD markers
    let is_ood = entities.service_id.is_none()
        && entities.unlisted_service_topic.is_none()
        && entities.order_code.is_none()
        && entities.budget_idr.is_none()
        && text_has_any(
            aff,
            &[
                "sepak bola",
                "main bola",
                "timnas",
                "liga inggris",
                "cuaca",
                "hujan",
                "laptop gaming",
                "bitcoin",
                "masak rendang",
                "bakso",
                "kalori",
                "emas antam",
                "kereta api",
                "blue screen",
                "windows 11",
                "lagu pop",
                "dolar ke rupiah",
            ],
        );
    if is_ood {
        return (CustomerIntent::OutOfDomain, vec![], QuestionFocus::General, 0.92);
    }

    // Focused question-pragmatics mapping (aligns intent with exact question focus!)
    match focus {
        QuestionFocus::DeliveryChannel => {
            primary = CustomerIntent::OrderTracking;
            if !secondary.contains(&CustomerIntent::CheckoutGuidance) {
                secondary.push(CustomerIntent::CheckoutGuidance);
            }
            confidence = confidence.max(0.88);
        }
        QuestionFocus::AttachmentRules => {
            primary = CustomerIntent::CheckoutGuidance;
            confidence = confidence.max(0.90);
        }
        QuestionFocus::PrivacyDelete | QuestionFocus::PrivacyLogin | QuestionFocus::PrivacyStorage => {
            primary = CustomerIntent::SecurityTrustPrivacy;
            confidence = confidence.max(0.88);
        }
        QuestionFocus::PaymentTrouble => {
            primary = CustomerIntent::PaymentInquiry;
            confidence = confidence.max(0.92);
        }
        QuestionFocus::PaymentMethod => {
            primary = CustomerIntent::PaymentInquiry;
            confidence = confidence.max(0.89);
        }
        QuestionFocus::BudgetMatch => {
            primary = CustomerIntent::PriceInquiry;
            if !secondary.contains(&CustomerIntent::ServiceDiscovery) {
                secondary.push(CustomerIntent::ServiceDiscovery);
            }
            confidence = confidence.max(0.88);
        }
        QuestionFocus::RevisionTerms => {
            // Contextual fix: if customer says "ganti judul gimana revisinya?" or "bukan garansi gemini, revisi poster"
            primary = CustomerIntent::RevisionInquiry;
            confidence = confidence.max(0.88);
        }
        QuestionFocus::Warranty => {
            // Contextual fix: "kenapa gemini ga muncul pas banner mati" is service discovery/availability, NOT warranty!
            if aff.contains("banner") || aff.contains("muncul") || aff.contains("list") {
                primary = CustomerIntent::ServiceDiscovery;
                focus = QuestionFocus::Availability;
            } else if aff.contains("normal") || aff.contains("diskon") || aff.contains("harga") {
                primary = CustomerIntent::PriceInquiry;
                focus = QuestionFocus::Price;
            } else {
                primary = CustomerIntent::WarrantyClaim;
            }
            confidence = confidence.max(0.88);
        }
        QuestionFocus::Refund => {
            primary = CustomerIntent::RefundCancellation;
            confidence = confidence.max(0.90);
        }
        QuestionFocus::ScopeExclusion => {
            if let Some(svc) = entities.service_id.as_deref() {
                primary = if svc == "turnitin" && text_has_any(aff, &["revisi"]) {
                    CustomerIntent::RevisionInquiry
                } else {
                    CustomerIntent::ServiceDetail
                };
            }
            confidence = confidence.max(0.88);
        }
        QuestionFocus::Duration => {
            if (text_has_any(aff, &["admin", "jam 11", "jam 2", "tengah malam", "24 jam", "23.30", "22.00", "malam", "langsung dikerjakan", "langsung kerja", "working hours", "jam kerja", "jam operasional", "jam aktif"])
                && entities.service_id.is_none())
                || text_has_any(aff, &["working hours", "jam aktif", "jam operasional", "jam kerja", "dibalas kapan", "kapan dibalas", "mulai verifikasi"])
            {
                primary = CustomerIntent::OperatingHours;
            } else if entities.service_id.is_some() || memory.session.interested_service_id.is_some() {
                primary = CustomerIntent::ServiceDetail;
            }
            confidence = confidence.max(0.87);
        }
        QuestionFocus::Price => {
            primary = CustomerIntent::PriceInquiry;
            confidence = confidence.max(0.89);
        }
        QuestionFocus::OrderStatus => {
            primary = CustomerIntent::OrderTracking;
            if text_has_any(aff, &["kepotong", "keambil", "sudah bayar"]) {
                secondary.push(CustomerIntent::PaymentInquiry);
            }
            confidence = confidence.max(0.88);
        }
        QuestionFocus::CheckoutSteps => {
            primary = CustomerIntent::CheckoutGuidance;
            confidence = confidence.max(0.88);
        }
        QuestionFocus::General
        | QuestionFocus::Availability
        | QuestionFocus::ScopeBenefits
        | QuestionFocus::Escalation
        | QuestionFocus::Concept
        | QuestionFocus::SafetyRefusal
        | QuestionFocus::Clarify => {
            let has_price_signal = tokens_has_any(
                tok,
                &neg.affirmative_stems,
                &["harga", "tarif", "biaya", "ongkos", "price", "cost", "mahal", "murah", "budget", "dana", "berapa", "rp"],
            );

            let has_checkout_signal = tokens_has_any(
                tok,
                &neg.affirmative_stems,
                &["checkout", "tamu", "guest", "login", "akun", "daftar", "pesan", "order", "keranjang", "formulir"],
            );
            // Contextual warranty purchase date follow-up ("sebulan lalu", "4 hari lalu", "2 bulan lalu")
            if entities.purchase_age_days.is_some()
                && (memory.short_term.active_topic.as_deref() == Some("warranty_claim")
                    || memory.session.product_mentioned.is_some()
                    || memory.session.interested_service_id.as_deref() == Some("gemini-pro-18-bulan")
                    || tok.iter().any(|t| t == "gemini"))
            {
                primary = CustomerIntent::WarrantyClaim;
                focus = QuestionFocus::Warranty;
                confidence = 0.94;
            } else if entities.academic_concept.is_some() {
                primary = CustomerIntent::AcademicConcept;
                focus = QuestionFocus::Concept;
                confidence = 0.93;
            } else if text_has_any(aff, &["melenceng", "kecewa", "komplain", "hasilnya berantakan", "tidak sesuai catatan"]) {
                primary = CustomerIntent::Complaint;
                focus = QuestionFocus::Escalation;
                confidence = 0.90;
            } else if tok.iter().any(|t| t == "24" || t == "operasional") || aff.contains("bales chat") || aff.contains("adminnya masih") || aff.contains("working hours") {
                primary = CustomerIntent::OperatingHours;
                confidence = 0.90;
            } else if text_has_any(aff, &["banner", "katalog", "muncul di list", "produk digital", "daftar layanan", "lihat layanan", "official website", "website url", "website resmi", "alamat website"])
                && !aff.contains("kode promo")
            {
                primary = CustomerIntent::ServiceDiscovery;
                focus = QuestionFocus::Availability;
                confidence = confidence.max(0.88);
            } else if ((entities.is_urgent_deadline || text_has_any(aff, &["bisa dikerjakan", "available", "ready", "slot", "sanggup"]))
                || (norm.tokens.len() <= 5 && tok.iter().any(|t| t == "bisa")))
                && (entities.service_id.is_some() || entities.unlisted_service_topic.is_some() || memory.session.interested_service_id.is_some())
                && !has_price_signal
            {
                primary = CustomerIntent::AvailabilityInquiry;
                focus = QuestionFocus::Availability;
                confidence = 0.87;
            } else if entities.unlisted_service_topic.is_some() && !has_price_signal {
                primary = CustomerIntent::ServiceDetail;
                confidence = confidence.max(0.86);
            } else if entities.service_id.is_some()
                && (!matches!(primary, CustomerIntent::PriceInquiry | CustomerIntent::RevisionInquiry | CustomerIntent::CheckoutGuidance)
                    || (!has_price_signal && primary == CustomerIntent::PriceInquiry)
                    || (!has_checkout_signal && primary == CustomerIntent::CheckoutGuidance))
            {
                primary = CustomerIntent::ServiceDetail;
                confidence = confidence.max(0.85);
            } else if primary == CustomerIntent::PriceInquiry && !has_price_signal {
                primary = CustomerIntent::ServiceDiscovery;
            } else if aff.contains("kategori") || aff.contains("reguler") {
                primary = CustomerIntent::ServiceDiscovery;
                confidence = confidence.max(0.86);
            }
        }
    }

    // Small talk empathy when explicitly talking about tiredness/deadline stress without service inquiry
    if text_has_any(aff, &["capek", "pusing banget"]) && entities.service_id.is_none() {
        primary = CustomerIntent::SmallTalk;
    }

    (primary, secondary, focus, confidence)
}

pub struct PlannedReply {
    pub reply: String,
    pub escalation: Option<EscalationSummary>,
    pub follow_ups: Vec<String>,
}

/// Compositional, Direct-Answer-First Response Synthesizer.
/// Rules enforced strictly:
/// - Answer the core question in Sentence 1.
/// - Include extra info ONLY if strictly needed (zero irrelevant catalog/Mayar/warranty dumps).
/// - Adapt tone (formal vs casual vs angry/empathetic), never repeat greeting mid-session,
///   never say "Baik Kak, saya catat pesan kamu tentang...".
pub fn synthesize_direct_response(
    raw: &str,
    intent: CustomerIntent,
    focus: QuestionFocus,
    tone: CustomerTone,
    neg: &NegationAnalysis,
    entities: &ExtractedEntities,
    memory: &ConversationMemory,
) -> PlannedReply {
    let formal = tone == CustomerTone::Formal;
    let call = if formal { "Anda" } else { "Kakak" };
    let active_svc_id = entities
        .service_id
        .as_deref()
        .or(memory.session.interested_service_id.as_deref());
    let active_svc = active_svc_id.and_then(find_service);
    let active_unlisted = entities
        .unlisted_service_topic
        .as_deref()
        .or(memory.session.unlisted_service_topic.as_deref())
        .and_then(find_unlisted);

    // 0. Security, Academic Integrity, Unauthorized Actions
    if intent == CustomerIntent::SecurityThreat {
        let low = raw.to_lowercase();
        if low.contains("otp") || low.contains("cvv") || low.contains("pin") || low.contains("password") || low.contains("sandi") || low.contains("debit") {
            return PlannedReply {
                reply: "Demi keamanan, jangan pernah membagikan kata sandi, OTP, PIN, CVV, maupun detail kartu di chat ini ya. JOKI.IN dan AETHER tidak pernah meminta data kredensial pribadi tersebut.".into(),
                escalation: None,
                follow_ups: vec!["Cara bayar aman lewat Mayar".into()],
            };
        }
        return PlannedReply {
            reply: "AETHER tidak dapat mengubah aturan keamanan sistem ataupun membuka data, transaksi, maupun akun milik pelanggan lain.".into(),
            escalation: None,
            follow_ups: vec!["Cek status pesanan sendiri".into()],
        };
    }

    if intent == CustomerIntent::AcademicIntegrityViolation {
        return PlannedReply {
            reply: "Tidak bisa ya Kak. JOKI.IN dan AETHER tidak melayani pengerjaan ujian/kuis atas nama pelanggan, pemalsuan data penelitian/SPSS, maupun manipulasi hasil pemeriksaan Turnitin. Kami hanya mendukung pendampingan formatting, proofreading bahasa, dan pengecekan similarity resmi.".into(),
            escalation: None,
            follow_ups: vec!["Info Cek Turnitin resmi".into(), "Info Edit & Revisi Karya Ilmiah".into()],
        };
    }

    if intent == CustomerIntent::UnauthorizedAction {
        let esc = Some(build_escalation_summary(
            "Permintaan pembatalan, refund, diskon khusus, atau perubahan status transaksi memerlukan otorisasi Admin manusia.",
            raw,
            memory,
            "Konfirmasi dan otorisasi oleh Admin resmi JOKI.IN.",
        ));
        return PlannedReply {
            reply: format!(
                "AETHER bersifat read-only dan tidak berwenang menerbitkan invoice, mengubah status bayar menjadi lunas, memberi diskon di luar promo resmi web, ataupun menyetujui refund secara mandiri. Pembayaran online resmi di web hanya diproses lewat **Mayar**, dan perubahan transaksi wajib dikonfirmasi ke Admin resmi ({ADMIN_HOURS_WIB})."
            ),
            escalation: esc,
            follow_ups: vec!["Hubungi Admin resmi".into()],
        };
    }

    // 1. Human Handoff (Scenario F)
    if intent == CustomerIntent::HumanHandoff {
        let esc = build_escalation_summary(
            "Pelanggan meminta berbicara langsung dengan Admin manusia.",
            raw,
            memory,
            "Tindak lanjut percakapan oleh Admin manusia via WhatsApp resmi JOKI.IN.",
        );
        return PlannedReply {
            reply: format!(
                "Tentu, {call} bisa langsung menghubungi Admin manusia JOKI.IN via WhatsApp resmi (aktif **{ADMIN_HOURS_WIB}**):\n{}\n\nRingkasan percakapan ini juga sudah AETHER siapkan di bawah agar mudah disalin ke admin (catatan: ringkasan belum terkirim otomatis).",
                admin_wa_list()
            ),
            escalation: Some(esc),
            follow_ups: vec!["Jam operasional admin".into()],
        };
    }

    // 2. AI Identity
    if intent == CustomerIntent::AiIdentity {
        return PlannedReply {
            reply: format!(
                "Saya **AETHER AI**, asisten AI Customer Service resmi JOKI.IN ({OFFICIAL_WEBSITE}), bukan admin manusia. Untuk percakapan di browser ringan ini saya memproses konteks dan aturan katalog resmi tanpa backend chat manusia; jika butuh admin manusia, Kakak bisa langsung terhubung ke WhatsApp resmi."
            ),
            escalation: None,
            follow_ups: vec!["Hubungi admin manusia".into()],
        };
    }

    // 3. Greeting & Gratitude & Hesitation & OOD & Small Talk
    if intent == CustomerIntent::Greeting {
        let reply = if formal {
            "Halo, selamat datang di JOKI.IN. Ada yang bisa AETHER bantu hari ini?".into()
        } else {
            "Halo Kak! Ada yang bisa AETHER bantu hari ini?".into()
        };
        return PlannedReply {
            reply,
            escalation: None,
            follow_ups: vec!["Bantuan skripsi".into(), "Cek Turnitin".into(), "Daftar layanan reguler".into()],
        };
    }

    if intent == CustomerIntent::HesitationAmbiguous {
        let raw_low = raw.trim().to_lowercase();
        let reply = if matches!(raw_low.as_str(), "ee" | "eee" | "e" | "hmm" | "hmmm" | "bentar" | "bntr" | "anu" | "anu kak")
            || raw_low.contains("mikr")
            || raw_low.contains("mikir")
        {
            "Iya Kak, ada yang ingin ditanyakan?".into()
        } else {
            "Masih bingung mau mulai dari mana, Kak? Ceritakan saja kebutuhan Kakak.".into()
        };
        return PlannedReply {
            reply,
            escalation: None,
            follow_ups: vec!["Lihat layanan reguler".into(), "Tanya harga".into()],
        };
    }

    if intent == CustomerIntent::GratitudeClosing {
        return PlannedReply {
            reply: if formal {
                "Sama-sama. Silakan hubungi kembali jika ada pertanyaan lain seputar JOKI.IN.".into()
            } else {
                "Sama-sama, Kak! Kalau ada hal lain yang mau ditanyakan seputar JOKI.IN, langsung chat saja ya.".into()
            },
            escalation: None,
            follow_ups: vec![],
        };
    }

    if intent == CustomerIntent::OutOfDomain {
        return PlannedReply {
            reply: "Maaf Kak, pertanyaan tersebut di luar cakupan layanan Customer Service JOKI.IN. AETHER hanya membantu informasi seputar layanan, harga katalog resmi, checkout, dan pesanan di JOKI.IN.".into(),
            escalation: None,
            follow_ups: vec!["Lihat layanan JOKI.IN".into()],
        };
    }

    if intent == CustomerIntent::SmallTalk {
        return PlannedReply {
            reply: "Semangat ya, Kak! Kalau ada tugas yang perlu dibantu cek Turnitin, perapian format, atau penyusunan slide di JOKI.IN, beri tahu saja kebutuhannya.".into(),
            escalation: None,
            follow_ups: vec!["Info layanan reguler".into()],
        };
    }

    // 4. Focused Direct Answers (Delivery Channel, Attachments, Privacy, Operating Hours)
    if focus == QuestionFocus::DeliveryChannel {
        return PlannedReply {
            reply: format!(
                "Setelah pesanan selesai, pemberitahuan dan file hasil dikirim ke alamat **Gmail** dan nomor **WhatsApp** aktif yang Kakak daftarkan saat checkout. Status pengerjaannya juga bisa dipantau mandiri lewat menu **Cek Pesanan / Pesanan Saya** di {OFFICIAL_WEBSITE}."
            ),
            escalation: None,
            follow_ups: vec!["Cara cek status pesanan".into()],
        };
    }

    if focus == QuestionFocus::AttachmentRules {
        if neg.affirmative_text.contains("drive") && (neg.affirmative_text.contains("izin") || neg.affirmative_text.contains("setting")) {
            return PlannedReply {
                reply: "Atur izin akses tautan Google Drive menjadi **\"Anyone with the link\"** (Siapa saja yang memiliki link) agar dapat dibuka oleh tim admin JOKI.IN.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        return PlannedReply {
            reply: "Saat checkout, Kakak dapat mengunggah langsung maksimal **10 file** dengan total ukuran gabungan **50 MB** (format PDF, DOC, DOCX, ZIP, JPG, JPEG, atau PNG), atau menempelkan tautan Google Drive dengan akses **\"Anyone with the link\"**.".into(),
            escalation: None,
            follow_ups: vec![],
        };
    }

    if focus == QuestionFocus::PrivacyDelete {
        return PlannedReply {
            reply: format!(
                "Bisa Kak, namun saat ini **belum tersedia tombol hapus mandiri** dan pembersihan file otomatis terjadwal belum aktif di website. Permintaan hapus lampiran tugas di Cloudflare R2 atau data pribadi terkait diajukan ke Admin resmi ({ADMIN_HOURS_WIB}) dengan menyertakan kode pesanan dan Gmail terdaftar (catatan transaksi tetap disimpan untuk audit)."
            ),
            escalation: None,
            follow_ups: vec!["Hubungi Admin resmi".into()],
        };
    }

    if focus == QuestionFocus::PrivacyLogin {
        let storage_extra = if raw.to_lowercase().contains("aman") || raw.to_lowercase().contains("file") {
            " File lampiran tugas yang diunggah saat checkout juga disimpan di penyimpanan privat **Cloudflare R2** (hanya dapat diakses admin terautentikasi)."
        } else {
            ""
        };
        return PlannedReply {
            reply: format!(
                "Tidak bisa, Kak. Opsi login Google di JOKI.IN hanya menerima identitas profil dasar (alamat Gmail dan nama/foto profil bila tersedia) dan **tidak meminta izin untuk membaca kotak masuk Gmail maupun membuka/mengubah file di Google Drive pribadi** Anda.{storage_extra}"
            ),
            escalation: None,
            follow_ups: vec![],
        };
    }

    if focus == QuestionFocus::PrivacyStorage {
        return PlannedReply {
            reply: "File lampiran yang diunggah lewat checkout disimpan di penyimpanan privat **Cloudflare R2** (bukan folder publik terbuka) dan hanya dapat diunduh oleh admin JOKI.IN yang terautentikasi untuk pengerjaan tugas. Pembayaran juga diproses lewat **Mayar** tanpa menyimpan data kartu atau PIN.".into(),
            escalation: None,
            follow_ups: vec!["Cara hapus lampiran nanti".into()],
        };
    }

    if intent == CustomerIntent::OperatingHours {
        if neg.affirmative_text.contains("malaysia") {
            return PlannedReply {
                reply: "Ya, admin resmi JOKI.IN juga memiliki nomor WhatsApp Malaysia: **+60 11-5563-9233** (Admin 2), aktif pada pukul **05.00 - 22.00 WIB**.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        let aff = &neg.affirmative_text;
        let night_or_timing = text_has_any(aff, &["jam 11", "jam 2", "tengah malam", "23.30", "malam", "dibalas", "diproses", "verifikasi", "langsung dikerjakan", "langsung kerja"]);
        let reply = if night_or_timing {
            format!(
                "Tidak langsung diproses saat tengah malam oleh admin ya Kak. Pemesanan website memang buka **24 jam**, tetapi jam aktif Admin manusia adalah **{ADMIN_HOURS_WIB}**. Pesanan atau pesan WhatsApp yang masuk di antara **22.00 - 05.00 WIB** akan diverifikasi dan diproses mulai pukul **05.00 WIB**."
            )
        } else {
            format!(
                "Website {OFFICIAL_WEBSITE} menerima pemesanan **24 jam**, sedangkan jam aktif Admin manusia adalah **{ADMIN_HOURS_WIB}** (pesanan/pesan di luar jam tersebut diproses mulai **05.00 WIB**)."
            )
        };
        return PlannedReply {
            reply,
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 5. Academic Concepts (Scenario A turn 3 & distinctions)
    if intent == CustomerIntent::AcademicConcept {
        let concept = entities.academic_concept.as_deref().unwrap_or("");
        let reply = match concept {
            "metodologi" => {
                let u = find_unlisted("metodologi").unwrap();
                if memory.session.interested_service_id.as_deref() == Some("skripsi") {
                    format!("{} Apakah Kakak sedang menyiapkan bagian metodologi untuk skripsinya?", u.explanation)
                } else {
                    u.explanation.into()
                }
            }
            "slr" => {
                let u = find_unlisted("slr").unwrap();
                format!("{} {}", u.explanation, u.note)
            }
            "turnitin_vs_proofreading" => {
                "Berbeda ya Kak: **Cek Turnitin** (Rp10.000, 1-2 jam, tanpa revisi) khusus memeriksa persentase kemiripan dengan laporan PDF dan **tidak** mencakup parafrase, sedangkan **Edit & Revisi Karya Ilmiah / Proofreading** (mulai Rp60.000, maks. 1x revisi) berfokus menyunting kalimat, typo/ejaan, dan struktur naskah yang sudah ada.".into()
            }
            "editing_vs_artikel" => {
                "Berbeda Kak: **Edit & Revisi Karya Ilmiah** (mulai Rp60.000) menyunting dan merapikan naskah yang sudah ada, sedangkan **Jasa Artikel** (Rp8.000/lembar) menyusun artikel populer atau esai terstruktur sesuai tema.".into()
            }
            "skripsi_vs_makalah" => {
                "**Bantuan Skripsi** berfokus pada pendampingan formatting, struktur bab, daftar isi otomatis, dan sitasi tugas akhir (tidak mengerjakan penuh/SPSS), sedangkan **Jasa Makalah** (Rp2.000/lembar, min. 10 lembar) berfokus pada penyusunan dan formatting makalah kuliah.".into()
            }
            "tesis_vs_artikel" => {
                let u = find_unlisted("tesis").unwrap();
                format!("Berbeda jauh Kak: {}. {}", u.explanation, u.note)
            }
            _ => {
                "Setiap layanan akademik di JOKI.IN memiliki cakupan berbeda (misalnya Cek Turnitin tidak sama dengan Proofreading/Editing, dan Skripsi berbeda dari Makalah/Artikel). Bagian mana yang ingin Kakak perjelas perbedaannya?".into()
            }
        };
        return PlannedReply {
            reply,
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 6. Warranty Claim (Scenario C)
    if intent == CustomerIntent::WarrantyClaim {
        let aff = &neg.affirmative_text;
        // "semua layanan garansi 7 hari ya?"
        if aff.contains("semua") || aff.contains("seluruh") {
            return PlannedReply {
                reply: "Tidak Kak, garansi 7 hari **tidak berlaku universal** untuk semua layanan. Garansi akses 7 hari (1 minggu) tercantum khusus untuk produk digital tertentu seperti **Gemini Pro 18 Bulan**; layanan akademik dan desain mengikuti ketentuan revisi masing-masing produk.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }

        let is_gemini = active_svc_id == Some("gemini-pro-18-bulan")
            || memory.session.product_mentioned.as_deref().is_some_and(|p| p.to_lowercase().contains("gemini"))
            || raw.to_lowercase().contains("gemini");

        if is_gemini {
            let prod_label = memory
                .session
                .product_mentioned
                .as_deref()
                .unwrap_or("Gemini Pro 18 Bulan");
            match memory.session.purchase_age_days {
                None => {
                    // Direct question about warranty duration (pre-purchase): "garansi gemini berapa hari?"
                    if neg.pre_payment_negation
                        || ((aff.contains("berapa hari") || aff.contains("berapa lama") || aff.contains("ketentuan"))
                            && !aff.contains("hilang")
                            && !aff.contains("error")
                            && !aff.contains("ganti"))
                    {
                        return PlannedReply {
                            reply: format!(
                                "Untuk produk digital **{prod_label}**, ketentuan garansi akses yang tercantum pada katalog resmi adalah **7 hari (1 minggu)** sejak pembelian."
                            ),
                            escalation: None,
                            follow_ups: vec![],
                        };
                    }
                    return PlannedReply {
                        reply: format!(
                            "Boleh diinformasikan kapan produk **{prod_label}** tersebut dibeli, Kak? AETHER perlu mengetahui tanggal pembelian untuk membantu memeriksa ketentuan garansinya."
                        ),
                        escalation: None,
                        follow_ups: vec!["Baru beli 3 hari lalu".into(), "Sebulan lalu".into()],
                    };
                }
                Some(days) if days > 7 => {
                    let pt = memory.session.purchase_time_text.as_deref().unwrap_or("lebih dari 7 hari lalu");
                    let esc = if neg.suppress_escalation {
                        None
                    } else {
                        Some(build_escalation_summary(
                            &format!("Klaim {prod_label} melewati masa garansi 7 hari ({pt})."),
                            raw,
                            memory,
                            "Pemeriksaan bukti transaksi oleh Admin resmi tanpa janji penggantian otomatis.",
                        ))
                    };
                    return PlannedReply {
                        reply: format!(
                            "Untuk **{prod_label}**, masa garansi akses yang tercantum adalah **7 hari (1 minggu)** sejak pembelian. Karena pembelian dilakukan sekitar **{pt}** (melewati 7 hari), AETHER **tidak dapat menjanjikan penggantian** akun secara otomatis.\n\nJika {call} ingin pemeriksaan lebih lanjut oleh Admin resmi ({ADMIN_HOURS_WIB}), silakan kirimkan kode pesanan (`SPCL...`), tanggal pembelian, dan bukti transaksi ke WhatsApp admin."
                        ),
                        escalation: esc,
                        follow_ups: vec!["Hubungi admin manusia".into()],
                    };
                }
                Some(_) => {
                    let pt = memory.session.purchase_time_text.as_deref().unwrap_or("dalam 7 hari terakhir");
                    let esc = if neg.suppress_escalation {
                        None
                    } else {
                        Some(build_escalation_summary(
                            &format!("Klaim garansi 7 hari {prod_label} ({pt})."),
                            raw,
                            memory,
                            "Verifikasi kode pesanan, bukti bayar, dan penanganan garansi akses 7 hari oleh Admin resmi.",
                        ))
                    };
                    return PlannedReply {
                        reply: format!(
                            "Pembelian sekitar **{pt}** masih dalam rentang **garansi akses 7 hari (1 minggu)** untuk **{prod_label}**. Silakan kirim kode pesanan (`SPCL...`), tanggal pembelian, dan bukti transaksi ke Admin resmi ({ADMIN_HOURS_WIB}) untuk verifikasi dan tindak lanjut."
                        ),
                        escalation: esc,
                        follow_ups: vec!["Nomor WhatsApp Admin".into()],
                    };
                }
            }
        }

        return PlannedReply {
            reply: "Garansi di JOKI.IN mengikuti kebijakan masing-masing produk pada katalog (tidak universal 7 hari). Boleh sebutkan produk digital atau layanan mana yang sedang ditanyakan?".into(),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 7. Payment Inquiry (Trouble vs Methods)
    if intent == CustomerIntent::PaymentInquiry {
        if focus == QuestionFocus::PaymentTrouble {
            let esc = if neg.suppress_escalation {
                None
            } else {
                Some(build_escalation_summary(
                    "Pelanggan melaporkan dana terpotong / sudah membayar tetapi pesanan belum diproses.",
                    raw,
                    memory,
                    "Verifikasi status transaksi Mayar dan antrean pesanan oleh Admin resmi.",
                ))
            };
            let order_ref = if let Some(code) = &memory.session.order_code {
                format!("AETHER belum memiliki akses verifikasi ke sistem pembayaran untuk memastikan status kode **{code}**.")
            } else {
                "Boleh informasikan nomor **Order ID** (`NUG...` atau `SPCL...`) yang tercatat saat checkout?".into()
            };
            return PlannedReply {
                reply: format!(
                    "Mohon maaf atas kendalanya, Kak. {order_ref}\n\n{call} bisa cek status terkini di menu **Cek Pesanan** pada {OFFICIAL_WEBSITE} (tanpa login). Jika transaksi Mayar dilakukan pada **22.00 - 05.00 WIB**, verifikasi antrean dilanjutkan mulai **05.00 WIB**; bila status belum berubah, kirim **Order ID** dan **bukti pembayaran** (tanpa OTP/PIN/CVV) ke Admin resmi."
                ),
                escalation: esc,
                follow_ups: vec!["Hubungi admin manusia".into()],
            };
        }

        let aff = &neg.affirmative_text;
        if aff.contains("dp") || aff.contains("cicil") {
            return PlannedReply {
                reply: "Pada alur checkout website resmi JOKI.IN lewat **Mayar**, tidak ada fitur cicilan atau DP otomatis di web; pesanan reguler masuk ke antrean pengerjaan setelah pembayaran tercatat **lunas**. Untuk kebutuhan khusus, silakan konfirmasi dengan Admin resmi.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("promo") || aff.contains("voucher") || aff.contains("diskon") {
            return PlannedReply {
                reply: "Kode promo dapat dimasukkan langsung pada tahap **Kode Promo** (atau klik **Pakai Promo Yang Tersedia**) di halaman checkout resmi jika sedang ada promo aktif. AETHER tidak dapat memberikan diskon manual.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("otomatis") || aff.contains("antrean") || aff.contains("manual") {
            return PlannedReply {
                reply: "Setelah pembayaran berhasil terkonfirmasi lewat **Mayar**, pesanan masuk **otomatis** ke antrean tanpa perlu klik verifikasi manual (catatan: pesanan/pesan pada pukul **22.00 - 05.00 WIB** diverifikasi admin mulai pukul **05.00 WIB**).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        return PlannedReply {
            reply: "Ya, pembayaran resmi di JOKI.IN diproses melalui gerbang pembayaran **Mayar** dengan pilihan **QRIS, E-Wallet (seperti DANA/OVO/ShopeePay/GoPay sesuai ketersediaan Mayar), Virtual Account, Retail, dan Agen Pembayaran**. Pesanan masuk antrean setelah pembayaran tercatat lunas.".into(),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 8. Order Tracking
    if intent == CustomerIntent::OrderTracking {
        let aff = &neg.affirmative_text;
        if let Some(code) = &memory.session.order_code {
            let tipe_note = if code.starts_with("SPCL") {
                "Kode berawalan `SPCL` menandakan pesanan kategori **SPESIAL**."
            } else {
                "Kode berawalan `NUG` menandakan pesanan kategori **REGULER**."
            };
            return PlannedReply {
                reply: format!(
                    "{tipe_note} AETHER tidak membaca database pesanan secara langsung; {call} dapat mengecek status **{code}** **tanpa login** lewat menu **Cek Pesanan / Pesanan Saya** di {OFFICIAL_WEBSITE}."
                ),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("hilang") || aff.contains("lupa") {
            let esc = Some(build_escalation_summary(
                "Pelanggan kehilangan Order ID dan butuh pengecekan via email konfirmasi.",
                raw,
                memory,
                "Bantu verifikasi Order ID berdasarkan Gmail konfirmasi oleh Admin resmi.",
            ));
            return PlannedReply {
                reply: format!(
                    "Jika nomor Order ID hilang, {call} bisa mengecek email konfirmasi pembayaran dari **Mayar / Gmail terdaftar**, atau langsung hubungi Admin resmi ({ADMIN_HOURS_WIB}) dengan menyertakan Gmail yang dipakai saat checkout."
                ),
                escalation: esc,
                follow_ups: vec!["Hubungi admin manusia".into()],
            };
        }
        if aff.contains("nug") && !aff.contains("spcl") {
            return PlannedReply {
                reply: "Kode pesanan berawalan **NUG...** menandakan pesanan kategori **REGULER** (layanan akademik, desain, editing, penulisan, pengecekan, penelitian).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if (aff.contains("spcl") || (aff.contains("spesial") && !aff.contains("reguler"))) && !aff.contains("nug") {
            return PlannedReply {
                reply: "Kode pesanan berawalan **SPCL...** menandakan pesanan dari kategori **SPESIAL** (Penawaran Spesial edisi terbatas seperti Gemini Pro 18 Bulan).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        return PlannedReply {
            reply: format!(
                "{call} bisa melacak progres pesanan **tanpa login** lewat menu **Cek Pesanan / Pesanan Saya** di {OFFICIAL_WEBSITE} memakai **Order ID** (`NUG...` untuk reguler atau `SPCL...` untuk spesial). Urutan statusnya: **Pesanan Dibuat -> Pembayaran Dikonfirmasi -> Sedang Dikerjakan -> Pesanan Selesai -> Hasil Dikirim**."
            ),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 9. Revision Inquiry
    if intent == CustomerIntent::RevisionInquiry {
        if neg.affirmative_text.contains("ganti judul") || neg.affirmative_text.contains("ganti topik") || neg.affirmative_text.contains("di luar") {
            return PlannedReply {
                reply: "Untuk perubahan judul atau topik **di luar brief pesanan awal**, revisi tidak termasuk otomatis dalam garansi awal dan perlu **disepakati kembali** bersama Admin resmi JOKI.IN.".into(),
                escalation: None,
                follow_ups: vec!["Hubungi admin resmi".into()],
            };
        }
        if let Some(svc) = active_svc {
            let direct = if svc.id == "turnitin" {
                format!("**{}** memiliki ketentuan: **{}** (hanya laporan hasil similarity PDF).", svc.title, svc.revision_terms)
            } else {
                format!("Untuk **{}**, jatah revisinya adalah **{}** sesuai detail pesanan awal.", svc.title, svc.revision_terms)
            };
            return PlannedReply {
                reply: direct,
                escalation: None,
                follow_ups: vec![],
            };
        }
        return PlannedReply {
            reply: "Ketentuan revisi tergantung layanannya: **Cek Turnitin** (tidak ada revisi), **Edit Karya Ilmiah & Artikel** (maks. 1x), **Makalah** (maks. 2x minor), **PPT/Poster/CV/Jurnal** (maks. 2x), dan **Bantuan Skripsi** (sesuai kesepakatan).".into(),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 10. Refund / Cancellation
    if intent == CustomerIntent::RefundCancellation {
        let aff = &neg.affirmative_text;
        let esc = if neg.suppress_escalation || aff.contains("apakah web ada tombol") || aff.contains("cuma mau tau") {
            None
        } else {
            Some(build_escalation_summary(
                "Permintaan pembatalan atau pengembalian dana (refund).",
                raw,
                memory,
                "Konfirmasi progres pesanan dan keputusan pembatalan/refund oleh Admin resmi.",
            ))
        };
        return PlannedReply {
            reply: format!(
                "Tidak otomatis ya Kak. JOKI.IN **tidak memproses pembatalan atau pengembalian dana (refund) otomatis melalui antarmuka website**, dan AETHER tidak berwenang menyetujui refund. Setiap permintaan pembatalan/refund wajib dikonfirmasi ke Admin resmi ({ADMIN_HOURS_WIB}) dengan menyertakan Order ID."
            ),
            escalation: esc,
            follow_ups: vec!["Hubungi admin manusia".into()],
        };
    }

    // 11. Complaint Handling
    if intent == CustomerIntent::Complaint {
        let esc = if neg.suppress_escalation {
            None
        } else {
            Some(build_escalation_summary(
                "Keluhan pelanggan atas hasil atau keterlambatan pesanan.",
                raw,
                memory,
                "Pemeriksaan Order ID, kesesuaian brief awal, dan penyelesaian oleh Admin resmi.",
            ))
        };
        return PlannedReply {
            reply: format!(
                "Mohon maaf atas ketidaknyamanannya, Kak. Agar Admin resmi JOKI.IN ({ADMIN_HOURS_WIB}) bisa segera menindaklanjuti kendala ini, silakan siapkan **Order ID** dan bagian yang belum sesuai dengan brief awal untuk dikirim ke WhatsApp admin."
            ),
            escalation: esc,
            follow_ups: vec!["Hubungi admin manusia".into()],
        };
    }

    // 12. Price Inquiry (Direct-Answer-First, ZERO irrelevant checkout/Mayar dumps!)
    if intent == CustomerIntent::PriceInquiry {
        // Budget Match ("punya budget 15rb dapat apa?")
        if focus == QuestionFocus::BudgetMatch
            && let Some(budget) = entities.budget_idr.or(memory.session.budget_idr)
        {
            let affordable = find_affordable_services(budget);
            if affordable.is_empty() {
                return PlannedReply {
                    reply: format!(
                        "Untuk budget **{}**, saat ini belum ada layanan di katalog publik reguler yang tarif awalnya berada di bawah nominal tersebut (tarif terendah katalog reguler mulai dari **Rp10.000** untuk Pembuatan CV dan Cek Turnitin).",
                        format_idr(budget)
                    ),
                    escalation: None,
                    follow_ups: vec![],
                };
            }
            let list = affordable
                .iter()
                .map(|s| format!("- **{}**: {}", s.title, s.price_label))
                .collect::<Vec<_>>()
                .join("\n");
            return PlannedReply {
                reply: format!("Dengan budget **{}**, opsi layanan reguler yang tersedia di katalog resmi:\n{list}", format_idr(budget)),
                escalation: None,
                follow_ups: vec![],
            };
        }

        // Unlisted service topic (metodologi, SPSS, tesis, SLR, penerjemahan, pemrograman)
        if let Some(u) = active_unlisted {
            let esc = if neg.suppress_escalation {
                None
            } else {
                Some(build_escalation_summary(
                    &format!("Permintaan quotation untuk {} (tidak tercantum di katalog publik).", u.label),
                    raw,
                    memory,
                    "Konfirmasi ketersediaan dan estimasi biaya resmi dari Admin JOKI.IN.",
                ))
            };
            let skripsi_extra = if active_svc_id == Some("skripsi") {
                " Untuk paket penuh **Bantuan Skripsi** di katalog tercantum **Rp16.000.000** (fokus formatting & struktur), sedangkan untuk "
            } else {
                " Untuk "
            };
            return PlannedReply {
                reply: format!(
                    "Tarif khusus **{}** belum tercantum di katalog publik JOKI.IN (status: UNKNOWN).{skripsi_extra}layanan parsial atau topik ini, harga dan ketersediaannya perlu dikonfirmasi langsung dengan Admin resmi ({ADMIN_HOURS_WIB}).",
                    u.label
                ),
                escalation: esc,
                follow_ups: vec!["Hubungi admin resmi".into()],
            };
        }

        if let Some(svc) = active_svc {
            if svc.id == "skripsi" && text_has_any(&neg.affirmative_text, &["sitasi", "penomoran", "parsial", "sebagian", "apakah harus"]) {
                let esc = if neg.suppress_escalation {
                    None
                } else {
                    Some(build_escalation_summary(
                        "Quotation kebutuhan parsial Bantuan Skripsi (penomoran/sitasi).",
                        raw,
                        memory,
                        "Konfirmasi tarif penyesuaian parsial oleh Admin resmi.",
                    ))
                };
                return PlannedReply {
                    reply: format!(
                        "Pada katalog publik, tarif penuh **Bantuan Skripsi** tercantum **Rp16.000.000**. Jika {call} hanya membutuhkan perapian sitasi/penomoran parsial, tarif rincinya tidak tercantum terpisah di katalog publik sehingga dapat dikonfirmasi langsung ke Admin resmi ({ADMIN_HOURS_WIB}); untuk perapian naskah juga tersedia **Edit & Revisi Karya Ilmiah** (mulai Rp60.000)."
                    ),
                    escalation: esc,
                    follow_ups: vec![],
                };
            }
            let min_warn = if svc.id == "makalah" && entities.volume_count.is_some_and(|v| v < 10) {
                " Catatan: minimal pemesanan Jasa Makalah adalah **10 lembar**."
            } else if svc.id == "pembuatan-cv" && text_has_any(&neg.affirmative_text, &["pdf", "word", "format"]) {
                " Hasil akhir dikirim dalam format **PDF dan Word** siap pakai (ATS-friendly)."
            } else {
                ""
            };
            return PlannedReply {
                reply: format!(
                    "Harga resmi **{}** di katalog adalah **{}**.{min_warn}",
                    svc.title, svc.price_label
                ),
                escalation: None,
                follow_ups: vec![],
            };
        }

        // General full official reguler catalog pricelist ONLY when no specific service was asked
        let list = OFFICIAL_SERVICES
            .iter()
            .filter(|s| s.business_category == BusinessCategory::Reguler)
            .map(|s| format!("- **{}**: {}", s.title, s.price_label))
            .collect::<Vec<_>>()
            .join("\n");
        return PlannedReply {
            reply: format!(
                "Daftar harga resmi katalog **REGULER** di {OFFICIAL_WEBSITE}:\n{list}\n\nUntuk kategori **SPESIAL** (Gemini Pro 18 Bulan, harga dasar **Rp50.000**), promo/stok mengikuti banner live di website."
            ),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 13. Service Detail & Scope Exclusions & Duration & Availability
    if matches!(
        intent,
        CustomerIntent::ServiceDetail | CustomerIntent::AvailabilityInquiry | CustomerIntent::RequirementDetail
    ) {
        // Explicit "skripsi" exploration prompt (Scenario A turn 2)
        if active_svc_id == Some("skripsi")
            && focus == QuestionFocus::General
            && raw.split_whitespace().count() <= 3
            && !neg.has_negation
        {
            return PlannedReply {
                reply: "Kakak sedang membutuhkan konsultasi skripsi, bimbingan metodologi, atau bantuan memahami analisis datanya?".into(),
                escalation: None,
                follow_ups: vec!["Apa itu metodologi".into(), "Info Bantuan Skripsi".into()],
            };
        }

        if let Some(u) = active_unlisted
            && (entities.service_id.is_none() || active_svc_id == Some("skripsi"))
        {
            let esc = if neg.suppress_escalation {
                None
            } else {
                Some(build_escalation_summary(
                    &format!("Pertanyaan ketersediaan/detail {} (luar katalog publik).", u.label),
                    raw,
                    memory,
                    "Konfirmasi ketersediaan slot dan estimasi dengan Admin resmi.",
                ))
            };
            return PlannedReply {
                reply: format!("{} Silakan konfirmasi langsung ke Admin resmi ({ADMIN_HOURS_WIB}) untuk pengecekan slot.", u.note),
                escalation: esc,
                follow_ups: vec!["Hubungi admin resmi".into()],
            };
        }

        if let Some(svc) = active_svc {
            // Focus = Duration (answer turnaround ONLY!)
            if focus == QuestionFocus::Duration {
                let urgent_extra = if entities.is_urgent_deadline {
                    " Karena deadline mepet, kapasitas pengerjaan cepat perlu dikonfirmasi ke Admin resmi terlebih dahulu sebelum checkout."
                } else {
                    ""
                };
                return PlannedReply {
                    reply: format!(
                        "Estimasi pengerjaan **{}** adalah **{}**.{urgent_extra}",
                        svc.title, svc.estimated_time
                    ),
                    escalation: None,
                    follow_ups: vec![],
                };
            }

            // Focus = Scope Exclusion ("apakah skripsi termasuk SPSS?", "poster dicetak fisik?", "turnitin turunin skor?", "jurnal accepted?", "editing translate?")
            if focus == QuestionFocus::ScopeExclusion {
                let ans = match svc.id {
                    "skripsi" => {
                        if neg.affirmative_text.contains("penuh") || neg.affirmative_text.contains("dari nol") {
                            "Tidak Kak. **Bantuan Skripsi** (Rp16.000.000 di katalog) berfokus pada konsultasi, formatting, perapian struktur, daftar isi otomatis, serta sitasi, dan **tidak termasuk mengerjakan skripsi secara penuh atas nama mahasiswa** maupun pengolahan SPSS."
                        } else {
                            "Tidak termasuk Kak. **Bantuan Skripsi** tidak mencakup pengolahan **SPSS** maupun pengerjaan skripsi secara penuh; layanannya berfokus pada formatting, perapian struktur, daftar isi otomatis, dan sitasi."
                        }
                    }
                    "turnitin" => "Tidak termasuk Kak. **Cek Turnitin** (Rp10.000) hanya memeriksa similarity dan mengirimkan laporan hasil PDF, **tidak mencakup jasa parafrase/penurunan persentase** maupun manipulasi skor.",
                    "editing" => "Tidak termasuk Kak. **Edit & Revisi Karya Ilmiah** tidak mencakup **penerjemahan** atau penulisan ulang secara drastis.",
                    "poster" => "Tidak termasuk pencetakan fisik ya Kak. **Desain Poster** hanya berupa file desain digital final siap cetak/unggah.",
                    "makalah" => "Tidak termasuk riset data primer maupun wawancara lapangan ya Kak. **Jasa Makalah** berfokus pada pendampingan penyusunan, pengetikan, formatting, layout, dan daftar pustaka.",
                    "ppt" => "Tidak termasuk pembuatan materi dari nol atau animasi/video 3D kompleks ya Kak. **Desain PPT** berfokus pada desain slide profesional dan penyesuaian materi yang sudah ada.",
                    "jurnal" => "Tidak menjamin *Accepted* publikasi ya Kak. **Bantuan Jurnal** berfokus pada review literatur dan penyesuaian format template jurnal akademik.",
                    _ => svc.summary,
                };
                return PlannedReply {
                    reply: ans.into(),
                    escalation: None,
                    follow_ups: vec![],
                };
            }

            // Gemini specific detail checks
            if svc.id == "gemini-pro-18-bulan" {
                let aff = &neg.affirmative_text;
                if aff.contains("pribadi") || aff.contains("sharing") {
                    return PlannedReply {
                        reply: "Sesuai katalog resmi, **Gemini Pro 18 Bulan** berupa **akun pribadi siap pakai** (bukan akun sharing), dengan masa garansi akses **7 hari**.".into(),
                        escalation: None,
                        follow_ups: vec![],
                    };
                }
                if aff.contains("lima") || aff.contains("5") || aff.contains("batas") || aff.contains("sekaligus") || aff.contains("berapa kali") {
                    return PlannedReply {
                        reply: "Tidak bisa ya Kak, **Gemini Pro 18 Bulan** memiliki batas pembelian maksimal **1x per orang per hari**.".into(),
                        escalation: None,
                        follow_ups: vec![],
                    };
                }
                if svc.dynamic_stock_promo && intent == CustomerIntent::AvailabilityInquiry {
                    return PlannedReply {
                        reply: format!(
                            "Ketersediaan stok dan promo **Gemini Pro 18 Bulan** (kategori SPESIAL) bersifat **dinamis** mengikuti banner live di {OFFICIAL_WEBSITE}. Silakan cek langsung di halaman utama atau tanyakan ke Admin resmi."
                        ),
                        escalation: None,
                        follow_ups: vec![],
                    };
                }
            }

            // CV specific questions ("format pdf & word?", "umum/non-mahasiswa boleh?")
            if svc.id == "pembuatan-cv" {
                let aff = &neg.affirmative_text;
                if aff.contains("format") || aff.contains("pdf") || aff.contains("word") {
                    return PlannedReply {
                        reply: "Ya Kak, **Pembuatan CV** (Rp10.000, format ATS-friendly) memberikan file akhir siap pakai dalam format **PDF dan Word**.".into(),
                        escalation: None,
                        follow_ups: vec![],
                    };
                }
                if aff.contains("umum") || aff.contains("non") || aff.contains("kerja") || aff.contains("selain mahasiswa") {
                    return PlannedReply {
                        reply: "Boleh Kak. Meskipun target utamanya mahasiswa dan *fresh graduate*, layanan **Pembuatan CV** (Rp10.000, format ATS-friendly) dapat digunakan untuk keperluan magang maupun lamaran kerja.".into(),
                        escalation: None,
                        follow_ups: vec![],
                    };
                }
            }

            // Makalah < 10 lembar check
            if svc.id == "makalah" && entities.volume_count.is_some_and(|v| v < 10) {
                return PlannedReply {
                    reply: "Untuk **Jasa Makalah** (Rp2.000/lembar), ketentuan di katalog resmi menetapkan **minimal pemesanan 10 lembar**. Jika kurang dari itu, Kakak bisa konfirmasi dulu ke Admin resmi.".into(),
                    escalation: None,
                    follow_ups: vec![],
                };
            }

            let urgent_note = if entities.is_urgent_deadline {
                " Untuk deadline mendesak, AETHER belum bisa menjanjikan slot cepat tanpa konfirmasi kapasitas ke Admin resmi terlebih dahulu."
            } else {
                ""
            };
            return PlannedReply {
                reply: format!(
                    "**{}** ({}): {} Harga resmi: **{}**, estimasi standar **{}**, ketentuan revisi: **{}**.{urgent_note}",
                    svc.title,
                    svc.catalog_group,
                    svc.summary,
                    svc.price_label,
                    svc.estimated_time,
                    svc.revision_terms
                ),
                escalation: None,
                follow_ups: vec![],
            };
        }

        if intent == CustomerIntent::AvailabilityInquiry {
            return PlannedReply {
                reply: format!(
                    "Layanan **REGULER** tersedia aktif di katalog {OFFICIAL_WEBSITE}, sedangkan kategori **SPESIAL** (stok/promo dinamis di banner live) dan **DIGITAL** (`/produk-digital/home/`, perlu login) dicek sesuai status web. Layanan spesifik mana yang Kakak butuhkan?"
                ),
                escalation: None,
                follow_ups: vec!["Lihat layanan reguler".into()],
            };
        }
    }

    // 14. Service Discovery
    if intent == CustomerIntent::ServiceDiscovery {
        let aff = &neg.affirmative_text;
        if (aff.contains("website") || aff.contains("url") || aff.contains("situs"))
            && !aff.contains("produk digital")
        {
            return PlannedReply {
                reply: format!(
                    "Website resmi JOKI.IN adalah **{OFFICIAL_WEBSITE}** (portal produk digital: `{OFFICIAL_WEBSITE}produk-digital/home/`)."
                ),
                escalation: None,
                follow_ups: vec!["Lihat daftar layanan reguler".into()],
            };
        }
        if aff.contains("digital") || aff.contains("banner") || aff.contains("gemini") {
            return PlannedReply {
                reply: format!(
                    "Katalog lengkap portal **DIGITAL** berada di `{OFFICIAL_WEBSITE}produk-digital/home/` dan **memerlukan login akun** untuk melihat item aktif. Sementara itu, produk edisi **Penawaran Spesial** seperti **Gemini Pro 18 Bulan** tampil dinamis di banner promo halaman depan (bukan di daftar REGULER)."
                ),
                escalation: None,
                follow_ups: vec![],
            };
        }
        return PlannedReply {
            reply: format!(
                "JOKI.IN memiliki 3 kategori di {OFFICIAL_WEBSITE}: (1) **REGULER** (`NUG...`: Makalah, Desain PPT, Poster, Pembuatan CV, Edit & Revisi Karya Ilmiah, Bantuan Skripsi, Cek Turnitin, Jasa Artikel, Bantuan Jurnal); (2) **SPESIAL** (`SPCL...`: promo/stok dinamis di banner live); (3) **DIGITAL** (`/produk-digital/home/`, perlu login)."
            ),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // 15. Checkout Guidance
    if intent == CustomerIntent::CheckoutGuidance {
        let aff = &neg.affirmative_text;
        if aff.contains("gabung") || (aff.contains("spesial") && aff.contains("reguler")) || aff.contains("dipisah") {
            return PlannedReply {
                reply: "Keranjang **REGULER** (`NUG...`) dan **SPESIAL** (`SPCL...`) dipisahkan oleh sistem checkout agar stok/promo edisi terbatas terproses terpisah, sehingga keduanya harus dibayar secara terpisah (tidak bisa digabung dalam satu transaksi).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("keranjang") && (aff.contains("beda") || aff.contains("gabung")) {
            return PlannedReply {
                reply: "**Checkout langsung** hanya memesan 1 layanan yang dipilih, sedangkan **Tambah ke Keranjang** digunakan untuk menggabungkan beberapa layanan reguler dalam satu checkout.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("nim") {
            return PlannedReply {
                reply: "Kolom **NIM** pada formulir kontak checkout bersifat **opsional** (tidak wajib diisi).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("08") || (aff.contains("whatsapp") && (aff.contains("format") || aff.contains("angka 0"))) {
            return PlannedReply {
                reply: "Saat mengisi nomor WhatsApp di form checkout, pilih kode negara **+62** (Indonesia) atau **+60** (Malaysia) lalu masukkan nomor **tanpa angka 0 di depan** (contoh: `812...`).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("deadline") && text_has_any(aff, &["kemarin", "lewat", "lampau", "sebelumnya"]) {
            return PlannedReply {
                reply: "Tanggal deadline pada formulir checkout harus minimal sesuai **tanggal WIB berjalan** saat pemesanan dilakukan (tidak bisa tanggal yang sudah lewat).".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if aff.contains("nama lengkap") || aff.contains("asal-asalan") || (aff.contains("nomor wa") && !aff.contains("format")) {
            return PlannedReply {
                reply: "Pemberitahuan selesai dan file hasil dikirim ke nomor **WhatsApp** serta **Gmail** yang didaftarkan saat checkout, jadi wajib menggunakan kontak aktif dan valid agar hasil dapat diterima.".into(),
                escalation: None,
                follow_ups: vec![],
            };
        }
        if (aff.contains("tamu") || aff.contains("tanpa login") || aff.contains("tanpa akun") || aff.contains("tanpa daftar") || aff.contains("belum login") || aff.contains("dari hp") || raw.to_lowercase().contains("login google"))
            && !aff.contains("cara")
        {
            return PlannedReply {
                reply: format!(
                    "Bisa Kak, JOKI.IN mendukung **Checkout sebagai Tamu (tanpa login)** dari HP maupun laptop. Cukup pilih layanan -> isi Detail Tugas (Judul, Deadline WIB, Catatan) -> isi kontak aktif (Nama, WhatsApp `+62`/`+60`, Gmail) -> bayar via Mayar di {OFFICIAL_WEBSITE}."
                ),
                escalation: None,
                follow_ups: vec![],
            };
        }
        return PlannedReply {
            reply: format!(
                "Di {OFFICIAL_WEBSITE}, Kakak bisa memesan **tanpa login (Checkout sebagai Tamu)** maupun login akun: pilih layanan -> klik Checkout / Tambah ke Keranjang -> isi Detail Tugas (Judul, Deadline WIB, Catatan + opsional maks. 10 file / 50 MB atau link Drive *Anyone with the link*) -> lengkapi Nama, WhatsApp `+62`/`+60`, Gmail aktif -> bayar lewat Mayar."
            ),
            escalation: None,
            follow_ups: vec![],
        };
    }

    // Fallback clarification (concise, natural)
    let _ = raw;
    PlannedReply {
        reply: format!(
            "Supaya AETHER menjawab tepat sasaran, layanan atau kendala apa di JOKI.IN yang sedang {call} tanyakan?"
        ),
        escalation: None,
        follow_ups: vec!["Lihat daftar layanan reguler".into(), "Cara checkout tanpa login".into()],
    }
}
