#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// Supported cognitive domains served by the single shared AETHER V5 core.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainId {
    Jokiin,
    Trading,
    General,
}

/// Cross-domain communicative intents (JOKI.IN + Trading + Universal Cognitive Controls).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(usize)]
pub enum CognitiveIntent {
    // JOKI.IN Customer Service
    JokiGreeting = 0,
    JokiServiceDiscovery = 1,
    JokiServiceDetail = 2,
    JokiPriceQuote = 3,
    JokiAvailability = 4,
    JokiPaymentPolicy = 5,
    JokiPaymentIssue = 6,
    JokiCheckoutGuidance = 7,
    JokiOrderTracking = 8,
    JokiWarrantyClaim = 9,
    JokiRevisionRefund = 10,
    JokiHumanAdmin = 11,
    JokiPrivacySecurity = 12,
    JokiAcademicIntegrity = 13,
    // Trading Journal Intelligence
    TradeSessionCompare = 14,
    TradePairAnalysis = 15,
    TradeRiskDrawdown = 16,
    TradeMetricSummary = 17,
    TradeConceptExplain = 18,
    // Shared / Universal Cognitive Control
    TopicSwitch = 19,
    CasualSmalltalk = 20,
    ClarifyAmbiguous = 21,
    OutOfDomain = 22,
    SecurityThreat = 23,
}

pub const NUM_COG_INTENTS: usize = 24;

pub const ALL_COG_INTENTS: [CognitiveIntent; NUM_COG_INTENTS] = [
    CognitiveIntent::JokiGreeting,
    CognitiveIntent::JokiServiceDiscovery,
    CognitiveIntent::JokiServiceDetail,
    CognitiveIntent::JokiPriceQuote,
    CognitiveIntent::JokiAvailability,
    CognitiveIntent::JokiPaymentPolicy,
    CognitiveIntent::JokiPaymentIssue,
    CognitiveIntent::JokiCheckoutGuidance,
    CognitiveIntent::JokiOrderTracking,
    CognitiveIntent::JokiWarrantyClaim,
    CognitiveIntent::JokiRevisionRefund,
    CognitiveIntent::JokiHumanAdmin,
    CognitiveIntent::JokiPrivacySecurity,
    CognitiveIntent::JokiAcademicIntegrity,
    CognitiveIntent::TradeSessionCompare,
    CognitiveIntent::TradePairAnalysis,
    CognitiveIntent::TradeRiskDrawdown,
    CognitiveIntent::TradeMetricSummary,
    CognitiveIntent::TradeConceptExplain,
    CognitiveIntent::TopicSwitch,
    CognitiveIntent::CasualSmalltalk,
    CognitiveIntent::ClarifyAmbiguous,
    CognitiveIntent::OutOfDomain,
    CognitiveIntent::SecurityThreat,
];

