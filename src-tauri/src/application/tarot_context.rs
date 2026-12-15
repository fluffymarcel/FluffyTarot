//! Builds bounded model evidence from a saved draw and the validated local catalogs.
use std::collections::HashSet;

use crate::domain::{
    knowledge::{CardKnowledge, ContextPair, KnowledgeCatalog, RelationKind},
    CardOrientation, ContextLens, ContextSource, Locale, PositionRelationshipKind,
    QuestionAnalysis, QuestionState, ReadingSnapshot, SpreadDefinition,
};
use super::ai_contract::{
    validate_fact_partition, AiCardEvidence, AiInterpretationPrompt, AiQuestionData,
    AiRelationshipEvidence, AiContractError, KnownUserFact, UnknownUserFact,
    AI_PROMPT_SCHEMA_VERSION,
};

const MAX_CARDS: usize = 10;
const MAX_RELATIONSHIPS: usize = 16;
use crate::domain::question_analysis::MAX_QUESTION_CHARS;

fn excerpt(text: &str, limit: usize) -> Result<String, AiContractError> {
    let text = text.trim();
    if text.is_empty() { return Err(AiContractError::InvalidEvidence); }
    if text.chars().count() <= limit { return Ok(text.to_owned()); }
    // Preserve a complete word where possible and mark the excerpt explicitly.
    let prefix: String = text.chars().take(limit - 1).collect();
    let prefix = prefix.rsplit_once(char::is_whitespace).map_or(prefix.as_str(), |(head, _)| head);
    Ok(format!("{}…", prefix.trim_end()))
}

fn localized(locale: Locale, text: &crate::domain::LocalizedText, limit: usize) -> Result<String, AiContractError> {
    excerpt(locale.select(text).ok_or(AiContractError::InvalidEvidence)?, limit)
}

fn context_pair(record: &CardKnowledge, lens: ContextLens) -> &ContextPair {
    let contexts = &record.contexts;
    match lens {
        ContextLens::General => &contexts.general,
        ContextLens::Relationships => &contexts.relationships,
        ContextLens::Career => &contexts.career,
        ContextLens::Education => &contexts.education,
        ContextLens::Finances => &contexts.finances,
        ContextLens::PersonalDevelopment => &contexts.personal_development,
        ContextLens::Decisions => &contexts.decisions,
        ContextLens::GoalsCompetition => &contexts.goals_competition,
    }
}

fn position_kind(kind: PositionRelationshipKind) -> &'static str {
    match kind {
        PositionRelationshipKind::Supports => "supports",
        PositionRelationshipKind::Challenges => "challenges",
        PositionRelationshipKind::Clarifies => "clarifies",
        PositionRelationshipKind::Contrasts => "contrasts",
        PositionRelationshipKind::Develops => "develops",
        PositionRelationshipKind::Influences => "influences",
        PositionRelationshipKind::PotentialOutcomeOfPath => "potential_outcome_of_path",
    }
}

fn card_kind(kind: RelationKind) -> &'static str {
    match kind {
        RelationKind::SharedArchetype => "card_shared_archetype",
        RelationKind::Complement => "card_complement",
        RelationKind::Contrast => "card_contrast",
        RelationKind::Progression => "card_progression",
    }
}

