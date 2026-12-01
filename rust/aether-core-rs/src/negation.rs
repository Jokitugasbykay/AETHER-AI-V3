#![forbid(unsafe_code)]

use crate::normalizer::normalize_text;

#[derive(Debug, Clone)]
pub struct Clause {
    pub text: String,
    pub tokens: Vec<String>,
    pub stems: Vec<String>,
    pub negated: bool,
    pub pre_payment_negation: bool,
    pub has_contrast_cue: bool,
}

#[derive(Debug, Clone)]
pub struct NegationAnalysis {
    pub clauses: Vec<Clause>,
    pub affirmative_text: String,
    pub affirmative_tokens: Vec<String>,
    pub affirmative_stems: Vec<String>,
    pub negated_tokens: Vec<String>,
    pub negated_stems: Vec<String>,
    pub has_negation: bool,
    pub pre_payment_negation: bool,
    pub suppress_escalation: bool,
}

fn is_clause_separator(tok: &str) -> bool {
    matches!(
        tok,
        "tapi"
            | "tetapi"
            | "melainkan"
            | "cuma"
            | "hanya"
            | "jadinya"
            | "sedangkan"
            | "padahal"
            | "malah"
            | "but"
            | "only"
            | "just"
            | "instead"
    )
}

fn is_negation_cue(tok: &str) -> bool {
    matches!(
        tok,
        "bukan" | "tidak" | "jangan" | "belum" | "batal" | "not" | "dont" | "don't" | "neither"
    )
}

