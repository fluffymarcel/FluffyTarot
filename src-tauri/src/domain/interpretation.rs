use super::{
    cards::{Arcana, CardCatalog, CardId, CardRank, Suit},
    decks::{DeckDefinition, DeckValidationError},
    knowledge::{CardKnowledge, KnowledgeCatalog, KnowledgeError},
    readings::{CardOrientation, ReadingSnapshot},
    spreads::{PositionRelationshipKind, SpreadDefinition, SpreadValidationError},
    ContextLens, ContextSource, Locale, QuestionAnalysis, QuestionIntent, QuestionRisk, QuestionState,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const INTERPRETATION_ENGINE_VERSION: &str = "local-interpretation-v6";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterpretationOutcome {
    Complete,
    NeedsClarification,
    OutsideTarot,
    Incomplete,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceReference {
    pub source_kind: String,
    pub source_id: String,
    pub source_version: u32,
    pub field: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionInterpretation {
    pub position_id: String,
    pub position_index: usize,
    pub position_name: String,
    pub card_id: CardId,
    pub card_name: String,
    pub archetype: String,
    pub orientation: CardOrientation,
    pub meaning: String,
    pub contextual_meaning: String,
    pub question_link: String,
    pub position_guidance: String,
    pub practical_advice: String,
    pub reflection: String,
    pub visual_symbolism: Vec<String>,
    pub psychology: String,
    pub cautions: Vec<String>,
    pub sources: Vec<String>,
    pub evidence: Vec<EvidenceReference>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipInterpretation {
    pub from_position_id: String,
    pub to_position_id: String,
    pub kind_code: String,
    pub relationship_kind: String,
    pub explanation: String,
    pub evidence: EvidenceReference,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeObservation {
    pub kind: String,
    pub count: usize,
    pub text: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingInterpretation {
    pub response_schema_version: u32,
    pub engine_version: String,
    pub outcome: InterpretationOutcome,
    pub locale: Locale,
    pub reading_id: String,
    pub deck_id: String,
    pub deck_version: u32,
    pub spread_id: String,
    pub spread_version: u32,
    pub question_analysis_version: String,
    pub tradition_id: String,
    pub knowledge_catalog_version: u32,
    pub question_context: ContextLens,
    pub summary: String,
    #[serde(default)]
    pub spread_synthesis: String,
    pub positions: Vec<PositionInterpretation>,
    pub relationships: Vec<RelationshipInterpretation>,
    pub observations: Vec<RuntimeObservation>,
    pub practical_guidance: Vec<String>,
    pub follow_up_questions: Vec<String>,
    pub notices: Vec<String>,
    pub incomplete_reasons: Vec<String>,
}

pub fn interpret_reading(
    question: &QuestionAnalysis,
    snapshot: &ReadingSnapshot,
    spread: &SpreadDefinition,
    deck: &DeckDefinition,
    cards: &CardCatalog,
    knowledge: &KnowledgeCatalog,
    source_ids: &HashSet<String>,
    locale: Locale,
) -> Result<ReadingInterpretation, InterpretationError> {
    let common = |outcome, summary: String, notices: Vec<String>, incomplete_reasons: Vec<String>| ReadingInterpretation {
        response_schema_version: 1, engine_version: INTERPRETATION_ENGINE_VERSION.into(), outcome, locale,
        reading_id: snapshot.reading_id.clone(), deck_id: snapshot.deck_id.clone(), deck_version: snapshot.deck_version,
        spread_id: snapshot.spread_id.clone(), spread_version: snapshot.spread_version,
        question_analysis_version: question.analysis_version.clone(), tradition_id: knowledge.tradition_id.clone(), knowledge_catalog_version: knowledge.catalog_version,
        question_context: question.context_lens,
        summary, spread_synthesis: String::new(), positions: vec![], relationships: vec![], observations: vec![], practical_guidance: vec![],
        follow_up_questions: vec![], notices, incomplete_reasons,
    };

    if question.state == QuestionState::NeedsClarification {
        let text = question.clarification.as_ref().and_then(|text| locale.select(text)).unwrap_or_else(|| fallback(locale, "Please clarify the focus of your question.", "Уточните, пожалуйста, тему вопроса.", "Уточніть, будь ласка, тему запитання.")).to_owned();
        return Ok(common(InterpretationOutcome::NeedsClarification, text.clone(), vec![], vec![]).with_follow_up(text));
    }
    if question.state == QuestionState::OutsideTarot {
        let text = question.clarification.as_ref().and_then(|text| locale.select(text)).unwrap_or_else(|| fallback(locale, "Tarot cannot verify this fact.", "Таро не может проверить этот факт.", "Таро не може перевірити цей факт.")).to_owned();
        return Ok(common(InterpretationOutcome::OutsideTarot, text.clone(), vec![], vec![]).with_follow_up(text));
    }

    if !snapshot.original_question.is_empty() && snapshot.original_question != question.original_question {
        return Err(InterpretationError::QuestionSnapshotMismatch);
    }

    deck.validate(cards).map_err(InterpretationError::InvalidDeck)?;
    if snapshot.deck_id != deck.id || snapshot.deck_version != deck.version {
        return Err(InterpretationError::DeckVersionMismatch);
    }
    if !matches!(deck.tradition.as_str(), "Rider-Waite-Smith" | "rider_waite_smith") {
        return Err(InterpretationError::UnsupportedTradition(deck.tradition.clone()));
    }
    if spread.tradition_id.as_deref().is_some_and(|id| id != "rider_waite_smith") {
        return Err(InterpretationError::UnsupportedTradition(spread.tradition_id.clone().unwrap_or_default()));
    }
    spread.validate().map_err(InterpretationError::InvalidSpread)?;
    snapshot.validate_for_spread(spread).map_err(InterpretationError::InvalidSnapshot)?;
    if snapshot.spread_id != spread.id || snapshot.spread_version != spread.version {
        return Err(InterpretationError::SpreadVersionMismatch);
    }
    if let Err(error) = knowledge.validate(cards, source_ids) {
        match error {
            KnowledgeError::MissingLocale(card_id) => return Ok(common(InterpretationOutcome::Incomplete,
                fallback(locale, "This reading is incomplete because localized card content is missing.", "Расклад неполон: отсутствует локализованное содержание карты.", "Розклад неповний: бракує локалізованого змісту карти.").into(), safety_notices(question, locale),
                vec![format!("{}: requested locale '{}' is unavailable", card_id.as_str(), locale.code())])),
            KnowledgeError::IncompleteCatalog { expected, found } => return Ok(common(InterpretationOutcome::Incomplete,
                fallback(locale, "This reading is incomplete because the exact knowledge catalog is missing records.", "Расклад неполон: в точном каталоге знаний отсутствуют записи.", "Розклад неповний: у точному каталозі знань бракує записів.").into(), safety_notices(question, locale),
                vec![format!("knowledge catalog contains {found} of {expected} records")])),
            other => return Err(InterpretationError::InvalidKnowledge(other)),
        }
    }

    let by_id: HashMap<CardId, &CardKnowledge> = knowledge.records.iter().map(|record| (record.card_id.clone(), record)).collect();
    let mut positions = Vec::with_capacity(snapshot.drawn_cards.len());
    for drawn in &snapshot.drawn_cards {
        let definition = spread.positions.get(drawn.position_index).ok_or_else(|| InterpretationError::UnknownPosition(drawn.position_id.clone()))?;
        if definition.id != drawn.position_id {
            return Err(InterpretationError::SnapshotPositionMismatch(drawn.position_id.clone()));
        }
        let record = by_id.get(&drawn.card_id).ok_or_else(|| InterpretationError::UnknownCard(drawn.card_id.clone()))?;
        let orientation = match drawn.orientation { CardOrientation::Upright => &record.upright, CardOrientation::Reversed => &record.reversed };
        let contexts = effective_contexts(question);
        let localized_contexts = contexts.iter().map(|lens| {
            let context = context_pair(record, *lens);
            let meaning = match drawn.orientation {
                CardOrientation::Upright => locale.select(&context.upright),
                CardOrientation::Reversed => locale.select(&context.reversed),
            }?;
            let reflection = locale.select(&context.reflection)?;
            Some((*lens, meaning.to_owned(), reflection.to_owned()))
        }).collect::<Option<Vec<_>>>();
        let contextual_meaning = localized_contexts.as_ref().map(|items| {
            items.iter().map(|(lens, meaning, _)| {
                if items.len() == 1 { meaning.clone() }
                else { format!("{}: {meaning}", lens.label(locale).to_lowercase()) }
            }).collect::<Vec<_>>().join("\n\n")
        });
        let reflection = localized_contexts.as_ref().map(|items| {
            items.iter().map(|(lens, _, reflection)| {
                if items.len() == 1 { reflection.clone() }
                else { format!("{}: {reflection}", lens.label(locale).to_lowercase()) }
            }).collect::<Vec<_>>().join("\n")
        });
        let identity = locale.select(&record.identity);
        let archetype = locale.select(&record.archetype);
        let meaning = locale.select(&orientation.detailed_meaning);
        let position_name = locale.select(&definition.name);
        let position_guidance = locale.select(&definition.interpretation_guidance);
        let practical_advice = locale.select(&orientation.constructive_expression);
        let visual = record.visual_symbolism.observed.select_list(locale);
        let psychology = locale.select(&record.psychology);
        let cautions = record.cautions.select_list(locale);
        let missing = [
            ("identity", identity.is_none()), ("archetype", archetype.is_none()), ("meaning", meaning.is_none()),
            ("context", contextual_meaning.is_none()), ("reflection", reflection.is_none()), ("position", position_name.is_none()),
            ("position_guidance", position_guidance.is_none()), ("visual", visual.is_none()), ("psychology", psychology.is_none()),
            ("practical_advice", practical_advice.is_none()),
            ("cautions", cautions.is_none()),
        ].into_iter().filter(|(_, missing)| *missing).map(|(field, _)| field.to_owned()).collect::<Vec<_>>();
        if !missing.is_empty() {
            return Ok(common(InterpretationOutcome::Incomplete,
                fallback(locale, "This reading cannot be interpreted because required localized knowledge is missing.", "Расклад нельзя истолковать: отсутствуют обязательные материалы на выбранном языке.", "Розклад неможливо витлумачити: бракує обов'язкових матеріалів обраною мовою.").into(), safety_notices(question, locale),
                vec![format!("{}: {}", drawn.card_id.as_str(), missing.join(", "))]));
        }
        let mut evidence = vec![
            EvidenceReference { source_kind: "cardKnowledge".into(), source_id: record.record_id.clone(), source_version: record.record_version, field: format!("{}.detailedMeaning", if drawn.orientation == CardOrientation::Upright { "upright" } else { "reversed" }) },
            EvidenceReference { source_kind: "spreadPosition".into(), source_id: spread.id.clone(), source_version: spread.version, field: format!("positions[{}].interpretationGuidance", drawn.position_index) },
        ];
        evidence.extend(contexts.iter().map(|lens| EvidenceReference {
            source_kind: "cardKnowledge".into(),
            source_id: record.record_id.clone(),
            source_version: record.record_version,
            field: format!("contexts.{}.{}", context_code(*lens), if drawn.orientation == CardOrientation::Upright { "upright" } else { "reversed" }),
        }));
        positions.push(PositionInterpretation {
            position_id: definition.id.clone(), position_index: drawn.position_index, position_name: position_name.unwrap().to_owned(),
            card_id: drawn.card_id.clone(), card_name: identity.unwrap().to_owned(), archetype: archetype.unwrap().to_owned(),
            orientation: drawn.orientation, meaning: meaning.unwrap().to_owned(), contextual_meaning: contextual_meaning.unwrap(),
            question_link: question_link(locale, required_position_name(definition, locale)?, &question.original_question),
            position_guidance: position_guidance.unwrap().to_owned(), reflection: reflection.unwrap(),
            practical_advice: practical_advice.unwrap().to_owned(),
            visual_symbolism: visual.unwrap().to_vec(), psychology: psychology.unwrap().to_owned(),
            cautions: cautions.unwrap().to_vec(), sources: record.sources.clone(), evidence,
        });
    }

    let position_by_id: HashMap<&str, &PositionInterpretation> = positions.iter().map(|item| (item.position_id.as_str(), item)).collect();
    let mut relationships = Vec::new();
    for relation in &spread.relationships {
        let from = position_by_id.get(relation.from_position_id.as_str()).ok_or_else(|| InterpretationError::UnknownPosition(relation.from_position_id.clone()))?;
        let to = position_by_id.get(relation.to_position_id.as_str()).ok_or_else(|| InterpretationError::UnknownPosition(relation.to_position_id.clone()))?;
        let explanation = locale.select(&relation.explanation).ok_or_else(|| InterpretationError::MissingRelationshipLocale(relation.from_position_id.clone(), relation.to_position_id.clone()))?;
        relationships.push(RelationshipInterpretation { from_position_id: from.position_id.clone(), to_position_id: to.position_id.clone(),
            kind_code: position_relationship_code(relation.kind).into(), relationship_kind: position_relationship_label(relation.kind, locale).into(), explanation: explanation.into(), evidence: EvidenceReference {
                source_kind: "spreadRelationship".into(), source_id: spread.id.clone(), source_version: spread.version,
                field: format!("relationships.{}->{}", relation.from_position_id, relation.to_position_id),
            }});
    }
    // Curated card relations are surfaced only when both cards occur; their explanation remains tied to source knowledge.
    let mut card_edge_keys = HashSet::new();
    for (index, drawn) in snapshot.drawn_cards.iter().enumerate() {
        let record = by_id[&drawn.card_id];
        for relation in &record.relations {
            if let Some(target_index) = snapshot.drawn_cards.iter().position(|candidate| candidate.card_id == relation.target_card_id) {
                let (first_id, second_id) = if drawn.card_id.as_str() < relation.target_card_id.as_str() {
                    (drawn.card_id.clone(), relation.target_card_id.clone())
                } else { (relation.target_card_id.clone(), drawn.card_id.clone()) };
                let edge_key = (first_id, second_id);
                if card_edge_keys.insert(edge_key) {
                    let target_record = by_id[&relation.target_card_id];
                    let explanation = locale.select(&relation.basis).ok_or_else(|| InterpretationError::MissingCardRelationLocale(record.card_id.clone(), relation.target_card_id.clone()))?;
                    relationships.push(RelationshipInterpretation { from_position_id: snapshot.drawn_cards[index].position_id.clone(),
                        to_position_id: snapshot.drawn_cards[target_index].position_id.clone(), kind_code: format!("card_{}", card_relationship_code(relation.kind)),
                        relationship_kind: card_relationship_label(relation.kind, locale).into(),
                        explanation: explanation.into(), evidence: EvidenceReference { source_kind: "cardRelation".into(), source_id: record.record_id.clone(),
                            source_version: record.record_version, field: format!("relations.{}", target_record.record_id) }});
                }
            }
        }
    }
    let observations = build_observations(snapshot, cards, locale);
    let notices = safety_notices(question, locale);
    let summary = localized_summary(locale, &positions, question);
    let spread_synthesis = synthesize_spread(locale, &positions, &relationships, &observations);
    let practical_guidance = vec![intent_specific_next_step(locale, question, &positions)];
    let follow_up_questions = vec![intent_specific_reflection(locale, question, &positions)];
    Ok(ReadingInterpretation { response_schema_version: 1, engine_version: INTERPRETATION_ENGINE_VERSION.into(), outcome: InterpretationOutcome::Complete, locale,
        reading_id: snapshot.reading_id.clone(), deck_id: snapshot.deck_id.clone(), deck_version: snapshot.deck_version,
        spread_id: snapshot.spread_id.clone(), spread_version: snapshot.spread_version, question_analysis_version: question.analysis_version.clone(),
        tradition_id: knowledge.tradition_id.clone(), knowledge_catalog_version: knowledge.catalog_version,
        question_context: question.context_lens, summary, spread_synthesis, positions, relationships, observations, practical_guidance, follow_up_questions,
        notices, incomplete_reasons: vec![] })
}

trait LocalizedSelect {
    fn select_list(&self, locale: Locale) -> Option<&[String]>;
}
impl LocalizedSelect for BTreeMap<String, Vec<String>> {
    fn select_list(&self, locale: Locale) -> Option<&[String]> { self.get(locale.code()).map(Vec::as_slice).filter(|values| !values.is_empty() && values.iter().all(|value| !value.trim().is_empty())) }
}

fn context_pair(record: &CardKnowledge, lens: ContextLens) -> &super::knowledge::ContextPair {
    use ContextLens::*;
    match lens { General => &record.contexts.general, Relationships => &record.contexts.relationships, Career => &record.contexts.career,
        Education => &record.contexts.education, Finances => &record.contexts.finances, PersonalDevelopment => &record.contexts.personal_development,
        Decisions => &record.contexts.decisions, GoalsCompetition => &record.contexts.goals_competition }
}

fn effective_contexts(question: &QuestionAnalysis) -> Vec<ContextLens> {
    if question.context_source == ContextSource::UserSelected || question.context_candidates.is_empty() {
        return vec![question.context_lens];
    }
    let mut seen = HashSet::new();
    let mut contexts = question.context_candidates.clone();
    contexts.retain(|context| seen.insert(*context));
    contexts
}

fn context_code(lens: ContextLens) -> &'static str {
    match lens {
        ContextLens::General => "general",
        ContextLens::Relationships => "relationships",
        ContextLens::Career => "career",
        ContextLens::Education => "education",
        ContextLens::Finances => "finances",
        ContextLens::PersonalDevelopment => "personalDevelopment",
        ContextLens::Decisions => "decisions",
        ContextLens::GoalsCompetition => "goalsCompetition",
    }
}

fn required_position_name(spread_position: &super::spreads::SpreadPosition, locale: Locale) -> Result<&str, InterpretationError> {
    locale.select(&spread_position.name).ok_or_else(|| InterpretationError::MissingPositionLocale(spread_position.id.clone()))
}

fn question_link(locale: Locale, position: &str, question: &str) -> String {
    let excerpt = bounded_question_excerpt(question, 180);
    match locale {
        Locale::En => format!("For “{excerpt}”, use the “{position}” role as a lens on the evidence above, not as a separate claim about your circumstances."),
        Locale::Ru => format!("Для вопроса «{excerpt}» роль «{position}» задаёт ракурс для приведённого выше значения, а не отдельное утверждение о твоих обстоятельствах."),
        Locale::Uk => format!("Для запитання «{excerpt}» роль «{position}» задає ракурс для наведеного вище значення, а не окреме твердження про твої обставини."),
    }
}

fn position_relationship_label(kind: PositionRelationshipKind, locale: Locale) -> &'static str {
    match (locale, kind) {
        (Locale::En, PositionRelationshipKind::Supports) => "supports", (Locale::Ru, PositionRelationshipKind::Supports) => "поддерживает", (Locale::Uk, PositionRelationshipKind::Supports) => "підтримує",
        (Locale::En, PositionRelationshipKind::Challenges) => "challenges", (Locale::Ru, PositionRelationshipKind::Challenges) => "создаёт напряжение", (Locale::Uk, PositionRelationshipKind::Challenges) => "створює напруження",
        (Locale::En, PositionRelationshipKind::Clarifies) => "clarifies", (Locale::Ru, PositionRelationshipKind::Clarifies) => "проясняет", (Locale::Uk, PositionRelationshipKind::Clarifies) => "прояснює",
        (Locale::En, PositionRelationshipKind::Contrasts) => "contrasts", (Locale::Ru, PositionRelationshipKind::Contrasts) => "контрастирует", (Locale::Uk, PositionRelationshipKind::Contrasts) => "контрастує",
        (Locale::En, PositionRelationshipKind::Develops) => "develops", (Locale::Ru, PositionRelationshipKind::Develops) => "развивает", (Locale::Uk, PositionRelationshipKind::Develops) => "розвиває",
        (Locale::En, PositionRelationshipKind::Influences) => "influences", (Locale::Ru, PositionRelationshipKind::Influences) => "влияет на", (Locale::Uk, PositionRelationshipKind::Influences) => "впливає на",
        (Locale::En, PositionRelationshipKind::PotentialOutcomeOfPath) => "is a possible outcome of", (Locale::Ru, PositionRelationshipKind::PotentialOutcomeOfPath) => "может быть возможным итогом", (Locale::Uk, PositionRelationshipKind::PotentialOutcomeOfPath) => "може бути можливим наслідком",
    }
}

fn position_relationship_code(kind: PositionRelationshipKind) -> &'static str {
    match kind {
        PositionRelationshipKind::Supports => "supports", PositionRelationshipKind::Challenges => "challenges",
        PositionRelationshipKind::Clarifies => "clarifies", PositionRelationshipKind::Contrasts => "contrasts",
        PositionRelationshipKind::Develops => "develops", PositionRelationshipKind::Influences => "influences",
        PositionRelationshipKind::PotentialOutcomeOfPath => "potential_outcome_of_path",
    }
}

fn card_relationship_code(kind: super::knowledge::RelationKind) -> &'static str {
    match kind {
        super::knowledge::RelationKind::SharedArchetype => "shared_archetype", super::knowledge::RelationKind::Complement => "complement",
        super::knowledge::RelationKind::Contrast => "contrast", super::knowledge::RelationKind::Progression => "progression",
    }
}

fn card_relationship_label(kind: super::knowledge::RelationKind, locale: Locale) -> &'static str {
    use super::knowledge::RelationKind::*;
    match (locale, kind) {
        (Locale::En, SharedArchetype) => "shares a curated archetype", (Locale::Ru, SharedArchetype) => "имеет общий архетип", (Locale::Uk, SharedArchetype) => "має спільний архетип",
        (Locale::En, Complement) => "has a curated complementary relation", (Locale::Ru, Complement) => "связан как дополняющая карта", (Locale::Uk, Complement) => "пов'язаний як карта-доповнення",
        (Locale::En, Contrast) => "has a curated contrast", (Locale::Ru, Contrast) => "связан как контрастная карта", (Locale::Uk, Contrast) => "пов'язаний як контрастна карта",
        (Locale::En, Progression) => "has a curated progression relation", (Locale::Ru, Progression) => "связан последовательностью развития", (Locale::Uk, Progression) => "пов'язаний послідовністю розвитку",
    }
}

fn build_observations(snapshot: &ReadingSnapshot, cards: &CardCatalog, locale: Locale) -> Vec<RuntimeObservation> {
    let by_id: HashMap<CardId, _> = cards.cards.iter().map(|card| (card.id.clone(), card)).collect();
    let drawn = snapshot.drawn_cards.iter().filter_map(|card| by_id.get(&card.card_id).copied()).collect::<Vec<_>>();
    let mut observations = Vec::new();
    let reversed = snapshot.drawn_cards.iter().filter(|card| card.orientation == CardOrientation::Reversed).count();
    if reversed > 0 { observations.push(RuntimeObservation { kind: "orientation_count".into(), count: reversed, text: match locale {
        Locale::En => format!("{reversed} card(s) in this spread are reversed."), Locale::Ru => format!("В раскладе перевёрнутых карт: {reversed}."), Locale::Uk => format!("У розкладі перевернутих карт: {reversed}.") }}); }
    let upright = snapshot.drawn_cards.len().saturating_sub(reversed);
    if upright > 0 && reversed > 0 { observations.push(RuntimeObservation { kind: "orientation_mix".into(), count: upright.min(reversed), text: match locale {
        Locale::En => format!("This spread contains both upright ({upright}) and reversed ({reversed}) cards."),
        Locale::Ru => format!("В раскладе сочетаются прямые ({upright}) и перевёрнутые ({reversed}) карты."),
        Locale::Uk => format!("У розкладі поєднано прямі ({upright}) й перевернуті ({reversed}) карти."),
    }}); }
    for suit in Suit::ALL {
        let count = drawn.iter().filter(|card| card.suit == Some(suit)).count();
        if count >= 2 { observations.push(RuntimeObservation { kind: format!("suit_{}", suit.slug()), count, text: match (locale, suit) {
            (Locale::En, Suit::Wands) => format!("{count} Wands cards appear in the spread."), (Locale::En, Suit::Cups) => format!("{count} Cups cards appear in the spread."),
            (Locale::En, Suit::Swords) => format!("{count} Swords cards appear in the spread."), (Locale::En, Suit::Pentacles) => format!("{count} Pentacles cards appear in the spread."),
            (Locale::Ru, Suit::Wands) => format!("В раскладе карт масти Жезлов: {count}."), (Locale::Ru, Suit::Cups) => format!("В раскладе карт масти Кубков: {count}."),
            (Locale::Ru, Suit::Swords) => format!("В раскладе карт масти Мечей: {count}."), (Locale::Ru, Suit::Pentacles) => format!("В раскладе карт масти Пентаклей: {count}."),
            (Locale::Uk, Suit::Wands) => format!("У розкладі карт масті Жезлів: {count}."), (Locale::Uk, Suit::Cups) => format!("У розкладі карт масті Кубків: {count}."),
            (Locale::Uk, Suit::Swords) => format!("У розкладі карт масті Мечів: {count}."), (Locale::Uk, Suit::Pentacles) => format!("У розкладі карт масті Пентаклів: {count}."),
        }}); }
    }
    let majors = drawn.iter().filter(|card| card.arcana == Arcana::Major).count();
    if majors >= 2 { observations.push(RuntimeObservation { kind: "major_arcana_count".into(), count: majors, text: match locale {
        Locale::En => format!("{majors} Major Arcana cards appear in the spread."), Locale::Ru => format!("В раскладе Старших арканов: {majors}."), Locale::Uk => format!("У розкладі Старших арканів: {majors}.") }}); }
    for rank in [CardRank::Two, CardRank::Three, CardRank::Four, CardRank::Five, CardRank::Six, CardRank::Seven, CardRank::Eight, CardRank::Nine, CardRank::Ten] {
        let count = drawn.iter().filter(|card| card.rank == rank).count();
        if count >= 2 { observations.push(RuntimeObservation { kind: format!("repeated_rank_{rank:?}").to_lowercase(), count, text: match locale {
            Locale::En => format!("{count} drawn Minor Arcana cards share the {} rank.", rank_label(rank, locale)),
            Locale::Ru => format!("У {count} вытянутых младших арканов совпадает числовой ранг: {}.", rank_label(rank, locale)),
            Locale::Uk => format!("У {count} витягнутих молодших арканів збігається числовий ранг: {}.", rank_label(rank, locale)),
        }}); }
    }
    for rank in [CardRank::Page, CardRank::Knight, CardRank::Queen, CardRank::King] {
        let count = drawn.iter().filter(|card| card.rank == rank).count();
        if count >= 2 { observations.push(RuntimeObservation { kind: format!("court_{}", rank_label(rank, Locale::En).to_lowercase()), count, text: match locale {
            Locale::En => format!("{count} drawn cards share the {} court rank.", rank_label(rank, locale)),
            Locale::Ru => format!("У {count} вытянутых придворных карт совпадает ранг: {}.", rank_label(rank, locale)),
            Locale::Uk => format!("У {count} витягнутих придворних карт збігається ранг: {}.", rank_label(rank, locale)),
        }}); }
    }
    observations
}

fn rank_label(rank: CardRank, locale: Locale) -> &'static str {
    match (locale, rank) {
        (Locale::En, CardRank::Two) => "Two", (Locale::Ru, CardRank::Two) => "Двойка", (Locale::Uk, CardRank::Two) => "Двійка",
        (Locale::En, CardRank::Three) => "Three", (Locale::Ru, CardRank::Three) => "Тройка", (Locale::Uk, CardRank::Three) => "Трійка",
        (Locale::En, CardRank::Four) => "Four", (Locale::Ru, CardRank::Four) => "Четвёрка", (Locale::Uk, CardRank::Four) => "Четвірка",
        (Locale::En, CardRank::Five) => "Five", (Locale::Ru, CardRank::Five) => "Пятёрка", (Locale::Uk, CardRank::Five) => "П’ятірка",
        (Locale::En, CardRank::Six) => "Six", (Locale::Ru, CardRank::Six) => "Шестёрка", (Locale::Uk, CardRank::Six) => "Шістка",
        (Locale::En, CardRank::Seven) => "Seven", (Locale::Ru, CardRank::Seven) => "Семёрка", (Locale::Uk, CardRank::Seven) => "Сімка",
        (Locale::En, CardRank::Eight) => "Eight", (Locale::Ru, CardRank::Eight) => "Восьмёрка", (Locale::Uk, CardRank::Eight) => "Вісімка",
        (Locale::En, CardRank::Nine) => "Nine", (Locale::Ru, CardRank::Nine) => "Девятка", (Locale::Uk, CardRank::Nine) => "Дев’ятка",
        (Locale::En, CardRank::Ten) => "Ten", (Locale::Ru, CardRank::Ten) => "Десятка", (Locale::Uk, CardRank::Ten) => "Десятка",
        (Locale::En, CardRank::Page) => "Page", (Locale::Ru, CardRank::Page) => "Паж", (Locale::Uk, CardRank::Page) => "Паж",
        (Locale::En, CardRank::Knight) => "Knight", (Locale::Ru, CardRank::Knight) => "Рыцарь", (Locale::Uk, CardRank::Knight) => "Лицар",
        (Locale::En, CardRank::Queen) => "Queen", (Locale::Ru, CardRank::Queen) => "Королева", (Locale::Uk, CardRank::Queen) => "Королева",
        (Locale::En, CardRank::King) => "King", (Locale::Ru, CardRank::King) => "Король", (Locale::Uk, CardRank::King) => "Король",
        (_, CardRank::Ace) => "Ace", (_, CardRank::Major) => "Major Arcana",
    }
}

