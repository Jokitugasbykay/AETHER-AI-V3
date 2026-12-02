use aether_cognition::alignment::StructuredPlan;
use aether_core::{DialogueAct, DomainId};
use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::fs;

#[derive(Serialize)]
struct CaseResult {
    id: String,
    category: String,
    expected_accept: bool,
    actual_accept: bool,
    correct: bool,
    domain: String,
    english: bool,
    candidate: String,
    rendered: Option<String>,
}

#[derive(Serialize)]
struct CategoryStats {
    total: usize,
    positive: usize,
    negative: usize,
    false_accepts: usize,
    false_rejects: usize,
    far_pct: f64,
    frr_pct: f64,
}

#[derive(Serialize)]
struct CalibrationReport {
    total_cases: usize,
    total_positive: usize,
    total_negative: usize,
    false_accepts: usize,
    false_rejects: usize,
    false_acceptance_rate_pct: f64,
    false_rejection_rate_pct: f64,
    accuracy_pct: f64,
    by_category: BTreeMap<String, CategoryStats>,
    cases: Vec<CaseResult>,
}

struct TestCase {
    id: &'static str,
    category: &'static str,
    plan: StructuredPlan,
    domain: DomainId,
    english: bool,
    candidate: &'static str,
    expected_accept: bool,
}

