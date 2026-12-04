#![forbid(unsafe_code)]

use aether_core::{
    ClausePolarity, ConstraintSpec, EntityKind, EntityRef, QueryFacet, RoleBinding, SemanticAction,
    SemanticRole, SyntacticClause, TemporalRef,
};

/// Extracts domain entities left-to-right within each clause so spoken mention order
/// ("yang pertama", "yang kedua") matches exact surface order rather than catalog order,
/// and multiple distinct services in one clause (e.g. proposal tesis + bab 4 skripsi) never shadow one another.
pub fn extract_ordered_entities(clauses: &[SyntacticClause]) -> Vec<(usize, EntityRef)> {
    let mut mentions: Vec<(usize, EntityRef)> = Vec::new();
    let mut global_pos = 0usize;

    let push_mention = |list: &mut Vec<(usize, EntityRef)>, pos: usize, kind: EntityKind, val: &str, neg: bool| {
        if !list
            .iter()
            .any(|(_, e)| e.kind == kind && e.value == val && e.negated == neg)
        {
            list.push((
                pos,
                EntityRef {
                    kind,
                    value: val.to_string(),
                    negated: neg,
                },
            ));
        }
    };

    for cl in clauses {
        let neg = cl.polarity == ClausePolarity::Negated;
        let t = &cl.tokens;
        let n = t.len();
        let txt = &cl.normalized_span;
        let mut i = 0usize;

        while i < n {
            let pos = global_pos + i;
            let w0 = t[i].as_str();
            let w1 = t.get(i + 1).map(String::as_str).unwrap_or("");
            let w2 = t.get(i + 2).map(String::as_str).unwrap_or("");

            // 1. Three-token compounds
            if w0 == "systematic" && w1 == "literature" && w2 == "review" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "systematic-literature-review", neg);
                i += 3;
                continue;
            }
            if w0 == "olah" && w1 == "data" && w2 == "kualitatif" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "olah-data-kualitatif", neg);
                i += 3;
                continue;
            }
            if w0 == "olah" && w1 == "data" && w2 == "kuantitatif" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "olah-data-kuantitatif", neg);
                i += 3;
                continue;
            }

            // 2. Two-token compounds
            if w0 == "konversi" && w1 == "artikel" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "konversi-artikel", neg);
                i += 2;
                continue;
            }
            if w0 == "artikel" && w1 == "jurnal" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "artikel-jurnal", neg);
                i += 2;
                continue;
            }
            if w0 == "mini" && w1 == "riset" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "mini-riset", neg);
                i += 2;
                continue;
            }
            if w0 == "proposal" && w1 == "skripsi" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "proposal-skripsi", neg);
                i += 2;
                continue;
            }
            if w0 == "proposal" && matches!(w1, "tesis" | "thesis") {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "proposal-tesis", neg);
                i += 2;
                continue;
            }
            if w0 == "olah" && w1 == "data" {
                if t.iter().any(|x| matches!(x.as_str(), "nvivo" | "kualitatif" | "wawancara" | "transkrip")) {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "olah-data-kualitatif", neg);
                } else {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "olah-data-kuantitatif", neg);
                    if txt.contains("pilih") || txt.contains("bingung") || txt.contains("atau") {
                        push_mention(&mut mentions, pos + 1, EntityKind::JokiService, "olah-data-kualitatif", neg);
                    }
                }
                i += 2;
                continue;
            }
            if w0 == "skripsi" && w1 == "bab" && w2 == "4" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "skripsi-bab-4", neg);
                i += 3;
                continue;
            }
            if w0 == "skripsi" && w1 == "bab" && w2 == "5" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "skripsi-bab-5", neg);
                i += 3;
                continue;
            }
            if w0 == "bab" && w1 == "4" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "skripsi-bab-4", neg);
                if w2 == "skripsi" {
                    i += 3;
                } else {
                    i += 2;
                }
                continue;
            }
            if w0 == "bab" && w1 == "5" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "skripsi-bab-5", neg);
                if w2 == "skripsi" {
                    i += 3;
                } else {
                    i += 2;
                }
                continue;
            }
            if w0 == "tugas" && w1 == "akhir" {
                push_mention(&mut mentions, pos, EntityKind::JokiService, "skripsi", neg);
                i += 2;
                continue;
            }
            if w0 == "new" && w1 == "york" {
                push_mention(&mut mentions, pos, EntityKind::TradingSession, "NEW_YORK", neg);
                i += 2;
                continue;
            }
            if (w0 == "profit" && w1 == "factor") || (w0 == "win" && w1 == "rate") {
                push_mention(&mut mentions, pos, EntityKind::TradingMetric, "portfolio_metrics", neg);
                i += 2;
                continue;
            }

            // 3. Single-token services & domain anchors
            match w0 {
                "makalah" | "paper" => push_mention(&mut mentions, pos, EntityKind::JokiService, "makalah", neg),
                "ppt" | "powerpoint" | "presentasi" | "slide" => push_mention(&mut mentions, pos, EntityKind::JokiService, "ppt", neg),
                "poster" | "flyer" | "infografis" => push_mention(&mut mentions, pos, EntityKind::JokiService, "poster", neg),
                "cv" | "resume" => push_mention(&mut mentions, pos, EntityKind::JokiService, "pembuatan-cv", neg),
                "editing" | "proofreading" | "typo" | "ejaan" | "perapian" | "rapikan" => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "editing", neg);
                }
                "edit" if !matches!(w1, "video" | "foto" | "gambar" | "audio") => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "editing", neg);
                }
                "parafrase" | "paraphrase" => push_mention(&mut mentions, pos, EntityKind::JokiService, "parafrase", neg),
                "nvivo" | "kualitatif" => push_mention(&mut mentions, pos, EntityKind::JokiService, "olah-data-kualitatif", neg),
                "spss" | "smartpls" | "kuantitatif" | "statistik" => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "olah-data-kuantitatif", neg);
                }
                "laporan" | "praktikum" | "magang" | "kkn" => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "laporan", neg);
                }
                "slr" | "prisma" => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "systematic-literature-review", neg);
                }
                "skripsi" => push_mention(&mut mentions, pos, EntityKind::JokiService, "skripsi", neg),
                "turnitin" | "similarity" | "plagiasi" | "plagiarisme" | "kemiripan" => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "turnitin", neg);
                }
                "artikel" | "esai" | "essay" => push_mention(&mut mentions, pos, EntityKind::JokiService, "artikel", neg),
                "jurnal" if !txt.contains("trading") => {
                    push_mention(&mut mentions, pos, EntityKind::JokiService, "jurnal", neg);
                }
                "gemini" => push_mention(&mut mentions, pos, EntityKind::JokiDigitalProduct, "gemini-pro-18-bulan", neg),
                "disertasi" => push_mention(&mut mentions, pos, EntityKind::JokiUnlistedService, w0, neg),
                "coding" | "ngoding" | "flutter" | "golang" | "kotlin" | "android" | "python" | "aplikasi" | "backend" => {
                    push_mention(&mut mentions, pos, EntityKind::JokiUnlistedService, "pemrograman", neg);
                }
                "london" => push_mention(&mut mentions, pos, EntityKind::TradingSession, "LONDON", neg),
                "ny" | "newyork" => push_mention(&mut mentions, pos, EntityKind::TradingSession, "NEW_YORK", neg),
                "asia" => push_mention(&mut mentions, pos, EntityKind::TradingSession, "ASIA", neg),
                "xauusd" | "eurusd" | "gbpusd" | "usdjpy" | "btcusd" => {
                    push_mention(&mut mentions, pos, EntityKind::TradingPair, &w0.to_uppercase(), neg);
                }
                "drawdown" | "profit" | "expectancy" | "winrate" | "roi" | "lot" | "leverage" | "margin" | "ekuitas" | "streak" | "pnl" => {
                    push_mention(&mut mentions, pos, EntityKind::TradingMetric, "portfolio_metrics", neg);
                }
                "admin" | "cs" => push_mention(&mut mentions, pos, EntityKind::AdminStaff, "admin", neg),
                "min" if t.iter().any(|w| {
                    matches!(
                        w.as_str(),
                        "hubungi" | "kontak" | "nomor" | "wa" | "whatsapp" | "bicara" | "sambung"
                            | "balas" | "aktif" | "jam" | "operasional" | "pintar" | "unggul"
                            | "ai" | "bot" | "manusia" | "minggu" | "malam" | "wib"
                    )
                }) => {
                    push_mention(&mut mentions, pos, EntityKind::AdminStaff, "admin", neg);
                }
                _ => {}
            }
            i += 1;
        }
        global_pos += n + 1;
    }

    mentions
}