/// Clause-level Syntactic Splitter and Negation Scope Analyzer.
/// Properly separates "bukan X, tapi Y" or "tanpa X" or "jangan sambungin ke admin dulu"
/// so negated concepts suppress false matches instead of overpowering the customer's actual ask.
pub fn analyze_negation_and_clauses(raw: &str) -> NegationAnalysis {
    // First split on explicit punctuation clause boundaries (, ; —) before normalizing words inside
    let mut raw_segments: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in raw.chars() {
        if matches!(ch, ',' | ';' | '—' | '\n') {
            if !cur.trim().is_empty() {
                raw_segments.push(cur.trim().to_string());
                cur.clear();
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        raw_segments.push(cur.trim().to_string());
    }

    let mut clauses = Vec::new();

    for seg in raw_segments {
        let norm = normalize_text(&seg);
        let mut sub_tokens: Vec<String> = Vec::new();
        let mut sub_stems: Vec<String> = Vec::new();
        let mut contrast_started = false;

        for (i, tok) in norm.tokens.iter().enumerate() {
            if is_clause_separator(tok) && !sub_tokens.is_empty() {
                clauses.push(build_clause(sub_tokens, sub_stems, contrast_started));
                sub_tokens = Vec::new();
                sub_stems = Vec::new();
                contrast_started = true;
            }
            sub_tokens.push(tok.clone());
            sub_stems.push(norm.stems[i].clone());
        }
        if !sub_tokens.is_empty() {
            clauses.push(build_clause(sub_tokens, sub_stems, contrast_started));
        }
    }

    let mut affirmative_parts = Vec::new();
    let mut affirmative_tokens = Vec::new();
    let mut affirmative_stems = Vec::new();
    let mut negated_tokens = Vec::new();
    let mut negated_stems = Vec::new();
    let mut has_negation = false;
    let mut pre_payment_negation = false;
    let mut suppress_escalation = false;

    for cl in &clauses {
        if cl.pre_payment_negation {
            pre_payment_negation = true;
        }
        // Check explicit directive NOT to escalate / contact human admin yet
        let low = cl.text.as_str();
        if (cl.negated || low.contains("tanpa admin"))
            && (low.contains("admin")
                || low.contains("wa")
                || low.contains("whatsapp")
                || low.contains("eskalasi")
                || low.contains("hubung"))
            && !low.contains("aktif")
            && !low.contains("bales")
            && !low.contains("balas")
        {
            suppress_escalation = true;
        }

        if cl.negated {
            has_negation = true;
            negated_tokens.extend(cl.tokens.iter().cloned());
            negated_stems.extend(cl.stems.iter().cloned());
        } else {
            affirmative_parts.push(cl.text.clone());
            affirmative_tokens.extend(cl.tokens.iter().cloned());
            affirmative_stems.extend(cl.stems.iter().cloned());
        }
    }

    // If all clauses ended up negated (e.g. "bisa ga?", "tidak jadi batal ya"), keep full text fallback
    // except explicit "tidak jadi <service>" which suppresses that service.
    let affirmative_text = if affirmative_parts.is_empty() {
        clauses
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        affirmative_parts.join(" ")
    };

    if affirmative_tokens.is_empty() {
        for cl in &clauses {
            affirmative_tokens.extend(cl.tokens.iter().cloned());
            affirmative_stems.extend(cl.stems.iter().cloned());
        }
    }

    NegationAnalysis {
        clauses,
        affirmative_text,
        affirmative_tokens,
        affirmative_stems,
        negated_tokens,
        negated_stems,
        has_negation,
        pre_payment_negation,
        suppress_escalation,
    }
}

fn build_clause(tokens: Vec<String>, stems: Vec<String>, has_contrast_cue: bool) -> Clause {
    let text = tokens.join(" ");

    // "bisa ga?" / "mahal ga?" / "aman gak?" / "otomatis gak?" has clause-final question particle `tidak`, NOT semantic negation!
    let is_polar_question_tail = tokens.len() >= 2
        && (tokens.last().map(String::as_str) == Some("tidak")
            || (tokens.len() >= 3
                && tokens[tokens.len() - 2] == "tidak"
                && matches!(tokens.last().map(String::as_str), Some("ya" | "kak" | "min" | "nih" | "sih"))));

    // Check if negation cue occurs in modifying/contrastive position (clause start or preceding a verb/noun),
    // distinguishing "tidak bisa masuk" (trouble) or "bukan mau pesan skripsi" (negated service)
    // vs polar questions "bisa gak" / "boleh atau gak".
    let pre_payment_negation = tokens.windows(2).any(|w| {
        w[0] == "belum"
            && matches!(
                w[1].as_str(),
                "bayar" | "transfer" | "pernah" | "order" | "beli" | "pesan" | "checkout"
            )
    });

    // Determine whether this clause negates an *action/topic* ("bukan X", "tidak jadi X", "jangan X", "tanpa X", "ga usah X", "ga nanya X", "belum beli/order/bayar X")
    let neg_verb_or_topic = tokens.iter().enumerate().any(|(i, t)| {
        if !is_negation_cue(t) {
            return false;
        }
        // Ignore clause-final polar question markers ("bisa tidak kak", "harus tidak sih")
        if is_polar_question_tail && i + 2 >= tokens.len() {
            return false;
        }
        if matches!(t.as_str(), "bukan" | "jangan" | "not") {
            return true;
        }
        if *t == "belum"
            && tokens
                .get(i + 1)
                .is_some_and(|nx| matches!(nx.as_str(), "bayar" | "transfer" | "beli" | "order" | "pernah" | "pesan"))
        {
            return true;
        }
        if *t == "tidak" {
            // Check "tidak jadi / tidak butuh / tidak mau / tidak nanya / tidak usah / tidak perlu / tidak punya"
            return tokens.get(i + 1).is_some_and(|nx| {
                matches!(
                    nx.as_str(),
                    "jadi"
                        | "butuh"
                        | "perlu"
                        | "mau"
                        | "nanya"
                        | "tanya"
                        | "usah"
                        | "minta"
                        | "punya"
                        | "asking"
                )
            });
        }
        false
    });

    Clause {
        text,
        tokens,
        stems,
        negated: neg_verb_or_topic,
        pre_payment_negation,
        has_contrast_cue,
    }
}
