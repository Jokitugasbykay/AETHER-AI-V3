use aether_core::{
    CognitiveIntent, DerivedConclusion, DialogueAct, DomainId, EntityKind, EpistemicGrade,
    EpistemicStatus, Hypothesis, SemanticFrame,
};
use aether_domains::lookup_service;
use aether_memory::CognitiveSessionState;

pub(super) fn refine(
    frame: &SemanticFrame,
    session: &CognitiveSessionState,
    hypothesis: &mut Hypothesis,
    references: &mut Vec<String>,
) {
    if frame.has_raw_xss_or_injection || frame.has_unauthorized_customer_query
        || matches!(hypothesis.intent, CognitiveIntent::SecurityThreat | CognitiveIntent::JokiAcademicIntegrity)
    {
        return;
    }
    let words: Vec<_> = frame.affirmative_text.split_whitespace().collect();
    let english = frame.discourse.is_english_dominant;
    let no_slots = frame.entities.is_empty() && frame.facets.is_empty() && frame.constraints.is_empty();
    let prior = session.episodic.last().filter(|turn| !turn.invalidated);
    let affirmative_fragment = matches!(words.as_slice(), ["ada"] | ["yes"] | ["yep"])
        || frame.discourse.hint_dialogue_act == Some(DialogueAct::Confirmation);
    let ordering = session.domain == DomainId::Jokiin && no_slots
        && !frame.discourse.is_hypothetical
        && frame.clauses.iter().all(|clause| clause.polarity != aether_core::ClausePolarity::Negated)
        && (words.windows(2).any(|pair| {
            matches!(pair[0], "mau" | "ingin" | "hendak" | "want" | "wanna")
                && matches!(pair[1], "pesan" | "order" | "beli" | "memesan" | "buy")
        }) || words.windows(3).any(|phrase| matches!(phrase, ["want", "to", "order" | "buy"])));
    let mut facts = Vec::new();
    let mut sources = Vec::new();
    let (intent, act, code, response) =
        if no_slots && words.len() <= 4 && affirmative_fragment
            && prior.is_some_and(|turn| turn.dialogue_act == DialogueAct::Greeting)
        {
            (CognitiveIntent::CasualSmalltalk, DialogueAct::Confirmation, "R58_ACCEPT_OFFER",
             if english { "Of course. What can I help you with?" } else { "Boleh, kamu butuh bantuan apa?" }.into())
        } else if ordering {
            (CognitiveIntent::JokiCheckoutGuidance, DialogueAct::Clarification, "R58_MISSING_SERVICE",
             if english { "What service would you like to order?" } else { "Boleh. Mau pesan layanan apa?" }.into())
        } else if session.domain == DomainId::Jokiin
            && frame.facets.iter().all(|facet| matches!(facet, aether_core::QueryFacet::ServiceInfo))
            && frame.clauses.iter().all(|clause| clause.polarity != aether_core::ClausePolarity::Negated)
            && words.iter().any(|word| matches!(*word, "metode" | "metodologi" | "pendekatan" | "method" | "approach"))
            && words.iter().any(|word| matches!(*word, "bisa" | "boleh" | "pakai" | "support" | "use"))
        {
            let active = session.active_service.as_deref().and_then(lookup_service);
            let named = frame.entities.iter().find(|entity| !entity.negated && entity.kind == EntityKind::JokiService)
                .and_then(|entity| lookup_service(&entity.value));
            let service = match (named, active) {
                (Some(named), Some(active)) if named.category == "KONSULTASI" && words.contains(&"itu") => active,
                (Some(named), _) => named,
                (_, Some(active)) if words.iter().any(|word| matches!(*word, "itu" | "tadi" | "that" | "it")) => active,
                _ => return,
            };
            let method = words.iter().find_map(|word| match *word {
                "kuanti" | "kuantitatif" | "quantitative" => Some("olah-data-kuantitatif"),
                "kuali" | "kualitatif" | "qualitative" => Some("olah-data-kualitatif"),
                _ => None,
            }).and_then(lookup_service);
            let response = if let Some(method) = method {
                facts.push(format!("kg-cat-{}", method.id));
                sources.push("https://jokiin.my.id/#harga".into());
                if english {
                    format!("The catalog lists {}. {} Admin can confirm whether that methodology support is included in {}.", method.title, method.scope, service.title)
                } else {
                    format!("Untuk {}, cakupan pendampingan metode perlu dikonfirmasi ke Admin. Katalog mencantumkan layanan {}. {}", service.title, method.title, method.scope)
                }
            } else {
                if english { format!("Which research method do you mean for {}?", service.title) }
                else { format!("Metode penelitian apa yang kamu maksud untuk {}?", service.title) }
            };
            if !references.contains(&service.id.to_string()) {
                references.push(service.id.into());
            }
            (CognitiveIntent::JokiAvailability, DialogueAct::InformationRequest, "R58_METHOD_SCOPE", response)
        } else if no_slots && words.len() <= 5
        && words.windows(2).any(|pair| matches!(pair[0], "mau" | "ingin" | "hendak" | "butuh") && matches!(pair[1], "tanya" | "bertanya" | "konsultasi"))
    {
        if let Some(svc) = session.active_service.as_deref().and_then(lookup_service) {
            return {
                hypothesis.intent = CognitiveIntent::JokiServiceDetail;
                hypothesis.dialogue_act = DialogueAct::Acknowledgement;
                hypothesis.conclusions = vec![DerivedConclusion::with_provenance(
                    format!("Silakan tulis pertanyaanmu terkait {}, aku siap bantu jawab.", svc.title),
                    EpistemicStatus::VerifiedFact,
                    EpistemicGrade::Known,
                    vec!["R58_READY_FOR_QUESTION".into()],
                    vec![format!("kg-cat-{}", svc.id)],
                    vec!["https://jokiin.my.id/#harga".into()],
                    vec![],
                    0.92,
                )];
            };
        }
        (CognitiveIntent::CasualSmalltalk, DialogueAct::Acknowledgement, "R58_READY_FOR_QUESTION",
         if english { "Sure, go ahead and ask what you'd like to know." } else { "Boleh, silakan tulis apa yang ingin kamu tanyakan." }.into())
    } else if no_slots
        && (words.iter().any(|word| matches!(*word, "harga" | "harganya" | "tarif" | "tarifnya" | "biaya" | "biayanya" | "ongkos" | "ongkosnya"))
            || (words.contains(&"berapa") && !words.iter().any(|w| matches!(*w, "lama" | "jam" | "hari" | "kali" | "menit"))))
        && let Some(svc) = session.active_service.as_deref().and_then(lookup_service)
    {
        hypothesis.intent = CognitiveIntent::JokiPriceQuote;
        hypothesis.dialogue_act = DialogueAct::InformationRequest;
        hypothesis.status = EpistemicStatus::VerifiedFact;
        hypothesis.clarification_needed = false;
        let stmt = format!("{} ({}): Tarif resmi {}. {}", svc.title, svc.category, svc.price_label, svc.scope);
        hypothesis.conclusions = vec![DerivedConclusion::with_provenance(
            stmt,
            EpistemicStatus::VerifiedFact,
            EpistemicGrade::Known,
            vec!["R58_CONTEXT_PRICE_QUOTE".into()],
            vec![format!("kg-cat-{}", svc.id)],
            vec!["https://jokiin.my.id/#harga".into()],
            vec![],
            hypothesis.posterior.max(0.88),
        )];
        if !references.iter().any(|r| r == svc.id) {
            references.push(svc.id.into());
        }
        return;
    } else if no_slots
        && words.iter().any(|word| matches!(*word, "estimasi" | "lama" | "durasi" | "selesai"))
        && let Some(svc) = session.active_service.as_deref().and_then(lookup_service)
    {
        hypothesis.intent = CognitiveIntent::JokiServiceDetail;
        hypothesis.dialogue_act = DialogueAct::InformationRequest;
        hypothesis.status = EpistemicStatus::VerifiedFact;
        hypothesis.clarification_needed = false;
        let stmt = format!("{} ({}): Estimasi pengerjaan resmi adalah {}. {}", svc.title, svc.category, svc.eta, svc.scope);
        hypothesis.conclusions = vec![DerivedConclusion::with_provenance(
            stmt,
            EpistemicStatus::VerifiedFact,
            EpistemicGrade::Known,
            vec!["R58_CONTEXT_ETA".into()],
            vec![format!("kg-cat-{}", svc.id)],
            vec!["https://jokiin.my.id/#harga".into()],
            vec![],
            hypothesis.posterior.max(0.88),
        )];
        if !references.iter().any(|r| r == svc.id) {
            references.push(svc.id.into());
        }
        return;
    } else if words.iter().any(|word| matches!(*word, "cara" | "caranya")) && !ordering && no_slots {
        if let Some(svc) = session.active_service.as_deref().and_then(lookup_service) {
            hypothesis.intent = CognitiveIntent::JokiCheckoutGuidance;
            hypothesis.dialogue_act = DialogueAct::FollowUpQuestion;
            hypothesis.status = EpistemicStatus::VerifiedFact;
            hypothesis.clarification_needed = false;
            let stmt = if english {
                format!("To order {} ({}), select it on jokiin.my.id -> Checkout -> fill task details -> pay via Mayar.", svc.title, svc.price_label)
            } else {
                format!("Untuk memesan {} ({}), buka jokiin.my.id -> klik Checkout -> isi Detail Tugas (judul, deadline WIB, lampiran) -> bayar lewat Mayar.", svc.title, svc.price_label)
            };
            hypothesis.conclusions = vec![DerivedConclusion::with_provenance(
                stmt,
                EpistemicStatus::VerifiedFact,
                EpistemicGrade::Known,
                vec!["R58_HOWTO_ACTIVE_SERVICE".into()],
                vec![format!("kg-cat-{}", svc.id)],
                vec!["https://jokiin.my.id/#checkout".into()],
                vec![],
                hypothesis.posterior.max(0.88),
            )];
            if !references.iter().any(|r| r == svc.id) {
                references.push(svc.id.into());
            }
            return;
        } else {
            (CognitiveIntent::ClarifyAmbiguous, DialogueAct::Clarification, "R58_HOWTO_MISSING_TOPIC",
             if english { "Which service or process would you like to know how to do?" } else { "Boleh sebutkan layanan atau langkah apa yang ingin kamu ketahui caranya?" }.into())
        }
    } else if no_slots && words.len() == 1 && words[0].chars().all(char::is_alphabetic)
            && frame.discourse.hint_dialogue_act.is_none()
            && matches!(hypothesis.intent, CognitiveIntent::OutOfDomain | CognitiveIntent::JokiPriceQuote | CognitiveIntent::CasualSmalltalk)
        {
            (CognitiveIntent::ClarifyAmbiguous, DialogueAct::Clarification, "R58_UNRESOLVED_MENTION",
             if english { "Could you tell me what you'd like to know?" } else { "Boleh jelaskan sedikit apa yang ingin kamu tanyakan?" }.into())
        } else {
            return;
        };

    hypothesis.intent = intent;
    hypothesis.dialogue_act = act;
    hypothesis.status = EpistemicStatus::Unknown;
    hypothesis.clarification_needed = true;
    hypothesis.conclusions = vec![DerivedConclusion::with_provenance(
        response, EpistemicStatus::Unknown, EpistemicGrade::Unknown,
        vec![code.into()], facts, sources, vec![], hypothesis.posterior,
    )];
}