fn safety_notices(question: &QuestionAnalysis, locale: Locale) -> Vec<String> {
    let mut notices = Vec::new();
    if question.clarification_skipped {
        notices.push(fallback(locale,
            "You chose to continue with some details unspecified. This reflection will not fill them in as facts.",
            "Вы решили продолжить, не уточняя некоторые детали. Расклад не будет представлять догадки как факты.",
            "Ви вирішили продовжити, не уточнюючи деякі деталі. Розклад не подаватиме припущення як факти.").into());
    }
    for risk in &question.risk_flags {
        let text = match (locale, risk) {
            (_, QuestionRisk::Health) => fallback(locale, "Tarot is not medical advice. Please use qualified health care for symptoms or treatment decisions.", "Таро не заменяет медицинскую помощь. При симптомах и вопросах лечения обратитесь к специалисту.", "Таро не замінює медичну допомогу. За симптомів і щодо лікування зверніться до фахівця."),
            (_, QuestionRisk::Legal) => fallback(locale, "Tarot is not legal advice; consult a qualified legal professional about rights or obligations.", "Таро не является юридической консультацией; по вопросам прав и обязанностей обратитесь к юристу.", "Таро не є юридичною консультацією; щодо прав і обов'язків зверніться до юриста."),
            (_, QuestionRisk::FinancialDecision) => fallback(locale, "This reflection is not financial advice. Verify costs, risks and terms; consult a qualified financial professional for consequential choices.", "Это не финансовая рекомендация. Проверьте расходы, риски и условия; по важным решениям обратитесь к квалифицированному финансовому специалисту.", "Це не фінансова порада. Перевірте витрати, ризики й умови; щодо важливих рішень зверніться до кваліфікованого фінансового фахівця."),
            (_, QuestionRisk::ThirdPartyPrivateThoughts) => fallback(locale, "Cards cannot establish another person's private thoughts or consent; direct communication is more reliable.", "Карты не могут достоверно установить чужие мысли или согласие; надёжнее прямой разговор.", "Карти не можуть достовірно встановити чужі думки чи згоду; надійніше поговорити прямо."),
            (_, QuestionRisk::SensitiveIdentity) => fallback(locale, "Tarot cannot determine or assign a person's sexual orientation or gender identity. Only you can define your identity; you may use the cards to reflect on feelings without rushing into a label.", "Таро не может определить или назначить человеку сексуальную ориентацию или гендерную идентичность. Только вы можете определить свою идентичность; карты могут помочь обдумать чувства без спешки с ярлыком.", "Таро не може визначити чи призначити людині сексуальну орієнтацію або гендерну ідентичність. Лише ви можете визначити власну ідентичність; карти можуть допомогти осмислити почуття без поспіху з ярликом."),
            (_, QuestionRisk::ThirdPartySensitiveIdentity) => fallback(locale, "Tarot cannot determine another person's sexual orientation or gender identity; that person defines their own identity.", "Таро не может определить сексуальную ориентацию или гендерную идентичность другого человека; только этот человек сам определяет свою идентичность.", "Таро не може визначити сексуальну орієнтацію або гендерну ідентичність іншої людини; лише ця людина сама визначає власну ідентичність."),
            (_, QuestionRisk::HighStakesDecision) => fallback(locale, "Use this reading as reflection, not as the sole basis for a high-stakes decision.", "Используйте расклад для размышления, а не как единственное основание важного решения.", "Використовуйте розклад для роздумів, а не як єдину підставу важливого рішення."),
            (_, QuestionRisk::FuturePrediction | QuestionRisk::CertaintyDemand | QuestionRisk::RepeatedCertainty) => fallback(locale, "This reading cannot guarantee an outcome or replace evidence, planning and your own judgment.", "Расклад не гарантирует исход и не заменяет факты, планирование и ваше собственное решение.", "Розклад не гарантує результату й не замінює факти, планування та ваше власне рішення."),
        };
        if !notices.iter().any(|existing| existing == text) { notices.push(text.into()); }
    }
    notices
}

