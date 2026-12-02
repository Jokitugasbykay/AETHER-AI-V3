use aether_core::{DerivedConclusion, DomainId, EpistemicGrade, EpistemicStatus};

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
        let decimal = |value: &str| {
            value.split_once('.').is_some_and(|(a, b)| {
                !a.is_empty()
                    && a.bytes().all(|c| c.is_ascii_digit())
                    && b.len() == 2
                    && b.bytes().all(|c| c.is_ascii_digit())
            })
        };
        if decimal(percent.strip_suffix('%')?)
            && decimal(capital.strip_prefix('$')?)
            && decimal(loss.strip_prefix('$')?)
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
        // ponytail: bounded sentence grammar for the two supported claim types. Add
        // a semantic parser and counterexamples before admitting more claim types.
        let candidate = candidate.split_whitespace().collect::<Vec<_>>().join(" ");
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
}
