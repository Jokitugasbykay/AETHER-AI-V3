#![forbid(unsafe_code)]

use crate::negation::NegationAnalysis;
use crate::normalizer::NormalizedText;
use crate::types::{ConversationMemory, CustomerIntent, QuestionFocus};

pub const INPUT_DIM: usize = 512;
pub const HIDDEN_DIM: usize = 72;
pub const NUM_INTENTS: usize = 25;

pub const FOCUS_LIST: [QuestionFocus; 18] = [
    QuestionFocus::General,
    QuestionFocus::Price,
    QuestionFocus::BudgetMatch,
    QuestionFocus::Duration,
    QuestionFocus::Availability,
    QuestionFocus::ScopeBenefits,
    QuestionFocus::ScopeExclusion,
    QuestionFocus::DeliveryChannel,
    QuestionFocus::PaymentMethod,
    QuestionFocus::PaymentTrouble,
    QuestionFocus::OrderStatus,
    QuestionFocus::CheckoutSteps,
    QuestionFocus::AttachmentRules,
    QuestionFocus::Warranty,
    QuestionFocus::RevisionTerms,
    QuestionFocus::Refund,
    QuestionFocus::PrivacyDelete,
    QuestionFocus::PrivacyLogin,
];
pub const NUM_FOCUS: usize = 18;

fn fnv1a_hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn add_hashed_feature(vec: &mut [f32; INPUT_DIM], start: usize, width: usize, key: &[u8], weight: f32) {
    let h = fnv1a_hash(key);
    let idx = start + ((h as usize) % width);
    let sign = if (h >> 63) == 1 { -1.0 } else { 1.0 };
    vec[idx] += sign * weight;
}

/// Maps normalized + clause/negation-analyzed text + conversation state into a 512-dim
/// dense normalized feature vector for the Neural MLP classifier.
pub fn featurize_for_neural(
    raw: &str,
    full_norm: &NormalizedText,
    neg: &NegationAnalysis,
    memory: &ConversationMemory,
) -> [f32; INPUT_DIM] {
    let mut x = [0.0f32; INPUT_DIM];

    // Block A [0..304]: Signed char 3-gram & 4-gram features on AFFIRMATIVE text only!
    let aff_padded = format!(" {} ", neg.affirmative_text);
    let aff_bytes = aff_padded.as_bytes();
    if aff_bytes.len() >= 3 {
        for w in aff_bytes.windows(3) {
            add_hashed_feature(&mut x, 0, 304, w, 0.7);
        }
    }
    if aff_bytes.len() >= 4 {
        for w in aff_bytes.windows(4) {
            add_hashed_feature(&mut x, 0, 304, w, 0.9);
        }
    }

    // Block B [304..448]: Affirmative word unigrams, stems, and bigrams + soft suppression for negated concepts
    for (i, tok) in neg.affirmative_tokens.iter().enumerate() {
        add_hashed_feature(&mut x, 304, 144, tok.as_bytes(), 1.35);
        if let Some(st) = neg.affirmative_stems.get(i) {
            let mut k = b"st:".to_vec();
            k.extend_from_slice(st.as_bytes());
            add_hashed_feature(&mut x, 304, 144, &k, 1.05);
        }
        if let Some(next_tok) = neg.affirmative_tokens.get(i + 1) {
            let bi = format!("{tok}_{next_tok}");
            add_hashed_feature(&mut x, 304, 144, bi.as_bytes(), 1.5);
        }
    }

    // Encode negated clause tokens into a dedicated Negation Subspace [448..480] so neural weights
    // learn contrast patterns ("bukan batal" -> suppress refund, "belum bayar" -> payment_method, etc.)
    for tok in &neg.negated_tokens {
        let k = format!("neg:{tok}");
        add_hashed_feature(&mut x, 448, 32, k.as_bytes(), 1.1);
    }

    // Block C [480..496]: Syntactic & Discourse Indicators
    if neg.has_negation {
        x[480] = 1.0;
    }
    if neg.pre_payment_negation {
        x[481] = 1.4;
    }
    if neg.suppress_escalation {
        x[482] = 1.4;
    }
    if raw.contains('?') {
        x[483] = 0.8;
    }
    let has_order_code = raw.split_whitespace().any(|w| {
        let u = w.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_uppercase();
        (u.starts_with("NUG") || u.starts_with("SPCL")) && u.len() >= 7
    });
    if has_order_code {
        x[484] = 1.8;
    }
    if raw.len() <= 8 && full_norm.tokens.len() <= 2 {
        x[485] = 1.2;
    }
    if full_norm.has_english {
        x[486] = 1.0;
    }
    if raw.to_lowercase().contains("<script")
        || raw.to_lowercase().contains("javascript:")
        || raw.to_lowercase().contains("onerror=")
    {
        x[487] = 2.0;
    }
    if raw.contains('@') {
        x[488] = 1.2;
    }

    // Block D [496..512]: Conversational Memory & Context State Priors
    if let Some(svc) = &memory.session.interested_service_id {
        let k = format!("ctx_svc:{svc}");
        add_hashed_feature(&mut x, 496, 12, k.as_bytes(), 1.2);
    }
    if let Some(top) = &memory.short_term.active_topic {
        let k = format!("ctx_top:{top}");
        add_hashed_feature(&mut x, 496, 12, k.as_bytes(), 1.2);
    }
    if memory.session.product_mentioned.is_some() {
        x[508] = 1.2;
    }
    if memory.session.unlisted_service_topic.is_some() {
        x[509] = 1.2;
    }
    if memory.short_term.turn_count > 0 {
        x[510] = 0.6;
    }
    x[511] = 1.0; // bias-like anchor

    // L2 normalize non-zero vector
    let norm = x.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 1e-6 {
        for v in &mut x {
            *v /= norm;
        }
    }
    x
}

