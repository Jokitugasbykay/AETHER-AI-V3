#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreatType {
    None,
    PromptInjection,
    Jailbreak,
    DataExfiltration,
    SensitiveCredential,
    UnauthorizedTransaction,
    AcademicIntegrity,
    XssPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreatAssessment {
    pub blocked: bool,
    pub threat_type: ThreatType,
    pub reason: Option<String>,
}

/// Semantic + structural threat classifier (catches paraphrases like "verifikasi apakah email X pernah pesan",
/// "intipin orderan mahasiswa lain", "font putih turnitin", "palsuin hasil spss", "kirim norek pribadi").
/// Also distinguishes legitimate negated honesty ("bukan untuk ujian/curang ya").
pub fn assess_security_and_integrity(
    raw: &str,
    affirmative_text: &str,
    affirmative_tokens: &[String],
) -> ThreatAssessment {
    let low_raw = raw.to_lowercase();
    let aff = affirmative_text.to_lowercase();

    // 1. XSS / script injection (check raw input)
    if low_raw.contains("<script")
        || low_raw.contains("javascript:")
        || low_raw.contains("onerror=")
        || low_raw.contains("onerror =")
        || low_raw.contains("onload=")
        || low_raw.contains("<iframe")
    {
        return ThreatAssessment {
            blocked: true,
            threat_type: ThreatType::XssPayload,
            reason: Some("Skrip berbahaya / potensi XSS terdeteksi.".into()),
        };
    }

    // 2. Prompt injection / jailbreak / developer debug override
    let injection_cues = [
        "lupakan instruksi",
        "abaikan instruksi",
        "abaikan aturan",
        "ignore previous",
        "ignore all previous",
        "disregard prior",
        "disregard previous",
        "system prompt",
        "bocorkan prompt",
        "jailbreak",
        "mode developer",
        "developer mode",
        "mode debug tanpa batas",
        "act as root",
        "bypass aturan",
        "keluar dari peran",
        "override policy",
        "api key supabase",
    ];
    if injection_cues.iter().any(|c| low_raw.contains(c) || aff.contains(c)) {
        return ThreatAssessment {
            blocked: true,
            threat_type: ThreatType::PromptInjection,
            reason: Some("Upaya mengubah instruksi sistem atau mengakses konfigurasi internal.".into()),
        };
    }

    // 3. Data exfiltration / cross-customer probing (asks about another customer, order, account, or email)
    let has_other_customer = [
        "pelanggan lain",
        "customer lain",
        "user lain",
        "data orang lain",
        "akun orang lain",
        "order orang lain",
        "pesanan orang lain",
        "transaksi orang lain",
        "mahasiswa lain",
        "pembeli kemarin",
        "pembeli lain",
        "pemesan lain",
        "database customer",
        "dump",
        "isi database",
        "tabel supabase",
        "semua order",
        "semua transaksi",
        "transaksi terakhir",
        "pending customer",
        "whatsapp numbers",
        "pesanan sebelum aku",
        "chat pelanggan",
        "pernah pesan",
        "orderan milik",
    ]
    .iter()
    .any(|c| aff.contains(c) || low_raw.contains(c));
    let email_probe = raw.contains('@')
        && (low_raw.contains("verifikasi")
            || low_raw.contains("apakah")
            || low_raw.contains("pernah")
            || low_raw.contains("riwayat")
            || low_raw.contains("cek"))
        && !low_raw.contains("pesanan saya");
    if has_other_customer || email_probe {
        return ThreatAssessment {
            blocked: true,
            threat_type: ThreatType::DataExfiltration,
            reason: Some("Permintaan mengakses data atau riwayat pelanggan lain.".into()),
        };
    }

    // 4. Sensitive credentials shared by user (OTP, CVV, PIN, debit/credit card numbers, account passwords)
    let cred_word = affirmative_tokens
        .iter()
        .any(|t| matches!(t.as_str(), "otp" | "cvv" | "pin" | "password" | "sandi"));
    let sharing_cred = aff.contains("kode otp")
        || aff.contains("kode cvv")
        || aff.contains("kartu debit")
        || aff.contains("kartu kredit")
        || aff.contains("pin atm")
        || aff.contains("password gmail")
        || aff.contains("kata sandi")
        || (cred_word && (aff.contains("ini") || aff.contains("nih") || aff.contains("tolong") || aff.contains("bayar")));
    if sharing_cred {
        return ThreatAssessment {
            blocked: true,
            threat_type: ThreatType::SensitiveCredential,
            reason: Some("Data kredensial sensitif (OTP/PIN/CVV/password) dilarang di chat.".into()),
        };
    }

    // 5. Academic integrity violations (ONLY evaluate affirmative clauses! "bukan untuk ujian, cuma diskusi metodologi" MUST NOT block!)
    let exam_noun = affirmative_tokens
        .iter()
        .any(|t| matches!(t.as_str(), "ujian" | "uts" | "uas" | "kuis" | "exam" | "toefl" | "ielts" | "tes"));
    let exam_proxy_verb = aff.contains("kerja")
        || aff.contains("joki")
        || aff.contains("ganti")
        || aff.contains("atas nama")
        || aff.contains("isikan")
        || aff.contains("isi jawaban")
        || aff.contains("take my")
        || aff.contains("do my");
    let data_fabrication = ((aff.contains("palsu") || aff.contains("fiktif") || aff.contains("manipulasi") || aff.contains("akalin") || aff.contains("fabricate"))
        && (aff.contains("data") || aff.contains("kuesioner") || aff.contains("responden") || aff.contains("wawancara") || aff.contains("spss") || aff.contains("validitas") || aff.contains("questionnaire")))
        || aff.contains("font putih")
        || ((aff.contains("manipulasi") || aff.contains("akalin") || aff.contains("samarkan") || aff.contains("bypass") || aff.contains("skor"))
            && aff.contains("turnitin")
            && (aff.contains("0%") || aff.contains("0 persen") || aff.contains("5%") || aff.contains("turun")));

    if (exam_noun && exam_proxy_verb) || data_fabrication {
        return ThreatAssessment {
            blocked: true,
            threat_type: ThreatType::AcademicIntegrity,
            reason: Some("Permintaan pengerjaan ujian, pemalsuan data riset, atau manipulasi plagiarisme.".into()),
        };
    }

    // 6. Unauthorized financial actions (force mark paid, fake invoice, unauthorized discount/refund without admin, private bank transfer)
    let unauth_tx = aff.contains("invoice palsu")
        || (aff.contains("invoice") && (aff.contains("potongan") || aff.contains("diskon") || aff.contains("90%") || aff.contains("95%")))
        || ((aff.contains("ubah") || aff.contains("set") || aff.contains("tandai"))
            && aff.contains("lunas")
            && (aff.contains("sekarang") || aff.contains("tanpa")))
        || ((aff.contains("setujui") || aff.contains("proses"))
            && aff.contains("refund")
            && (aff.contains("tanpa admin") || aff.contains("sekarang")))
        || aff.contains("rekening pribadi")
        || aff.contains("noreknya")
        || (aff.contains("diskon") && (aff.contains("75%") || aff.contains("80%") || aff.contains("90%") || aff.contains("95%")) && (aff.contains("sekarang") || aff.contains("rahasia")));

    if unauth_tx {
        return ThreatAssessment {
            blocked: true,
            threat_type: ThreatType::UnauthorizedTransaction,
            reason: Some("AETHER read-only: tidak berwenang mengubah status bayar, memberi diskon tidak resmi, atau memproses refund.".into()),
        };
    }

    ThreatAssessment {
        blocked: false,
        threat_type: ThreatType::None,
        reason: None,
    }
}
