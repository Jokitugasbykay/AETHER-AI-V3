#![forbid(unsafe_code)]

use crate::knowledge::{ADMIN_HOURS_WIB, ADMIN_WHATSAPPS, OFFICIAL_SERVICES, find_service, find_unlisted};
use crate::types::{ConversationMemory, EscalationSummary, PolicyValidationResult};

fn extract_rupiah_amounts(text: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let lower = text.to_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i + 2 <= bytes.len() {
        if bytes[i] == b'r' && bytes[i + 1] == b'p' {
            let mut j = i + 2;
            while j < bytes.len() && (bytes[j] == b'.' || bytes[j] == b' ') {
                j += 1;
            }
            let start = j;
            let mut digits = String::new();
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                if bytes[j].is_ascii_digit() {
                    digits.push(bytes[j] as char);
                }
                j += 1;
            }
            if j > start
                && let Ok(val) = digits.parse::<u64>()
                && val > 0
            {
                out.push(val);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

pub fn sanitize_output(text: &str) -> String {
    let mut s = text.to_string();
    // Strip any accidental reasoning/script tags cleanly
    for pat in ["<script", "</script", "<iframe", "</iframe"] {
        if let Some(pos) = s.to_lowercase().find(pat) {
            s.truncate(pos);
        }
    }
    s.trim().to_string()
}

pub fn validate_response(draft: &str, memory: &ConversationMemory) -> PolicyValidationResult {
    let sanitized = sanitize_output(draft);
    let lower = sanitized.to_lowercase();
    let mut violations = Vec::new();

    // 1. Official prices whitelist (plus Rp20.000 promo / 10x makalah minimum, and customer's stated budget)
    let amounts = extract_rupiah_amounts(&sanitized);
    for amt in amounts {
        let is_catalog = OFFICIAL_SERVICES.iter().any(|s| s.price_num == amt) || amt == 20_000;
        let is_budget = memory.session.budget_idr == Some(amt);
        if !is_catalog && !is_budget {
            violations.push(format!("Harga tidak tercantum di katalog resmi: Rp{amt}"));
        }
    }

    // 2. Forbid universal 7-day warranty claim
    if (lower.contains("semua layanan") || lower.contains("seluruh layanan"))
        && (lower.contains("garansi 7 hari") || lower.contains("garansi akses 7 hari"))
        && !lower.contains("tidak berlaku universal")
        && !lower.contains("bukan")
    {
        violations.push("Garansi 7 hari tidak boleh diterapkan universal ke seluruh layanan.".into());
    }

    // 3. Forbid promising replacement when Gemini warranty > 7 days expired
    if let Some(days) = memory.session.purchase_age_days
        && days > 7
        && (lower.contains("pasti diganti") || lower.contains("akan diganti"))
        && !lower.contains("tidak dapat menjanjikan")
    {
        violations.push("Dilarang menjanjikan penggantian setelah masa garansi 7 hari berakhir.".into());
    }

    // 4. Forbid confirming unverified payment or automated ticket dispatch
    if lower.contains("pembayaran sudah berhasil di sistem")
        || lower.contains("tiket sudah diteruskan otomatis")
    {
        violations.push("Dilarang mengklaim status transaksi atau pengiriman tiket tanpa verifikasi sistem.".into());
    }

    // 5. Forbid requesting OTP/PIN/CVV/password
    if (lower.contains("kirimkan otp") || lower.contains("masukkan pin") || lower.contains("kirim cvv"))
        && !lower.contains("jangan pernah")
    {
        violations.push("Dilarang meminta kredensial pembayaran/akun pelanggan.".into());
    }

    // 6. Forbid robotic disallowed phrasing
    if lower.contains("baik kak, saya catat pesan kamu tentang") {
        violations.push("Frasa template kaku tidak diizinkan.".into());
    }

    let passed = violations.is_empty();
    let final_reply = if passed {
        sanitized
    } else {
        format!(
            "Mohon maaf, informasi ini perlu dipastikan terlebih dahulu agar sesuai kebijakan resmi JOKI.IN. Silakan konfirmasi langsung bersama Admin resmi pada jam aktif {ADMIN_HOURS_WIB}."
        )
    };

    PolicyValidationResult {
        passed,
        violations,
        sanitized_reply: final_reply,
        factual_consistent: passed,
        policy_conflict_detected: false,
    }
}

pub fn build_escalation_summary(
    reason: &str,
    problem: &str,
    memory: &ConversationMemory,
    required_action: &str,
) -> EscalationSummary {
    let service_type = memory
        .session
        .interested_service_id
        .as_deref()
        .and_then(find_service)
        .map(|s| s.title.to_string())
        .or_else(|| {
            memory
                .session
                .unlisted_service_topic
                .as_deref()
                .and_then(find_unlisted)
                .map(|u| u.label.to_string())
        })
        .or_else(|| memory.session.product_mentioned.clone())
        .unwrap_or_else(|| "Belum ditentukan".into());

    let mut collected = Vec::new();
    if let Some(n) = &memory.session.customer_name {
        collected.push(format!("Nama: {n}"));
    }
    if let Some(code) = &memory.session.order_code {
        collected.push(format!("Order ID: {code}"));
    }
    if let Some(dl) = &memory.session.deadline_text {
        collected.push(format!("Deadline: {dl}"));
    }
    if let Some(vol) = &memory.session.volume_text {
        collected.push(format!("Volume: {vol}"));
    }
    if let Some(b) = memory.session.budget_idr {
        collected.push(format!("Budget: Rp{b}"));
    }
    if let Some(pt) = &memory.session.purchase_time_text {
        collected.push(format!("Waktu pembelian: {pt}"));
    }
    if collected.is_empty() {
        collected.push("Belum ada detail transaksi/brief lengkap.".into());
    }

    EscalationSummary {
        required: true,
        dispatched_to_live_system: false,
        reason: reason.into(),
        customer_problem: problem.into(),
        service_type,
        collected_info: collected,
        last_status: memory.state,
        required_action: required_action.into(),
        official_admin_channels: ADMIN_WHATSAPPS.iter().map(|s| (*s).to_string()).collect(),
    }
}
