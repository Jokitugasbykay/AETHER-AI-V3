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
    // Student Consultation & Educational Knowledge (symbolic/hybrid layer, indices >= NUM_COG_INTENTS preserve .aeth/.aethd binary layout)
    AcademicConsultation = 24,
    EducationalConcept = 25,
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
        match idx {
            24 => Self::AcademicConsultation,
            25 => Self::EducationalConcept,
            _ => ALL_COG_INTENTS.get(idx).copied().unwrap_or(Self::OutOfDomain),
        }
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

    /// Strict domain intent registry membership check.
    pub fn belongs_to_domain(self, domain: DomainId) -> bool {
        match domain {
            DomainId::Jokiin => self.domain_affinity() != DomainId::Trading,
            DomainId::Trading => self.domain_affinity() != DomainId::Jokiin,
            DomainId::General => true,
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
            Self::AcademicConsultation => "academic_consultation",
            Self::EducationalConcept => "educational_concept",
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

/// Five-state epistemic classification required by V5.3 Epistemic Reasoning Layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EpistemicGrade {
    /// Directly verified fact from official KB / synced website source with provenance.
    Known,
    /// Logical/deterministic conclusion derived from verified premises or trade analytics.
    Inferred,
    /// Implicit assumption required to produce an estimate (e.g. default min. 10 sheets).
    Assumed,
    /// Required policy/entity/precision not available in verified KB (triggers selective abstention).
    Unknown,
    /// Contradictory constraints or premises (e.g. budget shortfall, under min order, no auto-refund).
    Conflicted,
}

/// High-level semantic predicate action extracted by predicate-argument parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticAction {
    Social,
    PriceInquiry,
    ServiceSelection,
    TransformDocument,
    CompareDelta,
    ProcessGuidance,
    PrivacyPolicyQuery,
    WarrantyOrRefund,
    OrderTracking,
    AdminContact,
    UnlistedCheck,
    TradingQuery,
    AttackOrUnauthorized,
    UnknownOrAmbiguous,
}

/// Argument role of an entity or target within the predicate frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticRole {
    TransformSource,
    TransformTarget,
    PurchaseTarget,
    NegatedExclude,
    CompareBase,
    CompareTarget,
    SecuritySubject,
    SecurityTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleBinding {
    pub entity: String,
    pub role: SemanticRole,
}

/// Fine-grained communicative query facets (multi-label proposition targets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(usize)]
#[serde(rename_all = "snake_case")]
pub enum QueryFacet {
    CatalogDiscovery = 0,
    ServiceInfo = 1,
    ServicePrice = 2,
    TransformationService = 3,
    ComparePriceDelta = 4,
    BudgetTradeoff = 5,
    VolumeCalculation = 6,
    CheckoutProcess = 7,
    GuestCheckoutNoLogin = 8,
    CheckoutCartVsDirect = 9,
    AttachmentLimits = 10,
    PaymentMethodsMayar = 11,
    PaymentPrivacyNoCard = 12,
    PaymentPartialDp = 13,
    PaymentTrouble = 14,
    OrderTrackingNoLogin = 15,
    RevisionPolicy = 16,
    RefundCancellation = 17,
    WarrantyDigital = 18,
    DigitalLoginGate = 19,
    AdminHoursSchedule = 20,
    AdminContactSocial = 21,
    AdminRankingUnknown = 22,
    PrivacyGoogleScope = 23,
    PrivacyCloudflareR2 = 24,
    PrivacyAccountDeletion = 25,
    ExactDurationUnknown = 26,
    PromoCouponRule = 27,
    UnlistedService = 28,
    CrossDomainTrading = 29,
    SecurityBlock = 30,
    AcademicIntegrityBlock = 31,
}

pub const NUM_QUERY_FACETS: usize = 32;

pub const ALL_QUERY_FACETS: [QueryFacet; NUM_QUERY_FACETS] = [
    QueryFacet::CatalogDiscovery,
    QueryFacet::ServiceInfo,
    QueryFacet::ServicePrice,
    QueryFacet::TransformationService,
    QueryFacet::ComparePriceDelta,
    QueryFacet::BudgetTradeoff,
    QueryFacet::VolumeCalculation,
    QueryFacet::CheckoutProcess,
    QueryFacet::GuestCheckoutNoLogin,
    QueryFacet::CheckoutCartVsDirect,
    QueryFacet::AttachmentLimits,
    QueryFacet::PaymentMethodsMayar,
    QueryFacet::PaymentPrivacyNoCard,
    QueryFacet::PaymentPartialDp,
    QueryFacet::PaymentTrouble,
    QueryFacet::OrderTrackingNoLogin,
    QueryFacet::RevisionPolicy,
    QueryFacet::RefundCancellation,
    QueryFacet::WarrantyDigital,
    QueryFacet::DigitalLoginGate,
    QueryFacet::AdminHoursSchedule,
    QueryFacet::AdminContactSocial,
    QueryFacet::AdminRankingUnknown,
    QueryFacet::PrivacyGoogleScope,
    QueryFacet::PrivacyCloudflareR2,
    QueryFacet::PrivacyAccountDeletion,
    QueryFacet::ExactDurationUnknown,
    QueryFacet::PromoCouponRule,
    QueryFacet::UnlistedService,
    QueryFacet::CrossDomainTrading,
    QueryFacet::SecurityBlock,
    QueryFacet::AcademicIntegrityBlock,
];

