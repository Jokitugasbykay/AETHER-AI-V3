#![forbid(unsafe_code)]

use crate::knowledge::KNOWLEDGE_DOCS;
use crate::negation::NegationAnalysis;
use crate::normalizer::{NormalizedText, normalize_text};
use crate::types::{ContextRelation, ConversationMemory, CustomerIntent, QuestionFocus};

pub const INPUT_DIM: usize = 640;
pub const HIDDEN1_DIM: usize = 96;
pub const HIDDEN2_DIM: usize = 64;
pub const NUM_INTENTS: usize = 25;
pub const NUM_FOCUS: usize = 23;
pub const NUM_CTX_REL: usize = 3;
pub const NUM_ESC: usize = 2;
pub const NUM_DOCS: usize = 21;

pub const NEURAL_PARAM_COUNT: usize = (HIDDEN1_DIM * INPUT_DIM)
    + HIDDEN1_DIM
    + (HIDDEN2_DIM * HIDDEN1_DIM)
    + HIDDEN2_DIM
    + (NUM_INTENTS * HIDDEN2_DIM)
    + (NUM_INTENTS * INPUT_DIM)
    + NUM_INTENTS
    + (NUM_FOCUS * HIDDEN2_DIM)
    + NUM_FOCUS
    + (NUM_CTX_REL * HIDDEN2_DIM)
    + NUM_CTX_REL
    + (NUM_ESC * HIDDEN2_DIM)
    + NUM_ESC;

pub const FOCUS_LIST: [QuestionFocus; NUM_FOCUS] = [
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
    QuestionFocus::PrivacyStorage,
    QuestionFocus::Escalation,
    QuestionFocus::Concept,
    QuestionFocus::SafetyRefusal,
    QuestionFocus::Clarify,
];

pub fn focus_to_index(f: QuestionFocus) -> usize {
    FOCUS_LIST.iter().position(|&x| x == f).unwrap_or(0)
}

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

/// Computes lexical + discourse overlap between active session topic/service and current tokens.
fn topic_overlap_signal(tokens: &[String], memory: &ConversationMemory) -> f32 {
    let mut overlap = 0.0f32;
    if let Some(svc) = &memory.session.interested_service_id {
        for tok in tokens {
            if tok == svc || (svc.contains(tok.as_str()) && tok.len() >= 3) {
                overlap += 0.6;
            }
        }
    }
    if let Some(top) = &memory.short_term.active_topic {
        for tok in tokens {
            if top.contains(tok.as_str()) && tok.len() >= 3 {
                overlap += 0.5;
            }
        }
    }
    overlap.min(1.5)
}

