#![forbid(unsafe_code)]

use std::collections::HashMap;
use aether_core::{DomainId, EpistemicStatus, Provenance};
use aether_domains::OFFICIAL_SERVICES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationType {
    IsA,
    PartOf,
    Requires,
    DependsOn,
    Allows,
    Prohibits,
    RelatedTo,
    Contradicts,
    Supersedes,
}

#[derive(Debug, Clone)]
pub struct KnowledgeEdge {
    pub id: String,
    pub subject: String,
    pub relation: RelationType,
    pub object: String,
    pub domain: DomainId,
    pub status: EpistemicStatus,
    pub provenance: Provenance,
    pub confidence: f32,
}

/// Compact native Rust Knowledge Graph with adjacency list indexing and domain scoping.
#[derive(Debug, Clone)]
pub struct KnowledgeGraph {
    edges: Vec<KnowledgeEdge>,
    outgoing: HashMap<String, Vec<usize>>,
}

impl Default for KnowledgeGraph {
    fn default() -> Self {
        Self::with_official_ground_truth()
    }
}

impl KnowledgeGraph {
    pub fn new() -> Self {
        Self {
            edges: Vec::new(),
            outgoing: HashMap::new(),
        }
    }

    pub fn add_edge(&mut self, edge: KnowledgeEdge) {
        let idx = self.edges.len();
        self.outgoing
            .entry(edge.subject.clone())
            .or_default()
            .push(idx);
        self.edges.push(edge);
    }

    pub fn outgoing_for(&self, subject: &str, domain: Option<DomainId>) -> Vec<&KnowledgeEdge> {
        self.outgoing
            .get(subject)
            .into_iter()
            .flatten()
            .filter_map(|&idx| self.edges.get(idx))
            .filter(|e| domain.is_none_or(|d| e.domain == d || e.domain == DomainId::General))
            .collect()
    }

    pub fn has_relation(&self, subject: &str, rel: RelationType, object: &str) -> Option<&KnowledgeEdge> {
        self.outgoing_for(subject, None)
            .into_iter()
            .find(|e| e.relation == rel && e.object == object)
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Builds a strictly domain-isolated Knowledge Graph containing ONLY edges for `domain`.
    pub fn for_domain(domain: DomainId) -> Self {
        let full = Self::with_official_ground_truth();
        if domain == DomainId::General {
            return full;
        }
        let mut isolated = Self::new();
        for edge in full.edges {
            if edge.domain == domain {
                isolated.add_edge(edge);
            }
        }
        isolated
    }

    /// Populates official verified JOKI.IN & Trading constraints, explicitly preserving `Unknown` policies.
    pub fn with_official_ground_truth() -> Self {
        let mut kg = Self::new();
        let prov_joki = Provenance {
            source_id: "https://jokiin.my.id/ (catalog, /help, /terms, /privacy)".into(),
            domain: DomainId::Jokiin,
            version: "2026.12.01".into(),
            verified: true,
        };
        let prov_trade = Provenance {
            source_id: "trading_analytics_schema".into(),
            domain: DomainId::Trading,
            version: "2026.05".into(),
            verified: true,
        };

        let mut add = |id: &str, s: &str, r: RelationType, o: &str, dom: DomainId, st: EpistemicStatus, prov: Provenance| {
            kg.add_edge(KnowledgeEdge {
                id: id.into(),
                subject: s.into(),
                relation: r,
                object: o.into(),
                domain: dom,
                status: st,
                provenance: prov,
                confidence: if st == EpistemicStatus::VerifiedFact { 1.0 } else { 0.0 },
            });
        };

        for svc in OFFICIAL_SERVICES {
            add(
                &format!("kg-cat-{}", svc.id),
                svc.id,
                RelationType::IsA,
                svc.category,
                DomainId::Jokiin,
                EpistemicStatus::VerifiedFact,
                prov_joki.clone(),
            );
        }

        // Core business & epistemic constraints
        add("f-checkout-full", "checkout_reguler", RelationType::Requires, "full_payment_mayar", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-no-auto-dp", "checkout_reguler", RelationType::Prohibits, "automatic_dp_web", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-dp-unknown", "custom_dp_policy", RelationType::RelatedTo, "requires_admin_confirmation", DomainId::Jokiin, EpistemicStatus::Unknown, prov_joki.clone());
        add("f-admin-rank-unknown", "admin_staff", RelationType::RelatedTo, "competency_ranking_unknown", DomainId::Jokiin, EpistemicStatus::Unknown, prov_joki.clone());
        add("f-guest-checkout", "checkout", RelationType::Allows, "guest_without_login", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-website-24h", "website_order", RelationType::Allows, "24_hours_ordering", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-admin-hours", "admin_hours", RelationType::Requires, "05:00_22:00_wib", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-r2-retention", "attachment_r2", RelationType::Requires, "manual_admin_delete_no_auto_purge", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-no-auto-refund", "refund_cancel", RelationType::Prohibits, "automatic_web_refund", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-gemini-warranty", "gemini-pro-18-bulan", RelationType::Allows, "warranty_7_days", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-exam-prohibit", "academic_integrity", RelationType::Prohibits, "online_exam_or_data_falsification", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-turnitin-no-paraphrase", "turnitin", RelationType::Prohibits, "paraphrase_or_score_manipulation", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());
        add("f-skripsi-promo", "skripsi", RelationType::Allows, "promo_19pct_rp13000000", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki.clone());

        // Supersedes example for knowledge versioning verification
        add("f-price-old", "turnitin", RelationType::RelatedTo, "legacy_unverified_rate", DomainId::Jokiin, EpistemicStatus::Unknown, prov_joki.clone());
        add("f-price-cur", "turnitin_rp10000", RelationType::Supersedes, "legacy_unverified_rate", DomainId::Jokiin, EpistemicStatus::VerifiedFact, prov_joki);

        // Trading domain schema relations
        add("t-session-comp", "session_comparison", RelationType::Requires, "deterministic_trade_stats", DomainId::Trading, EpistemicStatus::VerifiedFact, prov_trade.clone());
        add("t-pair-rank", "pair_ranking", RelationType::Requires, "deterministic_trade_stats", DomainId::Trading, EpistemicStatus::VerifiedFact, prov_trade.clone());
        add("t-risk-calc", "risk_position_calc", RelationType::Requires, "capital_and_risk_pct", DomainId::Trading, EpistemicStatus::VerifiedFact, prov_trade);

        kg
    }
}
