#![forbid(unsafe_code)]

use std::collections::HashMap;
use crate::types::{
    ConversationMemory, ConversationState, CustomerIntent, ExtractedEntities, SessionMemory,
    ShortTermMemory, TurnEntry,
};

pub fn new_memory(session_id: &str) -> ConversationMemory {
    ConversationMemory {
        session_id: session_id.to_string(),
        state: ConversationState::Greeting,
        short_term: ShortTermMemory {
            recent_turns: Vec::new(),
            active_topic: None,
            last_user_question: None,
            referenced_entities: Vec::new(),
            last_assistant_reply: None,
            greeted_already: false,
            turn_count: 0,
        },
        session: SessionMemory {
            session_id: session_id.to_string(),
            interested_service_id: None,
            unlisted_service_topic: None,
            customer_need_summary: None,
            deadline_text: None,
            budget_idr: None,
            volume_text: None,
            requirements: Vec::new(),
            order_code: None,
            product_mentioned: None,
            purchase_age_days: None,
            purchase_time_text: None,
            consultation_status: "open".to_string(),
            missing_information: Vec::new(),
            escalation_required: false,
            escalation_reason: None,
            customer_name: None,
        },
    }
}

pub fn transition_state(
    current: ConversationState,
    intent: CustomerIntent,
    entities: &ExtractedEntities,
    escalation_required: bool,
) -> ConversationState {
    if escalation_required || intent == CustomerIntent::HumanHandoff {
        return ConversationState::HumanHandoff;
    }
    match intent {
        CustomerIntent::Greeting => {
            if current == ConversationState::Greeting {
                ConversationState::Greeting
            } else {
                current
            }
        }
        CustomerIntent::HesitationAmbiguous
        | CustomerIntent::SmallTalk
        | CustomerIntent::AiIdentity
        | CustomerIntent::OperatingHours
        | CustomerIntent::SecurityTrustPrivacy
        | CustomerIntent::OutOfDomain => {
            if current == ConversationState::Greeting {
                ConversationState::Exploration
            } else {
                current
            }
        }
        CustomerIntent::ServiceDiscovery
        | CustomerIntent::ServiceDetail
        | CustomerIntent::AvailabilityInquiry => ConversationState::ServiceDiscovery,
        CustomerIntent::AcademicConcept => {
            if matches!(
                current,
                ConversationState::ServiceDiscovery | ConversationState::RequirementCollection
            ) {
                current
            } else {
                ConversationState::Exploration
            }
        }
        CustomerIntent::RequirementDetail => ConversationState::RequirementCollection,
        CustomerIntent::PriceInquiry => {
            if entities.volume_text.is_some() || entities.deadline_text.is_some() {
                ConversationState::Quotation
            } else {
                ConversationState::PriceInquiry
            }
        }
        CustomerIntent::CheckoutGuidance => ConversationState::CheckoutGuidance,
        CustomerIntent::PaymentInquiry => ConversationState::PaymentInquiry,
        CustomerIntent::OrderTracking => ConversationState::OrderTracking,
        CustomerIntent::WarrantyClaim | CustomerIntent::RevisionInquiry => ConversationState::AfterSales,
        CustomerIntent::Complaint | CustomerIntent::RefundCancellation => ConversationState::Complaint,
        CustomerIntent::GratitudeClosing => ConversationState::Closed,
        CustomerIntent::HumanHandoff => ConversationState::HumanHandoff,
        CustomerIntent::SecurityThreat
        | CustomerIntent::AcademicIntegrityViolation
        | CustomerIntent::UnauthorizedAction => current,
    }
}