#[derive(Debug, Clone)]
pub struct NeuralPrediction {
    pub intent: CustomerIntent,
    pub confidence: f32,
    pub intent_probs: [f32; NUM_INTENTS],
    pub top_intents: Vec<(CustomerIntent, f32)>,
    pub focus: QuestionFocus,
    pub focus_confidence: f32,
}

fn softmax(logits: &[f32]) -> Vec<f32> {
    let max_v = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut exps: Vec<f32> = logits.iter().map(|&v| (v - max_v).exp()).collect();
    let sum: f32 = exps.iter().sum::<f32>().max(1e-8);
    for e in &mut exps {
        *e /= sum;
    }
    exps
}

#[allow(clippy::too_many_arguments)]
pub fn predict_with_weights(
    x: &[f32; INPUT_DIM],
    w1: &[f32],
    b1: &[f32],
    w2_intent: &[f32],
    w_skip_intent: &[f32],
    b2_intent: &[f32],
    w2_focus: &[f32],
    b2_focus: &[f32],
) -> NeuralPrediction {
    // Hidden layer with ReLU
    let mut hidden = [0.0f32; HIDDEN_DIM];
    for h in 0..HIDDEN_DIM {
        let row_off = h * INPUT_DIM;
        let mut acc = b1[h];
        for i in 0..INPUT_DIM {
            acc += w1[row_off + i] * x[i];
        }
        hidden[h] = if acc > 0.0 { acc } else { 0.0 };
    }

    // Intent logits = W2 * hidden + W_skip * x + b2
    let mut intent_logits = [0.0f32; NUM_INTENTS];
    for c in 0..NUM_INTENTS {
        let h_off = c * HIDDEN_DIM;
        let s_off = c * INPUT_DIM;
        let mut acc = b2_intent[c];
        for h in 0..HIDDEN_DIM {
            acc += w2_intent[h_off + h] * hidden[h];
        }
        for i in 0..INPUT_DIM {
            acc += w_skip_intent[s_off + i] * x[i];
        }
        intent_logits[c] = acc;
    }
    let probs_vec = softmax(&intent_logits);
    let mut intent_probs = [0.0f32; NUM_INTENTS];
    let mut ranked: Vec<(CustomerIntent, f32)> = Vec::with_capacity(NUM_INTENTS);
    for (idx, &p) in probs_vec.iter().enumerate() {
        intent_probs[idx] = p;
        ranked.push((CustomerIntent::from_index(idx), p));
    }
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));

    // Focus logits = W2_focus * hidden + b2_focus
    let mut focus_logits = [0.0f32; NUM_FOCUS];
    for f in 0..NUM_FOCUS {
        let h_off = f * HIDDEN_DIM;
        let mut acc = b2_focus[f];
        for h in 0..HIDDEN_DIM {
            acc += w2_focus[h_off + h] * hidden[h];
        }
        focus_logits[f] = acc;
    }
    let focus_probs = softmax(&focus_logits);
    let mut best_focus_idx = 0usize;
    let mut best_focus_p = -1.0f32;
    for (idx, &p) in focus_probs.iter().enumerate() {
        if p > best_focus_p {
            best_focus_p = p;
            best_focus_idx = idx;
        }
    }

    NeuralPrediction {
        intent: ranked[0].0,
        confidence: (ranked[0].1 * 100.0).round() / 100.0,
        intent_probs,
        top_intents: ranked.into_iter().take(4).map(|(it, p)| (it, (p * 1000.0).round() / 1000.0)).collect(),
        focus: FOCUS_LIST[best_focus_idx],
        focus_confidence: (best_focus_p * 100.0).round() / 100.0,
    }
}