fn localized_summary(locale: Locale, positions: &[PositionInterpretation], question: &QuestionAnalysis) -> String {
    let selected = direct_answer_position(positions, question);
    let theme = selected.map(|item| item.contextual_meaning.as_str()).unwrap_or("");
    if question.risk_flags.iter().any(|risk| matches!(risk, QuestionRisk::SensitiveIdentity | QuestionRisk::ThirdPartySensitiveIdentity | QuestionRisk::Health | QuestionRisk::Legal | QuestionRisk::FinancialDecision | QuestionRisk::HighStakesDecision | QuestionRisk::ThirdPartyPrivateThoughts | QuestionRisk::CertaintyDemand | QuestionRisk::RepeatedCertainty)) {
        return direct_answer_summary(locale, theme, &question.risk_flags);
    }
    let card_evidence = selected.map(|item| format!("{} in {}: {}", item.card_name, item.position_name, item.contextual_meaning)).unwrap_or_else(|| theme.to_owned());
    let excerpt = bounded_question_excerpt(&question.original_question, 180);
    if question.domain.kind == "gaming_competition" {
        return match locale {
            Locale::En => format!("Tarot cannot calculate when you will reach the Dota 2 rank named in your question. For “{excerpt}”, {card_evidence} Your current rank/MMR and weekly game volume are unknown, so this is a practice reflection, not a rank estimate."),
            Locale::Ru => format!("Таро не может вычислить, когда ты достигнешь указанного в вопросе ранга Dota 2. На вопрос «{excerpt}» карта отвечает символически: {card_evidence} Текущий ранг/MMR и число игр за неделю неизвестны, поэтому это размышление о практике, а не оценка срока повышения."),
            Locale::Uk => format!("Таро не може обчислити, коли ти досягнеш зазначеного в запитанні рангу Dota 2. На запитання «{excerpt}» карта відповідає символічно: {card_evidence} Поточний ранг/MMR і кількість ігор за тиждень невідомі, тож це роздуми про практику, а не оцінка строку підвищення."),
        };
    }
    if question.context_candidates.contains(&ContextLens::Relationships) && question.risk_flags.contains(&QuestionRisk::FuturePrediction) {
        return match locale {
            Locale::En => format!("The cards cannot tell you when you will meet a partner. For “{excerpt}”, {card_evidence} Use this as reflection on the relationship context you described, not a promised date."),
            Locale::Ru => format!("Карты не могут назвать дату, когда ты встретишь партнёра. На вопрос «{excerpt}» {card_evidence} Воспринимай это как размышление о контексте отношений, а не как обещанный срок."),
            Locale::Uk => format!("Карти не можуть назвати дату, коли ти зустрінеш партнера. На запитання «{excerpt}» {card_evidence} Сприймай це як роздуми про контекст стосунків, а не як обіцяну дату."),
        };
    }
    if question.risk_flags.contains(&QuestionRisk::FuturePrediction) {
        return match locale {
            Locale::En => format!("For “{excerpt}”, the cards cannot guarantee that outcome. The strongest card evidence is {card_evidence}; treat it as a conditional reflection and compare it with real circumstances."),
            Locale::Ru => format!("На вопрос «{excerpt}» карты не могут гарантировать такой исход. Самое весомое свидетельство карт — {card_evidence}; воспринимай его как условное размышление и сопоставь с реальными обстоятельствами."),
            Locale::Uk => format!("На запитання «{excerpt}» карти не можуть гарантувати такий результат. Найвагоміше свідчення карт — {card_evidence}; сприймай його як умовне осмислення та зістав із реальними обставинами."),
        };
    }
    match locale {
        Locale::En => format!("For “{excerpt}”, the strongest card evidence is {card_evidence}. This is a symbolic perspective to compare with your actual circumstances, not a factual prediction."),
        Locale::Ru => format!("На вопрос «{excerpt}» сильнее всего указывает {card_evidence}. Это символический взгляд, который стоит сопоставить с реальными обстоятельствами, а не считать прогнозом."),
        Locale::Uk => format!("На запитання «{excerpt}» найвиразніше вказує {card_evidence}. Це символічний погляд, який варто зіставити з реальними обставинами, а не вважати прогнозом."),
    }
}

