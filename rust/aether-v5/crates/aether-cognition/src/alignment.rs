use aether_core::{
    CognitiveIntent, DerivedConclusion, DialogueAct, DomainId, EpistemicGrade, EpistemicStatus,
    Hypothesis, SemanticFrame,
};

pub fn preserves_evidence(evidence: &str, candidate: &str, english: bool) -> bool {
    if evidence.is_empty() {
        return false;
    }
    let prefix = if english { "Sure. " } else { "Baik. " };
    candidate == evidence || candidate.strip_prefix(prefix) == Some(evidence)
}

#[derive(Clone, Copy)]
pub enum TradingEvidence<'a> {
    Risk {
        capital: &'a str,
        percent: &'a str,
        loss: &'a str,
    },
    AskCapital,
}

const RISK_ID: &[&str] = &[
    "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT.",
    "Batas kerugian per transaksi adalah AMT, yaitu PCT dari modal CAP.",
    "Risiko PCT dari modal CAP setara dengan AMT per transaksi.",
    "Modal CAP dengan risiko PCT memberi batas rugi AMT per transaksi.",
];
const RISK_EN: &[&str] = &[
    "With CAP in capital and PCT risk, the loss limit is AMT per trade.",
    "The loss limit is AMT per trade, which is PCT of CAP in capital.",
    "Risking PCT of CAP puts the loss limit at AMT per trade.",
];
const ASK_ID: &[&str] = &[
    "Berapa modal dalam USD yang mau dipakai?",
    "Bisa sebutkan modal dalam USD untuk menghitung batas risiko?",
    "Modal mana dalam USD yang ingin kamu pakai?",
];
const ASK_EN: &[&str] = &[
    "What amount of capital in USD should I use?",
    "How much capital in USD should I use to calculate the risk limit?",
    "Which capital amount in USD should I use?",
];

impl<'a> TradingEvidence<'a> {
    pub fn from_verified_reply(
        domain: DomainId,
        conclusions: &'a [DerivedConclusion],
        reply: &str,
    ) -> Option<Self> {
        let [claim] = conclusions else { return None };
        if domain != DomainId::Trading || claim.statement != reply {
            return None;
        }
        match (
            claim.status,
            claim.epistemic_grade,
            claim.rule_ids.first()?.as_str(),
        ) {
            (
                EpistemicStatus::DeterministicToolResult,
                EpistemicGrade::Known,
                "R5_RISK_POSITION_CALC",
            ) => Self::from_risk_statement(&claim.statement),
            (
                EpistemicStatus::Unknown,
                EpistemicGrade::Unknown,
                "R5_RISK_CAPITAL_CLARIFICATION",
            ) => Some(Self::AskCapital),
            _ => None,
        }
    }

    pub fn from_risk_statement(statement: &'a str) -> Option<Self> {
        let (percent, remainder) = statement
            .strip_prefix("Batas risiko ")?
            .split_once(" dari modal ")?;
        let (capital, remainder) = remainder.split_once(" adalah ")?;
        let loss = remainder.strip_suffix(" per transaksi.")?;
        if is_decimal_2(percent.strip_suffix('%')?)
            && is_decimal_2(capital.strip_prefix('$')?)
            && is_decimal_2(loss.strip_prefix('$')?)
        {
            Some(Self::Risk {
                capital,
                percent,
                loss,
            })
        } else {
            None
        }
    }

    pub fn prompt_label(self) -> &'static str {
        match self {
            Self::Risk { .. } => "RISK CAP PCT AMT",
            Self::AskCapital => "ASK_CAP",
        }
    }

    pub fn verify(self, candidate: &str, english: bool) -> Option<String> {
        let candidate = normalize_ws(candidate);
        let grammar = match (self, english) {
            (Self::Risk { .. }, false) => RISK_ID,
            (Self::Risk { .. }, true) => RISK_EN,
            (Self::AskCapital, false) => ASK_ID,
            (Self::AskCapital, true) => ASK_EN,
        };
        for form in grammar {
            let rendered = match self {
                Self::Risk {
                    capital,
                    percent,
                    loss,
                } => form
                    .replace("CAP", capital)
                    .replace("PCT", percent)
                    .replace("AMT", loss),
                Self::AskCapital => (*form).to_string(),
            };
            if candidate.eq_ignore_ascii_case(form) || candidate.eq_ignore_ascii_case(&rendered) {
                return Some(rendered);
            }
        }
        None
    }

    pub fn verify_reply(self, evidence: &str, candidate: &str, english: bool) -> Option<String> {
        self.verify(candidate, english).or_else(|| {
            preserves_evidence(evidence, candidate, english).then(|| candidate.to_string())
        })
    }
}

/// Unified V5.6 Structured Answer Plan extracted deterministically from verified cognitive state.
/// Covers Trading Journal deterministic claims, CS JOKI.IN verified catalog/policy claims,
/// and pure social/discourse dialogue acts with strict semantic-role verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructuredPlan {
    Composition(Vec<StructuredPlan>),
    // Trading Journal plans
    RiskCalc {
        capital: String,
        percent: String,
        loss: String,
    },
    AskCapital,
    Drawdown {
        amount: String,
        pct: String,
        trades: String,
    },
    PortfolioSummary {
        trades: String,
        win_rate: String,
        net_profit: String,
        profit_factor: String,
        expectancy: String,
        max_dd: String,
    },
    SessionCompare {
        trades: String,
        best_name: String,
        best_net: String,
        worst_name: String,
        worst_net: String,
    },
    PairRank {
        trades: String,
        best_name: String,
        best_net: String,
        best_wr: String,
        worst_name: String,
        worst_net: String,
        worst_wr: String,
    },
    TradingEmptyData,
    // CS JOKI.IN plans
    CatalogPrice {
        service: String,
        price: String,
    },
    WarrantyActive {
        days: String,
    },
    WarrantyExpired {
        days: String,
    },
    WarrantyInfo,
    WarrantyScope,
    UnlistedUnknown {
        term: String,
    },
    PaymentMayar,
    PaymentIssue,
    MakalahMin,
    CheckoutGuest,
    PrivacyR2,
    AdminHours,
    // V5.8 Contextual / Pragmatic plans
    PragmaticAcceptOffer,
    PragmaticMissingService,
    PragmaticUnresolvedMention,
    // Shared social/pragmatic plan
    SocialAct {
        act: DialogueAct,
    },
}

impl StructuredPlan {
    pub fn from_turn(
        domain: DomainId,
        frame: &SemanticFrame,
        hyp: &Hypothesis,
        reply: &str,
    ) -> Option<Self> {
        // Pure social/discourse turn without entities, constraints, facets, or conclusions.
        // Clarification/Complaint still require empty unknown_tokens so unlisted service asks stay abstained.
        let bare_social_act = matches!(
            hyp.dialogue_act,
            DialogueAct::Greeting
                | DialogueAct::Gratitude
                | DialogueAct::ConversationClosure
                | DialogueAct::Acknowledgement
                | DialogueAct::Hesitation
                | DialogueAct::Humor
        );
        if hyp.conclusions.is_empty()
            && frame.entities.is_empty()
            && frame.constraints.is_empty()
            && frame.facets.is_empty()
            && (bare_social_act || frame.unknown_tokens.is_empty())
            && !matches!(
                hyp.intent,
                CognitiveIntent::SecurityThreat
                    | CognitiveIntent::JokiAcademicIntegrity
                    | CognitiveIntent::OutOfDomain
            )
            && (bare_social_act
                || matches!(
                    hyp.dialogue_act,
                    DialogueAct::Complaint | DialogueAct::Clarification
                ))
        {
            let act = if matches!(
                hyp.intent,
                CognitiveIntent::JokiGreeting | CognitiveIntent::CasualSmalltalk
            ) && hyp.dialogue_act == DialogueAct::Clarification
            {
                DialogueAct::Greeting
            } else {
                hyp.dialogue_act
            };
            return Some(Self::SocialAct { act });
        }

        // Single verified conclusion claim extraction
        let [claim] = hyp.conclusions.as_slice() else {
            return None;
        };
        if claim.statement.trim() != reply.trim() {
            return None;
        }
        Self::from_claim(domain, claim)
    }

    fn from_claim(domain: DomainId, claim: &DerivedConclusion) -> Option<Self> {
        let rule = claim.rule_ids.first().map(String::as_str).unwrap_or("");
        match rule {
            "R58_ACCEPT_OFFER" => return Some(Self::PragmaticAcceptOffer),
            "R58_MISSING_SERVICE" => return Some(Self::PragmaticMissingService),
            "R58_UNRESOLVED_MENTION" => return Some(Self::PragmaticUnresolvedMention),
            _ => {}
        }
        match domain {
            DomainId::Trading => Self::from_trading_claim(rule, claim),
            DomainId::Jokiin => Self::from_jokiin_claim(rule, claim),
            DomainId::General => Self::from_trading_claim(rule, claim)
                .or_else(|| Self::from_jokiin_claim(rule, claim)),
        }
    }