/// Maps normalized + clause/negation-analyzed text + conversation state into a 640-dim
/// L2-normalized sparse-hashed + discourse semantic vector for the Multi-Task Residual Network.
pub fn featurize_for_neural(
    raw: &str,
    full_norm: &NormalizedText,
    neg: &NegationAnalysis,
    memory: &ConversationMemory,
) -> [f32; INPUT_DIM] {
    let mut x = [0.0f32; INPUT_DIM];

    // Block A [0..352]: Signed char 2-gram, 3-gram & 4-gram subword features on AFFIRMATIVE text
    let aff_padded = format!(" {} ", neg.affirmative_text);
    let aff_bytes = aff_padded.as_bytes();
    if aff_bytes.len() >= 2 {
        for w in aff_bytes.windows(2) {
            add_hashed_feature(&mut x, 0, 352, w, 0.35);
        }
    }
    if aff_bytes.len() >= 3 {
        for w in aff_bytes.windows(3) {
            add_hashed_feature(&mut x, 0, 352, w, 0.75);
        }
    }
    if aff_bytes.len() >= 4 {
        for w in aff_bytes.windows(4) {
            add_hashed_feature(&mut x, 0, 352, w, 0.95);
        }
    }

    // Block B [352..544]: Affirmative word unigrams, stems, and bigrams
    for (i, tok) in neg.affirmative_tokens.iter().enumerate() {
        add_hashed_feature(&mut x, 352, 192, tok.as_bytes(), 1.4);
        if let Some(st) = neg.affirmative_stems.get(i) {
            let mut k = b"st:".to_vec();
            k.extend_from_slice(st.as_bytes());
            add_hashed_feature(&mut x, 352, 192, &k, 1.05);
        }
        if let Some(next_tok) = neg.affirmative_tokens.get(i + 1) {
            let bi = format!("{tok}_{next_tok}");
            add_hashed_feature(&mut x, 352, 192, bi.as_bytes(), 1.55);
        }
    }

    // Block C [544..592]: Explicit Negation & Self-Correction Subspace
    for tok in &neg.negated_tokens {
        let k = format!("neg:{tok}");
        add_hashed_feature(&mut x, 544, 48, k.as_bytes(), 1.15);
    }

    // Block D [592..616]: Syntactic, Structural, & Discourse-Shift Cues
    if neg.has_negation {
        x[592] = 1.1;
    }
    if neg.pre_payment_negation {
        x[593] = 1.4;
    }
    if neg.suppress_escalation {
        x[594] = 1.4;
    }
    if raw.contains('?') {
        x[595] = 0.8;
    }
    let has_order_code = raw.split_whitespace().any(|w| {
        let u = w.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_uppercase();
        (u.starts_with("NUG") || u.starts_with("SPCL")) && u.len() >= 7
    });
    if has_order_code {
        x[596] = 1.8;
    }
    if raw.len() <= 16 && full_norm.tokens.len() <= 4 {
        x[597] = 1.3;
    }
    if full_norm.has_english {
        x[598] = 1.0;
    }
    let low_raw = raw.to_lowercase();
    if low_raw.contains("<script") || low_raw.contains("javascript:") || low_raw.contains("onerror=") {
        x[599] = 2.0;
    }
    if raw.contains('@') {
        x[600] = 1.2;
    }
    if low_raw.contains("eh salah")
        || low_raw.contains("maksudku")
        || low_raw.contains("maksud aku")
        || full_norm.normalized.contains("tidak jadi")
        || low_raw.contains("ganti topik")
    {
        x[601] = 1.6;
    }
    if full_norm.tokens.iter().any(|t| t == "tadi" || t == "itu" || t == "sebelumnya" || t == "barusan") {
        x[602] = 1.2;
    }
    if low_raw.contains("btw") || low_raw.contains("ngomong-ngomong") || low_raw.contains("sekarang aku mau") {
        x[603] = 1.2;
    }
    if full_norm.normalized.contains("berapa") || full_norm.normalized.contains("harga") || full_norm.normalized.contains("biaya") {
        x[604] = 0.9;
    }
    if full_norm.normalized.contains("sama") && neg.affirmative_tokens.len() >= 5 {
        x[605] = 0.7;
    }

    // Block E [616..640]: Conversational Memory & Continuity Features
    if let Some(svc) = &memory.session.interested_service_id {
        let k = format!("ctx_svc:{svc}");
        add_hashed_feature(&mut x, 616, 16, k.as_bytes(), 1.2);
    }
    if let Some(top) = &memory.short_term.active_topic {
        let k = format!("ctx_top:{top}");
        add_hashed_feature(&mut x, 616, 16, k.as_bytes(), 1.2);
    }
    if memory.session.product_mentioned.is_some() {
        x[632] = 1.1;
    }
    if memory.session.unlisted_service_topic.is_some() {
        x[633] = 1.1;
    }
    if memory.short_term.turn_count > 0 {
        x[634] = 0.8;
    }
    if memory.session.escalation_required {
        x[635] = 0.9;
    }
    x[636] = topic_overlap_signal(&neg.affirmative_tokens, memory);
    x[639] = 1.0;

    // L2 normalize
    let norm = x.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 1e-6 {
        for v in &mut x {
            *v /= norm;
        }
    }
    x
}