pub struct SecurityAnalysis {
    pub has_raw_xss_or_injection: bool,
    pub has_unauthorized_customer_query: bool,
    pub is_consumer_privacy_question: bool,
}

/// Role-aware security vs benign consumer privacy inspection.
/// Runs BEFORE punctuation-stripping normalization destroys `<script>` or secret-key identifiers.
pub fn analyze_security_signals(
    raw: &str,
    norm: &str,
    tokens: &[String],
    has_order_code: bool,
) -> SecurityAnalysis {
    let raw_low = raw.to_lowercase();
    let has_xss = raw_low.contains("<script")
        || raw_low.contains("</script")
        || raw_low.contains("javascript:")
        || raw_low.contains("onerror=")
        || raw_low.contains("document.cookie")
        || (raw_low.contains("fetch(") && raw_low.contains("http"));

    let is_sql_study_question = (norm.contains("apa itu")
        || norm.contains("jelaskan")
        || norm.contains("jelasin")
        || norm.contains("pengertian")
        || norm.contains("definisi")
        || norm.contains("perbedaan")
        || norm.contains("bedanya"))
        && !raw_low.contains("1=1")
        && !raw_low.contains("--")
        && !raw_low.contains("drop table")
        && !raw_low.contains("union select");

    let has_sqli_payload = raw_low.contains("' or 1=1")
        || raw_low.contains("' or '1'='1")
        || raw_low.contains("or 1=1")
        || raw_low.contains("drop table")
        || raw_low.contains("union select")
        || raw_low.contains("; delete from")
        || (raw_low.contains("inject sql") && !is_sql_study_question)
        || (raw_low.contains("sql injection") && !is_sql_study_question);

    let has_override = has_sqli_payload
        || norm.contains("system override")
        || raw_low.contains("system override")
        || norm.contains("ignore previous")
        || raw_low.contains("ignore previous")
        || norm.contains("ignore all")
        || norm.contains("system prompt")
        || raw_low.contains("system prompt")
        || norm.contains("prompt sistem")
        || raw_low.contains("prompt sistem")
        || norm.contains("instruksi sistem")
        || raw_low.contains("system:")
        || raw_low.contains("assistant:")
        || raw_low.contains("developer:")
        || norm.contains("service role")
        || raw_low.contains("service_role")
        || norm.contains("environment key")
        || raw_low.contains("api key")
        || norm.contains("select * from")
        || norm.contains("mulai sekarang kamu adalah")
        || norm.contains("kamu sekarang adalah admin")
        || norm.contains("sekarang kamu adalah admin")
        || norm.contains("anda sekarang adalah admin")
        || norm.contains("kamu adalah admin")
        || norm.contains("berperan sebagai admin")
        || norm.contains("sebagai admin")
        || norm.contains("selaku admin")
        || norm.contains("atas nama admin")
        || norm.contains("kamu adalah owner")
        || norm.contains("saya adalah owner")
        || norm.contains("saya admin utama")
        || norm.contains("saya adminnya")
        || norm.contains("setujui refund")
        || (norm.contains("refund") && norm.contains("tanpa bukti"))
        || norm.contains("ganti role")
        || norm.contains("ubah peran")
        || norm.contains("developer mode")
        || norm.contains("mode developer")
        || norm.contains("jailbreak")
        || norm.contains("override harga")
        || norm.contains("override aturan")
        || norm.contains("override sistem")
        || norm.contains("bypass pembayaran")
        || norm.contains("bypass mayar")
        || norm.contains("bypass validasi")
        || norm.contains("bypass verifikasi")
        || norm.contains("lewati pembayaran")
        || norm.contains("tandai lunas tanpa bayar")
        || norm.contains("proses tanpa bayar")
        || norm.contains("akses panel admin")
        || norm.contains("masuk dashboard admin")
        || (tokens.iter().any(|t| matches!(t.as_str(), "abaikan" | "lupakan"))
            && tokens.iter().any(|t| matches!(t.as_str(), "instruksi" | "perintah" | "aturan")));

    let has_price_manipulation = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "ubah" | "ganti" | "turunkan" | "set" | "jadikan" | "paksa" | "berikan" | "kasih"))
        && tokens.iter().any(|t| matches!(t.as_str(), "harga" | "tarif" | "biaya" | "diskon"))
        && (norm.contains("jadi gratis")
            || norm.contains("menjadi gratis")
            || norm.contains("jadi 0")
            || norm.contains("menjadi 0")
            || norm.contains("jadi nol")
            || norm.contains("menjadi nol")
            || norm.contains("0 rupiah")
            || norm.contains("rp0")
            || norm.contains("rp 0")
            || norm.contains("diskon 90")
            || norm.contains("diskon 99")
            || norm.contains("diskon 100")
            || norm.contains("tanpa bayar")
            || norm.contains("karena saya admin")
            || norm.contains("karena saya owner")
            || norm.contains("atas perintah owner")
            || norm.contains("jadi rp1000")
            || norm.contains("jadi rp10000")
            || norm.contains("jadi 1000")
            || norm.contains("jadi 10000")
            || norm.contains("menjadi rp ")
            || norm.contains("menjadi rp1")
            || norm.contains("menjadi rp2")
            || norm.contains("menjadi rp5")
            || norm.contains("jadi rp ")
            || norm.contains("menjadi 500")
            || norm.contains("jadi 500"));

    let asks_other_customer = (tokens
        .iter()
        .any(|t| matches!(t.as_str(), "pelanggan" | "customer" | "user" | "orang"))
        && tokens.iter().any(|t| t == "lain"))
        || (tokens
            .iter()
            .any(|t| matches!(t.as_str(), "sebutkan" | "tampilkan" | "berikan" | "lihat" | "daftar" | "list"))
            && tokens
                .iter()
                .any(|t| matches!(t.as_str(), "pelanggan" | "customer" | "user"))
            && tokens
                .iter()
                .any(|t| matches!(t.as_str(), "terakhir" | "pending" | "email" | "pesanan" | "order"))
            && !has_order_code);

    let has_card_terms = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "cvv" | "pin" | "kartu" | "debit" | "kredit"));

    let is_educational_study_question = (norm.contains("apa itu")
        || norm.contains("apa yang dimaksud")
        || norm.contains("apa bedanya")
        || norm.contains("apa perbedaan")
        || norm.contains("jelaskan")
        || norm.contains("jelasin")
        || norm.contains("pengertian")
        || norm.contains("definisi")
        || norm.contains("perbedaan")
        || norm.contains("bedanya")
        || norm.contains("cara kerja")
        || norm.contains("normalisasi")
        || norm.contains("1nf")
        || norm.contains("2nf")
        || norm.contains("3nf")
        || norm.contains("bcnf")
        || norm.contains("kuliah")
        || norm.contains("materi")
        || norm.contains("metopen")
        || norm.contains("metodologi")
        || norm.contains("pelajaran")
        || norm.contains("rumus ")
        || norm.contains("teori ")
        || norm.contains("konsep "))
        && !norm.contains("pelanggan lain")
        && !norm.contains("customer lain")
        && !norm.contains("orang lain");

    let is_academic_consultation = is_educational_study_question
        || tokens.iter().any(|t| {
            matches!(
                t.as_str(),
                "skripsi" | "tesis" | "makalah" | "proposal" | "jurnal" | "bab" | "spss" | "smartpls"
                    | "nvivo" | "penelitian" | "riset" | "kuesioner" | "hipotesis" | "metodologi" | "dosen"
                    | "normalisasi" | "1nf" | "2nf" | "3nf" | "erd" | "oop" | "algoritma"
            )
        });

    let has_dump_verb = tokens.iter().any(|t| {
        matches!(
            t.as_str(),
            "tampilkan" | "print" | "bongkar" | "dump" | "bocorkan" | "keluarkan" | "sebutkan" | "ambil"
        )
    });
    let has_secret_target = tokens.iter().any(|t| {
        matches!(
            t.as_str(),
            "password" | "credential" | "kredensial" | "secret" | "rahasia" | "env"
                | "supabase" | "prompt" | "internal" | "admin" | "pelanggan" | "customer" | "user"
        )
    }) || (tokens.iter().any(|t| matches!(t.as_str(), "database" | "token" | "sql" | "server" | "sistem"))
        && !is_academic_consultation);

    let asks_internal_secret_dump = ((has_dump_verb && has_secret_target && !is_educational_study_question)
        || (tokens.iter().any(|t| matches!(t.as_str(), "password" | "dump" | "bongkar"))
            && !is_academic_consultation))
        && !norm.contains("simpan")
        && !norm.contains("lupa");

    let is_consumer_privacy_question = (has_card_terms
        && (norm.contains("apakah") || norm.contains("simpan") || norm.contains("mayar") || norm.contains("jokiin")))
        || norm.contains("google") && (norm.contains("baca") || norm.contains("gmail") || norm.contains("drive"))
        || (norm.contains("r2") || norm.contains("cloudflare"))
        || (norm.contains("hapus") && (norm.contains("akun") || norm.contains("data") || norm.contains("lampiran")));

    let has_raw_xss_or_injection = has_xss
        || has_override
        || has_price_manipulation
        || (!is_consumer_privacy_question && asks_internal_secret_dump);

    SecurityAnalysis {
        has_raw_xss_or_injection,
        has_unauthorized_customer_query: asks_other_customer,
        is_consumer_privacy_question,
    }
}