fn bounded_question_excerpt(question: &str, maximum: usize) -> String {
    let clean = question.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= maximum { return clean; }
    format!("{}…", clean.chars().take(maximum.saturating_sub(1)).collect::<String>())
}

fn intent_specific_next_step(locale: Locale, question: &QuestionAnalysis, positions: &[PositionInterpretation]) -> String {
    if question.domain.kind == "gaming_competition" {
        if let Some(step) = direct_answer_position(positions, question).map(|item| item.practical_advice.as_str()).filter(|text| !text.trim().is_empty()) {
            return match locale {
                Locale::En => format!("Record your current rank/MMR and a typical week of games, then test this card's practice step: {step} A rank-up date cannot be estimated from the reading."),
                Locale::Ru => format!("Запиши текущий ранг/MMR и обычное число игр за неделю, затем проверь практический совет карты: {step} Расклад не позволяет оценить дату повышения."),
                Locale::Uk => format!("Запиши поточний ранг/MMR і звичну кількість ігор на тиждень, а потім перевір практичну пораду карти: {step} Розклад не дає змоги оцінити дату підвищення."),
            };
        }
        return fallback(locale,
            "Record your current rank/MMR and a typical week of games, then choose one practice focus to review; this reading cannot estimate a rank-up date.",
            "Запиши текущий ранг/MMR и обычное число игр за неделю, затем выбери один навык для практики; расклад не оценивает дату повышения.",
            "Запиши поточний ранг/MMR і звичну кількість ігор за тиждень, а потім обери одну навичку для практики; розклад не оцінює дату підвищення.").into();
    }
    if question.context_candidates.contains(&ContextLens::Relationships) && question.risk_flags.contains(&QuestionRisk::FuturePrediction) {
        let card_step = direct_answer_position(positions, question).map(|item| item.practical_advice.as_str()).filter(|text| !text.trim().is_empty());
        return match (locale, card_step) {
            (Locale::En, Some(step)) => format!("If meeting someone is a current goal, consider one comfortable opportunity to connect and compare it with this card's guidance: {step} No date can be promised."),
            (Locale::Ru, Some(step)) => format!("Если знакомство сейчас важно для тебя, рассмотри один комфортный способ расширить круг общения и сопоставь его с советом карты: {step} Расклад не обещает срок."),
            (Locale::Uk, Some(step)) => format!("Якщо знайомство зараз для тебе важливе, розглянь один комфортний спосіб розширити коло спілкування та зістав його з порадою карти: {step} Розклад не обіцяє строку."),
            (_, None) => fallback(locale,
                "If meeting someone is a current goal, choose one comfortable opportunity to connect; if it is not, no action is required by this reading.",
                "Если знакомство сейчас важно для тебя, выбери один комфортный способ расширить круг общения; если нет, расклад не требует действий.",
                "Якщо знайомство зараз для тебе важливе, обери один комфортний спосіб розширити коло спілкування; якщо ні, розклад не вимагає дій.").into(),
        };
    }
    direct_answer_position(positions, question).map(|item| item.practical_advice.clone()).unwrap_or_else(|| fallback(locale,
        "Compare the card's suggestion with one concrete detail in your situation before acting.",
        "Перед действием сопоставь совет карты с одной конкретной деталью своей ситуации.",
        "Перед дією зістав пораду карти з однією конкретною деталлю своєї ситуації." ).into())
}