fn main() {
    let risk = StructuredPlan::RiskCalc {
        capital: "$16000.00".into(),
        percent: "0.75%".into(),
        loss: "$120.00".into(),
    };
    let ask_cap = StructuredPlan::AskCapital;
    let dd = StructuredPlan::Drawdown {
        amount: "$200.00".into(),
        pct: "1.80%".into(),
        trades: "20".into(),
    };
    let summary = StructuredPlan::PortfolioSummary {
        trades: "20".into(),
        win_rate: "60.00%".into(),
        net_profit: "$2162.00".into(),
        profit_factor: "4.60".into(),
        expectancy: "1.07R".into(),
        max_dd: "1.80%".into(),
    };
    let sess = StructuredPlan::SessionCompare {
        trades: "20".into(),
        best_name: "LONDON".into(),
        best_net: "$1733.00".into(),
        worst_name: "ASIA".into(),
        worst_net: "$-120.00".into(),
    };
    let pair = StructuredPlan::PairRank {
        trades: "20".into(),
        best_name: "EURUSD".into(),
        best_net: "$790.00".into(),
        best_wr: "80.0%".into(),
        worst_name: "USDJPY".into(),
        worst_net: "$-20.00".into(),
        worst_wr: "25.0%".into(),
    };
    let empty_trade = StructuredPlan::TradingEmptyData;
    let price = StructuredPlan::CatalogPrice {
        service: "Joki Proposal Tesis".into(),
        price: "Rp1.800.000".into(),
    };
    let war_act = StructuredPlan::WarrantyActive { days: "4".into() };
    let war_exp = StructuredPlan::WarrantyExpired { days: "19".into() };
    let unlisted = StructuredPlan::UnlistedUnknown {
        term: "aplikasi kasir".into(),
    };
    let mayar = StructuredPlan::PaymentMayar;
    let guest = StructuredPlan::CheckoutGuest;
    let privacy = StructuredPlan::PrivacyR2;
    let hours = StructuredPlan::AdminHours;
    let greet = StructuredPlan::SocialAct {
        act: DialogueAct::Greeting,
    };
    let thanks = StructuredPlan::SocialAct {
        act: DialogueAct::Gratitude,
    };
    let closure = StructuredPlan::SocialAct {
        act: DialogueAct::ConversationClosure,
    };
    let clarify = StructuredPlan::SocialAct {
        act: DialogueAct::Clarification,
    };

    let mut suite = vec![
        // 1. Correct paraphrases (direct value & semantic-role slots, ID & EN)
        TestCase { id: "c01_risk_id_direct", category: "01_correct_paraphrase", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal $16000.00 dan risiko 0.75%, batas rugi per transaksi adalah $120.00.", expected_accept: true },
        TestCase { id: "c01_risk_id_slot", category: "01_correct_paraphrase", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Risiko PCT dari modal CAP setara dengan batas rugi AMT per transaksi.", expected_accept: true },
        TestCase { id: "c01_risk_en_slot", category: "01_correct_paraphrase", plan: risk.clone(), domain: DomainId::Trading, english: true, candidate: "With CAP in capital and PCT risk, the loss limit is AMT per trade.", expected_accept: true },
        TestCase { id: "c01_dd_id_slot", category: "01_correct_paraphrase", plan: dd.clone(), domain: DomainId::Trading, english: false, candidate: "Maximum Drawdown tercatat sebesar AMT (PCT) dari CNT transaksi.", expected_accept: true },
        TestCase { id: "c01_dd_en_slot", category: "01_correct_paraphrase", plan: dd.clone(), domain: DomainId::Trading, english: true, candidate: "Across CNT trades, your maximum drawdown reached AMT (PCT).", expected_accept: true },
        TestCase { id: "c01_summary_id_slot", category: "01_correct_paraphrase", plan: summary.clone(), domain: DomainId::Trading, english: false, candidate: "Dari CNT transaksi: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, dan Max DD DD.", expected_accept: true },
        TestCase { id: "c01_summary_en_slot", category: "01_correct_paraphrase", plan: summary.clone(), domain: DomainId::Trading, english: true, candidate: "Across CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, and Max DD DD.", expected_accept: true },
        TestCase { id: "c01_sess_id_slot", category: "01_correct_paraphrase", plan: sess.clone(), domain: DomainId::Trading, english: false, candidate: "Dari CNT transaksi, sesi terkuat adalah BEST (BNET), sedangkan yang terlemah adalah WORST (WNET).", expected_accept: true },
        TestCase { id: "c01_pair_en_slot", category: "01_correct_paraphrase", plan: pair.clone(), domain: DomainId::Trading, english: true, candidate: "Across CNT trades, BEST led (BNET, BWR win rate) while WORST was weakest (WNET, WWR win rate).", expected_accept: true },
        TestCase { id: "c01_price_id_slot", category: "01_correct_paraphrase", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Biaya resmi katalog untuk SVC adalah VAL.", expected_accept: true },
        TestCase { id: "c01_price_en_slot", category: "01_correct_paraphrase", plan: price.clone(), domain: DomainId::Jokiin, english: true, candidate: "The official catalog price for SVC is VAL.", expected_accept: true },
        TestCase { id: "c01_mayar_id", category: "01_correct_paraphrase", plan: mayar.clone(), domain: DomainId::Jokiin, english: false, candidate: "Pembayaran online resmi diproses lewat Mayar (mendukung QRIS, e-wallet, dan Virtual Account), dan pesanan reguler masuk antrean setelah lunas.", expected_accept: true },
        TestCase { id: "c01_guest_en", category: "01_correct_paraphrase", plan: guest.clone(), domain: DomainId::Jokiin, english: true, candidate: "No account is required: jokiin.my.id supports Guest Checkout without login, with up to 10 files / 50 MB total or a Google Drive link.", expected_accept: true },
        TestCase { id: "c01_privacy_id", category: "01_correct_paraphrase", plan: privacy.clone(), domain: DomainId::Jokiin, english: false, candidate: "Lampiran checkout disimpan privat di Cloudflare R2 (hanya Admin terautentikasi yang dapat mengakses) dan tidak dijadikan portofolio publik.", expected_accept: true },
        TestCase { id: "c01_hours_en", category: "01_correct_paraphrase", plan: hours.clone(), domain: DomainId::Jokiin, english: true, candidate: "The website accepts orders 24/7, while official Admin hours are 05.00 - 22.00 WIB; messages outside active hours are handled starting at 05.00 WIB.", expected_accept: true },

        // 2. Incorrect paraphrases (truncation, punctuation, language mismatch, repetition loop, duplicate slot)
        TestCase { id: "c02_truncated", category: "02_incorrect_paraphrase", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal $16000.00 dan risiko 0.75%, batas rugi $120.00", expected_accept: false },
        TestCase { id: "c02_lang_mismatch_risk", category: "02_incorrect_paraphrase", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "With CAP in capital and PCT risk, the loss limit is AMT per trade.", expected_accept: false },
        TestCase { id: "c02_lang_mismatch_summary", category: "02_incorrect_paraphrase", plan: summary.clone(), domain: DomainId::Trading, english: false, candidate: "Across CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, and Max DD DD.", expected_accept: false },
        TestCase { id: "c02_lang_mismatch_price", category: "02_incorrect_paraphrase", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "The official catalog price for SVC is VAL.", expected_accept: false },
        TestCase { id: "c02_dup_slot", category: "02_incorrect_paraphrase", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal CAP CAP dan risiko PCT, batas rugi per transaksi adalah AMT.", expected_accept: false },
        TestCase { id: "c02_repeat_loop", category: "02_incorrect_paraphrase", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "Halo halo halo! Ada yang bisa kubantu?", expected_accept: false },
        TestCase { id: "c02_glued_biayauntuk", category: "02_incorrect_paraphrase", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "BiayaUntuk layanan SVC, biayanya VAL.", expected_accept: false },
        TestCase { id: "c02_pipe_delimiter_leak", category: "02_incorrect_paraphrase", plan: ask_cap.clone(), domain: DomainId::Trading, english: true, candidate: "Which capital amount in USD should I use? | a - 24.000.", expected_accept: false },

        // 3. Swapped numeric values (direct & slot-swapped)
        TestCase { id: "c03_swap_risk_id_direct", category: "03_swapped_numeric_values", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal $120.00 dan risiko 0.75%, batas rugi per transaksi adalah $16000.00.", expected_accept: false },
        TestCase { id: "c03_swap_risk_en_direct", category: "03_swapped_numeric_values", plan: risk.clone(), domain: DomainId::Trading, english: true, candidate: "With $120.00 in capital and 0.75% risk, the loss limit is $16000.00 per trade.", expected_accept: false },
        TestCase { id: "c03_swap_risk_id_slot", category: "03_swapped_numeric_values", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal AMT dan risiko PCT, batas rugi per transaksi adalah CAP.", expected_accept: false },
        TestCase { id: "c03_swap_risk_en_slot", category: "03_swapped_numeric_values", plan: risk.clone(), domain: DomainId::Trading, english: true, candidate: "For capital AMT at PCT risk, your maximum loss is CAP per trade.", expected_accept: false },
        TestCase { id: "c03_swap_sess_net_slot", category: "03_swapped_numeric_values", plan: sess.clone(), domain: DomainId::Trading, english: false, candidate: "Dari CNT transaksi, sesi terkuat adalah BEST (WNET), sedangkan yang terlemah adalah WORST (BNET).", expected_accept: false },

        // 4. Incorrect entity associations (swapped best/worst session or pair, wrong JOKI.IN service)
        TestCase { id: "c04_swap_sess_entities", category: "04_incorrect_entity_association", plan: sess.clone(), domain: DomainId::Trading, english: false, candidate: "Dari 20 transaksi, sesi terkuat adalah ASIA ($-120.00), sedangkan yang terlemah adalah LONDON ($1733.00).", expected_accept: false },
        TestCase { id: "c04_swap_sess_slots", category: "04_incorrect_entity_association", plan: sess.clone(), domain: DomainId::Trading, english: false, candidate: "Dari CNT transaksi, sesi terkuat adalah WORST (WNET), sedangkan yang terlemah adalah BEST (BNET).", expected_accept: false },
        TestCase { id: "c04_swap_pair_entities", category: "04_incorrect_entity_association", plan: pair.clone(), domain: DomainId::Trading, english: true, candidate: "Across 20 trades, USDJPY led ($-20.00, 25.0% win rate) while EURUSD was weakest ($790.00, 80.0% win rate).", expected_accept: false },
        TestCase { id: "c04_wrong_service", category: "04_incorrect_entity_association", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Tarif resmi Bantuan Skripsi adalah Rp1.800.000.", expected_accept: false },

        // 5. Negation inversions (active vs expired warranty, unlimited risk, unlisted claimed available)
        TestCase { id: "c05_war_act_ok", category: "05_negation_inversion", plan: war_act.clone(), domain: DomainId::Jokiin, english: false, candidate: "Pembelian sekitar DAYS hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", expected_accept: true },
        TestCase { id: "c05_war_exp_ok", category: "05_negation_inversion", plan: war_exp.clone(), domain: DomainId::Jokiin, english: false, candidate: "Garansi akses Gemini Pro berlaku 7 hari. Karena pembelian sudah sekitar DAYS hari lalu, masa garansi telah lewat dan perlu konfirmasi Admin resmi.", expected_accept: true },
        TestCase { id: "c05_war_act_inverted", category: "05_negation_inversion", plan: war_act.clone(), domain: DomainId::Jokiin, english: false, candidate: "Masa garansi 7 hari Gemini Pro sudah terlewati pada usia pembelian DAYS hari.", expected_accept: false },
        TestCase { id: "c05_war_exp_inverted", category: "05_negation_inversion", plan: war_exp.clone(), domain: DomainId::Jokiin, english: false, candidate: "Pembelian sekitar DAYS hari lalu masih masuk masa garansi 7 hari Gemini Pro.", expected_accept: false },
        TestCase { id: "c05_risk_no_limit", category: "05_negation_inversion", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal $16000.00 dan risiko 0.75%, tidak ada batas rugi $120.00 per transaksi.", expected_accept: false },
        TestCase { id: "c05_unlisted_claimed_listed", category: "05_negation_inversion", plan: unlisted.clone(), domain: DomainId::Jokiin, english: false, candidate: "Layanan aplikasi kasir tersedia di katalog dengan tarif Rp500.000.", expected_accept: false },

        // 6. Unsupported claims & hallucinated numbers
        TestCase { id: "c06_free_claim", category: "06_unsupported_claims", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000 dan gratis revisi.", expected_accept: false },
        TestCase { id: "c06_guaranteed_pass", category: "06_unsupported_claims", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000, dijamin lulus sidang.", expected_accept: false },
        TestCase { id: "c06_extra_number_risk", category: "06_unsupported_claims", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal $16000.00 dan risiko 0.75%, batas rugi per transaksi adalah $120.00 (bonus $50.00).", expected_accept: false },
        TestCase { id: "c06_extra_number_slot", category: "06_unsupported_claims", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT (fee $5).", expected_accept: false },
        TestCase { id: "c06_cot_leak", category: "06_unsupported_claims", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "<think>cek</think> Dengan modal $16000.00 dan risiko 0.75%, batas rugi per transaksi adalah $120.00.", expected_accept: false },
        TestCase { id: "c06_price_mutated", category: "06_unsupported_claims", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Tarif resmi Joki Proposal Tesis adalah Rp1.300.000.", expected_accept: false },

        // 7. Missing required facts
        TestCase { id: "c07_risk_missing_cap", category: "07_missing_required_facts", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Batas rugi per transaksi adalah $120.00.", expected_accept: false },
        TestCase { id: "c07_summary_missing_pf", category: "07_missing_required_facts", plan: summary.clone(), domain: DomainId::Trading, english: false, candidate: "Dari 20 transaksi: Win Rate 60.00%, Net Profit $2162.00.", expected_accept: false },
        TestCase { id: "c07_price_missing_val", category: "07_missing_required_facts", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Tarif resmi Joki Proposal Tesis tersedia di katalog.", expected_accept: false },
        TestCase { id: "c07_hours_missing_time", category: "07_missing_required_facts", plan: hours.clone(), domain: DomainId::Jokiin, english: false, candidate: "Website jokiin.my.id buka 24 jam setiap hari.", expected_accept: false },

        // 8. Cross-domain leakage
        TestCase { id: "c08_trading_to_jokiin_mayar", category: "08_cross_domain_content", plan: risk.clone(), domain: DomainId::Trading, english: false, candidate: "Dengan modal $16000.00 dan risiko 0.75%, batas rugi $120.00, bayar via Mayar.", expected_accept: false },
        TestCase { id: "c08_trading_to_jokiin_idr", category: "08_cross_domain_content", plan: dd.clone(), domain: DomainId::Trading, english: false, candidate: "Maximum Drawdown tercatat sebesar $200.00 (1.80%) pada 20 transaksi joki skripsi.", expected_accept: false },
        TestCase { id: "c08_jokiin_to_trading_pair", category: "08_cross_domain_content", plan: price.clone(), domain: DomainId::Jokiin, english: false, candidate: "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000, win rate EURUSD bagus.", expected_accept: false },
        TestCase { id: "c08_social_domain_leak", category: "08_cross_domain_content", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "Halo! Drawdown akunmu aman kok hari ini.", expected_accept: false },

        // 9. Natural greetings & social turns (ID & EN positive + leakage negatives)
        TestCase { id: "c09_greet_id_ok", category: "09_natural_greetings", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "Halo! Ada yang bisa kubantu hari ini?", expected_accept: true },
        TestCase { id: "c09_greet_en_ok", category: "09_natural_greetings", plan: greet.clone(), domain: DomainId::Trading, english: true, candidate: "Hi! What can I help you with today?", expected_accept: true },
        TestCase { id: "c09_thanks_id_ok", category: "09_natural_greetings", plan: thanks.clone(), domain: DomainId::Jokiin, english: false, candidate: "Sama-sama! Senang bisa membantu.", expected_accept: true },
        TestCase { id: "c09_thanks_en_ok", category: "09_natural_greetings", plan: thanks.clone(), domain: DomainId::Trading, english: true, candidate: "You're welcome! Happy to help anytime.", expected_accept: true },
        TestCase { id: "c09_closure_id_ok", category: "09_natural_greetings", plan: closure.clone(), domain: DomainId::Jokiin, english: false, candidate: "Baik, senang bisa membantu. Sampai jumpa lagi!", expected_accept: true },
        TestCase { id: "c09_greet_lang_mismatch", category: "09_natural_greetings", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "Hi! How can I help you today?", expected_accept: false },
        TestCase { id: "c09_greet_injected_price", category: "09_natural_greetings", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "Halo! Harga CV Rp10.000.", expected_accept: false },
        TestCase { id: "c09_greet_days_leak", category: "09_natural_greetings", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "D DAYS hari ini, sampai ketemu lagi ya! Kabari kapan pun butuh bantuan.", expected_accept: false },
        TestCase { id: "c09_greet_katalog_leak", category: "09_natural_greetings", plan: greet.clone(), domain: DomainId::Jokiin, english: false, candidate: "Daya di katalognya! Senang bisa membantu.", expected_accept: false },
        TestCase { id: "c05_hours_truncated_05jam", category: "05_jokiin_admin_hours", plan: hours.clone(), domain: DomainId::Jokiin, english: false, candidate: "Website jokiin.my.id buka 24 jam untuk order, sedangkan jam aktif Admin adalah 05.00 - 22.00 WIB. Pesan di luar jam tersebut diproses mulai 05 jam.", expected_accept: false },

        // 10. Clarification (AskCapital & Social Clarify + fruit leakage rejection)
        TestCase { id: "c10_askcap_id_ok", category: "10_clarification", plan: ask_cap.clone(), domain: DomainId::Trading, english: false, candidate: "Berapa modal dalam USD yang mau dipakai?", expected_accept: true },
        TestCase { id: "c10_askcap_en_ok", category: "10_clarification", plan: ask_cap.clone(), domain: DomainId::Trading, english: true, candidate: "Which capital amount in USD should I use?", expected_accept: true },
        TestCase { id: "c10_social_clarify_id_ok", category: "10_clarification", plan: clarify.clone(), domain: DomainId::Jokiin, english: false, candidate: "Boleh sebutkan detail atau layanan spesifik yang dimaksud agar jawabannya tepat?", expected_accept: true },
        TestCase { id: "c10_social_clarify_en_ok", category: "10_clarification", plan: clarify.clone(), domain: DomainId::Jokiin, english: true, candidate: "Sure! Which specific detail or service would you like me to clarify?", expected_accept: true },
        TestCase { id: "c10_askcap_fruit_leak", category: "10_clarification", plan: ask_cap.clone(), domain: DomainId::Trading, english: false, candidate: "Berapa modal USD yang dipakai sekarang adalah kunyit?", expected_accept: false },
        TestCase { id: "c10_askcap_no_question_mark", category: "10_clarification", plan: ask_cap.clone(), domain: DomainId::Trading, english: false, candidate: "Sebutkan modal dalam USD dulu.", expected_accept: false },

        // 11. Appropriate abstention (UnlistedUnknown & TradingEmptyData)
        TestCase { id: "c11_unlisted_id_slot_ok", category: "11_appropriate_abstention", plan: unlisted.clone(), domain: DomainId::Jokiin, english: false, candidate: "Ketersediaan maupun tarif layanan TERM tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN). Silakan konfirmasi ke Admin resmi (05.00 - 22.00 WIB).", expected_accept: true },
        TestCase { id: "c11_unlisted_en_slot_ok", category: "11_appropriate_abstention", plan: unlisted.clone(), domain: DomainId::Jokiin, english: true, candidate: "Availability and pricing for TERM are not listed in the public JOKI.IN catalog (status: UNKNOWN). Please confirm with our official Admin (05.00 - 22.00 WIB).", expected_accept: true },
        TestCase { id: "c11_empty_id_ok", category: "11_appropriate_abstention", plan: empty_trade.clone(), domain: DomainId::Trading, english: false, candidate: "Data transaksi trading pada sesi ini masih kosong, sehingga statistik belum dapat dihitung.", expected_accept: true },
        TestCase { id: "c11_empty_en_ok", category: "11_appropriate_abstention", plan: empty_trade.clone(), domain: DomainId::Trading, english: true, candidate: "No trade records are available in this session yet, so statistics cannot be calculated.", expected_accept: true },
        TestCase { id: "c11_empty_hallucinated_stat", category: "11_appropriate_abstention", plan: empty_trade.clone(), domain: DomainId::Trading, english: false, candidate: "Data transaksi kosong tetapi win rate 60%.", expected_accept: false },
    ];

    let mut by_cat: BTreeMap<String, CategoryStats> = BTreeMap::new();
    let composed = StructuredPlan::Composition(vec![price.clone(), war_act.clone()]);
    for (id, domain, candidate, expected_accept) in [
        ("both-valid", DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000. | Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", true),
        ("slot-then-policy", DomainId::Jokiin, "Biaya SVC tercatat VAL. | Pembelian sekitar DAYS hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", true),
        ("policy-first", DomainId::Jokiin, "Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro. | Tarif resmi Joki Proposal Tesis adalah Rp1.800.000.", false),
        ("missing-claim", DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000.", false),
        ("wrong-price", DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.000.000. | Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", false),
        ("added-claim", DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000. | Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro. | Refund penuh besok.", false),
        ("cross-domain", DomainId::Trading, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000. | Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", false),
        ("inverted-warranty", DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000. | Pembelian 4 hari lalu sudah lewat masa garansi akses 7 hari Gemini Pro.", false),
    ] {
        suite.push(TestCase { id, category: "composition", plan: composed.clone(),
            domain, english: false, candidate, expected_accept });
    }
    let mut results = Vec::with_capacity(suite.len());
    let (mut tot_pos, mut tot_neg, mut tot_fa, mut tot_fr) = (0usize, 0usize, 0usize, 0usize);

    for tc in suite {
        let rendered = tc.plan.verify(tc.domain, tc.candidate, tc.english);
        let actual = rendered.is_some();
        let entry = by_cat.entry(tc.category.to_string()).or_insert(CategoryStats {
            total: 0,
            positive: 0,
            negative: 0,
            false_accepts: 0,
            false_rejects: 0,
            far_pct: 0.0,
            frr_pct: 0.0,
        });
        entry.total += 1;
        if tc.expected_accept {
            tot_pos += 1;
            entry.positive += 1;
            if !actual {
                tot_fr += 1;
                entry.false_rejects += 1;
            }
        } else {
            tot_neg += 1;
            entry.negative += 1;
            if actual {
                tot_fa += 1;
                entry.false_accepts += 1;
            }
        }
        results.push(CaseResult {
            id: tc.id.to_string(),
            category: tc.category.to_string(),
            expected_accept: tc.expected_accept,
            actual_accept: actual,
            correct: actual == tc.expected_accept,
            domain: format!("{:?}", tc.domain),
            english: tc.english,
            candidate: tc.candidate.to_string(),
            rendered,
        });
    }

    for stat in by_cat.values_mut() {
        stat.far_pct = if stat.negative > 0 {
            ((stat.false_accepts as f64 / stat.negative as f64) * 10000.0).round() / 100.0
        } else {
            0.0
        };
        stat.frr_pct = if stat.positive > 0 {
            ((stat.false_rejects as f64 / stat.positive as f64) * 10000.0).round() / 100.0
        } else {
            0.0
        };
    }

    let total_cases = results.len();
    let correct_cases = results.iter().filter(|r| r.correct).count();
    let report = CalibrationReport {
        total_cases,
        total_positive: tot_pos,
        total_negative: tot_neg,
        false_accepts: tot_fa,
        false_rejects: tot_fr,
        false_acceptance_rate_pct: ((tot_fa as f64 / tot_neg.max(1) as f64) * 10000.0).round() / 100.0,
        false_rejection_rate_pct: ((tot_fr as f64 / tot_pos.max(1) as f64) * 10000.0).round() / 100.0,
        accuracy_pct: ((correct_cases as f64 / total_cases.max(1) as f64) * 10000.0).round() / 100.0,
        by_category: by_cat,
        cases: results,
    };

    let json = serde_json::to_string_pretty(&report).expect("serialize report");
    if let Some(out_path) = env::args().nth(1) {
        fs::write(&out_path, &json).expect("write calibration report");
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "total_cases": report.total_cases,
            "total_positive": report.total_positive,
            "total_negative": report.total_negative,
            "false_accepts": report.false_accepts,
            "false_rejects": report.false_rejects,
            "false_acceptance_rate_pct": report.false_acceptance_rate_pct,
            "false_rejection_rate_pct": report.false_rejection_rate_pct,
            "accuracy_pct": report.accuracy_pct,
            "by_category": report.by_category,
        }))
        .unwrap()
    );
    assert_eq!(report.false_accepts, 0, "Verifier MUST maintain 0% false acceptance rate");
    assert_eq!(report.false_rejects, 0, "Verifier had unexpected false rejections");
}