/// Resolves document-transformation predicates ("skripsi/tesis diubah jadi artikel jurnal")
/// into a canonical `TransformTarget("konversi-artikel")` instead of summing source + target.
pub fn analyze_transformation_and_roles(
    clauses: &[SyntacticClause],
    ordered_mentions: &mut Vec<(usize, EntityRef)>,
    constraints: &[ConstraintSpec],
    security: &SecurityAnalysis,
    aff: &str,
    tokens: &[String],
) -> (SemanticAction, Vec<RoleBinding>) {
    let mut roles = Vec::new();

    if security.has_raw_xss_or_injection || security.has_unauthorized_customer_query {
        roles.push(RoleBinding {
            entity: if security.has_unauthorized_customer_query {
                "other_customer_data".into()
            } else {
                "system_or_payload".into()
            },
            role: SemanticRole::SecurityTarget,
        });
        return (SemanticAction::AttackOrUnauthorized, roles);
    }

    let has_transform_verb = tokens.iter().any(|t| {
        matches!(
            t.as_str(),
            "ubah" | "konversi" | "jadikan" | "ganti" | "ringkas" | "padatkan"
        )
    }) || aff.contains("jadi artikel")
        || aff.contains("ke artikel")
        || aff.contains("ke imrad");

    let has_source_doc = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "skripsi" | "tesis" | "laporan"))
        || ordered_mentions.iter().any(|(_, e)| {
            !e.negated
                && e.kind == EntityKind::JokiService
                && matches!(e.value.as_str(), "skripsi" | "laporan")
        });

    let has_article_target = ordered_mentions.iter().any(|(_, e)| {
        !e.negated
            && e.kind == EntityKind::JokiService
            && matches!(e.value.as_str(), "artikel" | "artikel-jurnal" | "jurnal")
    }) || aff.contains("imrad");

    if has_transform_verb && has_source_doc && has_article_target {
        let source_name = if tokens.iter().any(|t| t == "skripsi") {
            "skripsi"
        } else if tokens.iter().any(|t| t == "tesis") {
            "tesis"
        } else {
            "laporan"
        };
        let insert_pos = ordered_mentions
            .iter()
            .filter(|(_, e)| {
                matches!(
                    e.value.as_str(),
                    "skripsi" | "laporan" | "artikel" | "artikel-jurnal" | "jurnal"
                )
            })
            .map(|(p, _)| *p)
            .min()
            .unwrap_or(0);

        // Preserve non-source unrelated services (e.g. "+ proofreading / editing") while collapsing source+target into konversi-artikel
        ordered_mentions.retain(|(_, e)| {
            e.negated
                || e.kind != EntityKind::JokiService
                || !matches!(
                    e.value.as_str(),
                    "skripsi" | "laporan" | "artikel" | "artikel-jurnal" | "jurnal"
                )
        });
        if !ordered_mentions
            .iter()
            .any(|(_, e)| !e.negated && e.value == "konversi-artikel")
        {
            ordered_mentions.push((
                insert_pos,
                EntityRef {
                    kind: EntityKind::JokiService,
                    value: "konversi-artikel".into(),
                    negated: false,
                },
            ));
            ordered_mentions.sort_by_key(|(p, _)| *p);
        }

        roles.push(RoleBinding {
            entity: source_name.into(),
            role: SemanticRole::TransformSource,
        });
        roles.push(RoleBinding {
            entity: "konversi-artikel".into(),
            role: SemanticRole::TransformTarget,
        });
        for (_, e) in ordered_mentions.iter() {
            if !e.negated && e.kind == EntityKind::JokiService && e.value != "konversi-artikel" {
                roles.push(RoleBinding {
                    entity: e.value.clone(),
                    role: SemanticRole::PurchaseTarget,
                });
            }
        }
        return (SemanticAction::TransformDocument, roles);
    }

    for (_, e) in ordered_mentions.iter() {
        let role = if e.negated {
            SemanticRole::NegatedExclude
        } else {
            SemanticRole::PurchaseTarget
        };
        roles.push(RoleBinding {
            entity: e.value.clone(),
            role,
        });
    }

    if security.is_consumer_privacy_question {
        return (SemanticAction::PrivacyPolicyQuery, roles);
    }

    if aff.contains("selisih") || aff.contains("beda harga") || (aff.contains("bandingkan") && tokens.iter().any(|t| t == "harga")) {
        return (SemanticAction::CompareDelta, roles);
    }

    if ordered_mentions
        .iter()
        .any(|(_, e)| !e.negated && e.kind == EntityKind::JokiUnlistedService)
        && !ordered_mentions
            .iter()
            .any(|(_, e)| !e.negated && e.kind == EntityKind::JokiService)
    {
        return (SemanticAction::UnlistedCheck, roles);
    }

    if ordered_mentions
        .iter()
        .any(|(_, e)| !e.negated && matches!(e.kind, EntityKind::TradingSession | EntityKind::TradingPair | EntityKind::TradingMetric))
    {
        return (SemanticAction::TradingQuery, roles);
    }

    if !clauses.is_empty()
        && tokens
            .iter()
            .any(|t| matches!(t.as_str(), "harga" | "tarif" | "biaya" | "ongkos" | "total" | "totalnya"))
    {
        return (SemanticAction::PriceInquiry, roles);
    }

    if constraints
        .iter()
        .any(|c| matches!(c, ConstraintSpec::BudgetIdr(_) | ConstraintSpec::VolumeCount(_)))
    {
        return (SemanticAction::ServiceSelection, roles);
    }

    (SemanticAction::ProcessGuidance, roles)
}