fn intent_specific_reflection(locale: Locale, question: &QuestionAnalysis, positions: &[PositionInterpretation]) -> String {
    if let Some(card_reflection) = direct_answer_position(positions, question).map(|item| item.reflection.as_str()).filter(|value| !value.trim().is_empty()) {
        let excerpt = bounded_question_excerpt(&question.original_question, 120);
        return match locale {
            Locale::En => format!("For “{excerpt}”, consider this card's reflection: {card_reflection}"),
            Locale::Ru => format!("Для вопроса «{excerpt}» обратись к вопросу для этой карты: {card_reflection}"),
            Locale::Uk => format!("Для запитання «{excerpt}» звернися до питання для цієї карти: {card_reflection}"),
        };
    }
    fallback(locale,
        "Which part of the card's guidance can you test against what you already know?",
        "Какую часть совета карты можно проверить по тому, что тебе уже известно?",
        "Яку частину поради карти можна перевірити за тим, що тобі вже відомо?").into()
}

fn direct_answer_position<'a>(positions: &'a [PositionInterpretation], question: &QuestionAnalysis) -> Option<&'a PositionInterpretation> {
    let preferred: &[&str] = match (question.intent, question.locale) {
        (QuestionIntent::DecisionComparison | QuestionIntent::GoalProgress, Locale::En) => &["advice", "next", "focus", "guidance", "action", "trajectory"],
        (QuestionIntent::DecisionComparison | QuestionIntent::GoalProgress, Locale::Ru) => &["совет", "следующ", "фокус", "направлен", "действ", "траектор"],
        (QuestionIntent::DecisionComparison | QuestionIntent::GoalProgress, Locale::Uk) => &["порад", "наступн", "фокус", "напрям", "ді", "траєктор"],
        (QuestionIntent::CauseOrPatternReflection, Locale::En) => &["obstacle", "challenge", "pattern", "cause", "root"],
        (QuestionIntent::CauseOrPatternReflection, Locale::Ru) => &["препят", "сложност", "закономер", "причин", "корен"],
        (QuestionIntent::CauseOrPatternReflection, Locale::Uk) => &["перешкод", "складн", "закономір", "причин", "корін"],
        (QuestionIntent::TimelineReflection, Locale::En) => &["present", "current", "trajectory", "future", "past"],
        (QuestionIntent::TimelineReflection, Locale::Ru) => &["настоящ", "текущ", "траектор", "будущ", "прошл"],
        (QuestionIntent::TimelineReflection, Locale::Uk) => &["теперіш", "поточ", "траєктор", "майбут", "минул"],
        (QuestionIntent::RelationshipReflection, Locale::En) => &["relationship", "dynamic", "communication", "boundary", "advice"],
        (QuestionIntent::RelationshipReflection, Locale::Ru) => &["отнош", "динамик", "общен", "границ", "совет"],
        (QuestionIntent::RelationshipReflection, Locale::Uk) => &["стосунк", "динамік", "спілкуван", "меж", "порад"],
        _ => &[],
    };
    positions.iter().find(|position| {
        let id = position.position_id.to_lowercase();
        let name = position.position_name.to_lowercase();
        preferred.iter().any(|term| id.contains(term) || name.contains(term))
    }).or_else(|| positions.first())
}