pub(super) fn build(
    question: &QuestionAnalysis,
    snapshot: &ReadingSnapshot,
    spread: &SpreadDefinition,
    knowledge: &KnowledgeCatalog,
) -> Result<AiInterpretationPrompt, AiContractError> {
    if question.state != QuestionState::Ready {
        return Err(AiContractError::ReadingNotReady);
    }
    if question.original_question != snapshot.original_question
        || snapshot.original_question.trim().is_empty()
        || snapshot.original_question.chars().count() > MAX_QUESTION_CHARS
        || question.follow_up_context.as_ref().is_some_and(|s| s.chars().count() > MAX_QUESTION_CHARS)
        || snapshot.drawn_cards.is_empty() || snapshot.drawn_cards.len() > MAX_CARDS
        || knowledge.tradition_id != "rider_waite_smith"
        || spread.tradition_id.as_ref().is_some_and(|id| id != &knowledge.tradition_id)
        || snapshot.validate_for_spread(spread).is_err()
    {
        return Err(AiContractError::ReadingMismatch);
    }
    let locale = question.locale;
    // Only an explicitly selected focus changes the contextual evidence.
    let focus = if question.context_source == ContextSource::UserSelected {
        question.context_lens
    } else { ContextLens::General };
    let known = question.supplied_context.as_ref().map(|value| vec![KnownUserFact {
        topic: "user-provided context".into(), value: value.clone(),
    }]).unwrap_or_default();
    let unknown: Vec<UnknownUserFact> = question.unknown_user_facts.iter().cloned()
        .map(|topic| UnknownUserFact { topic }).collect();
    validate_fact_partition(&known, &unknown)?;

    let mut positions = Vec::with_capacity(snapshot.drawn_cards.len());
    let mut records = Vec::with_capacity(snapshot.drawn_cards.len());
    for drawn in &snapshot.drawn_cards {
        let position = spread.positions.get(drawn.position_index).ok_or(AiContractError::ReadingMismatch)?;
        let record = knowledge.records.iter().find(|record| record.card_id == drawn.card_id)
            .ok_or(AiContractError::UnknownCard)?;
        if record.tradition_id != knowledge.tradition_id { return Err(AiContractError::InvalidEvidence); }
        let orientation = match drawn.orientation {
            CardOrientation::Upright => &record.upright,
            CardOrientation::Reversed => &record.reversed,
        };
        let context = context_pair(record, focus);
        let contextual = match drawn.orientation {
            CardOrientation::Upright => &context.upright,
            CardOrientation::Reversed => &context.reversed,
        };
        positions.push(AiCardEvidence {
            card_id: drawn.card_id.clone(), position_id: drawn.position_id.clone(), position_index: Some(drawn.position_index),
            position_role: localized(locale, &position.reading_role, 240)?,
            orientation: drawn.orientation,
            meaning: localized(locale, &orientation.detailed_meaning, 480)?,
            contextual_meaning: localized(locale, contextual, 320)?,
            question_link: None,
            core_meaning: Some(localized(locale, &orientation.core_meaning, 240)?),
            position_meaning: Some(localized(locale, &position.semantic_meaning, 240)?),
            position_guidance: Some(localized(locale, &position.interpretation_guidance, 240)?),
        });
        records.push(record);
    }

    let mut relationships = Vec::new();
    for relation in &spread.relationships {
        if !snapshot.drawn_cards.iter().any(|card| card.position_id == relation.from_position_id)
            || !snapshot.drawn_cards.iter().any(|card| card.position_id == relation.to_position_id)
        { return Err(AiContractError::UnknownPosition); }
        relationships.push(AiRelationshipEvidence {
            from_position_id: relation.from_position_id.clone(), to_position_id: relation.to_position_id.clone(),
            kind: position_kind(relation.kind).into(),
            explanation: localized(locale, &relation.explanation, 320)?,
        });
    }
    relationships.sort_by(|a, b| (&a.from_position_id, &a.to_position_id, &a.kind)
        .cmp(&(&b.from_position_id, &b.to_position_id, &b.kind)));
    let mut card_relations = Vec::new();
    let mut seen = HashSet::new();
    for (index, record) in records.iter().enumerate() {
        for relation in &record.relations {
            let Some(target) = snapshot.drawn_cards.iter().position(|card| card.card_id == relation.target_card_id) else { continue };
            if target == index { continue; }
            let pair = (index.min(target), index.max(target));
            // Sort before deduplication so source record order cannot change the selected edge.
            card_relations.push((pair, index, target, relation));
        }
    }
    card_relations.sort_by_key(|(pair, from, to, relation)| (*pair, *from, *to, card_kind(relation.kind)));
    for (pair, from, to, relation) in card_relations {
        if seen.insert(pair) {
            relationships.push(AiRelationshipEvidence {
                from_position_id: snapshot.drawn_cards[from].position_id.clone(),
                to_position_id: snapshot.drawn_cards[to].position_id.clone(),
                kind: card_kind(relation.kind).into(),
                explanation: localized(locale, &relation.basis, 320)?,
            });
        }
    }
    relationships.truncate(MAX_RELATIONSHIPS);
    let prompt = AiInterpretationPrompt {
        schema_version: AI_PROMPT_SCHEMA_VERSION, reading_id: snapshot.reading_id.clone(), locale,
        spread_id: Some(snapshot.spread_id.clone()), spread_version: Some(snapshot.spread_version),
        knowledge_catalog_version: Some(knowledge.catalog_version),
        intent_hints: vec![question.intent], context_hints: if question.context_source == ContextSource::UserSelected { vec![focus] } else { Vec::new() },
        question: AiQuestionData { original_question: snapshot.original_question.clone(), follow_up_context: question.follow_up_context.clone() },
        user_known_facts: known, unknown_user_facts: unknown, positions, relationships,
        observations: Vec::new(), classic_synthesis: None,
    };
    // Reject oversized payloads without dropping required card or position evidence.
    prompt.user_message_json()?;
    Ok(prompt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{analyze_question, DrawnCard, SpreadCatalog};

    fn fixture() -> (QuestionAnalysis, ReadingSnapshot, SpreadDefinition, KnowledgeCatalog) {
        let knowledge: KnowledgeCatalog = serde_json::from_str(include_str!(
            "../../../content/knowledge/rider_waite_smith.json"
        )).unwrap();
        let spreads = SpreadCatalog::from_json(include_str!("../../../content/spreads.json")).unwrap();
        let spread = spreads.spreads.iter().find(|s| s.card_count == 3).unwrap().clone();
        let question = analyze_question("What should I focus on in my studies?", Locale::En, Some(ContextLens::Education)).unwrap();
        let snapshot = ReadingSnapshot {
            schema_version: 1, reading_id: "context-fixture".into(), deck_id: "fixture-deck".into(),
            deck_version: 1, visual_deck: None, spread_id: spread.id.clone(), spread_version: spread.version,
            created_at_utc_unix_ms: 1, drawing_algorithm_version: "fixture".into(),
            original_question: question.original_question.clone(),
            drawn_cards: spread.positions.iter().enumerate().map(|(index, position)| DrawnCard {
                card_id: knowledge.records[index].card_id.clone(), position_id: position.id.clone(),
                position_index: index, orientation: if index == 0 { CardOrientation::Reversed } else { CardOrientation::Upright },
            }).collect(),
        };
        (question, snapshot, spread, knowledge)
    }

    #[test]
    fn uses_only_drawn_cards_and_selected_orientation_in_stable_order() {
        let (question, snapshot, spread, mut knowledge) = fixture();
        let context = build(&question, &snapshot, &spread, &knowledge).unwrap();
        assert_eq!(context.context_hints, vec![ContextLens::Education]);
        assert_eq!(context.positions.len(), snapshot.drawn_cards.len());
        for (position, drawn) in context.positions.iter().zip(&snapshot.drawn_cards) {
            assert_eq!(position.card_id, drawn.card_id);
            assert_eq!(position.position_id, drawn.position_id);
            assert_eq!(position.position_index, Some(drawn.position_index));
            assert_eq!(position.orientation, drawn.orientation);
        }
        let first = knowledge.records.iter().find(|r| r.card_id == snapshot.drawn_cards[0].card_id).unwrap();
        assert_eq!(context.positions[0].meaning, localized(Locale::En, &first.reversed.detailed_meaning, 480).unwrap());
        for relation in &context.relationships {
            assert!(snapshot.drawn_cards.iter().any(|c| c.position_id == relation.from_position_id));
            assert!(snapshot.drawn_cards.iter().any(|c| c.position_id == relation.to_position_id));
        }
        let json = context.user_message_json().unwrap();
        knowledge.records.reverse();
        assert_eq!(json, build(&question, &snapshot, &spread, &knowledge).unwrap().user_message_json().unwrap());
    }

    #[test]
    fn rejects_mismatched_snapshot_and_missing_knowledge() {
        let (question, mut snapshot, spread, mut knowledge) = fixture();
        snapshot.spread_version += 1;
        assert!(matches!(build(&question, &snapshot, &spread, &knowledge), Err(AiContractError::ReadingMismatch)));
        snapshot.spread_version -= 1;
        knowledge.records.retain(|record| record.card_id != snapshot.drawn_cards[0].card_id);
        assert!(matches!(build(&question, &snapshot, &spread, &knowledge), Err(AiContractError::UnknownCard)));
    }
}
