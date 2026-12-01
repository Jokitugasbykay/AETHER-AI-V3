#![forbid(unsafe_code)]

use std::collections::HashMap;
use aether_core::{CognitiveIntent, DomainId, Hypothesis};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkingMemory {
    pub active_goal: Option<CognitiveIntent>,
    pub pending_slots: Vec<String>,
    pub hypotheses_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveSessionState {
    pub domain: DomainId,
    pub user_id: String,
    pub session_id: String,
    pub turn_count: usize,
    pub active_service: Option<String>,
    pub active_product: Option<String>,
    pub active_order_code: Option<String>,
    pub purchase_days_ago: Option<u32>,
    pub active_pair: Option<String>,
    pub active_session: Option<String>,
    pub escalated_keys: Vec<String>,
    pub recent_intents: Vec<CognitiveIntent>,
    pub working: WorkingMemory,
}

impl CognitiveSessionState {
    pub fn new(domain: DomainId, user_id: &str, session_id: &str) -> Self {
        Self {
            domain,
            user_id: user_id.to_string(),
            session_id: session_id.to_string(),
            turn_count: 0,
            active_service: None,
            active_product: None,
            active_order_code: None,
            purchase_days_ago: None,
            active_pair: None,
            active_session: None,
            escalated_keys: Vec::new(),
            recent_intents: Vec::new(),
            working: WorkingMemory {
                active_goal: None,
                pending_slots: Vec::new(),
                hypotheses_count: 0,
            },
        }
    }

    /// Clears stale task context on explicit TopicSwitch or SelfCorrection without erasing user identity.
    pub fn invalidate_stale_context(&mut self) {
        self.active_service = None;
        self.active_product = None;
        self.purchase_days_ago = None;
        self.working.active_goal = None;
        self.working.pending_slots.clear();
    }

    pub fn update_after_decision(&mut self, hyp: &Hypothesis, escalation_key: Option<&str>) {
        self.turn_count += 1;
        if self.recent_intents.len() >= 8 {
            self.recent_intents.remove(0);
        }
        self.recent_intents.push(hyp.intent);
        self.working.active_goal = Some(hyp.intent);
        if let Some(k) = escalation_key
            && !self.escalated_keys.iter().any(|x| x == k)
        {
            self.escalated_keys.push(k.to_string());
        }
    }
}

/// Strictly isolated per `(domain, user_id, session_id)` memory store.
#[derive(Debug, Default)]
pub struct NamespacedMemoryStore {
    sessions: HashMap<(DomainId, String, String), CognitiveSessionState>,
}

impl NamespacedMemoryStore {
    pub fn get_or_create(&mut self, domain: DomainId, user_id: &str, session_id: &str) -> &mut CognitiveSessionState {
        let key = (domain, user_id.to_string(), session_id.to_string());
        self.sessions
            .entry(key)
            .or_insert_with(|| CognitiveSessionState::new(domain, user_id, session_id))
    }

    pub fn get(&self, domain: DomainId, user_id: &str, session_id: &str) -> Option<&CognitiveSessionState> {
        self.sessions
            .get(&(domain, user_id.to_string(), session_id.to_string()))
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_domain_and_session_isolation() {
        let mut store = NamespacedMemoryStore::default();
        store.get_or_create(DomainId::Jokiin, "u1", "s1").active_order_code = Some("NUG999".into());
        let trading = store.get_or_create(DomainId::Trading, "u1", "s1");
        assert!(trading.active_order_code.is_none());
        assert_eq!(store.session_count(), 2);
    }
}
