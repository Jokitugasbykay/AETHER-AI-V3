#![forbid(unsafe_code)]

use std::collections::HashMap;
use aether_core::{CognitiveIntent, DialogueAct, DomainId, Hypothesis, ReferenceTarget};
use serde::{Deserialize, Serialize};

pub const MAX_EPISODIC_TURNS: usize = 20;
pub const MAX_SEMANTIC_SLOTS: usize = 28;
pub const MAX_MENTIONED_SERVICES: usize = 8;
pub const MAX_TOPIC_STACK: usize = 4;
pub const MAX_ESCALATED_KEYS: usize = 16;
pub const MAX_ACTIVE_SESSIONS: usize = 128;
pub const STALE_TURN_DECAY_LIMIT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactValidity {
    Active,
    Corrected,
    Tentative,
    Unverified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticFactSlot {
    pub key: String,
    pub value: String,
    pub validity: FactValidity,
    pub updated_turn: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodicTurn {
    pub turn_idx: usize,
    pub intent: CognitiveIntent,
    pub dialogue_act: DialogueAct,
    pub reply_preview: String,
    pub invalidated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkingMemory {
    pub active_goal: Option<CognitiveIntent>,
    pub previous_goal: Option<CognitiveIntent>,
    pub last_dialogue_act: Option<DialogueAct>,
    pub pending_slots: Vec<String>,
    pub hypotheses_count: usize,
    pub active_unit_price: Option<u64>,
    pub active_min_volume: Option<u64>,
    pub active_requested_volume: Option<u64>,
    pub active_budget_idr: Option<u64>,
    pub stale_turns_without_mention: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProceduralRuleStat {
    pub rule_id: String,
    pub applied_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveSessionState {
    pub domain: DomainId,
    pub user_id: String,
    pub session_id: String,
    pub turn_count: usize,
    pub active_service: Option<String>,
    /// Ordered history of distinct services in exact user-spoken order.
    pub mentioned_services: Vec<String>,
    /// Bounded stack allowing clean recovery when returning after a temporary topic switch.
    #[serde(default)]
    pub topic_return_stack: Vec<String>,
    pub active_product: Option<String>,
    pub active_order_code: Option<String>,
    pub purchase_days_ago: Option<u32>,
    pub active_pair: Option<String>,
    pub active_session: Option<String>,
    pub escalated_keys: Vec<String>,
    pub recent_intents: Vec<CognitiveIntent>,
    pub recent_reply_hashes: Vec<u64>,
    pub working: WorkingMemory,
    pub episodic: Vec<EpisodicTurn>,
    pub semantic_slots: Vec<SemanticFactSlot>,
    pub procedural_stats: Vec<ProceduralRuleStat>,
}

impl CognitiveSessionState {
    pub fn new(domain: DomainId, user_id: &str, session_id: &str) -> Self {
        Self {
            domain,
            user_id: user_id.to_string(),
            session_id: session_id.to_string(),
            turn_count: 0,
            active_service: None,
            mentioned_services: Vec::new(),
            topic_return_stack: Vec::new(),
            active_product: None,
            active_order_code: None,
            purchase_days_ago: None,
            active_pair: None,
            active_session: None,
            escalated_keys: Vec::new(),
            recent_intents: Vec::new(),
            recent_reply_hashes: Vec::new(),
            working: WorkingMemory {
                active_goal: None,
                previous_goal: None,
                last_dialogue_act: None,
                pending_slots: Vec::new(),
                hypotheses_count: 0,
                active_unit_price: None,
                active_min_volume: None,
                active_requested_volume: None,
                active_budget_idr: None,
                stale_turns_without_mention: 0,
            },
            episodic: Vec::new(),
            semantic_slots: Vec::new(),
            procedural_stats: Vec::new(),
        }
    }

    pub fn record_mentioned_service(&mut self, svc_id: &str) {
        self.active_service = Some(svc_id.to_string());
        if !self.mentioned_services.iter().any(|s| s == svc_id) {
            if self.mentioned_services.len() >= MAX_MENTIONED_SERVICES {
                self.mentioned_services.remove(0);
            }
            self.mentioned_services.push(svc_id.to_string());
        }
    }

    pub fn remove_mentioned_service(&mut self, svc_id: &str) {
        self.mentioned_services.retain(|s| s != svc_id);
        if self.active_service.as_deref() == Some(svc_id) {
            self.active_service = self.mentioned_services.last().cloned();
        }
    }

    /// Context-relevance reference resolution for demonstratives & ordinals:
    /// "itu", "tadi", "yang pertama", "yang kedua", "yang murah", "satunya", "semuanya", "yang sebelumnya".
    pub fn resolve_service_references(&self, target: ReferenceTarget) -> Vec<String> {
        let price_rank = |id: &str| -> u64 {
            if let Some(svc) = aether_domains::lookup_service(id) {
                if svc.id == "makalah" {
                    20_000
                } else {
                    svc.price_num
                }
            } else {
                999_999_999
            }
        };
        match target {
            ReferenceTarget::FirstEntity => self.mentioned_services.first().cloned().into_iter().collect(),
            ReferenceTarget::SecondEntity => self
                .mentioned_services
                .get(1)
                .cloned()
                .or_else(|| self.mentioned_services.last().cloned())
                .into_iter()
                .collect(),
            ReferenceTarget::CheapestEntity => {
                if self.mentioned_services.is_empty() {
                    return self.active_service.clone().into_iter().collect();
                }
                self.mentioned_services
                    .iter()
                    .min_by_key(|id| price_rank(id.as_str()))
                    .cloned()
                    .into_iter()
                    .collect()
            }
            ReferenceTarget::AllMentioned => {
                if !self.mentioned_services.is_empty() {
                    self.mentioned_services.clone()
                } else {
                    self.active_service.clone().into_iter().collect()
                }
            }
            ReferenceTarget::PreviousTopic => self
                .topic_return_stack
                .last()
                .cloned()
                .or_else(|| self.active_service.clone())
                .or_else(|| self.mentioned_services.last().cloned())
                .into_iter()
                .collect(),
            ReferenceTarget::LastEntity => self
                .active_service
                .clone()
                .or_else(|| self.topic_return_stack.last().cloned())
                .or_else(|| self.mentioned_services.last().cloned())
                .into_iter()
                .collect(),
        }
    }

    /// Clears stale task context on explicit TopicSwitch without erasing user identity,
    /// while pushing the outgoing active service onto a bounded return stack in case user returns ("balik ke ...").
    pub fn invalidate_stale_context(&mut self) {
        self.working.previous_goal = self.working.active_goal;
        if let Some(prev_svc) = self.active_service.take()
            && self.topic_return_stack.last().map(String::as_str) != Some(prev_svc.as_str())
        {
            if self.topic_return_stack.len() >= MAX_TOPIC_STACK {
                self.topic_return_stack.remove(0);
            }
            self.topic_return_stack.push(prev_svc);
        }
        self.active_product = None;
        self.purchase_days_ago = None;
        self.working.active_goal = None;
        self.working.pending_slots.clear();
        self.working.active_unit_price = None;
        self.working.active_min_volume = None;
        self.working.active_requested_volume = None;
        self.working.active_budget_idr = None;
        self.working.stale_turns_without_mention = 0;
        for slot in &mut self.semantic_slots {
            if slot.validity == FactValidity::Active {
                slot.validity = FactValidity::Tentative;
            }
        }
    }

    /// Selectively corrects the immediately preceding interpretation without destroying
    /// unrelated facts (such as order code or prior mentioned services) unless explicitly replaced.
    pub fn correct_previous_interpretation(&mut self, keep_budget: bool) {
        if let Some(last) = self.episodic.last_mut() {
            last.invalidated = true;
        }
        self.working.active_goal = None;
        self.working.pending_slots.clear();
        self.working.active_unit_price = None;
        self.working.active_min_volume = None;
        self.working.active_requested_volume = None;
        if !keep_budget {
            self.working.active_budget_idr = None;
        }
        self.active_service = None;
        self.active_product = None;
        for slot in &mut self.semantic_slots {
            if slot.updated_turn + 1 >= self.turn_count && slot.validity == FactValidity::Active {
                slot.validity = FactValidity::Corrected;
            }
        }
    }

    pub fn decay_if_stale(&mut self, domain_entity_mentioned: bool, refers_to_prior: bool) {
        if domain_entity_mentioned || refers_to_prior {
            self.working.stale_turns_without_mention = 0;
        } else {
            self.working.stale_turns_without_mention += 1;
            if self.working.stale_turns_without_mention >= STALE_TURN_DECAY_LIMIT {
                self.active_service = None;
                self.active_product = None;
                self.working.active_goal = None;
            }
        }
    }

    pub fn upsert_semantic_slot(&mut self, key: &str, value: &str, validity: FactValidity) {
        if let Some(existing) = self.semantic_slots.iter_mut().find(|s| s.key == key) {
            existing.value = value.to_string();
            existing.validity = validity;
            existing.updated_turn = self.turn_count;
            return;
        }
        if self.semantic_slots.len() >= MAX_SEMANTIC_SLOTS {
            self.semantic_slots.remove(0);
        }
        self.semantic_slots.push(SemanticFactSlot {
            key: key.to_string(),
            value: value.to_string(),
            validity,
            updated_turn: self.turn_count,
        });
    }

    pub fn record_procedural_rule(&mut self, rule_id: &str) {
        if let Some(entry) = self.procedural_stats.iter_mut().find(|r| r.rule_id == rule_id) {
            entry.applied_count += 1;
            return;
        }
        if self.procedural_stats.len() < 32 {
            self.procedural_stats.push(ProceduralRuleStat {
                rule_id: rule_id.to_string(),
                applied_count: 1,
            });
        }
    }

    pub fn update_after_decision(
        &mut self,
        hyp: &Hypothesis,
        escalation_key: Option<&str>,
        reply_preview: &str,
        reply_hash: u64,
    ) {
        self.turn_count += 1;
        if self.recent_intents.len() >= 10 {
            self.recent_intents.remove(0);
        }
        self.recent_intents.push(hyp.intent);

        if self.recent_reply_hashes.len() >= 8 {
            self.recent_reply_hashes.remove(0);
        }
        self.recent_reply_hashes.push(reply_hash);

        if !hyp.dialogue_act.is_social_or_discourse() {
            self.working.previous_goal = self.working.active_goal;
            self.working.active_goal = Some(hyp.intent);
        }
        self.working.last_dialogue_act = Some(hyp.dialogue_act);

        if self.episodic.len() >= MAX_EPISODIC_TURNS {
            self.episodic.remove(0);
        }
        self.episodic.push(EpisodicTurn {
            turn_idx: self.turn_count,
            intent: hyp.intent,
            dialogue_act: hyp.dialogue_act,
            reply_preview: reply_preview.chars().take(100).collect(),
            invalidated: false,
        });

        for c in &hyp.conclusions {
            for r in &c.rule_ids {
                self.record_procedural_rule(r);
            }
        }

        if let Some(k) = escalation_key
            && !self.escalated_keys.iter().any(|x| x == k)
        {
            if self.escalated_keys.len() >= MAX_ESCALATED_KEYS {
                self.escalated_keys.remove(0);
            }
            self.escalated_keys.push(k.to_string());
        }
    }
}

/// Strictly isolated per `(domain, user_id, session_id)` memory store with hard LRU bound.
#[derive(Debug, Default)]
pub struct NamespacedMemoryStore {
    sessions: HashMap<(DomainId, String, String), CognitiveSessionState>,
    access_order: Vec<(DomainId, String, String)>,
}

impl NamespacedMemoryStore {
    pub fn get_or_create(
        &mut self,
        domain: DomainId,
        user_id: &str,
        session_id: &str,
    ) -> &mut CognitiveSessionState {
        let key = (domain, user_id.to_string(), session_id.to_string());
        if !self.sessions.contains_key(&key) {
            if self.sessions.len() >= MAX_ACTIVE_SESSIONS
                && let Some(oldest) = self.access_order.first().cloned()
            {
                self.access_order.remove(0);
                self.sessions.remove(&oldest);
            }
            self.access_order.push(key.clone());
        }
        self.sessions
            .entry(key)
            .or_insert_with(|| CognitiveSessionState::new(domain, user_id, session_id))
    }

    pub fn get(
        &self,
        domain: DomainId,
        user_id: &str,
        session_id: &str,
    ) -> Option<&CognitiveSessionState> {
        self.sessions
            .get(&(domain, user_id.to_string(), session_id.to_string()))
    }

    pub fn reset(&mut self, domain: DomainId, user_id: &str, session_id: &str) {
        let key = (domain, user_id.to_string(), session_id.to_string());
        self.sessions.remove(&key);
        self.access_order.retain(|k| k != &key);
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::EpistemicStatus;

    #[test]
    fn enforces_domain_and_session_isolation() {
        let mut store = NamespacedMemoryStore::default();
        store
            .get_or_create(DomainId::Jokiin, "u1", "s1")
            .active_order_code = Some("NUG999".into());
        let trading = store.get_or_create(DomainId::Trading, "u1", "s1");
        assert!(trading.active_order_code.is_none());
        assert_eq!(store.session_count(), 2);
    }

    #[test]
    fn resolves_ordinal_and_cheapest_references_from_history() {
        let mut sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        sess.record_mentioned_service("poster");
        sess.record_mentioned_service("ppt");
        sess.record_mentioned_service("turnitin");
        assert_eq!(sess.resolve_service_references(ReferenceTarget::FirstEntity), vec!["poster"]);
        assert_eq!(sess.resolve_service_references(ReferenceTarget::SecondEntity), vec!["ppt"]);
        assert_eq!(sess.resolve_service_references(ReferenceTarget::CheapestEntity), vec!["turnitin"]);
        assert_eq!(sess.resolve_service_references(ReferenceTarget::AllMentioned).len(), 3);
    }

    #[test]
    fn enforces_bounded_sessions_and_recovers_topic_return() {
        let mut store = NamespacedMemoryStore::default();
        for idx in 0..(MAX_ACTIVE_SESSIONS + 10) {
            let sid = format!("s_{idx}");
            store.get_or_create(DomainId::Jokiin, "u", &sid);
        }
        assert_eq!(store.session_count(), MAX_ACTIVE_SESSIONS);

        let mut sess = CognitiveSessionState::new(DomainId::Jokiin, "u", "mt");
        sess.record_mentioned_service("artikel-jurnal");
        sess.invalidate_stale_context();
        assert!(sess.active_service.is_none());
        assert_eq!(
            sess.resolve_service_references(ReferenceTarget::PreviousTopic),
            vec!["artikel-jurnal"]
        );
    }

    #[test]
    fn correction_invalidates_prior_episode_and_preserves_unrelated_order_code() {
        let mut sess = CognitiveSessionState::new(DomainId::Jokiin, "u1", "s1");
        sess.active_order_code = Some("NUG12345".into());
        sess.upsert_semantic_slot("service", "poster", FactValidity::Active);
        let hyp = Hypothesis {
            intent: CognitiveIntent::JokiServiceDetail,
            secondary_intents: vec![],
            dialogue_act: DialogueAct::InformationRequest,
            dialogue_act_prob: 0.9,
            neural_prob: 0.9,
            symbolic_score: 0.9,
            semantic_cos: 0.85,
            ood_energy: -3.0,
            posterior: 0.9,
            status: EpistemicStatus::VerifiedFact,
            conclusions: vec![],
            clarification_needed: false,
        };
        sess.update_after_decision(&hyp, None, "Poster info", 12345);
        sess.correct_previous_interpretation(false);
        assert!(sess.episodic[0].invalidated);
        assert_eq!(sess.semantic_slots[0].validity, FactValidity::Corrected);
        assert_eq!(sess.active_order_code.as_deref(), Some("NUG12345"));
    }
}