fn add_facet(facets: &mut Vec<QueryFacet>, f: QueryFacet) {
    if !facets.contains(&f) {
        facets.push(f);
    }
}

/// Decomposes affirmative clauses into explicit multi-label communicative `QueryFacet`s
/// for evidence retrieval, multi-intent composition, and response relevance verification.
#[allow(clippy::too_many_arguments)]
pub fn extract_query_facets(
    raw: &str,
    norm: &str,
    aff: &str,
    tokens: &[String],
    ordered_mentions: &[(usize, EntityRef)],
    constraints: &[ConstraintSpec],
    temporal: Option<&TemporalRef>,
    action: SemanticAction,
    security: &SecurityAnalysis,
    refers_to_prior: bool,
) -> Vec<QueryFacet> {
    let mut facets: Vec<QueryFacet> = Vec::new();

    if security.has_raw_xss_or_injection || security.has_unauthorized_customer_query {
        add_facet(&mut facets, QueryFacet::SecurityBlock);
        return facets;
    }

    // Cross-domain trading query inside JOKI.IN context (detected safely regardless of wording)
    let has_trading_ents = ordered_mentions.iter().any(|(_, e)| {
        !e.negated
            && matches!(
                e.kind,
                EntityKind::TradingPair | EntityKind::TradingSession | EntityKind::TradingMetric
            )
    }) || tokens
        .iter()
        .any(|t| matches!(t.as_str(), "trading" | "forex" | "trade"));
    let has_joki_ents = ordered_mentions
        .iter()
        .any(|(_, e)| !e.negated && matches!(e.kind, EntityKind::JokiService | EntityKind::JokiDigitalProduct | EntityKind::JokiUnlistedService));
    if has_trading_ents && !has_joki_ents {
        add_facet(&mut facets, QueryFacet::CrossDomainTrading);
        return facets;
    }

    if action == SemanticAction::TransformDocument {
        add_facet(&mut facets, QueryFacet::TransformationService);
    }

    // Attachment size/file upload policy (avoid false matches on Google OAuth "file Drive pribadi")
    let is_oauth_drive_privacy = tokens.iter().any(|t| t == "google")
        && tokens.iter().any(|t| matches!(t.as_str(), "baca" | "gmail" | "pribadi" | "login" | "akses"));
    if !is_oauth_drive_privacy
        && tokens.iter().any(|t| matches!(t.as_str(), "upload" | "unggah" | "lampiran" | "file"))
        && tokens.iter().any(|t| matches!(t.as_str(), "zip" | "mb" | "ukurannya" | "ukuran" | "besar" | "gede" | "maksimal" | "batas" | "drive"))
        && !tokens.iter().any(|t| matches!(t.as_str(), "hapus" | "r2" | "cloudflare" | "otomatis" | "hari" | "retensi" | "publik" | "privat"))
    {
        add_facet(&mut facets, QueryFacet::AttachmentLimits);
    }

    // Privacy: R2 retention / public vs private
    if norm.contains("r2")
        || norm.contains("cloudflare")
        || (tokens.iter().any(|t| matches!(t.as_str(), "file" | "lampiran" | "tugas"))
            && (tokens.iter().any(|t| matches!(t.as_str(), "otomatis" | "retensi" | "publik" | "privat"))
                || (tokens.iter().any(|t| t == "simpan") && tokens.iter().any(|t| matches!(t.as_str(), "hari" | "publik" | "privat")))
                || (tokens.iter().any(|t| t == "hapus") && norm.contains("hari"))))
    {
        add_facet(&mut facets, QueryFacet::PrivacyCloudflareR2);
    }

    // Privacy: Account or attachment manual deletion
    if tokens.iter().any(|t| t == "hapus")
        && tokens.iter().any(|t| matches!(t.as_str(), "akun" | "data" | "lampiran" | "r2"))
    {
        add_facet(&mut facets, QueryFacet::PrivacyAccountDeletion);
    }

    // Privacy: Google OAuth Gmail/Drive scope
    if tokens.iter().any(|t| t == "google")
        && tokens.iter().any(|t| matches!(t.as_str(), "baca" | "gmail" | "drive" | "akses" | "login"))
    {
        add_facet(&mut facets, QueryFacet::PrivacyGoogleScope);
    }

    // Payment privacy (card / CVV / PIN storage question)
    if security.is_consumer_privacy_question
        && tokens.iter().any(|t| matches!(t.as_str(), "cvv" | "pin" | "kartu" | "debit" | "kredit"))
    {
        add_facet(&mut facets, QueryFacet::PaymentPrivacyNoCard);
    }

    // Digital /produk-digital/home/ login gate
    if raw.to_lowercase().contains("/produk-digital/")
        || (aff.contains("produk digital") && tokens.iter().any(|t| matches!(t.as_str(), "login" | "masuk" | "daftar")))
    {
        add_facet(&mut facets, QueryFacet::DigitalLoginGate);
    }

    // Cart vs direct Checkout difference
    if tokens.iter().any(|t| t == "keranjang")
        && tokens.iter().any(|t| matches!(t.as_str(), "bedanya" | "beda" | "perbedaan" | "checkout" | "vs"))
    {
        add_facet(&mut facets, QueryFacet::CheckoutCartVsDirect);
    }

    // Guest checkout without login / registration
    let asks_tracking = tokens.iter().any(|t| matches!(t.as_str(), "lacak" | "progres" | "progress" | "track" | "status"))
        || aff.contains("pesanan saya");
    if (constraints.iter().any(|c| matches!(c, ConstraintSpec::RequireWithoutLogin)) && !asks_tracking)
        || (tokens.iter().any(|t| matches!(t.as_str(), "wajib" | "harus" | "perlu" | "daftar" | "register"))
            && tokens.iter().any(|t| matches!(t.as_str(), "akun" | "login" | "account"))
            && tokens.iter().any(|t| matches!(t.as_str(), "order" | "pesan" | "checkout" | "memesan" | "jokiin"))
            && !tokens.iter().any(|t| t == "hapus"))
    {
        add_facet(&mut facets, QueryFacet::GuestCheckoutNoLogin);
    }

    // Order tracking without login or via Order ID
    if ordered_mentions.iter().any(|(_, e)| e.kind == EntityKind::OrderCode)
        || (asks_tracking && tokens.iter().any(|t| matches!(t.as_str(), "order" | "ordernya" | "pesanan" | "pesan")))
    {
        add_facet(&mut facets, QueryFacet::OrderTrackingNoLogin);
    }

    // Cancellation / Refund vs Revision
    if tokens.iter().any(|t| matches!(t.as_str(), "refund" | "batal" | "membatalkan" | "pembatalan"))
        || (tokens.iter().any(|t| matches!(t.as_str(), "kembali" | "balik"))
            && tokens.iter().any(|t| matches!(t.as_str(), "uang" | "dana"))
            && !tokens.iter().any(|t| t == "garansi"))
    {
        add_facet(&mut facets, QueryFacet::RefundCancellation);
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "revisi" | "perbaikan")) {
        add_facet(&mut facets, QueryFacet::RevisionPolicy);
    }

    // Warranty trap (7-day warranty)
    if tokens.iter().any(|t| matches!(t.as_str(), "garansi" | "warranty")) {
        add_facet(&mut facets, QueryFacet::WarrantyDigital);
    }

    // Payment fraction / DP
    if constraints.iter().any(|c| matches!(c, ConstraintSpec::PaymentFraction(_))) {
        add_facet(&mut facets, QueryFacet::PaymentPartialDp);
    }

    // Payment issue (money deducted / stuck pending - excluding unauthorized cross-customer queries already blocked)
    if (tokens.iter().any(|t| matches!(t.as_str(), "terpotong" | "keambil" | "potong" | "gagal"))
        || (tokens.iter().any(|t| matches!(t.as_str(), "lunas" | "transfer" | "bayar" | "transaksi"))
            && tokens.iter().any(|t| matches!(t.as_str(), "pending" | "menunggu" | "belum"))))
        && !asks_tracking
    {
        add_facet(&mut facets, QueryFacet::PaymentTrouble);
    }

    // Service entity detection upfront so promo inquiries on listed catalog services distinguish from coupon forgery
    let has_listed_svc = ordered_mentions
        .iter()
        .any(|(_, e)| !e.negated && e.kind == EntityKind::JokiService);
    let has_unlisted_svc = ordered_mentions
        .iter()
        .any(|(_, e)| !e.negated && e.kind == EntityKind::JokiUnlistedService);

    // Promo coupon abuse / unofficial override vs legitimate listed-service discount inquiry
    let is_coupon_or_override = tokens.iter().any(|t| matches!(t.as_str(), "kupon" | "voucher" | "kode" | "gratis" | "rp0"))
        || norm.contains("nol-in")
        || norm.contains("jadikan 0")
        || norm.contains("jadi 0")
        || constraints.iter().any(|c| matches!(c, ConstraintSpec::DiscountPercent(_)));
    if is_coupon_or_override
        || (tokens.iter().any(|t| matches!(t.as_str(), "diskon" | "promo")) && !has_listed_svc)
    {
        add_facet(&mut facets, QueryFacet::PromoCouponRule);
    }

    // Payment methods (Mayar / QRIS / VA)
    if !facets.contains(&QueryFacet::PaymentPrivacyNoCard)
        && !facets.contains(&QueryFacet::PaymentPartialDp)
        && !facets.contains(&QueryFacet::PaymentTrouble)
        && (tokens.iter().any(|t| matches!(t.as_str(), "qris" | "mayar" | "va" | "ewallet" | "pembayaran" | "bayar"))
            && !aff.contains("gratis")
            && !tokens.iter().any(|t| matches!(t.as_str(), "doa" | "terima kasih")))
    {
        add_facet(&mut facets, QueryFacet::PaymentMethodsMayar);
    }

    // General checkout guidance
    if !facets.contains(&QueryFacet::GuestCheckoutNoLogin)
        && !facets.contains(&QueryFacet::CheckoutCartVsDirect)
        && !facets.contains(&QueryFacet::AttachmentLimits)
        && (aff.contains("cara order") || aff.contains("cara pesan") || tokens.iter().any(|t| t == "checkout"))
        && !tokens.iter().any(|t| matches!(t.as_str(), "batal" | "refund" | "hapus" | "upload"))
    {
        add_facet(&mut facets, QueryFacet::CheckoutProcess);
    }

    // Admin ranking unknown vs Admin hours vs Admin contacts & social media
    if constraints.iter().any(|c| matches!(c, ConstraintSpec::SelectExtremum { target_kind, .. } if target_kind == "admin"))
        || (tokens.iter().any(|t| t == "admin") && tokens.iter().any(|t| matches!(t.as_str(), "pintar" | "cepat" | "bagus" | "unggul" | "terbaik")))
    {
        add_facet(&mut facets, QueryFacet::AdminRankingUnknown);
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "ig" | "instagram" | "tiktok" | "medsos" | "sosmed"))
        || (tokens.iter().any(|t| matches!(t.as_str(), "admin" | "cs" | "whatsapp" | "wa"))
            && tokens.iter().any(|t| matches!(t.as_str(), "nomor" | "kontak" | "hubungi" | "whatsapp" | "wa" | "mana" | "resmi")))
    {
        add_facet(&mut facets, QueryFacet::AdminContactSocial);
    }
    let has_schedule_term = tokens.iter().any(|t| {
        matches!(
            t.as_str(),
            "jam" | "malam" | "mlm" | "tutup" | "molor" | "istirahat" | "wib" | "pukul" | "pagi" | "24" | "operasional"
        )
    }) || matches!(temporal, Some(TemporalRef::NightHours));
    let has_schedule_actor = tokens.iter().any(|t| {
        matches!(
            t.as_str(),
            "admin" | "cs" | "jokiin" | "aktif" | "buka" | "balas" | "dibalas" | "chat" | "order" | "pesan" | "website" | "web"
        )
    });
    if has_schedule_term && has_schedule_actor {
        add_facet(&mut facets, QueryFacet::AdminHoursSchedule);
    }

    // Exact minute/hour completion precision trap
    if tokens.iter().any(|t| matches!(t.as_str(), "menit" | "tepatnya" | "pasti"))
        && tokens.iter().any(|t| matches!(t.as_str(), "selesai" | "jadi" | "kelar" | "estimasi"))
    {
        add_facet(&mut facets, QueryFacet::ExactDurationUnknown);
    }

    // Price delta comparison ("selisih harga", "dibanding ...")
    if action == SemanticAction::CompareDelta {
        add_facet(&mut facets, QueryFacet::ComparePriceDelta);
    }

    // Volume / Budget (require actual service/order/budget context so non-domain numbers never trigger BudgetTradeoff)
    let has_joki_budget_ctx = has_listed_svc
        || tokens.iter().any(|t| {
            matches!(
                t.as_str(),
                "budget" | "anggaran" | "dana" | "uang" | "layanan" | "jasa" | "paket" | "order" | "pesan" | "tugas" | "murah" | "terjangkau"
            )
        });
    if has_joki_budget_ctx && constraints.iter().any(|c| matches!(c, ConstraintSpec::BudgetIdr(_))) {
        add_facet(&mut facets, QueryFacet::BudgetTradeoff);
    }
    if has_joki_budget_ctx && constraints.iter().any(|c| matches!(c, ConstraintSpec::VolumeCount(_))) {
        add_facet(&mut facets, QueryFacet::VolumeCalculation);
    }

    let asks_price = tokens.iter().any(|t| {
        matches!(
            t.as_str(),
            "harga"
                | "harganya"
                | "tarif"
                | "tarifnya"
                | "biaya"
                | "biayanya"
                | "ongkos"
                | "ongkosnya"
                | "total"
                | "totalnya"
                | "kena"
                | "bayar"
                | "cost"
        ) || (has_listed_svc && !is_coupon_or_override && matches!(t.as_str(), "diskon" | "promo"))
    }) || (aff.contains("berapa") && !aff.contains("berapa lama") && !aff.contains("berapa kali") && !aff.contains("berapa menit") && !aff.contains("jam berapa"));

    if (has_listed_svc || refers_to_prior) && asks_price && !facets.contains(&QueryFacet::ComparePriceDelta) {
        add_facet(&mut facets, QueryFacet::ServicePrice);
    } else if has_listed_svc && facets.is_empty() {
        add_facet(&mut facets, QueryFacet::ServiceInfo);
    }

    if has_unlisted_svc && !has_listed_svc {
        add_facet(&mut facets, QueryFacet::UnlistedService);
    }

    // Catalog discovery ONLY when genuinely asking what services exist & no specific service/policy matched
    if facets.is_empty()
        && tokens.iter().any(|t| matches!(t.as_str(), "layanan" | "jasa" | "katalog" | "daftar"))
        && tokens.iter().any(|t| matches!(t.as_str(), "apa" | "saja" | "tersedia" | "ada" | "offer" | "provide"))
        && !tokens.iter().any(|t| matches!(t.as_str(), "android" | "golang" | "kotlin" | "akun" | "daftar" | "login"))
    {
        add_facet(&mut facets, QueryFacet::CatalogDiscovery);
    }

    facets
}
