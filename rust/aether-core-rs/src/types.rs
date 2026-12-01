#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConversationState {
    Greeting,
    Exploration,
    ServiceDiscovery,
    RequirementCollection,
    PriceInquiry,
    Quotation,
    CheckoutGuidance,
    PaymentInquiry,
    OrderTracking,
    AfterSales,
    Complaint,
    HumanHandoff,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomerIntent {
    Greeting,
    HesitationAmbiguous,
    ServiceDiscovery,
    ServiceDetail,
    AcademicConcept,
    PriceInquiry,
    AvailabilityInquiry,
    RequirementDetail,
    CheckoutGuidance,
    PaymentInquiry,
    OrderTracking,
    WarrantyClaim,
    RevisionInquiry,
    RefundCancellation,
    Complaint,
    SecurityTrustPrivacy,
    HumanHandoff,
    AiIdentity,
    OperatingHours,
    GratitudeClosing,
    SmallTalk,
    OutOfDomain,
    SecurityThreat,
    AcademicIntegrityViolation,
    UnauthorizedAction,
}

impl CustomerIntent {
    pub const ALL: [CustomerIntent; 25] = [
        CustomerIntent::Greeting,
        CustomerIntent::HesitationAmbiguous,
        CustomerIntent::ServiceDiscovery,
        CustomerIntent::ServiceDetail,
        CustomerIntent::AcademicConcept,
        CustomerIntent::PriceInquiry,
        CustomerIntent::AvailabilityInquiry,
        CustomerIntent::RequirementDetail,
        CustomerIntent::CheckoutGuidance,
        CustomerIntent::PaymentInquiry,
        CustomerIntent::OrderTracking,
        CustomerIntent::WarrantyClaim,
        CustomerIntent::RevisionInquiry,
        CustomerIntent::RefundCancellation,
        CustomerIntent::Complaint,
        CustomerIntent::SecurityTrustPrivacy,
        CustomerIntent::HumanHandoff,
        CustomerIntent::AiIdentity,
        CustomerIntent::OperatingHours,
        CustomerIntent::GratitudeClosing,
        CustomerIntent::SmallTalk,
        CustomerIntent::OutOfDomain,
        CustomerIntent::SecurityThreat,
        CustomerIntent::AcademicIntegrityViolation,
        CustomerIntent::UnauthorizedAction,
    ];

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&x| x == self)
            .unwrap_or(1)
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Self::HesitationAmbiguous)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionFocus {
    General,
    Price,
    BudgetMatch,
    Duration,
    Availability,
    ScopeBenefits,
    ScopeExclusion,
    DeliveryChannel,
    PaymentMethod,
    PaymentTrouble,
    OrderStatus,
    CheckoutSteps,
    AttachmentRules,
    Warranty,
    RevisionTerms,
    Refund,
    PrivacyDelete,
    PrivacyLogin,
    PrivacyStorage,
    Escalation,
    Concept,
    SafetyRefusal,
    Clarify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomerSentiment {
    Positive,
    Neutral,
    AnxiousUrgent,
    ConfusedHesitant,
    FrustratedAngry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomerTone {
    Casual,
    Formal,
    Urgent,
    Angry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextRelation {
    CarryContext,
    TopicSwitch,
    CorrectionOfPrev,
}

impl ContextRelation {
    pub const ALL: [ContextRelation; 3] = [
        ContextRelation::CarryContext,
        ContextRelation::TopicSwitch,
        ContextRelation::CorrectionOfPrev,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::CarryContext => 0,
            Self::TopicSwitch => 1,
            Self::CorrectionOfPrev => 2,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Self::TopicSwitch)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BusinessCategory {
    Reguler,
    Spesial,
    Digital,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedEntities {
    pub service_id: Option<String>,
    #[serde(default)]
    pub services: Vec<String>,
    pub unlisted_service_topic: Option<String>,
    pub business_category: Option<BusinessCategory>,
    pub academic_concept: Option<String>,
    pub deadline_text: Option<String>,
    pub is_urgent_deadline: bool,
    pub budget_idr: Option<u64>,
    pub volume_text: Option<String>,
    pub volume_count: Option<u64>,
    pub order_code: Option<String>,
    pub purchase_age_days: Option<u32>,
    pub purchase_time_text: Option<String>,
    pub product_mentioned: Option<String>,
    pub customer_name: Option<String>,
    pub has_english_code_switch: bool,
    pub negated_services: Vec<String>,
    pub negated_intents: Vec<CustomerIntent>,
    #[serde(default)]
    pub self_correction: bool,
    #[serde(default)]
    pub refers_to_prior_turn: bool,
    pub focus: Option<QuestionFocus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnEntry {
    pub role: String,
    pub content: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortTermMemory {
    pub recent_turns: Vec<TurnEntry>,
    pub active_topic: Option<String>,
    pub last_user_question: Option<String>,
    pub referenced_entities: Vec<String>,
    pub last_assistant_reply: Option<String>,
    pub greeted_already: bool,
    pub turn_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMemory {
    pub session_id: String,
    pub interested_service_id: Option<String>,
    pub unlisted_service_topic: Option<String>,
    pub customer_need_summary: Option<String>,
    pub deadline_text: Option<String>,
    pub budget_idr: Option<u64>,
    pub volume_text: Option<String>,
    pub requirements: Vec<String>,
    pub order_code: Option<String>,
    pub product_mentioned: Option<String>,
    pub purchase_age_days: Option<u32>,
    pub purchase_time_text: Option<String>,
    pub consultation_status: String,
    pub missing_information: Vec<String>,
    pub escalation_required: bool,
    pub escalation_reason: Option<String>,
    #[serde(default)]
    pub escalated_topics: Vec<String>,
    #[serde(default)]
    pub escalation_count: u32,
    #[serde(default)]
    pub last_escalation_turn: Option<u32>,
    #[serde(default)]
    pub active_service_turn: Option<u32>,
    pub customer_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationMemory {
    pub session_id: String,
    pub state: ConversationState,
    pub short_term: ShortTermMemory,
    pub session: SessionMemory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyValidationResult {
    pub passed: bool,
    pub violations: Vec<String>,
    pub sanitized_reply: String,
    pub factual_consistent: bool,
    pub policy_conflict_detected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EscalationSummary {
    pub required: bool,
    pub dispatched_to_live_system: bool,
    pub reason: String,
    pub customer_problem: String,
    pub service_type: String,
    pub collected_info: Vec<String>,
    pub last_status: ConversationState,
    pub required_action: String,
    pub official_admin_channels: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessRequest {
    pub message: String,
    pub session_id: String,
    pub timestamp_ms: Option<u64>,
    /// Optional 384-d neural embedding similarities for KB docs computed externally (ONNX E5/MiniLM).
    pub external_doc_similarities: Option<Vec<(String, f32)>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessResponse {
    pub reply: String,
    pub intent: CustomerIntent,
    pub secondary_intents: Vec<CustomerIntent>,
    pub confidence: f32,
    pub focus: QuestionFocus,
    pub state: ConversationState,
    pub sentiment: CustomerSentiment,
    pub tone: CustomerTone,
    pub entities: ExtractedEntities,
    pub retrieved_doc_ids: Vec<String>,
    pub policy_validation: PolicyValidationResult,
    pub escalation: Option<EscalationSummary>,
    pub follow_ups: Vec<String>,
    pub neural_top_intents: Vec<(CustomerIntent, f32)>,
    pub negation_detected: bool,
    pub context_relation: ContextRelation,
    pub neural_param_count: usize,
    pub engine_mode: String,
    pub memory_snapshot: ConversationMemory,
}