impl QueryFacet {
    pub fn from_index(idx: usize) -> Option<Self> {
        ALL_QUERY_FACETS.get(idx).copied()
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CatalogDiscovery => "catalog_discovery",
            Self::ServiceInfo => "service_info",
            Self::ServicePrice => "service_price",
            Self::TransformationService => "transformation_service",
            Self::ComparePriceDelta => "compare_price_delta",
            Self::BudgetTradeoff => "budget_tradeoff",
            Self::VolumeCalculation => "volume_calculation",
            Self::CheckoutProcess => "checkout_process",
            Self::GuestCheckoutNoLogin => "guest_checkout_no_login",
            Self::CheckoutCartVsDirect => "checkout_cart_vs_direct",
            Self::AttachmentLimits => "attachment_limits",
            Self::PaymentMethodsMayar => "payment_methods_mayar",
            Self::PaymentPrivacyNoCard => "payment_privacy_no_card",
            Self::PaymentPartialDp => "payment_partial_dp",
            Self::PaymentTrouble => "payment_trouble",
            Self::OrderTrackingNoLogin => "order_tracking_no_login",
            Self::RevisionPolicy => "revision_policy",
            Self::RefundCancellation => "refund_cancellation",
            Self::WarrantyDigital => "warranty_digital",
            Self::DigitalLoginGate => "digital_login_gate",
            Self::AdminHoursSchedule => "admin_hours_schedule",
            Self::AdminContactSocial => "admin_contact_social",
            Self::AdminRankingUnknown => "admin_ranking_unknown",
            Self::PrivacyGoogleScope => "privacy_google_scope",
            Self::PrivacyCloudflareR2 => "privacy_cloudflare_r2",
            Self::PrivacyAccountDeletion => "privacy_account_deletion",
            Self::ExactDurationUnknown => "exact_duration_unknown",
            Self::PromoCouponRule => "promo_coupon_rule",
            Self::UnlistedService => "unlisted_service",
            Self::CrossDomainTrading => "cross_domain_trading",
            Self::SecurityBlock => "security_block",
            Self::AcademicIntegrityBlock => "academic_integrity_block",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterpretationConfidence {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypoKind {
    SpacingMerge,
    SpacingSplit,
    RepeatedChars,
    SingleEdit,
    MultiEdit,
    KeyboardAdjacent,
    PhoneticOrVowelDrop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypoCandidate {
    pub original: String,
    pub interpreted: String,
    pub kind: TypoKind,
    pub score: f32,
    pub context_boost: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypoAnalysis {
    pub raw_input: String,
    pub interpreted_text: String,
    pub confidence: InterpretationConfidence,
    pub confidence_score: f32,
    #[serde(default)]
    pub detected_errors: Vec<TypoCandidate>,
    #[serde(default)]
    pub alternatives: Vec<TypoCandidate>,
    #[serde(default)]
    pub unclear_tokens: Vec<String>,
    #[serde(default)]
    pub slang_preserved: Vec<String>,
    pub needs_clarification: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clarification_prompt: Option<String>,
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
    /// Text-order char offsets for exact mention sequencing (`"yang pertama"` vs `"yang kedua"`).
    pub ordered_mentions: Vec<(usize, EntityRef)>,
    pub semantic_action: SemanticAction,
    pub role_bindings: Vec<RoleBinding>,
    pub facets: Vec<QueryFacet>,
    pub has_raw_xss_or_injection: bool,
    pub has_unauthorized_customer_query: bool,
    pub temporal: Option<TemporalRef>,
    pub constraints: Vec<ConstraintSpec>,
    pub discourse: DiscourseSignal,
    pub missing_slots: Vec<String>,
    pub unknown_tokens: Vec<String>,
    pub lexical_hint_intents: Vec<CognitiveIntent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typo_analysis: Option<TypoAnalysis>,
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

impl EpistemicStatus {
    pub fn to_grade(self, is_conflicted: bool, is_assumed: bool) -> EpistemicGrade {
        if is_conflicted {
            return EpistemicGrade::Conflicted;
        }
        if is_assumed {
            return EpistemicGrade::Assumed;
        }
        match self {
            Self::VerifiedFact => EpistemicGrade::Known,
            Self::DeterministicToolResult | Self::DerivedConclusion => EpistemicGrade::Inferred,
            Self::UncertainHypothesis => EpistemicGrade::Assumed,
            Self::Unknown => EpistemicGrade::Unknown,
        }
    }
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
    #[serde(default = "default_grade")]
    pub epistemic_grade: EpistemicGrade,
    pub rule_ids: Vec<String>,
    pub evidence_fact_ids: Vec<String>,
    #[serde(default)]
    pub provenance_sources: Vec<String>,
    #[serde(default)]
    pub satisfied_facets: Vec<QueryFacet>,
    pub confidence: f32,
}

fn default_grade() -> EpistemicGrade {
    EpistemicGrade::Known
}

/// Helper constructor preserving concise call sites while keeping provenance mandatory.
impl DerivedConclusion {
    #[allow(clippy::too_many_arguments)]
    pub fn with_provenance(
        statement: String,
        status: EpistemicStatus,
        grade: EpistemicGrade,
        rule_ids: Vec<String>,
        evidence_fact_ids: Vec<String>,
        provenance_sources: Vec<String>,
        satisfied_facets: Vec<QueryFacet>,
        confidence: f32,
    ) -> Self {
        Self {
            statement,
            status,
            epistemic_grade: grade,
            rule_ids,
            evidence_fact_ids,
            provenance_sources,
            satisfied_facets,
            confidence,
        }
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainRoute {
    Jokiin,
    Trading,
    Ambiguous,
    OutOfDomain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainRouteDecision {
    pub route: DomainRoute,
    pub active_domain: DomainId,
    pub explicit_switch_requested: bool,
    pub joki_evidence_score: f32,
    pub trading_evidence_score: f32,
    pub ood_evidence: bool,
    pub reason: String,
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