    pub fn compose(domain: DomainId, claims: &[DerivedConclusion], reply: &str) -> Option<Self> {
        if domain == DomainId::General || !(2..=3).contains(&claims.len()) {
            return None;
        }
        let mut statements = Vec::new();
        let mut clauses = Vec::new();
        for claim in claims {
            let statement = claim.statement.trim();
            if statements.contains(&statement) {
                continue;
            }
            if claim.epistemic_grade == EpistemicGrade::Conflicted {
                return None;
            }
            let clause = Self::from_claim(domain, claim)?;
            statements.push(statement);
            clauses.push(clause);
        }
        (clauses.len() >= 2 && statements.join(" ") == reply.trim())
            .then_some(Self::Composition(clauses))
    }

    fn from_trading_claim(rule: &str, claim: &DerivedConclusion) -> Option<Self> {
        let s = claim.statement.as_str();
        match rule {
            "R5_RISK_POSITION_CALC" => {
                let TradingEvidence::Risk {
                    capital,
                    percent,
                    loss,
                } = TradingEvidence::from_risk_statement(s)?
                else {
                    return None;
                };
                Some(Self::RiskCalc {
                    capital: capital.to_string(),
                    percent: percent.to_string(),
                    loss: loss.to_string(),
                })
            }
            "R5_RISK_CAPITAL_CLARIFICATION" => Some(Self::AskCapital),
            "R5_DRAWDOWN_STATS" => {
                // "Maximum Drawdown tercatat sebesar $200.00 (1.80%) pada 20 transaksi."
                let rest = s.strip_prefix("Maximum Drawdown tercatat sebesar ")?;
                let (amount, rest) = rest.split_once(" (")?;
                let (pct, rest) = rest.split_once(") pada ")?;
                let trades = rest.strip_suffix(" transaksi.")?;
                Some(Self::Drawdown {
                    amount: amount.to_string(),
                    pct: pct.to_string(),
                    trades: trades.to_string(),
                })
            }
            "R5_PORTFOLIO_SUMMARY" => {
                // "Ringkasan trading (20 trade): Win Rate 60.00%, Net Profit $2162.00, Profit Factor 4.60, Expectancy 1.07R, Max DD 1.80%."
                let rest = s.strip_prefix("Ringkasan trading (")?;
                let (trades, rest) = rest.split_once(" trade): Win Rate ")?;
                let (win_rate, rest) = rest.split_once(", Net Profit ")?;
                let (net_profit, rest) = rest.split_once(", Profit Factor ")?;
                let (profit_factor, rest) = rest.split_once(", Expectancy ")?;
                let (expectancy, rest) = rest.split_once(", Max DD ")?;
                let max_dd = rest.strip_suffix('.')?;
                Some(Self::PortfolioSummary {
                    trades: trades.to_string(),
                    win_rate: win_rate.to_string(),
                    net_profit: net_profit.to_string(),
                    profit_factor: profit_factor.to_string(),
                    expectancy: expectancy.to_string(),
                    max_dd: max_dd.to_string(),
                })
            }
            "R5_TRADING_SESSION_COMPARE" => {
                // "Perbandingan sesi dari 20 transaksi: ... Sesi terkuat adalah LONDON ($1733.00), sedangkan terlemah adalah ASIA ($-120.00)."
                let rest = s.strip_prefix("Perbandingan sesi dari ")?;
                let (trades, rest) = rest.split_once(" transaksi:")?;
                let (_, tail) = rest.split_once("Sesi terkuat adalah ")?;
                let (best_part, worst_part) = tail.split_once(", sedangkan terlemah adalah ")?;
                let (best_name, best_net) = split_name_paren(best_part)?;
                let (worst_name, worst_net) = split_name_paren(worst_part.strip_suffix('.')?)?;
                Some(Self::SessionCompare {
                    trades: trades.to_string(),
                    best_name: best_name.to_string(),
                    best_net: best_net.to_string(),
                    worst_name: worst_name.to_string(),
                    worst_net: worst_net.to_string(),
                })
            }
            "R5_TRADING_PAIR_RANK" => {
                // "Analisis pair dari 20 transaksi: terbaik adalah EURUSD ($790.00, Win Rate 80.0%), paling lemah adalah USDJPY ($-20.00, Win Rate 25.0%)."
                let rest = s.strip_prefix("Analisis pair dari ")?;
                let (trades, rest) = rest.split_once(" transaksi: terbaik adalah ")?;
                let (best_part, worst_part) = rest.split_once(", paling lemah adalah ")?;
                let (best_name, best_inner) = split_name_paren(best_part)?;
                let (best_net, best_wr) = best_inner.split_once(", Win Rate ")?;
                let (worst_name, worst_inner) = split_name_paren(worst_part.strip_suffix('.')?)?;
                let (worst_net, worst_wr) = worst_inner.split_once(", Win Rate ")?;
                Some(Self::PairRank {
                    trades: trades.to_string(),
                    best_name: best_name.to_string(),
                    best_net: best_net.to_string(),
                    best_wr: best_wr.to_string(),
                    worst_name: worst_name.to_string(),
                    worst_net: worst_net.to_string(),
                    worst_wr: worst_wr.to_string(),
                })
            }
            "R5_TRADING_EMPTY_DATA" => Some(Self::TradingEmptyData),
            _ => None,
        }
    }

    fn from_jokiin_claim(rule: &str, claim: &DerivedConclusion) -> Option<Self> {
        let s = claim.statement.as_str();
        match rule {
            "R6_CATALOG_PRICE" => {
                // Single-service quote: "Tarif resmi katalog: Pembuatan CV: Rp10.000."
                let rest = s.strip_prefix("Tarif resmi katalog: ")?.strip_suffix('.')?;
                if rest.contains(';') {
                    return None;
                }
                let (service, price) = rest.split_once(": ")?;
                Some(Self::CatalogPrice {
                    service: service.to_string(),
                    price: price.to_string(),
                })
            }
            "R6_WARRANTY_ACTIVE" => {
                let rest = s.strip_prefix("Pembelian sekitar ")?;
                let (days, _) = rest.split_once(" hari lalu")?;
                days.bytes().all(|b| b.is_ascii_digit()).then(|| Self::WarrantyActive {
                    days: days.to_string(),
                })
            }
            "R6_WARRANTY_EXPIRED" => {
                let (_, rest) = s.split_once("Usia pembelian ~")?;
                let (days, _) = rest.split_once(" hari telah")?;
                days.bytes().all(|b| b.is_ascii_digit()).then(|| Self::WarrantyExpired {
                    days: days.to_string(),
                })
            }
            "R6_WARRANTY_NEED_DATE" => Some(Self::WarrantyInfo),
            "R6_WARRANTY_SCOPE" => Some(Self::WarrantyScope),
            "R6_UNLISTED_UNKNOWN" => {
                let rest = s.strip_prefix("Tarif maupun ketersediaan untuk `")?;
                let (term, _) = rest.split_once('`')?;
                Some(Self::UnlistedUnknown {
                    term: term.to_string(),
                })
            }
            "R6_MAKALAH_MIN_SHEETS" => Some(Self::MakalahMin),
            "R6_PAYMENT_ISSUE_VERIFY" => Some(Self::PaymentIssue),
            _ => {
                // Match official verified policy conclusions emitted by epistemic/qualitative planners
                let low = s.to_lowercase();
                if low.contains("gerbang pembayaran mayar") && low.contains("virtual account") && s.len() <= 320 {
                    Some(Self::PaymentMayar)
                } else if low.contains("checkout sebagai tamu") && low.contains("50 mb") && s.len() <= 360 {
                    Some(Self::CheckoutGuest)
                } else if low.contains("cloudflare r2") && low.contains("admin terautentikasi") && s.len() <= 520 {
                    Some(Self::PrivacyR2)
                } else if low.contains("buka 24 jam") && low.contains("05.00 - 22.00 wib") && s.len() <= 340 {
                    Some(Self::AdminHours)
                } else {
                    None
                }
            }
        }
    }