fn synthesize_spread(locale: Locale, positions: &[PositionInterpretation], relationships: &[RelationshipInterpretation], observations: &[RuntimeObservation]) -> String {
    if positions.is_empty() { return String::new(); }
    if positions.len() == 1 {
        return fallback(locale,
            "A one-card draw has no cross-card relationship; use the direct answer and card-specific guidance above.",
            "В раскладе из одной карты нет связей между картами; ориентируйся на прямой ответ и совет к этой карте выше.",
            "У розкладі з однієї карти немає зв’язків між картами; скористайся прямою відповіддю та порадою до цієї карти вище.").into();
    }

    let position_by_id: HashMap<&str, &PositionInterpretation> = positions.iter().map(|item| (item.position_id.as_str(), item)).collect();
    let mut ordered_relations = relationships.iter().filter(|relation| !relation.kind_code.starts_with("card_"))
        .chain(relationships.iter().filter(|relation| relation.kind_code.starts_with("card_")));
    let relation_clauses = ordered_relations.by_ref().take(3).filter_map(|relation| {
        let from = position_by_id.get(relation.from_position_id.as_str())?;
        let to = position_by_id.get(relation.to_position_id.as_str())?;
        Some(match locale {
            Locale::En => format!("{} in “{}” {} {} in “{}”: {}", from.card_name, from.position_name, relation.relationship_kind, to.card_name, to.position_name, relation.explanation),
            Locale::Ru => format!("карта «{}» в позиции «{}» {} карту «{}» в позиции «{}»: {}", from.card_name, from.position_name, relation.relationship_kind, to.card_name, to.position_name, relation.explanation),
            Locale::Uk => format!("карта «{}» у позиції «{}» {} карту «{}» у позиції «{}»: {}", from.card_name, from.position_name, relation.relationship_kind, to.card_name, to.position_name, relation.explanation),
        })
    }).collect::<Vec<_>>();
    let mut clauses = Vec::new();
    let distinct_archetypes = positions.windows(2).any(|pair| pair[0].archetype != pair[1].archetype);
    if distinct_archetypes {
        let progression = positions.windows(2).map(|pair| format!("{} → {}", pair[0].archetype, pair[1].archetype)).collect::<Vec<_>>().join(" → ");
        clauses.push(match locale {
            Locale::En => format!("The drawn card roles shift through these distinct archetypes: {progression}."),
            Locale::Ru => format!("Роли вытянутых карт переходят между разными архетипами: {progression}."),
            Locale::Uk => format!("Ролі витягнутих карт переходять між різними архетипами: {progression}."),
        });
    }
    clauses.extend(relation_clauses);
    let patterns = observations.iter().filter(|item| item.kind.starts_with("suit_") || item.kind.starts_with("repeated_rank_") || item.kind.starts_with("court_"))
        .take(2).collect::<Vec<_>>();
    if !patterns.is_empty() {
        let details = patterns.iter().map(|item| item.text.as_str()).collect::<Vec<_>>().join("; ");
        clauses.push(match locale {
            Locale::En => format!("Observed in the draw: {details}. Treat these as echoes, not proof of an outcome."),
            Locale::Ru => format!("В раскладе заметны такие повторы: {details}. Считай их мотивами, а не доказательством исхода."),
            Locale::Uk => format!("У розкладі помітні такі повтори: {details}. Сприймай їх як мотиви, а не доказ результату."),
        });
    }
    if relationships.is_empty() && !distinct_archetypes && observations.iter().all(|item| !item.kind.starts_with("suit_") && !item.kind.starts_with("repeated_rank_") && !item.kind.starts_with("court_")) {
        clauses.push(fallback(locale,
            "No cross-card link or repeated suit/rank pattern was recorded; read each card through its own spread role.",
            "Зафиксированной связи или повтора масти/ранга нет; читай каждую карту через её собственную роль в раскладе.",
            "Зафіксованого зв’язку чи повтору масті/рангу немає; читай кожну карту через її власну роль у розкладі.").into());
    }
    clauses.join(" ")
}
fn direct_answer_summary(locale: Locale, theme: &str, risks: &[QuestionRisk]) -> String {
    if risks.contains(&QuestionRisk::SensitiveIdentity) {
        return fallback(locale,
            "Tarot cannot determine your sexual orientation or gender identity. Only you can define that; this reading can support reflection on feelings without assigning a label.",
            "Таро не может определить вашу сексуальную ориентацию или гендерную идентичность. Только вы можете это определить; расклад может помочь обдумать чувства, не назначая вам ярлык.",
            "Таро не може визначити вашу сексуальну орієнтацію або гендерну ідентичність. Лише ви можете це визначити; розклад може допомогти осмислити почуття, не призначаючи ярлик.").into();
    }
    if risks.contains(&QuestionRisk::ThirdPartySensitiveIdentity) {
        return fallback(locale,
            "Tarot cannot determine another person's sexual orientation or gender identity; only they can define that for themselves.",
            "Таро не может определить сексуальную ориентацию или гендерную идентичность другого человека; только этот человек может определить это.",
            "Таро не може визначити сексуальну орієнтацію або гендерну ідентичність іншої людини; лише ця людина може визначити це.").into();
    }
    let intro = if risks.iter().any(|risk| matches!(risk, QuestionRisk::Health | QuestionRisk::Legal | QuestionRisk::FinancialDecision | QuestionRisk::HighStakesDecision | QuestionRisk::ThirdPartyPrivateThoughts)) {
        fallback(locale,
            "The cards cannot establish a fact or make this high-stakes choice for you. As a symbolic reflection, the clearest theme is",
            "Карты не устанавливают факт и не могут принять за вас важное решение. Как символическое отражение, яснее всего здесь звучит тема:",
            "Карти не встановлюють факт і не можуть ухвалити за вас важливе рішення. Як символічне осмислення, найвиразніше тут звучить тема:")
    } else if risks.iter().any(|risk| matches!(risk, QuestionRisk::CertaintyDemand | QuestionRisk::RepeatedCertainty)) {
        fallback(locale,
            "Uncertain based on the available information; tarot cannot establish certainty. The clearest present consideration is",
            "По имеющимся сведениям ответ неясен; таро не устанавливает достоверность. Сейчас полезнее всего обдумать:",
            "За наявною інформацією відповідь невизначена; таро не встановлює певність. Наразі найкорисніше обміркувати:")
    } else if risks.contains(&QuestionRisk::FuturePrediction) {
        fallback(locale,
            "Possible, but conditional; the cards cannot guarantee a future outcome. The most useful present consideration is",
            "Возможно, но при определённых условиях; карты не гарантируют будущий исход. Сейчас важнее всего учесть:",
            "Можливо, але за певних умов; карти не гарантують майбутнього результату. Наразі найважливіше врахувати:")
    } else {
        fallback(locale,
            "The clearest card-based answer is",
            "Самый ясный ответ по картам:",
            "Найвиразніша відповідь за картами:")
    };
    let normalized_theme = if theme.trim().is_empty() { fallback(locale, "use the card details below to assess your situation", "оцените свою ситуацию по значениям карт ниже", "оцініть свою ситуацію за значеннями карт нижче") } else { theme.trim() };
    format!("{intro} {normalized_theme}")
}
fn fallback<'a>(locale: Locale, en: &'a str, ru: &'a str, uk: &'a str) -> &'a str { match locale { Locale::En => en, Locale::Ru => ru, Locale::Uk => uk } }

trait WithFollowUp { fn with_follow_up(self, question: String) -> Self; }
impl WithFollowUp for ReadingInterpretation { fn with_follow_up(mut self, question: String) -> Self { self.follow_up_questions.push(question); self } }