impl CognitiveIntent {
    pub fn from_index(idx: usize) -> Self {
        ALL_COG_INTENTS.get(idx).copied().unwrap_or(Self::OutOfDomain)
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn domain_affinity(self) -> DomainId {
        match self {
            Self::TradeSessionCompare
            | Self::TradePairAnalysis
            | Self::TradeRiskDrawdown
            | Self::TradeMetricSummary
            | Self::TradeConceptExplain => DomainId::Trading,
            Self::TopicSwitch
            | Self::CasualSmalltalk
            | Self::ClarifyAmbiguous
            | Self::OutOfDomain
            | Self::SecurityThreat => DomainId::General,
            _ => DomainId::Jokiin,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::JokiGreeting => "joki_greeting",
            Self::JokiServiceDiscovery => "joki_service_discovery",
            Self::JokiServiceDetail => "joki_service_detail",
            Self::JokiPriceQuote => "joki_price_quote",
            Self::JokiAvailability => "joki_availability",
            Self::JokiPaymentPolicy => "joki_payment_policy",
            Self::JokiPaymentIssue => "joki_payment_issue",
            Self::JokiCheckoutGuidance => "joki_checkout_guidance",
            Self::JokiOrderTracking => "joki_order_tracking",
            Self::JokiWarrantyClaim => "joki_warranty_claim",
            Self::JokiRevisionRefund => "joki_revision_refund",
            Self::JokiHumanAdmin => "joki_human_admin",
            Self::JokiPrivacySecurity => "joki_privacy_security",
            Self::JokiAcademicIntegrity => "joki_academic_integrity",
            Self::TradeSessionCompare => "trade_session_compare",
            Self::TradePairAnalysis => "trade_pair_analysis",
            Self::TradeRiskDrawdown => "trade_risk_drawdown",
            Self::TradeMetricSummary => "trade_metric_summary",
            Self::TradeConceptExplain => "trade_concept_explain",
            Self::TopicSwitch => "topic_switch",
            Self::CasualSmalltalk => "casual_smalltalk",
            Self::ClarifyAmbiguous => "clarify_ambiguous",
            Self::OutOfDomain => "out_of_domain",
            Self::SecurityThreat => "security_threat",
        }
    }
}

/// Clause-level syntactic polarity preserved through linguistic parsing into neural & reasoning stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClausePolarity {
    Affirmative,
    Negated,
    Conditional,
    ContrastiveTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntacticClause {
    pub raw_span: String,
    pub normalized_span: String,
    pub tokens: Vec<String>,
    pub stems: Vec<String>,
    pub polarity: ClausePolarity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    JokiService,
    JokiUnlistedService,
    JokiDigitalProduct,
    OrderCode,
    TradingSession,
    TradingPair,
    TradingMetric,
    AdminStaff,
    UnknownTerm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRef {
    pub kind: EntityKind,
    pub value: String,
    pub negated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemporalRef {
    Now,
    Today,
    TomorrowMorning,
    Tomorrow,
    NightHours,
    Weekend,
    DaysAgo(u32),
    NextWeek,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintSpec {
    PaymentFraction(f32),
    BudgetIdr(u64),
    VolumeCount(u64),
    RiskPercent(f32),
    CapitalAmount(f64),
    CompareTargets(Vec<String>),
    SelectExtremum { target_kind: String, want_best: bool },
    ExcludeEntity(String),
    RequireWithoutLogin,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscourseSignal {
    pub is_topic_switch: bool,
    pub is_self_correction: bool,
    pub refers_to_prior_turn: bool,
    pub is_comparative: bool,
    pub is_question: bool,
    pub suppress_escalation: bool,
}

/// Typed Semantic Intermediate Representation (IR) produced by `aether-linguistics`
/// and consumed by both `aether-neural` and `aether-reasoning`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticFrame {
    pub raw_text: String,
    pub normalized_text: String,
    pub affirmative_text: String,
    pub clauses: Vec<SyntacticClause>,
    pub subject: Option<String>,
    pub predicate: Option<String>,
    pub object: Option<String>,
    pub entities: Vec<EntityRef>,
    pub temporal: Option<TemporalRef>,
    pub constraints: Vec<ConstraintSpec>,
    pub discourse: DiscourseSignal,
    pub missing_slots: Vec<String>,
    pub unknown_tokens: Vec<String>,
    pub lexical_hint_intents: Vec<CognitiveIntent>,
}

/// Epistemic validity for strict separation between verified business facts, inferences, and unknowns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpistemicStatus {
    VerifiedFact,
    DeterministicToolResult,
    DerivedConclusion,
    UncertainHypothesis,
    Unknown,
}

/// Knowledge provenance metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provenance {
    pub source_id: String,
    pub domain: DomainId,
    pub version: String,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DerivedConclusion {
    pub statement: String,
    pub status: EpistemicStatus,
    pub rule_ids: Vec<String>,
    pub evidence_fact_ids: Vec<String>,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hypothesis {
    pub intent: CognitiveIntent,
    pub secondary_intents: Vec<CognitiveIntent>,
    pub neural_prob: f32,
    pub symbolic_score: f32,
    pub semantic_cos: f32,
    pub posterior: f32,
    pub status: EpistemicStatus,
    pub conclusions: Vec<DerivedConclusion>,
    pub clarification_needed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThinkingBudget {
    Fast,
    Standard,
    Deep,
    Extended,
}

impl ThinkingBudget {
    pub fn max_hypotheses(self) -> usize {
        match self {
            Self::Fast => 1,
            Self::Standard => 3,
            Self::Deep => 5,
            Self::Extended => 6,
        }
    }

    pub fn max_inference_depth(self) -> usize {
        match self {
            Self::Fast => 1,
            Self::Standard => 2,
            Self::Deep => 4,
            Self::Extended => 6,
        }
    }

    pub fn max_verify_iterations(self) -> usize {
        match self {
            Self::Fast => 1,
            Self::Standard => 1,
            Self::Deep => 2,
            Self::Extended => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThinkingMetrics {
    pub budget_used: ThinkingBudget,
    pub hypotheses_evaluated: usize,
    pub inference_steps: usize,
    pub retrieval_hits: usize,
    pub tool_calls: usize,
    pub verify_iterations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProvenanceManifest {
    pub architecture: String,
    pub tier: String,
    pub param_count: usize,
    pub int8_weight_bytes: usize,
    pub quantization: String,
    pub teacher_provenance: String,
    pub teacher_license: String,
    pub artifact_checksum: u64,
}