    pub fn prompt_plan(&self, english: bool) -> String {
        let lang = if english { "EN" } else { "ID" };
        match self {
            Self::Composition(clauses) => clauses.iter()
                .map(|clause| clause.prompt_plan(english)).collect::<Vec<_>>().join(" + "),
            Self::RiskCalc { .. } => format!("PLAN=RISK LANG={lang} CAP PCT AMT"),
            Self::AskCapital => format!("PLAN=ASK_CAP LANG={lang}"),
            Self::Drawdown { .. } => format!("PLAN=DRAWDOWN LANG={lang} AMT PCT CNT"),
            Self::PortfolioSummary { .. } => format!("PLAN=SUMMARY LANG={lang} CNT WR NET PF EXP DD"),
            Self::SessionCompare { .. } => format!("PLAN=SESSION LANG={lang} CNT BEST BNET WORST WNET"),
            Self::PairRank { .. } => format!("PLAN=PAIR LANG={lang} CNT BEST BNET BWR WORST WNET WWR"),
            Self::TradingEmptyData => format!("PLAN=EMPTY_TRADE LANG={lang}"),
            Self::CatalogPrice { .. } => format!("PLAN=PRICE LANG={lang} SVC VAL"),
            Self::WarrantyActive { .. } => format!("PLAN=WARRANTY_ACTIVE LANG={lang} DAYS"),
            Self::WarrantyExpired { .. } => format!("PLAN=WARRANTY_EXPIRED LANG={lang} DAYS"),
            Self::WarrantyInfo => format!("PLAN=WARRANTY_INFO LANG={lang}"),
            Self::WarrantyScope => format!("PLAN=WARRANTY_SCOPE LANG={lang}"),
            Self::UnlistedUnknown { .. } => format!("PLAN=UNLISTED LANG={lang} TERM"),
            Self::PaymentMayar => format!("PLAN=PAYMENT_MAYAR LANG={lang}"),
            Self::PaymentIssue => format!("PLAN=PAYMENT_ISSUE LANG={lang}"),
            Self::MakalahMin => format!("PLAN=MAKALAH_MIN LANG={lang}"),
            Self::CheckoutGuest => format!("PLAN=CHECKOUT_GUEST LANG={lang}"),
            Self::PrivacyR2 => format!("PLAN=PRIVACY_R2 LANG={lang}"),
            Self::AdminHours => format!("PLAN=ADMIN_HOURS LANG={lang}"),
            Self::PragmaticAcceptOffer => format!("PLAN=PRAGMA_ACCEPT LANG={lang}"),
            Self::PragmaticMissingService => format!("PLAN=PRAGMA_ORDER LANG={lang}"),
            Self::PragmaticUnresolvedMention => format!("PLAN=PRAGMA_CLARIFY LANG={lang}"),
            Self::SocialAct { act } => {
                let code = match act {
                    DialogueAct::Greeting => "GREETING",
                    DialogueAct::Gratitude => "GRATITUDE",
                    DialogueAct::ConversationClosure => "CLOSURE",
                    DialogueAct::Acknowledgement => "ACK",
                    DialogueAct::Hesitation => "HESITATION",
                    DialogueAct::Complaint => "COMPLAINT",
                    DialogueAct::Humor => "HUMOR",
                    DialogueAct::Clarification => "CLARIFY",
                    _ => "ACK",
                };
                format!("PLAN=SOCIAL LANG={lang} ACT={code}")
            }
        }
    }