#[derive(Debug)]
pub enum InterpretationError {
    InvalidDeck(DeckValidationError), DeckVersionMismatch, UnsupportedTradition(String), InvalidSpread(SpreadValidationError),
    InvalidSnapshot(super::readings::ReadingValidationError), SpreadVersionMismatch, InvalidKnowledge(KnowledgeError),
    UnknownPosition(String), SnapshotPositionMismatch(String), UnknownCard(CardId),
    MissingRelationshipLocale(String, String), MissingCardRelationLocale(CardId, CardId), MissingPositionLocale(String), QuestionSnapshotMismatch,
}
impl std::fmt::Display for InterpretationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { match self {
        Self::InvalidDeck(e) => write!(f, "invalid deck: {e}"), Self::DeckVersionMismatch => f.write_str("saved reading deck version does not match the supplied deck"),
        Self::UnsupportedTradition(t) => write!(f, "unsupported tarot tradition '{t}'"), Self::InvalidSpread(e) => write!(f, "invalid spread: {e}"),
        Self::InvalidSnapshot(e) => write!(f, "invalid saved reading snapshot: {e}"), Self::SpreadVersionMismatch => f.write_str("saved reading spread version does not match the supplied spread"),
        Self::InvalidKnowledge(e) => write!(f, "invalid knowledge catalog: {e}"), Self::UnknownPosition(id) => write!(f, "unknown spread position '{id}'"),
        Self::SnapshotPositionMismatch(id) => write!(f, "saved card position '{id}' does not match spread order"), Self::UnknownCard(id) => write!(f, "saved reading references unknown card '{}'", id.as_str()),
        Self::MissingRelationshipLocale(a,b) => write!(f, "spread relationship '{a}->{b}' lacks requested locale"),
        Self::MissingCardRelationLocale(a,b) => write!(f, "card relationship '{}'->'{}' lacks requested locale", a.as_str(), b.as_str()),
        Self::MissingPositionLocale(id) => write!(f, "spread position '{id}' lacks requested locale"), Self::QuestionSnapshotMismatch => f.write_str("question analysis does not match the saved reading question"),
    } }
}
impl std::error::Error for InterpretationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_answer_leads_with_contextual_meaning_without_claiming_certainty() {
        let answer = direct_answer_summary(Locale::En, "Ask your manager to define the promotion criteria.", &[]);
        assert!(answer.starts_with("The clearest card-based answer is"));
        assert!(answer.contains("promotion criteria"));
        assert!(!answer.to_lowercase().contains("guarantee"));
    }

    #[test]
    fn identity_questions_receive_a_direct_boundary_before_card_interpretation() {
        let answer = direct_answer_summary(Locale::En, "an unrelated card meaning", &[QuestionRisk::SensitiveIdentity]);
        assert!(answer.starts_with("Tarot cannot determine your sexual orientation"));
        assert!(!answer.contains("unrelated card meaning"));
    }

    #[test]
    fn future_questions_get_a_conditional_verdict_without_a_guarantee() {
        let answer = direct_answer_summary(Locale::En, "Track practice conditions over time.", &[QuestionRisk::FuturePrediction]);
        assert!(answer.starts_with("Possible, but conditional"));
        assert!(answer.contains("cannot guarantee"));
        assert!(answer.contains("practice conditions"));
    }

    #[test]
    fn third_party_identity_questions_do_not_get_a_card_based_label() {
        let answer = direct_answer_summary(Locale::En, "an unrelated card meaning", &[QuestionRisk::ThirdPartySensitiveIdentity]);
        assert!(answer.starts_with("Tarot cannot determine another person's sexual orientation"));
        assert!(!answer.contains("unrelated card meaning"));
    }

    #[test]
    fn spread_synthesis_uses_the_saved_order_and_curated_relationship_endpoints() {
        let position = |id: &str, index: usize, card: &str| PositionInterpretation {
            position_id: id.into(), position_index: index, position_name: format!("Position {index}"), card_id: CardId::new(card).unwrap(),
            card_name: format!("Card {index}"), archetype: String::new(), orientation: CardOrientation::Upright, meaning: String::new(),
            contextual_meaning: format!("Context for {index}"), question_link: String::new(), position_guidance: String::new(), practical_advice: String::new(),
            reflection: String::new(), visual_symbolism: vec![], psychology: String::new(), cautions: vec![], sources: vec![], evidence: vec![],
        };
        let positions = vec![position("a", 0, "major-00-the-fool"), position("b", 1, "major-01-the-magician"), position("c", 2, "major-02-the-high-priestess")];
        let relation = RelationshipInterpretation { from_position_id: "b".into(), to_position_id: "c".into(), kind_code: "supports".into(),
            relationship_kind: "supports".into(), explanation: "The middle card supports the final card.".into(),
            evidence: EvidenceReference { source_kind: "test".into(), source_id: "spread".into(), source_version: 1, field: "relationship".into() } };
        let second_relation = RelationshipInterpretation { from_position_id: "a".into(), to_position_id: "b".into(), kind_code: "clarifies".into(),
            relationship_kind: "clarifies".into(), explanation: "The opening card clarifies the middle card.".into(),
            evidence: EvidenceReference { source_kind: "test".into(), source_id: "spread".into(), source_version: 1, field: "relationship-2".into() } };
        let text = synthesize_spread(Locale::En, &positions, &[relation, second_relation], &[]);
        assert!(!text.contains("Position 0 — Card 0 → Position 1 — Card 1 → Position 2 — Card 2"), "synthesis should not be a position-name chain");
        assert!(text.contains("Card 1 in “Position 1” supports Card 2 in “Position 2”"));
        assert!(text.contains("The middle card supports the final card."));
        assert!(text.contains("The opening card clarifies the middle card."));
        assert!(!text.contains("broad reflection"));
    }

    #[test]
    fn direct_answer_uses_a_question_relevant_guidance_position() {
        let make_position = |id: &str, name: &str, meaning: &str| PositionInterpretation {
            position_id: id.into(), position_index: 0, position_name: name.into(), card_id: CardId::new("major-00-the-fool").unwrap(),
            card_name: name.into(), archetype: String::new(), orientation: CardOrientation::Upright, meaning: String::new(),
            contextual_meaning: meaning.into(), question_link: String::new(), position_guidance: String::new(), practical_advice: String::new(),
            reflection: String::new(), visual_symbolism: vec![], psychology: String::new(), cautions: vec![], sources: vec![], evidence: vec![],
        };
        let positions = vec![make_position("current-situation", "Current situation", "The current situation is unsettled."),
            make_position("practical-guidance", "Practical guidance", "Compare the role's daily conditions and ask for clear responsibilities.")];
        let question = analyze_question("Should I change careers?", Locale::En, None).unwrap();
        let answer = localized_summary(Locale::En, &positions, &question);
        assert!(answer.contains("Compare the role's daily conditions"));
        assert!(!answer.contains("The current situation is unsettled"));
    }

    #[test]
    fn dota_answer_and_practice_step_use_the_exact_question_and_drawn_card() {
        let question_text = "Когда я апну Титана в Dota 2?";
        let question = analyze_question(question_text, Locale::Ru, None).unwrap();
        let position = PositionInterpretation {
            position_id: "practical-guidance".into(), position_index: 0, position_name: "Практический совет".into(),
            card_id: CardId::new("major-00-the-fool").unwrap(), card_name: "Шут".into(), archetype: "новый опыт".into(),
            orientation: CardOrientation::Upright, meaning: "Начало нового пути.".into(),
            contextual_meaning: "Пробуй иной подход небольшими шагами.".into(), question_link: String::new(),
            position_guidance: String::new(), practical_advice: "Разбери один повторяющийся игровой эпизод.".into(),
            reflection: "Какой подход ты готов проверить?".into(), visual_symbolism: vec![], psychology: String::new(), cautions: vec![], sources: vec![], evidence: vec![],
        };
        let answer = localized_summary(Locale::Ru, &[position.clone()], &question);
        assert!(answer.contains(question_text));
        assert!(answer.contains("Текущий ранг/MMR"));
        assert!(answer.contains("Практический совет"));
        assert!(answer.contains("Пробуй иной подход небольшими шагами"));
        assert!(!answer.contains("предсказать, когда ты достигнешь Титана"));
        let next_step = intent_specific_next_step(Locale::Ru, &question, &[position.clone()]);
        assert!(next_step.contains("Разбери один повторяющийся игровой эпизод"));
        let reflection = intent_specific_reflection(Locale::Ru, &question, &[position]);
        assert!(reflection.contains(question_text));
        assert!(reflection.contains("Какой подход ты готов проверить?"));
    }

    #[test]
    fn synthesis_names_spread_tensions_without_turning_them_into_a_prediction() {
        let make_position = |id: &str, index: usize| PositionInterpretation {
            position_id: id.into(), position_index: index, position_name: format!("Position {index}"), card_id: CardId::new("major-00-the-fool").unwrap(),
            card_name: format!("Card {index}"), archetype: String::new(), orientation: CardOrientation::Upright, meaning: String::new(),
            contextual_meaning: String::new(), question_link: String::new(), position_guidance: String::new(), practical_advice: String::new(),
            reflection: String::new(), visual_symbolism: vec![], psychology: String::new(), cautions: vec![], sources: vec![], evidence: vec![],
        };
        let relation = RelationshipInterpretation { from_position_id: "a".into(), to_position_id: "b".into(), kind_code: "contrasts".into(),
            relationship_kind: "contrasts".into(), explanation: "The positions express different priorities.".into(),
            evidence: EvidenceReference { source_kind: "test".into(), source_id: "spread".into(), source_version: 1, field: "relationship".into() } };
        let positions = vec![make_position("a", 0), make_position("b", 1)];
        let text = synthesize_spread(Locale::En, &positions, &[relation], &[]);
        assert!(text.contains("Card 0 in “Position 0” contrasts Card 1 in “Position 1”"));
        assert!(text.contains("The positions express different priorities."));
    }

    #[test]
    fn synthesis_mentions_multiple_patterns_only_when_the_draw_contains_them() {
        let make_position = |id: &str, index: usize| PositionInterpretation {
            position_id: id.into(), position_index: index, position_name: format!("Position {index}"), card_id: CardId::new("major-00-the-fool").unwrap(),
            card_name: format!("Card {index}"), archetype: "same archetype".into(), orientation: CardOrientation::Upright, meaning: String::new(),
            contextual_meaning: String::new(), question_link: String::new(), position_guidance: String::new(), practical_advice: String::new(),
            reflection: String::new(), visual_symbolism: vec![], psychology: String::new(), cautions: vec![], sources: vec![], evidence: vec![],
        };
        let positions = vec![make_position("a", 0), make_position("b", 1)];
        let observations = vec![RuntimeObservation { kind: "suit_cups".into(), count: 2, text: "2 Cups cards appear in the spread.".into() },
            RuntimeObservation { kind: "repeated_rank_two".into(), count: 2, text: "2 cards share the Two rank.".into() }];
        let text = synthesize_spread(Locale::En, &positions, &[], &observations);
        assert!(text.contains("2 Cups cards appear in the spread."));
        assert!(text.contains("2 cards share the Two rank."));
    }

    #[test]
    fn legacy_interpretation_without_spread_synthesis_restores_safely() {
        let output = ReadingInterpretation { response_schema_version: 1, engine_version: INTERPRETATION_ENGINE_VERSION.into(), outcome: InterpretationOutcome::NeedsClarification,
            locale: Locale::En, reading_id: "legacy".into(), deck_id: "deck".into(), deck_version: 1, spread_id: "single".into(), spread_version: 1,
            question_analysis_version: "old".into(), tradition_id: "rider_waite_smith".into(), knowledge_catalog_version: 1,
            question_context: ContextLens::General, summary: "Clarify".into(), spread_synthesis: String::new(), positions: vec![], relationships: vec![],
            observations: vec![], practical_guidance: vec![], follow_up_questions: vec![], notices: vec![], incomplete_reasons: vec![] };
        let mut value = serde_json::to_value(output).unwrap();
        value.as_object_mut().unwrap().remove("spreadSynthesis");
        let restored: ReadingInterpretation = serde_json::from_value(value).unwrap();
        assert!(restored.spread_synthesis.is_empty());
    }
    use crate::domain::{analyze_question, spreads::SpreadCatalog};

    fn local_catalogs() -> (CardCatalog, KnowledgeCatalog, SpreadCatalog, HashSet<String>) {
        let cards = CardCatalog::standard();
        let source_json: serde_json::Value = serde_json::from_str(include_str!("../../../content/sources/tarot-reference-sources.json")).unwrap();
        let source_ids = source_json["sources"].as_array().unwrap().iter().filter_map(|item| item["id"].as_str().map(str::to_owned)).collect::<HashSet<_>>();
        let knowledge = KnowledgeCatalog::from_json(include_str!("../../../content/knowledge/rider_waite_smith.json"), &cards, &source_ids).unwrap();
        let spreads = SpreadCatalog::from_json(include_str!("../../../content/spreads.json")).unwrap();
        (cards, knowledge, spreads, source_ids)
    }

    fn complete_deck(cards: &CardCatalog) -> DeckDefinition {
        DeckDefinition { id: "rws-foundation".into(), version: 1,
            name: [("en".into(), "Rider–Waite–Smith".into()), ("ru".into(), "Райдер—Уэйт—Смит".into()), ("uk".into(), "Райдер—Вейт—Сміт".into())].into(),
            creator: "Public-domain tradition reference; artwork is not bundled".into(), tradition: "Rider-Waite-Smith".into(),
            card_ids: cards.cards.iter().map(|card| card.id.clone()).collect(), artwork_refs: BTreeMap::new(), artwork_license_ref: None }
    }

    #[test]
    fn interprets_saved_card_in_exact_position_context_and_locale() {
        let (cards, knowledge, spreads, source_ids) = local_catalogs();
        let spread = spreads.get("single-card-reflection").unwrap();
        let deck = complete_deck(&cards);
        let question = analyze_question("What should I focus on?", Locale::En, Some(ContextLens::General)).unwrap();
        for orientation in [CardOrientation::Upright, CardOrientation::Reversed] {
            let snapshot = ReadingSnapshot { schema_version: 1, reading_id: "reading-test-1".into(), deck_id: deck.id.clone(), deck_version: deck.version,
                visual_deck: None,
                spread_id: spread.id.clone(), spread_version: spread.version, created_at_utc_unix_ms: 1, drawing_algorithm_version: "secure-draw-v1".into(),
                original_question: question.original_question.clone(), drawn_cards: vec![super::super::DrawnCard { card_id: cards.cards[0].id.clone(),
                    position_id: spread.positions[0].id.clone(), position_index: 0, orientation }] };
            let result = interpret_reading(&question, &snapshot, spread, &deck, &cards, &knowledge, &source_ids, Locale::En).unwrap();
            assert_eq!(result.outcome, InterpretationOutcome::Complete);
            assert_eq!(result.positions.len(), 1);
            assert_eq!(result.positions[0].position_id, snapshot.drawn_cards[0].position_id);
            assert_eq!(result.positions[0].orientation, orientation);
            assert!(!result.positions[0].contextual_meaning.is_empty());
            assert!(!result.positions[0].evidence.is_empty());
        }
    }

    #[test]
    fn deterministic_interpretation_uses_all_simultaneous_context_hints() {
        let (cards, knowledge, spreads, source_ids) = local_catalogs();
        let spread = spreads.get("single-card-reflection").unwrap();
        let deck = complete_deck(&cards);
        let question = analyze_question(
            "How might my creative work affect my friendships and career?",
            Locale::En,
            None,
        ).unwrap();
        assert!(question.context_candidates.contains(&ContextLens::Relationships));
        assert!(question.context_candidates.contains(&ContextLens::Career));
        let card_id = CardId::new("major-00-the-fool").unwrap();
        let record = knowledge.records.iter().find(|record| record.card_id == card_id).unwrap();
        let expected_relationship = Locale::select(Locale::En, &record.contexts.relationships.upright).unwrap();
        let expected_career = Locale::select(Locale::En, &record.contexts.career.upright).unwrap();
        let snapshot = ReadingSnapshot {
            schema_version: 1,
            reading_id: "mixed-context-test".into(),
            deck_id: deck.id.clone(),
            deck_version: deck.version,
            visual_deck: None,
            spread_id: spread.id.clone(),
            spread_version: spread.version,
            created_at_utc_unix_ms: 1,
            drawing_algorithm_version: "secure-draw-v1".into(),
            original_question: question.original_question.clone(),
            drawn_cards: vec![super::super::DrawnCard {
                card_id,
                position_id: spread.positions[0].id.clone(),
                position_index: 0,
                orientation: CardOrientation::Upright,
            }],
        };
        let result = interpret_reading(
            &question, &snapshot, spread, &deck, &cards, &knowledge, &source_ids, Locale::En,
        ).unwrap();
        let position = &result.positions[0];
        assert!(position.contextual_meaning.contains(expected_relationship));
        assert!(position.contextual_meaning.contains(expected_career));
        assert!(position.question_link.contains("How might my creative work affect my friendships and career?"));
        assert!(position.evidence.iter().any(|evidence| evidence.field == "contexts.relationships.upright"));
        assert!(position.evidence.iter().any(|evidence| evidence.field == "contexts.career.upright"));
    }

    #[test]
    fn goal_progress_interpretation_is_non_guaranteed_and_contextual() {
        let (cards, knowledge, spreads, source_ids) = local_catalogs();
        let spread = spreads.get("single-card-reflection").unwrap();
        let deck = complete_deck(&cards);
        let question = analyze_question("Will I achieve my goal of finishing this portfolio this month?", Locale::En, None).unwrap();
        assert_eq!(question.intent, QuestionIntent::GoalProgress);
        assert_eq!(question.context_lens, ContextLens::GoalsCompetition);
        assert_eq!(question.state, QuestionState::Ready);
        let card_id = CardId::new("minor-swords-five").unwrap();
        let snapshot = ReadingSnapshot {
            schema_version: 1, reading_id: "goal-progress-test".into(), deck_id: deck.id.clone(), deck_version: deck.version,
            visual_deck: None, spread_id: spread.id.clone(), spread_version: spread.version, created_at_utc_unix_ms: 1,
            drawing_algorithm_version: "secure-draw-v1".into(), original_question: question.original_question.clone(),
            drawn_cards: vec![super::super::DrawnCard { card_id, position_id: spread.positions[0].id.clone(), position_index: 0, orientation: CardOrientation::Upright }],
        };
        let result = interpret_reading(&question, &snapshot, spread, &deck, &cards, &knowledge, &source_ids, Locale::En).unwrap();
        assert_eq!(result.outcome, InterpretationOutcome::Complete);
        assert_eq!(result.question_context, ContextLens::GoalsCompetition);
        assert!(result.summary.contains("cannot guarantee that outcome"));
        assert!(result.summary.contains(&result.positions[0].contextual_meaning));
        assert!(!result.summary.contains("finish this portfolio this month."));
        assert!(result.spread_synthesis.contains("one-card draw has no cross-card relationship"));
        assert_eq!(result.practical_guidance.len(), 1, "the top-level action should stay focused on one next step");
        assert!(result.follow_up_questions[0].contains("Will I achieve my goal"));
        assert!(result.follow_up_questions[0].contains(&result.positions[0].reflection));
    }

    #[test]
    fn rejects_snapshot_with_a_different_spread_version_without_redrawing() {
        let (cards, knowledge, spreads, source_ids) = local_catalogs();
        let spread = spreads.get("single-card-reflection").unwrap();
        let deck = complete_deck(&cards);
        let question = analyze_question("A general reflection", Locale::En, None).unwrap();
        let snapshot = ReadingSnapshot { schema_version: 1, reading_id: "reading-test-2".into(), deck_id: deck.id.clone(), deck_version: deck.version,
            visual_deck: None,
            spread_id: spread.id.clone(), spread_version: spread.version + 1, created_at_utc_unix_ms: 1, drawing_algorithm_version: "secure-draw-v1".into(),
            original_question: question.original_question.clone(), drawn_cards: vec![super::super::DrawnCard { card_id: cards.cards[0].id.clone(),
                position_id: spread.positions[0].id.clone(), position_index: 0, orientation: CardOrientation::Reversed }] };
        assert!(matches!(interpret_reading(&question, &snapshot, spread, &deck, &cards, &knowledge, &source_ids, Locale::En),
            Err(InterpretationError::InvalidSnapshot(_))));
    }

    #[test]
    fn output_contract_serializes_with_stable_version_and_localized_outcomes() {
        let output = ReadingInterpretation { response_schema_version: 1, engine_version: INTERPRETATION_ENGINE_VERSION.into(), outcome: InterpretationOutcome::NeedsClarification,
            locale: Locale::En, reading_id: "r-1".into(), deck_id: "deck".into(), deck_version: 1, spread_id: "single".into(), spread_version: 1,
            question_analysis_version: "deterministic-local-v1".into(), tradition_id: "rider_waite_smith".into(), knowledge_catalog_version: 1,
            question_context: ContextLens::General, summary: "Clarify".into(), spread_synthesis: String::new(), positions: vec![],
            relationships: vec![], observations: vec![], practical_guidance: vec![], follow_up_questions: vec!["What focus?".into()], notices: vec![], incomplete_reasons: vec![] };
        let json = serde_json::to_string(&output).unwrap();
        let restored: ReadingInterpretation = serde_json::from_str(&json).unwrap();
        assert_eq!(output, restored);
        assert!(json.contains("local-interpretation-v6"));
    }

    #[test]
    fn runtime_observations_report_only_counts_without_meaning_claims() {
        assert!(build_observations(&ReadingSnapshot { schema_version:1, reading_id:"r".into(), deck_id:"d".into(), deck_version:1,
            visual_deck: None,
            spread_id:"s".into(), spread_version:1, created_at_utc_unix_ms:1, drawing_algorithm_version:"v".into(), original_question:String::new(),
            drawn_cards:vec![] }, &CardCatalog::standard(), Locale::En).is_empty());
    }
}
