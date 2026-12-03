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

/// 16-class Conversational Cognition Dialogue Acts (shared across all domains).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(usize)]
#[serde(rename_all = "snake_case")]
pub enum DialogueAct {
    Greeting = 0,
    Acknowledgement = 1,
    Gratitude = 2,
    Confirmation = 3,
    Rejection = 4,
    Correction = 5,
    Hesitation = 6,
    Clarification = 7,
    SmallTalk = 8,
    Humor = 9,
    TopicTransition = 10,
    FollowUpQuestion = 11,
    ConversationClosure = 12,
    Complaint = 13,
    InformationRequest = 14,
    ActionRequest = 15,
}

pub const NUM_DIALOGUE_ACTS: usize = 16;

pub const ALL_DIALOGUE_ACTS: [DialogueAct; NUM_DIALOGUE_ACTS] = [
    DialogueAct::Greeting,
    DialogueAct::Acknowledgement,
    DialogueAct::Gratitude,
    DialogueAct::Confirmation,
    DialogueAct::Rejection,
    DialogueAct::Correction,
    DialogueAct::Hesitation,
    DialogueAct::Clarification,
    DialogueAct::SmallTalk,
    DialogueAct::Humor,
    DialogueAct::TopicTransition,
    DialogueAct::FollowUpQuestion,
    DialogueAct::ConversationClosure,
    DialogueAct::Complaint,
    DialogueAct::InformationRequest,
    DialogueAct::ActionRequest,
];

impl DialogueAct {
    pub fn from_index(idx: usize) -> Self {
        ALL_DIALOGUE_ACTS
            .get(idx)
            .copied()
            .unwrap_or(Self::InformationRequest)
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Greeting => "greeting",
            Self::Acknowledgement => "acknowledgement",
            Self::Gratitude => "gratitude",
            Self::Confirmation => "confirmation",
            Self::Rejection => "rejection",
            Self::Correction => "correction",
            Self::Hesitation => "hesitation",
            Self::Clarification => "clarification",
            Self::SmallTalk => "small_talk",
            Self::Humor => "humor",
            Self::TopicTransition => "topic_transition",
            Self::FollowUpQuestion => "follow_up_question",
            Self::ConversationClosure => "conversation_closure",
            Self::Complaint => "complaint",
            Self::InformationRequest => "information_request",
            Self::ActionRequest => "action_request",
        }
    }

    /// True when the utterance is primarily a social/conversational turn rather than OOD noise.
    pub fn is_social_or_discourse(self) -> bool {
        matches!(
            self,
            Self::Greeting
                | Self::Acknowledgement
                | Self::Gratitude
                | Self::Confirmation
                | Self::Rejection
                | Self::Correction
                | Self::Hesitation
                | Self::SmallTalk
                | Self::Humor
                | Self::TopicTransition
                | Self::ConversationClosure
                | Self::Complaint
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserStyle {
    Casual,
    Neutral,
    Formal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmotionalTone {
    Neutral,
    Positive,
    Hesitant,
    Frustrated,
    PriceSensitive,
    Urgent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceTarget {
    LastEntity,
    FirstEntity,
    SecondEntity,
    CheapestEntity,
    PreviousTopic,
    AllMentioned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NlgStrategy {
    Compositional,
    NeuralDecoder,
    HybridConstrained,
}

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
    UnitPriceIdr(u64),
    MinimumVolume(u64),
    VolumeCount(u64),
    DiscountPercent(f32),
    RiskPercent(f32),
    CapitalAmount(f64),
    CompareTargets(Vec<String>),
    SelectExtremum { target_kind: String, want_best: bool },
    ExcludeEntity(String),
    RequireWithoutLogin,
    HypotheticalCondition(String),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscourseSignal {
    pub is_topic_switch: bool,
    pub is_self_correction: bool,
    pub refers_to_prior_turn: bool,
    pub is_comparative: bool,
    pub is_question: bool,
    pub suppress_escalation: bool,
    pub is_hypothetical: bool,
    pub is_english_dominant: bool,
    pub style: Option<UserStyle>,
    pub emotional_tone: Option<EmotionalTone>,
    pub reference_target: Option<ReferenceTarget>,
    pub hint_dialogue_act: Option<DialogueAct>,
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
    pub dialogue_act: DialogueAct,
    pub dialogue_act_prob: f32,
    pub neural_prob: f32,
    pub symbolic_score: f32,
    pub semantic_cos: f32,
    pub ood_energy: f32,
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
    pub budget_requested: ThinkingBudget,
    pub budget_used: ThinkingBudget,
    pub auto_escalated: bool,
    pub goals_decomposed: usize,
    pub constraints_solved: usize,
    pub contradictions_detected: usize,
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