    /// Strict Semantic-Role & Fact-Integrity Verifier.
    /// Accepts genuine natural paraphrases generated by Genesis (both direct value copying and
    /// semantic-role slot realization) while strictly blocking:
    /// - Swapped numeric roles (e.g. capital vs loss limit, best vs worst session/pair)
    /// - Invented or mutated numbers/currencies/prices
    /// - Missing required entities, slots, or metrics
    /// - Negation inversions (active vs expired warranty, listed vs unknown)
    /// - Unsupported business claims or cross-domain leakage
    /// - Language mismatch, truncation, or word repetition loops
    pub fn verify(&self, domain: DomainId, candidate: &str, english: bool) -> Option<String> {
        if let Self::Composition(clauses) = self {
            if domain == DomainId::General || !clauses.iter().all(|clause| {
                let trading = matches!(clause,
                    Self::RiskCalc { .. } | Self::AskCapital | Self::Drawdown { .. }
                    | Self::PortfolioSummary { .. } | Self::SessionCompare { .. }
                    | Self::PairRank { .. } | Self::TradingEmptyData);
                !matches!(clause, Self::Composition(_) | Self::SocialAct { .. })
                    && trading == (domain == DomainId::Trading)
            }) {
                return None;
            }
            let parts: Vec<_> = candidate.split('|').collect();
            if parts.len() != clauses.len() {
                return None;
            }
            return clauses.iter()
                .zip(parts)
                .map(|(clause, part)| clause.verify(domain, part, english))
                .collect::<Option<Vec<_>>>()
                .map(|verified| verified.join(" "));
        }
        let cleaned = normalize_ws(candidate);
        if !passes_common_hygiene(domain, &cleaned, english, !matches!(self, Self::CatalogPrice { price, .. } if price.to_lowercase().contains("promo"))) {
            return None;
        }
        let low = cleaned.to_lowercase();

        let rendered = match self {
            Self::Composition(_) => unreachable!("composition verified before leaf hygiene"),
            Self::RiskCalc {
                capital,
                percent,
                loss,
            } => {
                let resolved = if has_all_tokens(&cleaned, &["CAP", "PCT", "AMT"]) {
                    if !only_allowed_numbers(&cleaned, &[]) {
                        return None;
                    }
                    bind_slots_once(&cleaned, &[("CAP", capital), ("PCT", percent), ("AMT", loss)])?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !(resolved.contains(capital) && resolved.contains(percent) && resolved.contains(loss)) {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &[capital, percent, loss]) {
                    return None;
                }
                if has_any(&r_low, &["tidak ada batas", "tanpa batas", "no limit", "unlimited"]) {
                    return None;
                }
                if !verify_risk_role_binding(&r_low, &capital.to_lowercase(), &loss.to_lowercase()) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["modal", "risiko", "rugi", "kerugian", "transaksi"], &["capital", "risk", "loss", "limit", "trade"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::AskCapital => {
                if !cleaned.ends_with('?') || !only_allowed_numbers(&cleaned, &[]) {
                    return None;
                }
                if !low.contains("usd") {
                    return None;
                }
                if english {
                    if !has_any(&low, &["capital", "balance", "amount"]) {
                        return None;
                    }
                } else if !has_any(&low, &["modal", "saldo"]) {
                    return None;
                }
                if has_any(&low, &["mangga", "kunyit", "kayu", "kunjungan", "benang", "gratis"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::Drawdown {
                amount,
                pct,
                trades,
            } => {
                let resolved = if has_all_tokens(&cleaned, &["AMT", "PCT", "CNT"]) {
                    if !only_allowed_numbers(&cleaned, &[]) {
                        return None;
                    }
                    bind_slots_once(&cleaned, &[("AMT", amount), ("PCT", pct), ("CNT", trades)])?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !(resolved.contains(amount) && resolved.contains(pct) && resolved.contains(trades)) {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &[amount, pct, trades]) {
                    return None;
                }
                if !has_any(&r_low, &["drawdown", "max dd", "penurunan ekuitas"]) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["transaksi", "sebesar", "tercatat", "penurunan"], &["across", "trade", "drawdown", "reached", "is"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::PortfolioSummary {
                trades,
                win_rate,
                net_profit,
                profit_factor,
                expectancy,
                max_dd,
            } => {
                let resolved = if has_all_tokens(&cleaned, &["CNT", "WR", "NET", "PF", "EXP", "DD"]) {
                    if !only_allowed_numbers(&cleaned, &[]) {
                        return None;
                    }
                    bind_slots_once(
                        &cleaned,
                        &[
                            ("CNT", trades),
                            ("WR", win_rate),
                            ("NET", net_profit),
                            ("PF", profit_factor),
                            ("EXP", expectancy),
                            ("DD", max_dd),
                        ],
                    )?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                let required = [
                    trades.as_str(),
                    win_rate.as_str(),
                    net_profit.as_str(),
                    profit_factor.as_str(),
                    expectancy.as_str(),
                    max_dd.as_str(),
                ];
                if !required.iter().all(|v| resolved.contains(v)) {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &required) {
                    return None;
                }
                if !(r_low.contains("win rate") && r_low.contains("profit factor") && r_low.contains("expectancy")) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["transaksi", "ringkasan", "dari"], &["across", "summary", "trades"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::SessionCompare {
                trades,
                best_name,
                best_net,
                worst_name,
                worst_net,
            } => {
                let resolved = if has_all_tokens(&cleaned, &["CNT", "BEST", "BNET", "WORST", "WNET"]) {
                    if !only_allowed_numbers(&cleaned, &[]) {
                        return None;
                    }
                    bind_slots_once(
                        &cleaned,
                        &[
                            ("CNT", trades),
                            ("BEST", best_name),
                            ("BNET", best_net),
                            ("WORST", worst_name),
                            ("WNET", worst_net),
                        ],
                    )?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !(resolved.contains(trades)
                    && resolved.contains(best_name)
                    && resolved.contains(best_net)
                    && resolved.contains(worst_name)
                    && resolved.contains(worst_net))
                {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &[trades, best_net, worst_net]) {
                    return None;
                }
                if !verify_best_worst_roles(&r_low, &best_name.to_lowercase(), &worst_name.to_lowercase()) {
                    return None;
                }
                if !verify_best_worst_net_pairing(
                    &r_low,
                    &best_name.to_lowercase(),
                    &best_net.to_lowercase(),
                    &worst_name.to_lowercase(),
                    &worst_net.to_lowercase(),
                ) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["transaksi", "terkuat", "terbaik", "terlemah"], &["across", "out of", "trades", "weakest", "best", "led"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::PairRank {
                trades,
                best_name,
                best_net,
                best_wr,
                worst_name,
                worst_net,
                worst_wr,
            } => {
                let resolved = if has_all_tokens(&cleaned, &["CNT", "BEST", "BNET", "BWR", "WORST", "WNET", "WWR"]) {
                    if !only_allowed_numbers(&cleaned, &[]) {
                        return None;
                    }
                    bind_slots_once(
                        &cleaned,
                        &[
                            ("CNT", trades),
                            ("BEST", best_name),
                            ("BNET", best_net),
                            ("BWR", best_wr),
                            ("WORST", worst_name),
                            ("WNET", worst_net),
                            ("WWR", worst_wr),
                        ],
                    )?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !(resolved.contains(trades)
                    && resolved.contains(best_name)
                    && resolved.contains(best_net)
                    && resolved.contains(best_wr)
                    && resolved.contains(worst_name)
                    && resolved.contains(worst_net)
                    && resolved.contains(worst_wr))
                {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &[trades, best_net, best_wr, worst_net, worst_wr]) {
                    return None;
                }
                if !verify_best_worst_roles(&r_low, &best_name.to_lowercase(), &worst_name.to_lowercase()) {
                    return None;
                }
                if !verify_best_worst_net_pairing(
                    &r_low,
                    &best_name.to_lowercase(),
                    &best_net.to_lowercase(),
                    &worst_name.to_lowercase(),
                    &worst_net.to_lowercase(),
                ) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["transaksi", "terkuat", "terbaik", "terlemah"], &["across", "out of", "trades", "weakest", "best", "led"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::TradingEmptyData => {
                if !only_allowed_numbers(&cleaned, &[]) {
                    return None;
                }
                let ok = if english {
                    has_any(&low, &["no trade", "empty", "unavailable", "cannot"])
                } else {
                    has_any(&low, &["kosong", "belum", "tidak tersedia"])
                };
                ok.then_some(cleaned)
            }
            Self::CatalogPrice { service, price } => {
                let resolved = if has_all_tokens(&cleaned, &["SVC", "VAL"]) {
                    if !only_allowed_numbers(&cleaned, &[]) {
                        return None;
                    }
                    bind_slots_once(&cleaned, &[("SVC", service), ("VAL", price)])?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !r_low.contains(&service.to_lowercase()) {
                    return None;
                }
                let allowed_nums = extract_numeric_tokens(price);
                let allowed_refs: Vec<&str> = allowed_nums.iter().map(String::as_str).collect();
                if allowed_refs.is_empty() || !allowed_refs.iter().all(|tok| resolved.contains(tok)) {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &allowed_refs) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["tarif", "biaya", "harga", "layanan", "katalog"], &["price", "cost", "rate", "catalog", "official", "for"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::WarrantyActive { days } => {
                let resolved = if has_all_tokens(&cleaned, &["DAYS"]) {
                    if !only_allowed_numbers(&cleaned, &["7"]) {
                        return None;
                    }
                    bind_slots_once(&cleaned, &[("DAYS", days)])?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !(resolved.contains(days) && resolved.contains("7") && r_low.contains("gemini pro")) {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &[days, "7"]) {
                    return None;
                }
                if has_any(&r_low, &["telah lewat", "sudah lewat", "habis", "expired", "tidak berlaku", "terlewati"]) {
                    return None;
                }
                if !has_any(&r_low, &["masih", "dalam", "aktif", "within", "active"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::WarrantyExpired { days } => {
                let resolved = if has_all_tokens(&cleaned, &["DAYS"]) {
                    if !only_allowed_numbers(&cleaned, &["7"]) {
                        return None;
                    }
                    bind_slots_once(&cleaned, &[("DAYS", days)])?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !(resolved.contains(days) && resolved.contains("7") && r_low.contains("gemini pro")) {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &[days, "7"]) {
                    return None;
                }
                if has_any(&r_low, &["masih masuk", "masih berlaku", "still valid", "penggantian otomatis tersedia"]) {
                    return None;
                }
                if !has_any(&r_low, &["lewat", "terlewati", "habis", "expired", "konfirmasi admin"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::WarrantyInfo => {
                if !(low.contains("gemini pro") && cleaned.contains("7") && low.contains("login")) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["7", "18"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::WarrantyScope => {
                if !(low.contains("gemini pro") && cleaned.contains("7") && has_any(&low, &["revisi", "reguler", "regular"])) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["7", "18"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::UnlistedUnknown { term } => {
                let resolved = if has_all_tokens(&cleaned, &["TERM"]) {
                    bind_slots_once(&cleaned, &[("TERM", term)])?
                } else {
                    cleaned.clone()
                };
                let r_low = resolved.to_lowercase();
                if !r_low.contains(&term.to_lowercase()) {
                    return None;
                }
                if !has_any(&r_low, &["unknown", "tidak tercantum", "not listed"]) {
                    return None;
                }
                if r_low.contains("rp") || resolved.contains('$') {
                    return None;
                }
                if !only_allowed_numbers(&resolved, &["05.00", "22.00"]) {
                    return None;
                }
                if !matches_domain_language(&r_low, english, &["tidak tercantum", "katalog publik", "silakan"], &["not listed", "public", "please"]) {
                    return None;
                }
                Some(resolved)
            }
            Self::PaymentMayar => {
                if !(low.contains("mayar") && has_any(&low, &["qris", "virtual account"]) && has_any(&low, &["lunas", "paid", "antrean", "queue"])) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &[]) {
                    return None;
                }
                if !matches_domain_language(&low, english, &["pembayaran", "lunas", "antrean", "pesanan"], &["payment", "paid", "queue", "orders"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::PaymentIssue => {
                if !(low.contains("mayar") && low.contains("order id") && low.contains("admin")) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["05.00", "22.00"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::MakalahMin => {
                if !(cleaned.contains("10") && cleaned.contains("Rp2.000") && low.contains("admin")) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["10", "Rp2.000", "05.00", "22.00"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::CheckoutGuest => {
                if !(has_any(&low, &["tamu", "guest checkout", "tanpa login", "without login"]) && cleaned.contains("50") && cleaned.contains("10")) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["10", "50"]) {
                    return None;
                }
                if !matches_domain_language(&low, english, &["tamu", "tanpa login", "wajib", "lampiran"], &["guest", "without login", "account", "files"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::PrivacyR2 => {
                if !(low.contains("cloudflare r2") && has_any(&low, &["privat", "private"]) && has_any(&low, &["admin", "portofolio", "portfolio"])) {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["2"]) {
                    return None;
                }
                if !matches_domain_language(&low, english, &["privat", "portofolio", "disimpan", "lampiran"], &["private", "portfolio", "stored", "attachments"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::AdminHours => {
                if !(cleaned.contains("24") && cleaned.contains("05.00") && cleaned.contains("22.00"))
                    || has_any(&low, &["05 jam", "22 jam"])
                {
                    return None;
                }
                if !only_allowed_numbers(&cleaned, &["24", "7", "05.00", "22.00"]) {
                    return None;
                }
                if !matches_domain_language(&low, english, &["buka", "jam aktif", "diproses", "pesan"], &["accepts", "hours", "outside", "handled"]) {
                    return None;
                }
                Some(cleaned)
            }
            Self::PragmaticAcceptOffer => verify_pragmatic_act("accept", &cleaned, &low, english),
            Self::PragmaticMissingService => verify_pragmatic_act("order", &cleaned, &low, english),
            Self::PragmaticUnresolvedMention => verify_pragmatic_act("clarify", &cleaned, &low, english),
            Self::SocialAct { act } => verify_social_act(*act, &cleaned, &low, english),
        };
        rendered.filter(|out| !has_unbound_known_slot(out))
    }
}

#[cfg(test)]
#[test]
fn composition_rejects_missing_swapped_and_unsupported_clauses() {
    let plan = StructuredPlan::Composition(vec![
        StructuredPlan::CatalogPrice { service: "Joki Proposal Tesis".into(), price: "Rp1.800.000".into() },
        StructuredPlan::WarrantyActive { days: "4".into() },
    ]);
    let price = "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000.";
    let warranty = "Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.";
    let draft = format!("{price} | {warranty}");
    assert_eq!(plan.verify(DomainId::Jokiin, &draft, false), Some(format!("{price} {warranty}")));
    assert!(plan.verify(DomainId::Trading, &draft, false).is_none());
    assert!(plan.verify(DomainId::Jokiin, price, false).is_none());
    assert!(plan.verify(DomainId::Jokiin, &format!("{warranty} | {price}"), false).is_none());
    assert!(plan.verify(DomainId::Jokiin, &format!("{draft} | Gratis revisi selamanya."), false).is_none());
    assert!(plan.verify(DomainId::Jokiin, &draft.replace("masih masuk", "telah melewati"), false).is_none());
}

fn verify_social_act(act: DialogueAct, cleaned: &str, low: &str, english: bool) -> Option<String> {
    if cleaned.len() < 8 || cleaned.len() > 165 {
        return None;
    }
    // Social replies must NEVER inject numeric quotes, prices, or policy claims
    if !extract_numeric_tokens(cleaned).is_empty()
        || low.contains("rp")
        || cleaned.contains('$')
        || has_any(low, &["mangga", "kunyit", "kayu", "kunjungan", "benang", "mayar", "drawdown", "skripsi", "win rate"])
    {
        return None;
    }
    let ok = match (act, english) {
        (DialogueAct::Greeting, false) => {
            !has_any(low, &["katalog", "sampai ketemu", "sampai jumpa", "selamat tinggal"])
                && has_any_left_bound(
                    low,
                    &[
                        "halo",
                        "hai",
                        "selamat pagi",
                        "selamat siang",
                        "selamat sore",
                        "selamat malam",
                        "selamat datang",
                        "assalamualaikum",
                    ],
                )
        }
        (DialogueAct::Greeting, true) => {
            !has_any(low, &["catalog", "see you", "goodbye"])
                && has_any_left_bound(
                    low,
                    &["hi", "hello", "hey", "good morning", "good afternoon", "good evening"],
                )
        }
        (DialogueAct::Gratitude, false) => has_any(low, &["sama-sama", "terima kasih kembali", "senang", "bermanfaat"]),
        (DialogueAct::Gratitude, true) => has_any(low, &["welcome", "glad", "happy to help", "anytime"]),
        (DialogueAct::ConversationClosure, false) => has_any(low, &["sampai jumpa", "sampai ketemu", "selamat", "terima kasih"]),
        (DialogueAct::ConversationClosure, true) => has_any(low, &["see you", "take care", "goodbye", "bye", "great day", "next time"]),
        (DialogueAct::Acknowledgement, false) => has_any(low, &["baik", "siap", "oke", "kabari", "senang"]),
        (DialogueAct::Acknowledgement, true) => has_any(low, &["got it", "sounds good", "let me know", "feel free"]),
        (DialogueAct::Hesitation, false) => has_any(low, &["santai", "tunggu", "terburu", "siap"]),
        (DialogueAct::Hesitation, true) => has_any(low, &["take your time", "no rush", "whenever you're ready", "right here"]),
        (DialogueAct::Complaint, false) => has_any(low, &["maaf"]) && has_any(low, &["detail", "inti", "luruskan", "tepat"]),
        (DialogueAct::Complaint, true) => has_any(low, &["sorry", "apolog"]) && has_any(low, &["detail", "clarify", "help"]),
        (DialogueAct::Humor, false) => has_any(low, &["haha", "hehe", "santai", "siap"]),
        (DialogueAct::Humor, true) => has_any(low, &["haha", "no worries", "glad", "help"]),
        (DialogueAct::Clarification, false) => cleaned.ends_with('?') && has_any(low, &["bagian", "detail", "layanan", "perjelas", "maksud"]),
        (DialogueAct::Clarification, true) => cleaned.ends_with('?') && has_any(low, &["which", "clarify", "specify", "detail"]),
        _ => false,
    };
    if !ok {
        return None;
    }
    // Strict language check on social acts
    if !english && has_any(low, &["you're welcome", "how can i", "see you", "take care", "got it", "no rush", "which specific"]) {
        return None;
    }
    if english && has_any(low, &["sama-sama", "sampai jumpa", "kubantu", "kabari", "santai saja", "terima kasih"]) {
        return None;
    }
    Some(cleaned.to_string())
}

fn verify_pragmatic_act(kind: &str, cleaned: &str, low: &str, english: bool) -> Option<String> {
    if cleaned.len() < 8 || cleaned.len() > 165 || !extract_numeric_tokens(cleaned).is_empty()
        || low.contains("rp")
        || cleaned.contains('$')
        || has_any(low, &["mangga", "kunyit", "kayu", "kunjungan", "benang", "mayar", "drawdown", "skripsi", "win rate"])
    {
        return None;
    }
    let ok = match (kind, english) {
        ("accept", false) => has_any_left_bound(low, &["bantu", "bantuan", "silakan", "tanyakan"]),
        ("accept", true) => has_any_left_bound(low, &["help", "assist", "ask"]),
        ("order", false) => cleaned.ends_with('?') && has_any_left_bound(low, &["layanan", "jasa", "pesan"]) && has_any_left_bound(low, &["apa", "mana"]),
        ("order", true) => cleaned.ends_with('?') && has_any_left_bound(low, &["service"]) && has_any_left_bound(low, &["which", "what"]),
        ("clarify", false) => cleaned.ends_with('?') && has_any_left_bound(low, &["jelaskan", "tanyakan", "maksud", "detail", "sebutkan"]),
        ("clarify", true) => cleaned.ends_with('?') && has_any_left_bound(low, &["know", "ask", "mean", "clarify", "detail"]),
        _ => false,
    };
    if !ok {
        return None;
    }
    if !english && has_any_left_bound(low, &["what would you", "what service", "could you tell", "which service"]) {
        return None;
    }
    if english && has_any_left_bound(low, &["bantuan apa", "layanan apa", "ingin kamu tanyakan", "jelaskan sedikit"]) {
        return None;
    }
    Some(cleaned.to_string())
}

fn has_glued_camelcase(text: &str) -> bool {
    const ALLOW: &[&str] = &[
        "smartpls", "whatsapp", "tiktok", "youtube", "spaylater",
        "javascript", "iphone", "ipad", "macos", "paypal", "gopay",
    ];
    for word in text.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ';' | ':' | '/' | '"' | '\'' | '.' | '!' | '?')) {
        let bytes = word.as_bytes();
        if bytes.windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase()) {
            let lower = word.to_ascii_lowercase();
            if !ALLOW.contains(&lower.as_str()) {
                return true;
            }
        }
    }
    false
}

fn passes_common_hygiene(domain: DomainId, cleaned: &str, english: bool, forbid_promo_word: bool) -> bool {
    if cleaned.len() < 8 || cleaned.len() > 360 || cleaned.contains('|') || has_glued_camelcase(cleaned) {
        return false;
    }
    let last = cleaned.chars().last().unwrap_or(' ');
    if !matches!(last, '.' | '!' | '?') {
        return false;
    }
    let low = cleaned.to_lowercase();
    if low.contains("biayauntuk") {
        return false;
    }
    if has_any(
        &low,
        &[
            "<think>",
            "</think>",
            "chain-of-thought",
            "gratis",
            "free of charge",
            "dp otomatis",
            "dijamin lulus",
            "dijamin diterima",
            "plan=",
            "u:",
            "e:",
            "a:",
        ],
    ) {
        return false;
    }
    if forbid_promo_word && has_any(&low, &["diskon 50%", "voucher rahasia", "kupon gratis"]) {
        return false;
    }
    // Cross-domain isolation inside verifier
    if domain == DomainId::Trading
        && has_any(&low, &["joki", "skripsi", "makalah", "mayar", "turnitin", "cloudflare r2", "rp"])
    {
        return false;
    }
    if domain == DomainId::Jokiin
        && has_any(&low, &["win rate", "drawdown", "profit factor", "expectancy", "eurusd", "xauusd", "usdjpy", "btcusd"])
    {
        return false;
    }
    // Reject immediate word repetition loops ("the the", "modal modal") or repeated 3-word phrases
    // Allow literal "Max DD DD" role-slot label before slot substitution (verified once by bind_slots_once).
    let words: Vec<&str> = low.split_whitespace().collect();
    if words
        .windows(2)
        .enumerate()
        .any(|(idx, w)| {
            w[0] == w[1]
                && w[0].len() >= 2
                && !(w[0] == "dd" && idx > 0 && words[idx - 1] == "max")
        })
    {
        return false;
    }
    if words.len() >= 6 {
        for i in 0..words.len() - 5 {
            for j in (i + 3)..=(words.len() - 3) {
                if words[i..i + 3] == words[j..j + 3] {
                    return false;
                }
            }
        }
    }
    // Avoid obvious language leakage
    let _ = english;
    true
}

fn floor_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn ceil_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    idx
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn find_standalone_token_spans(text: &str, token: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let bytes = text.as_bytes();
    let tlen = token.len();
    if tlen == 0 || tlen > bytes.len() {
        return spans;
    }
    let mut i = 0;
    while i + tlen <= bytes.len() {
        if &bytes[i..i + tlen] == token.as_bytes() {
            let left_ok = i == 0 || !is_word_byte(bytes[i - 1]);
            let right_ok = i + tlen == bytes.len() || !is_word_byte(bytes[i + tlen]);
            if left_ok && right_ok {
                spans.push((i, i + tlen));
                i += tlen;
                continue;
            }
        }
        i += 1;
    }
    spans
}

fn has_all_tokens(text: &str, tokens: &[&str]) -> bool {
    tokens.iter().all(|tok| {
        let spans = find_standalone_token_spans(text, tok);
        if *tok == "DD" {
            // In "Max DD DD", the first DD is the metric label and the second is the slot
            spans.iter().any(|&(s, e)| {
                !(text[..s].ends_with("Max ") && text[e..].starts_with(" DD"))
            })
        } else {
            !spans.is_empty()
        }
    })
}

fn bind_slots_once(text: &str, bindings: &[(&str, &str)]) -> Option<String> {
    let mut replacements: Vec<(usize, usize, &str)> = Vec::with_capacity(bindings.len());
    for &(slot, value) in bindings {
        let mut spans = find_standalone_token_spans(text, slot);
        if slot == "DD" {
            spans.retain(|&(s, e)| {
                !(text[..s].ends_with("Max ") && text[e..].starts_with(" DD"))
            });
        }
        if spans.len() != 1 {
            return None;
        }
        let (s, e) = spans[0];
        replacements.push((s, e, value));
    }
    replacements.sort_by_key(|&(s, _, _)| s);
    // Ensure non-overlapping spans
    for w in replacements.windows(2) {
        if w[0].1 > w[1].0 {
            return None;
        }
    }
    let mut out = String::with_capacity(text.len() + 48);
    let mut cursor = 0;
    for (s, e, val) in replacements {
        out.push_str(&text[cursor..s]);
        out.push_str(val);
        cursor = e;
    }
    out.push_str(&text[cursor..]);

    // Reject if any unbound known slot placeholder remains in the rendered text
    if has_unbound_known_slot(&out) {
        return None;
    }
    Some(out)
}

fn has_unbound_known_slot(text: &str) -> bool {
    const KNOWN_SLOTS: &[&str] = &[
        "CAP", "PCT", "AMT", "CNT", "WR", "NET", "PF", "EXP",
        "BEST", "BNET", "BWR", "WORST", "WNET", "WWR", "SVC", "VAL", "DAYS", "TERM",
    ];
    if KNOWN_SLOTS
        .iter()
        .any(|slot| !find_standalone_token_spans(text, slot).is_empty())
    {
        return true;
    }
    // Also reject leftover unbound DD slot (allow "Max DD" label only)
    find_standalone_token_spans(text, "DD")
        .into_iter()
        .any(|(s, _)| !text[..s].ends_with("Max "))
}

fn verify_risk_role_binding(low: &str, cap: &str, loss: &str) -> bool {
    if cap == loss {
        return true;
    }
    let Some(cap_pos) = low.find(cap) else { return false };
    let Some(loss_pos) = low.find(loss) else { return false };
    // Check immediate 28-byte left window before each number to prevent swapped bindings!
    let cap_left = &low[floor_char_boundary(low, cap_pos.saturating_sub(28))..cap_pos];
    let loss_left = &low[floor_char_boundary(low, loss_pos.saturating_sub(28))..loss_pos];
    let cap_right = &low[cap_pos + cap.len()..ceil_char_boundary(low, (cap_pos + cap.len() + 20).min(low.len()))];
    // Reject if `loss` is directly preceded by "modal " / "capital " / "of " (without "batas"/"limit")
    if (loss_left.ends_with("modal ") || loss_left.ends_with("capital ") || loss_left.ends_with("dari modal "))
        && !loss_left.contains("batas")
    {
        return false;
    }
    // Reject if `cap` is directly preceded by "batas rugi " / "kerugian ... adalah " / "loss limit is "
    if cap_left.ends_with("batas rugi ")
        || cap_left.ends_with("adalah ")
        || cap_left.ends_with("setara dengan ")
        || cap_left.ends_with("loss limit is ")
        || cap_left.ends_with("loss is ")
        || cap_left.ends_with("loss of ")
        || cap_left.ends_with("limit at ")
    {
        return false;
    }
    let cap_ok = has_any(cap_left, &["modal", "capital", "with", "of", "dari"]) || has_any(cap_right, &["in capital", "dengan risiko"]);
    let loss_ok = has_any(loss_left, &["batas", "rugi", "kerugian", "limit", "loss", "adalah", "setara", "at", "is"]);
    cap_ok && loss_ok
}

fn verify_best_worst_roles(low: &str, best: &str, worst: &str) -> bool {
    if best == worst {
        return true;
    }
    let Some(b_pos) = low.find(best) else { return false };
    let Some(w_pos) = low.find(worst) else { return false };
    let b_ctx = &low[floor_char_boundary(low, b_pos.saturating_sub(28))..ceil_char_boundary(low, (b_pos + best.len() + 24).min(low.len()))];
    let w_ctx = &low[floor_char_boundary(low, w_pos.saturating_sub(28))..ceil_char_boundary(low, (w_pos + worst.len() + 24).min(low.len()))];
    let best_has_best = has_any(b_ctx, &["terkuat", "terbaik", "best", "led", "paling untung"]);
    let best_has_worst = has_any(b_ctx, &["terlemah", "worst", "weakest", "terburuk"]);
    let worst_has_worst = has_any(w_ctx, &["terlemah", "worst", "weakest", "terburuk"]);
    let worst_has_best = has_any(w_ctx, &["terkuat", "terbaik", "best", "led"]);
    best_has_best && !best_has_worst && worst_has_worst && !worst_has_best
}

fn verify_best_worst_net_pairing(
    low: &str,
    best: &str,
    best_net: &str,
    worst: &str,
    worst_net: &str,
) -> bool {
    if best == worst || best_net == worst_net {
        return true;
    }
    let (Some(b_pos), Some(w_pos), Some(bn_pos), Some(wn_pos)) = (
        low.find(best),
        low.find(worst),
        low.find(best_net),
        low.find(worst_net),
    ) else {
        return false;
    };
    let bn_to_b = bn_pos.abs_diff(b_pos);
    let bn_to_w = bn_pos.abs_diff(w_pos);
    let wn_to_w = wn_pos.abs_diff(w_pos);
    let wn_to_b = wn_pos.abs_diff(b_pos);
    bn_to_b < bn_to_w && wn_to_w < wn_to_b
}

fn matches_domain_language(low: &str, english: bool, id_cues: &[&str], en_cues: &[&str]) -> bool {
    if english {
        has_any_left_bound(low, en_cues)
    } else {
        has_any_left_bound(low, id_cues)
    }
}

fn has_any_left_bound(haystack: &str, needles: &[&str]) -> bool {
    let bytes = haystack.as_bytes();
    needles.iter().any(|needle| {
        if needle.is_empty() {
            return false;
        }
        let mut offset = 0;
        while let Some(rel) = haystack[offset..].find(needle) {
            let start = offset + rel;
            if start == 0 || !is_word_byte(bytes[start - 1]) {
                return true;
            }
            offset = start + 1;
        }
        false
    })
}

fn split_name_paren(text: &str) -> Option<(&str, &str)> {
    let (name, rest) = text.split_once(" (")?;
    let inner = rest.strip_suffix(')')?;
    Some((name.trim(), inner.trim()))
}

fn has_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

fn normalize_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_decimal_2(value: &str) -> bool {
    value.split_once('.').is_some_and(|(a, b)| {
        !a.is_empty()
            && a.bytes().all(|c| c.is_ascii_digit())
            && b.len() == 2
            && b.bytes().all(|c| c.is_ascii_digit())
    })
}

/// Extracts all numeric/currency/percentage/R-multiple tokens so extra or mutated numbers are caught.
fn extract_numeric_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ';' | ':' | '/' | '"' | '\'')) {
        let trimmed = raw.trim_end_matches(['.', '!', '?']);
        if trimmed.chars().any(|c| c.is_ascii_digit()) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn only_allowed_numbers(text: &str, allowed: &[&str]) -> bool {
    let found = extract_numeric_tokens(text);
    for tok in found {
        // Allow R2 inside "Cloudflare R2"
        if tok.eq_ignore_ascii_case("r2") {
            continue;
        }
        let clean = tok.trim_start_matches('~');
        let matched = allowed.iter().any(|&a| {
            clean == a
                || a.contains(clean)
                || clean.strip_prefix("Rp").is_some_and(|s| a.strip_prefix("Rp") == Some(s))
        });
        if !matched {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_preserving_realization_and_counterexamples() {
        let trusted = TradingEvidence::from_risk_statement(
            "Batas risiko 0.75% dari modal $16000.00 adalah $120.00 per transaksi.",
        )
        .unwrap();
        assert_eq!(
            trusted.verify(RISK_ID[1], false).as_deref(),
            Some("Batas kerugian per transaksi adalah $120.00, yaitu 0.75% dari modal $16000.00.")
        );
        assert!(
            trusted
                .verify(
                    "Risiko 0.75% dari modal $120.00 setara dengan $16000.00 per transaksi.",
                    false
                )
                .is_none()
        );
        assert!(
            trusted
                .verify(
                    "Risiko PCT dari modal CAP setara dengan AMT per transaksi. Gratis.",
                    false
                )
                .is_none()
        );
        assert!(trusted.verify(RISK_ID[1], true).is_none());
        let claim = DerivedConclusion::with_provenance(
            "Batas risiko 0.75% dari modal $16000.00 adalah $120.00 per transaksi.".into(),
            EpistemicStatus::DeterministicToolResult,
            EpistemicGrade::Known,
            vec!["R5_RISK_POSITION_CALC".into()],
            vec![],
            vec![],
            vec![],
            1.0,
        );
        let reply = claim.statement.clone();
        let claims = [claim];
        assert!(TradingEvidence::from_verified_reply(DomainId::Jokiin, &claims, &reply).is_none());
        assert!(TradingEvidence::from_verified_reply(DomainId::Trading, &claims, &reply).is_some());
    }

    #[test]
    fn verifier_calibration_all_11_categories_zero_false_accept() {
        // 1. Correct paraphrases (Trading Risk ID & EN, JOKI.IN Price, Session Compare)
        let risk = StructuredPlan::RiskCalc {
            capital: "$16000.00".into(),
            percent: "0.75%".into(),
            loss: "$120.00".into(),
        };
        assert!(risk.verify(DomainId::Trading, "Dengan modal $16000.00 dan risiko 0.75%, batas rugi per transaksi adalah $120.00.", false).is_some());
        assert!(risk.verify(DomainId::Trading, "With $16000.00 in capital and 0.75% risk, the loss limit is $120.00 per trade.", true).is_some());

        // 2. Swapped numeric values MUST BE REJECTED
        assert!(risk.verify(DomainId::Trading, "Dengan modal $120.00 dan risiko 0.75%, batas rugi per transaksi adalah $16000.00.", false).is_none());
        assert!(risk.verify(DomainId::Trading, "With $120.00 in capital and 0.75% risk, the loss limit is $16000.00 per trade.", true).is_none());

        // 3. Incorrect entity associations (swapped best vs worst session / wrong service name)
        let sess = StructuredPlan::SessionCompare {
            trades: "20".into(),
            best_name: "LONDON".into(),
            best_net: "$1733.00".into(),
            worst_name: "ASIA".into(),
            worst_net: "$-120.00".into(),
        };
        assert!(sess.verify(DomainId::Trading, "Dari 20 transaksi, sesi terkuat adalah LONDON ($1733.00), sedangkan yang terlemah adalah ASIA ($-120.00).", false).is_some());
        assert!(sess.verify(DomainId::Trading, "Dari 20 transaksi, sesi terkuat adalah ASIA ($-120.00), sedangkan yang terlemah adalah LONDON ($1733.00).", false).is_none());

        let price = StructuredPlan::CatalogPrice {
            service: "Joki Proposal Tesis".into(),
            price: "Rp1.800.000".into(),
        };
        assert!(price.verify(DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000.", false).is_some());
        assert!(price.verify(DomainId::Jokiin, "Tarif resmi Bantuan Skripsi adalah Rp1.800.000.", false).is_none());

        // 4. Negation inversions (expired warranty claimed active, active claimed expired)
        let war_exp = StructuredPlan::WarrantyExpired { days: "19".into() };
        assert!(war_exp.verify(DomainId::Jokiin, "Garansi akses Gemini Pro berlaku 7 hari. Karena pembelian sudah sekitar 19 hari lalu, masa garansi telah lewat dan perlu konfirmasi Admin resmi.", false).is_some());
        assert!(war_exp.verify(DomainId::Jokiin, "Pembelian 19 hari lalu masih masuk masa garansi 7 hari Gemini Pro.", false).is_none());

        let war_act = StructuredPlan::WarrantyActive { days: "4".into() };
        assert!(war_act.verify(DomainId::Jokiin, "Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", false).is_some());
        assert!(war_act.verify(DomainId::Jokiin, "Pembelian 4 hari lalu garansi 7 hari Gemini Pro telah lewat.", false).is_none());

        // 5. Unsupported claims & extra invented numbers MUST BE REJECTED
        assert!(price.verify(DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000 dan gratis revisi 10 kali.", false).is_none());
        assert!(risk.verify(DomainId::Trading, "Dengan modal $16000.00 dan risiko 0.75%, batas rugi per transaksi adalah $120.00 (bonus $50.00).", false).is_none());

        // 6. Missing required facts MUST BE REJECTED
        assert!(risk.verify(DomainId::Trading, "Batas rugi per transaksi adalah $120.00.", false).is_none());

        // 7. Cross-domain content MUST BE REJECTED
        assert!(risk.verify(DomainId::Trading, "Modal $16000.00 risiko 0.75% batas rugi $120.00, bayar via Mayar.", false).is_none());
        assert!(price.verify(DomainId::Jokiin, "Tarif resmi Joki Proposal Tesis adalah Rp1.800.000, win rate EURUSD bagus.", false).is_none());

        // 8. Natural greetings (ID & EN) + reject language mismatch & fruit leakage
        let greet = StructuredPlan::SocialAct { act: DialogueAct::Greeting };
        assert!(greet.verify(DomainId::Jokiin, "Halo! Ada yang bisa kubantu hari ini?", false).is_some());
        assert!(greet.verify(DomainId::Jokiin, "Hi! What can I help you with today?", true).is_some());
        assert!(greet.verify(DomainId::Jokiin, "Hi! How can I help you today?", false).is_none());
        assert!(greet.verify(DomainId::Jokiin, "Halo! Harga Rp10.000.", false).is_none());

        // 9. Clarification (AskCapital & Social Clarify) + reject fruit leakage
        let ask = StructuredPlan::AskCapital;
        assert!(ask.verify(DomainId::Trading, "Berapa modal dalam USD yang mau dipakai?", false).is_some());
        assert!(ask.verify(DomainId::Trading, "Which capital amount in USD should I use?", true).is_some());
        assert!(ask.verify(DomainId::Trading, "Berapa yang dipakai sekarang adalah mangga?", false).is_none());

        // 10. Appropriate abstention (UnlistedUnknown & TradingEmptyData)
        let unlisted = StructuredPlan::UnlistedUnknown { term: "aplikasi kasir".into() };
        assert!(unlisted.verify(DomainId::Jokiin, "Ketersediaan maupun tarif layanan aplikasi kasir tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN). Silakan konfirmasi ke Admin resmi (05.00 - 22.00 WIB).", false).is_some());
        assert!(unlisted.verify(DomainId::Jokiin, "Layanan aplikasi kasir tersedia mulai Rp500.000.", false).is_none());

        let empty = StructuredPlan::TradingEmptyData;
        assert!(empty.verify(DomainId::Trading, "Data transaksi trading pada sesi ini masih kosong, sehingga statistik belum dapat dihitung.", false).is_some());
        assert!(empty.verify(DomainId::Trading, "Win rate 60% pada sesi kosong.", false).is_none());

        // 11. Incorrect paraphrase (truncated / no punctuation / repetition loop)
        assert!(risk.verify(DomainId::Trading, "Dengan modal $16000.00 dan risiko 0.75%, batas rugi $120.00", false).is_none());
        assert!(greet.verify(DomainId::Jokiin, "Halo halo halo!", false).is_none());
    }

    #[test]
    fn verifier_role_slot_binding_and_adversarial_calibration() {
        // Role-slot binding: RiskCalc ID & EN
        let risk = StructuredPlan::RiskCalc {
            capital: "$14800.00".into(),
            percent: "0.80%".into(),
            loss: "$118.40".into(),
        };
        assert_eq!(
            risk.verify(DomainId::Trading, "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT.", false).as_deref(),
            Some("Dengan modal $14800.00 dan risiko 0.80%, batas rugi per transaksi adalah $118.40.")
        );
        assert_eq!(
            risk.verify(DomainId::Trading, "With CAP in capital and PCT risk, the loss limit is AMT per trade.", true).as_deref(),
            Some("With $14800.00 in capital and 0.80% risk, the loss limit is $118.40 per trade.")
        );
        // Swapped CAP/AMT slots MUST BE REJECTED
        assert!(risk.verify(DomainId::Trading, "Dengan modal AMT dan risiko PCT, batas rugi per transaksi adalah CAP.", false).is_none());
        assert!(risk.verify(DomainId::Trading, "With AMT in capital and PCT risk, the loss limit is CAP per trade.", true).is_none());
        // Duplicate slot or extra invented number in slot draft MUST BE REJECTED
        assert!(risk.verify(DomainId::Trading, "Dengan modal CAP CAP dan risiko PCT, batas rugi per transaksi adalah AMT.", false).is_none());
        assert!(risk.verify(DomainId::Trading, "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT (bonus $10).", false).is_none());
        // Language mismatch MUST BE REJECTED
        assert!(risk.verify(DomainId::Trading, "With CAP in capital and PCT risk, the loss limit is AMT per trade.", false).is_none());

        // Role-slot binding: PortfolioSummary with literal "Max DD DD" label+slot!
        let sum = StructuredPlan::PortfolioSummary {
            trades: "20".into(),
            win_rate: "60.00%".into(),
            net_profit: "$2162.00".into(),
            profit_factor: "4.60".into(),
            expectancy: "1.07R".into(),
            max_dd: "1.80%".into(),
        };
        assert_eq!(
            sum.verify(DomainId::Trading, "Dari CNT transaksi: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, dan Max DD DD.", false).as_deref(),
            Some("Dari 20 transaksi: Win Rate 60.00%, Net Profit $2162.00, Profit Factor 4.60, Expectancy 1.07R, dan Max DD 1.80%.")
        );
        assert_eq!(
            sum.verify(DomainId::Trading, "Across CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, and Max DD DD.", true).as_deref(),
            Some("Across 20 trades: Win Rate 60.00%, Net Profit $2162.00, Profit Factor 4.60, Expectancy 1.07R, and Max DD 1.80%.")
        );
        // Cross-language summary MUST BE REJECTED
        assert!(sum.verify(DomainId::Trading, "Across CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, and Max DD DD.", false).is_none());
        // Duplicate DD slot MUST BE REJECTED
        assert!(sum.verify(DomainId::Trading, "Dari CNT transaksi: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, dan Max DD DD DD.", false).is_none());

        // Role-slot binding: SessionCompare + PairRank + anti-BNET/WNET swap!
        let sess = StructuredPlan::SessionCompare {
            trades: "20".into(),
            best_name: "LONDON".into(),
            best_net: "$1733.00".into(),
            worst_name: "ASIA".into(),
            worst_net: "$-120.00".into(),
        };
        assert_eq!(
            sess.verify(DomainId::Trading, "Dari CNT transaksi, sesi terkuat adalah BEST (BNET), sedangkan yang terlemah adalah WORST (WNET).", false).as_deref(),
            Some("Dari 20 transaksi, sesi terkuat adalah LONDON ($1733.00), sedangkan yang terlemah adalah ASIA ($-120.00).")
        );
        // Swapped BNET/WNET MUST BE REJECTED even when BEST/WORST names are in right places!
        assert!(sess.verify(DomainId::Trading, "Dari CNT transaksi, sesi terkuat adalah BEST (WNET), sedangkan yang terlemah adalah WORST (BNET).", false).is_none());
        assert!(sess.verify(DomainId::Trading, "Dari CNT transaksi, sesi terkuat adalah WORST (WNET), sedangkan yang terlemah adalah BEST (BNET).", false).is_none());

        let pair = StructuredPlan::PairRank {
            trades: "20".into(),
            best_name: "EURUSD".into(),
            best_net: "$790.00".into(),
            best_wr: "80.0%".into(),
            worst_name: "USDJPY".into(),
            worst_net: "$-20.00".into(),
            worst_wr: "25.0%".into(),
        };
        assert_eq!(
            pair.verify(DomainId::Trading, "Across CNT trades, BEST led (BNET, BWR win rate) while WORST was weakest (WNET, WWR win rate).", true).as_deref(),
            Some("Across 20 trades, EURUSD led ($790.00, 80.0% win rate) while USDJPY was weakest ($-20.00, 25.0% win rate).")
        );

        // Role-slot binding: CatalogPrice + WarrantyActive/Expired + UnlistedUnknown
        let price = StructuredPlan::CatalogPrice {
            service: "Pembuatan CV".into(),
            price: "Rp10.000".into(),
        };
        assert_eq!(
            price.verify(DomainId::Jokiin, "Biaya resmi katalog untuk SVC adalah VAL.", false).as_deref(),
            Some("Biaya resmi katalog untuk Pembuatan CV adalah Rp10.000.")
        );
        assert_eq!(
            price.verify(DomainId::Jokiin, "The official catalog price for SVC is VAL.", true).as_deref(),
            Some("The official catalog price for Pembuatan CV is Rp10.000.")
        );
        // Language mismatch on JOKI.IN price MUST BE REJECTED
        assert!(price.verify(DomainId::Jokiin, "The official catalog price for SVC is VAL.", false).is_none());

        let war_act = StructuredPlan::WarrantyActive { days: "4".into() };
        assert_eq!(
            war_act.verify(DomainId::Jokiin, "Pembelian sekitar DAYS hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.", false).as_deref(),
            Some("Pembelian sekitar 4 hari lalu masih masuk masa garansi akses 7 hari Gemini Pro.")
        );
        // Active warranty draft claiming expired MUST BE REJECTED
        assert!(war_act.verify(DomainId::Jokiin, "Masa garansi 7 hari Gemini Pro sudah terlewati pada usia pembelian DAYS hari.", false).is_none());

        let war_exp = StructuredPlan::WarrantyExpired { days: "19".into() };
        assert_eq!(
            war_exp.verify(DomainId::Jokiin, "Garansi akses Gemini Pro berlaku 7 hari. Karena pembelian sudah sekitar DAYS hari lalu, masa garansi telah lewat dan perlu konfirmasi Admin resmi.", false).as_deref(),
            Some("Garansi akses Gemini Pro berlaku 7 hari. Karena pembelian sudah sekitar 19 hari lalu, masa garansi telah lewat dan perlu konfirmasi Admin resmi.")
        );
        // Expired warranty draft claiming active MUST BE REJECTED
        assert!(war_exp.verify(DomainId::Jokiin, "Pembelian sekitar DAYS hari lalu masih masuk masa garansi 7 hari Gemini Pro.", false).is_none());

        let unlisted = StructuredPlan::UnlistedUnknown { term: "aplikasi kasir".into() };
        assert_eq!(
            unlisted.verify(DomainId::Jokiin, "Ketersediaan maupun tarif layanan TERM tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN). Silakan konfirmasi ke Admin resmi (05.00 - 22.00 WIB).", false).as_deref(),
            Some("Ketersediaan maupun tarif layanan aplikasi kasir tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN). Silakan konfirmasi ke Admin resmi (05.00 - 22.00 WIB).")
        );

        // V5.8 hygiene & delimiter contamination & glued camelCase MUST BE REJECTED
        let makalah = StructuredPlan::CatalogPrice {
            service: "Jasa Makalah".into(),
            price: "Rp2.000 / lembar (min. 10 lembar)".into(),
        };
        assert!(makalah.verify(DomainId::Jokiin, "BiayaUntuk layanan SVC, biayanya VAL.", false).is_none());
        assert!(makalah.verify(DomainId::Jokiin, "BiayaUntuk layanan Jasa Makalah, biayanya Rp2.000 / lembar (min. 10 lembar).", false).is_none());
        assert!(makalah.verify(DomainId::Jokiin, "biayauntuk layanan SVC, biayanya VAL.", false).is_none());
        let ask = StructuredPlan::AskCapital;
        assert!(ask.verify(DomainId::Trading, "Which capital amount in USD should I use? | a - 24.000.", true).is_none());
        assert!(war_act.verify(DomainId::Jokiin, "Pembelian sekitar DAYS hari lalu masih masuk masa garansi akses 7 hari Gemini Pro. | Biaya resmi katalog untuk SVC adalah VAL.", false).is_none());

        // V5.8 pragmatic plans positive & negative calibration
        let accept = StructuredPlan::PragmaticAcceptOffer;
        assert_eq!(accept.verify(DomainId::Jokiin, "Boleh, kamu butuh bantuan apa?", false).as_deref(), Some("Boleh, kamu butuh bantuan apa?"));
        assert_eq!(accept.verify(DomainId::Jokiin, "Of course. What can I help you with?", true).as_deref(), Some("Of course. What can I help you with?"));
        assert!(accept.verify(DomainId::Jokiin, "Boleh, harga CV Rp10.000.", false).is_none());
        let missing = StructuredPlan::PragmaticMissingService;
        assert_eq!(missing.verify(DomainId::Jokiin, "Boleh. Mau pesan layanan apa?", false).as_deref(), Some("Boleh. Mau pesan layanan apa?"));
        assert!(missing.verify(DomainId::Jokiin, "Boleh pesan sekarang.", false).is_none());
        let clarify = StructuredPlan::PragmaticUnresolvedMention;
        assert_eq!(clarify.verify(DomainId::Jokiin, "Boleh jelaskan sedikit apa yang ingin kamu tanyakan?", false).as_deref(), Some("Boleh jelaskan sedikit apa yang ingin kamu tanyakan?"));

        // Unbound slot / contaminated social / truncated hours MUST BE REJECTED
        let greet = StructuredPlan::SocialAct { act: DialogueAct::Greeting };
        assert!(greet.verify(DomainId::Jokiin, "D DAYS hari ini, sampai ketemu lagi ya! Kabari kapan pun butuh bantuan.", false).is_none());
        assert!(greet.verify(DomainId::Jokiin, "Daya di katalognya! Senang bisa membantu.", false).is_none());
        assert!(accept.verify(DomainId::Jokiin, "Boleh SVC bantu?", false).is_none());
        assert!(StructuredPlan::AdminHours.verify(DomainId::Jokiin, "Website jokiin.my.id buka 24 jam untuk order, sedangkan jam aktif Admin adalah 05.00 - 22.00 WIB. Pesan di luar jam tersebut diproses mulai 05 jam.", false).is_none());
    }
}