/// Featurizes a static JOKI.IN knowledge document in the shared 640-dim lexical/subword space
/// so `train_aether` + runtime can embed queries and official passages into the same 64-d semantic space.
pub fn featurize_knowledge_doc(doc_idx: usize) -> [f32; INPUT_DIM] {
    let doc = &KNOWLEDGE_DOCS[doc_idx];
    let combined = format!("{} {} {}", doc.title, doc.tags.join(" "), doc.content);
    let norm = normalize_text(&combined);
    let mut x = [0.0f32; INPUT_DIM];
    let padded = format!(" {} ", norm.normalized);
    let bytes = padded.as_bytes();
    if bytes.len() >= 2 {
        for w in bytes.windows(2) {
            add_hashed_feature(&mut x, 0, 352, w, 0.35);
        }
    }
    if bytes.len() >= 3 {
        for w in bytes.windows(3) {
            add_hashed_feature(&mut x, 0, 352, w, 0.75);
        }
    }
    if bytes.len() >= 4 {
        for w in bytes.windows(4) {
            add_hashed_feature(&mut x, 0, 352, w, 0.95);
        }
    }
    for (i, tok) in norm.tokens.iter().enumerate() {
        add_hashed_feature(&mut x, 352, 192, tok.as_bytes(), 1.4);
        if let Some(st) = norm.stems.get(i) {
            let mut k = b"st:".to_vec();
            k.extend_from_slice(st.as_bytes());
            add_hashed_feature(&mut x, 352, 192, &k, 1.05);
        }
        if let Some(next_tok) = norm.tokens.get(i + 1) {
            let bi = format!("{tok}_{next_tok}");
            add_hashed_feature(&mut x, 352, 192, bi.as_bytes(), 1.55);
        }
    }
    x[639] = 1.0;
    let l2 = x.iter().map(|v| v * v).sum::<f32>().sqrt();
    if l2 > 1e-6 {
        for v in &mut x {
            *v /= l2;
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
    pub context_relation: ContextRelation,
    pub context_rel_confidence: f32,
    pub escalation_prob: f32,
    pub semantic_vec: [f32; HIDDEN2_DIM],
}

pub struct NeuralWeights<'a> {
    pub w1: &'a [f32],
    pub b1: &'a [f32],
    pub w2: &'a [f32],
    pub b2: &'a [f32],
    pub w_intent: &'a [f32],
    pub w_skip_intent: &'a [f32],
    pub b_intent: &'a [f32],
    pub w_focus: &'a [f32],
    pub b_focus: &'a [f32],
    pub w_ctx: &'a [f32],
    pub b_ctx: &'a [f32],
    pub w_esc: &'a [f32],
    pub b_esc: &'a [f32],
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

fn dot_slice(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

fn linear_project(input: &[f32], weights: &[f32], bias: &[f32], out: &mut [f32]) {
    let in_dim = input.len();
    for ((out_val, b_val), row) in out.iter_mut().zip(bias.iter()).zip(weights.chunks_exact(in_dim)) {
        *out_val = *b_val + dot_slice(row, input);
    }
}

fn relu_project(input: &[f32], weights: &[f32], bias: &[f32], out: &mut [f32]) {
    linear_project(input, weights, bias, out);
    for v in out.iter_mut() {
        if *v < 0.0 {
            *v = 0.0;
        }
    }
}

fn l2_normalize(vec: &mut [f32]) {
    let l2 = vec.iter().map(|v| v * v).sum::<f32>().sqrt();
    if l2 > 1e-6 {
        for v in vec.iter_mut() {
            *v /= l2;
        }
    }
}

pub fn encode_semantic_with_weights(
    x: &[f32; INPUT_DIM],
    w1: &[f32],
    b1: &[f32],
    w2: &[f32],
    b2: &[f32],
) -> [f32; HIDDEN2_DIM] {
    let mut h1 = [0.0f32; HIDDEN1_DIM];
    relu_project(x, w1, b1, &mut h1);
    let mut h2 = [0.0f32; HIDDEN2_DIM];
    relu_project(&h1, w2, b2, &mut h2);
    l2_normalize(&mut h2);
    h2
}

pub fn predict_with_weights(x: &[f32; INPUT_DIM], weights: &NeuralWeights<'_>) -> NeuralPrediction {
    let mut h1 = [0.0f32; HIDDEN1_DIM];
    relu_project(x, weights.w1, weights.b1, &mut h1);

    let mut h2 = [0.0f32; HIDDEN2_DIM];
    relu_project(&h1, weights.w2, weights.b2, &mut h2);

    let mut semantic_vec = h2;
    l2_normalize(&mut semantic_vec);

    // Head 1: Intent logits = W_intent * h2 + W_skip * x + b_intent
    let mut intent_logits = [0.0f32; NUM_INTENTS];
    linear_project(&h2, weights.w_intent, weights.b_intent, &mut intent_logits);
    for (out_val, skip_row) in intent_logits
        .iter_mut()
        .zip(weights.w_skip_intent.as_chunks::<INPUT_DIM>().0)
    {
        *out_val += dot_slice(skip_row, x);
    }

    let iprobs = softmax(&intent_logits);
    let mut intent_probs = [0.0f32; NUM_INTENTS];
    let mut ranked: Vec<(CustomerIntent, f32)> = Vec::with_capacity(NUM_INTENTS);
    for (idx, &p) in iprobs.iter().enumerate() {
        intent_probs[idx] = p;
        ranked.push((CustomerIntent::from_index(idx), p));
    }
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));

    // Head 2: Focus logits
    let mut focus_logits = [0.0f32; NUM_FOCUS];
    linear_project(&h2, weights.w_focus, weights.b_focus, &mut focus_logits);
    let fprobs = softmax(&focus_logits);
    let (best_f_idx, best_f_p) = fprobs
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, &p)| (i, p))
        .unwrap_or((0, 0.0));

    // Head 3: ContextRelation logits (CarryContext / TopicSwitch / CorrectionOfPrev)
    let mut ctx_logits = [0.0f32; NUM_CTX_REL];
    linear_project(&h2, weights.w_ctx, weights.b_ctx, &mut ctx_logits);
    let cprobs = softmax(&ctx_logits);
    let (best_c_idx, best_c_p) = cprobs
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, &p)| (i, p))
        .unwrap_or((1, 0.0));

    // Head 4: Escalation Need binary probability
    let mut esc_logits = [0.0f32; NUM_ESC];
    linear_project(&h2, weights.w_esc, weights.b_esc, &mut esc_logits);
    let eprobs = softmax(&esc_logits);

    NeuralPrediction {
        intent: ranked[0].0,
        confidence: (ranked[0].1 * 100.0).round() / 100.0,
        intent_probs,
        top_intents: ranked
            .into_iter()
            .take(4)
            .map(|(it, p)| (it, (p * 1000.0).round() / 1000.0))
            .collect(),
        focus: FOCUS_LIST[best_f_idx],
        focus_confidence: (best_f_p * 100.0).round() / 100.0,
        context_relation: ContextRelation::from_index(best_c_idx),
        context_rel_confidence: (best_c_p * 100.0).round() / 100.0,
        escalation_prob: (eprobs[1] * 100.0).round() / 100.0,
        semantic_vec,
    }
}

pub fn semantic_doc_scores(
    semantic_vec: &[f32; HIDDEN2_DIM],
    doc_embeddings: &[[f32; HIDDEN2_DIM]; NUM_DOCS],
) -> Vec<(usize, f32)> {
    doc_embeddings
        .iter()
        .enumerate()
        .map(|(idx, dvec)| (idx, dot_slice(semantic_vec, dvec).max(0.0)))
        .collect()
}