pub fn update_memory_before_response(
    mut mem: ConversationMemory,
    raw_user: &str,
    ts: u64,
    intent: CustomerIntent,
    entities: &ExtractedEntities,
) -> ConversationMemory {
    mem.short_term.turn_count += 1;
    mem.short_term.last_user_question = Some(raw_user.to_string());
    mem.short_term.recent_turns.push(TurnEntry {
        role: "user".into(),
        content: raw_user.into(),
        timestamp: ts,
    });
    if mem.short_term.recent_turns.len() > 20 {
        let keep = mem.short_term.recent_turns.len() - 20;
        mem.short_term.recent_turns.drain(0..keep);
    }

    if let Some(name) = &entities.customer_name {
        mem.session.customer_name = Some(name.clone());
    }

    // If customer explicitly negated previous service ("tidak jadi tanya skripsi, ganti jurnal")
    for neg_svc in &entities.negated_services {
        if mem.session.interested_service_id.as_deref() == Some(neg_svc.as_str())
            && entities.service_id.is_some()
        {
            mem.session.interested_service_id = None;
        }
    }

    if let Some(svc) = &entities.service_id {
        mem.session.interested_service_id = Some(svc.clone());
        if svc != "skripsi" && entities.unlisted_service_topic.is_none() {
            mem.session.unlisted_service_topic = None;
        }
        if !mem.short_term.referenced_entities.contains(svc) {
            mem.short_term.referenced_entities.push(svc.clone());
        }
    }
    if let Some(unlisted) = &entities.unlisted_service_topic {
        mem.session.unlisted_service_topic = Some(unlisted.clone());
        if !mem.short_term.referenced_entities.contains(unlisted) {
            mem.short_term.referenced_entities.push(unlisted.clone());
        }
    }
    if let Some(dl) = &entities.deadline_text {
        mem.session.deadline_text = Some(dl.clone());
        let tag = format!("Deadline: {dl}");
        if !mem.session.requirements.contains(&tag) {
            mem.session.requirements.push(tag);
        }
    }
    if let Some(b) = entities.budget_idr {
        mem.session.budget_idr = Some(b);
        mem.session.requirements.retain(|r| !r.starts_with("Budget:"));
        mem.session.requirements.push(format!("Budget: Rp{b}"));
    }
    if let Some(vol) = &entities.volume_text {
        mem.session.volume_text = Some(vol.clone());
        let tag = format!("Volume: {vol}");
        if !mem.session.requirements.contains(&tag) {
            mem.session.requirements.push(tag);
        }
    }
    if let Some(code) = &entities.order_code {
        mem.session.order_code = Some(code.clone());
    }
    if let Some(prod) = &entities.product_mentioned {
        mem.session.product_mentioned = Some(prod.clone());
        if prod.to_lowercase().contains("gemini") {
            mem.session.interested_service_id = Some("gemini-pro-18-bulan".into());
        }
    }
    if let Some(days) = entities.purchase_age_days {
        mem.session.purchase_age_days = Some(days);
        mem.session.purchase_time_text = entities.purchase_time_text.clone();
    }

    mem.short_term.active_topic = match intent {
        CustomerIntent::WarrantyClaim => Some("warranty_claim".into()),
        CustomerIntent::PaymentInquiry => Some("payment".into()),
        CustomerIntent::OrderTracking => Some("order_tracking".into()),
        CustomerIntent::RevisionInquiry => Some("revision".into()),
        CustomerIntent::RefundCancellation => Some("refund".into()),
        CustomerIntent::CheckoutGuidance => Some("checkout".into()),
        _ if entities.unlisted_service_topic.is_some() => entities.unlisted_service_topic.clone(),
        _ if entities.service_id.is_some() => entities.service_id.clone(),
        _ => mem.short_term.active_topic.clone(),
    };

    let mut missing = Vec::new();
    match intent {
        CustomerIntent::WarrantyClaim => {
            if mem.session.purchase_age_days.is_none() {
                missing.push("Tanggal pembelian produk".into());
            }
            if mem.session.order_code.is_none() {
                missing.push("Kode pesanan / bukti transaksi".into());
            }
        }
        CustomerIntent::OrderTracking | CustomerIntent::PaymentInquiry => {
            if mem.session.order_code.is_none() {
                missing.push("Nomor Order ID (NUG... / SPCL...)".into());
            }
        }
        CustomerIntent::PriceInquiry | CustomerIntent::RequirementDetail
            if mem.session.interested_service_id.is_none() && mem.session.unlisted_service_topic.is_none() => {
            missing.push("Jenis layanan".into());
        }
        _ => {}
    }
    mem.session.missing_information = missing;
    mem
}

pub fn record_assistant_turn(
    mut mem: ConversationMemory,
    reply: &str,
    ts: u64,
    new_state: ConversationState,
    escalation_required: bool,
    escalation_reason: Option<String>,
) -> ConversationMemory {
    mem.state = new_state;
    mem.short_term.last_assistant_reply = Some(reply.to_string());
    let low = reply.trim().to_lowercase();
    if low.starts_with("halo") || low.starts_with("hai") || low.starts_with("selamat") {
        mem.short_term.greeted_already = true;
    }
    mem.short_term.recent_turns.push(TurnEntry {
        role: "assistant".into(),
        content: reply.into(),
        timestamp: ts,
    });
    if mem.short_term.recent_turns.len() > 20 {
        let keep = mem.short_term.recent_turns.len() - 20;
        mem.short_term.recent_turns.drain(0..keep);
    }
    if escalation_required {
        mem.session.escalation_required = true;
        mem.session.escalation_reason = escalation_reason;
        mem.session.consultation_status = "escalated".into();
    } else if new_state == ConversationState::Closed {
        mem.session.consultation_status = "resolved".into();
    }
    mem
}

#[derive(Default)]
pub struct IsolatedMemoryStore {
    sessions: HashMap<String, ConversationMemory>,
}

impl IsolatedMemoryStore {
    pub fn get_or_create(&mut self, session_id: &str) -> ConversationMemory {
        self.sessions
            .entry(session_id.to_string())
            .or_insert_with(|| new_memory(session_id))
            .clone()
    }

    pub fn save(&mut self, mem: ConversationMemory) {
        self.sessions.insert(mem.session_id.clone(), mem);
    }

    pub fn reset(&mut self, session_id: &str) {
        self.sessions.insert(session_id.to_string(), new_memory(session_id));
    }

    pub fn delete(&mut self, session_id: &str) {
        self.sessions.remove(session_id);
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }
}
