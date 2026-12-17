use crate::domain::cards::{Arcana, CardCatalog, CardId, CardRank, Suit};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const SUPPORTED_LOCALES: [&str; 3] = ["en", "ru", "uk"];
pub const RWS_TRADITION_ID: &str = "rider_waite_smith";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeCatalog {
    pub schema_version: u8,
    pub catalog_version: u32,
    pub tradition_id: String,
    pub source_catalog_ref: String,
    pub records: Vec<CardKnowledge>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardKnowledge {
    pub record_id: String,
    pub record_version: u32,
    pub tradition_id: String,
    pub card_id: CardId,
    pub arcana: Arcana,
    pub suit: Option<Suit>,
    pub rank: CardRank,
    pub sources: Vec<String>,
    pub interpretation_origin: InterpretationOrigin,
    pub identity: LocalizedText,
    pub archetype: LocalizedText,
    pub upright: OrientationKnowledge,
    pub reversed: OrientationKnowledge,
    pub visual_symbolism: VisualSymbolism,
    pub psychology: LocalizedText,
    pub contexts: ContextKnowledge,
    pub relations: Vec<CardRelation>,
    pub cautions: LocalizedList,
    pub translation_review: TranslationReview,
}

pub type LocalizedText = std::collections::BTreeMap<String, String>;
pub type LocalizedList = std::collections::BTreeMap<String, Vec<String>>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrientationKnowledge {
    pub keywords: LocalizedList,
    pub core_meaning: LocalizedText,
    pub detailed_meaning: LocalizedText,
    pub constructive_expression: LocalizedText,
    pub strengths: LocalizedList,
    pub challenges: LocalizedList,
    pub reflection: LocalizedText,
    pub reversal_mode: ReversalMode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReversalMode {
    NotApplicable,
    Excess,
    Deficiency,
    Delay,
    Internalization,
    Avoidance,
    Distortion,
    BlockedExpression,
    Mixed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualSymbolism {
    pub observed: LocalizedList,
    pub interpretations: LocalizedList,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextKnowledge {
    pub general: ContextPair,
    pub relationships: ContextPair,
    pub career: ContextPair,
    pub education: ContextPair,
    pub finances: ContextPair,
    #[serde(rename = "personalDevelopment")]
    pub personal_development: ContextPair,
    pub decisions: ContextPair,
    #[serde(rename = "goalsCompetition")]
    pub goals_competition: ContextPair,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextPair {
    pub upright: LocalizedText,
    pub reversed: LocalizedText,
    pub reflection: LocalizedText,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardRelation {
    pub target_card_id: CardId,
    pub kind: RelationKind,
    pub basis: LocalizedText,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    SharedArchetype,
    Complement,
    Contrast,
    Progression,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TranslationReview {
    pub en: ReviewStatus,
    pub ru: ReviewStatus,
    pub uk: ReviewStatus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    NotNativeReviewed,
    NativeReviewed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterpretationOrigin {
    FurryArcanaOriginal,
}

impl KnowledgeCatalog {
    pub fn from_json(json: &str, cards: &CardCatalog, source_ids: &HashSet<String>) -> Result<Self, KnowledgeError> {
        let catalog: Self = serde_json::from_str(json).map_err(KnowledgeError::InvalidJson)?;
        catalog.validate(cards, source_ids)?;
        Ok(catalog)
    }

    pub fn validate(&self, cards: &CardCatalog, source_ids: &HashSet<String>) -> Result<(), KnowledgeError> {
        cards.validate().map_err(KnowledgeError::InvalidCardCatalog)?;
        if self.schema_version != 1 || self.catalog_version == 0 {
            return Err(KnowledgeError::UnsupportedVersion);
        }
        if self.tradition_id != RWS_TRADITION_ID {
            return Err(KnowledgeError::UnknownTradition(self.tradition_id.clone()));
        }
        if self.source_catalog_ref != "../sources/tarot-reference-sources.json" {
            return Err(KnowledgeError::InvalidSourceCatalogReference);
        }
        let expected: HashSet<CardId> = cards.cards.iter().map(|card| card.id.clone()).collect();
        let mut seen = HashSet::with_capacity(self.records.len());
        for record in &self.records {
            if record.tradition_id != self.tradition_id
                || record.record_version == 0
                || record.record_id != format!("{}:{}", self.tradition_id, record.card_id.as_str())
            {
                return Err(KnowledgeError::InvalidRecord(record.record_id.clone()));
            }
            if !expected.contains(&record.card_id) {
                return Err(KnowledgeError::UnknownCard(record.card_id.clone()));
            }
            let canonical = cards.cards.iter().find(|card| card.id == record.card_id).expect("membership checked above");
            if (record.arcana, record.suit, record.rank) != (canonical.arcana, canonical.suit, canonical.rank) {
                return Err(KnowledgeError::InvalidRecord(record.record_id.clone()));
            }
            if !seen.insert(record.card_id.clone()) {
                return Err(KnowledgeError::DuplicateCard(record.card_id.clone()));
            }
            if record.sources.is_empty() {
                return Err(KnowledgeError::MissingSources(record.card_id.clone()));
            }
            if record.sources.iter().any(|source| !source_ids.contains(source)) {
                return Err(KnowledgeError::UnknownSource(record.card_id.clone()));
            }
            validate_locales(&record.identity, &record.card_id)?;
            validate_locales(&record.archetype, &record.card_id)?;
            validate_locales(&record.upright.core_meaning, &record.card_id)?;
            validate_locales(&record.upright.detailed_meaning, &record.card_id)?;
            validate_locales(&record.upright.constructive_expression, &record.card_id)?;
            validate_locales(&record.upright.reflection, &record.card_id)?;
            validate_locales(&record.reversed.core_meaning, &record.card_id)?;
            validate_locales(&record.reversed.detailed_meaning, &record.card_id)?;
            validate_locales(&record.reversed.constructive_expression, &record.card_id)?;
            validate_locales(&record.reversed.reflection, &record.card_id)?;
            validate_locales(&record.psychology, &record.card_id)?;
            validate_localized_lists(&record.upright.keywords, &record.card_id)?;
            validate_localized_lists(&record.upright.strengths, &record.card_id)?;
            validate_localized_lists(&record.upright.challenges, &record.card_id)?;
            validate_localized_lists(&record.reversed.keywords, &record.card_id)?;
            validate_localized_lists(&record.reversed.strengths, &record.card_id)?;
            validate_localized_lists(&record.reversed.challenges, &record.card_id)?;
            validate_localized_lists(&record.visual_symbolism.observed, &record.card_id)?;
            validate_localized_lists(&record.visual_symbolism.interpretations, &record.card_id)?;
            validate_localized_lists(&record.cautions, &record.card_id)?;
            for context in [&record.contexts.general, &record.contexts.relationships, &record.contexts.career,
                &record.contexts.education, &record.contexts.finances, &record.contexts.personal_development,
                &record.contexts.decisions, &record.contexts.goals_competition] {
                validate_locales(&context.upright, &record.card_id)?;
                validate_locales(&context.reversed, &record.card_id)?;
                validate_locales(&context.reflection, &record.card_id)?;
            }
            if record.relations.iter().any(|relation| !expected.contains(&relation.target_card_id)) {
                return Err(KnowledgeError::UnknownRelationTarget(record.card_id.clone()));
            }
            for relation in &record.relations {
                validate_locales(&relation.basis, &record.card_id)?;
            }
        }
        if seen != expected {
            return Err(KnowledgeError::IncompleteCatalog { expected: expected.len(), found: seen.len() });
        }
        Ok(())
    }
}

fn validate_locales(values: &LocalizedText, card: &CardId) -> Result<(), KnowledgeError> {
    if SUPPORTED_LOCALES.iter().any(|locale| values.get(*locale).is_none_or(|text| text.trim().is_empty())) {
        return Err(KnowledgeError::MissingLocale(card.clone()));
    }
    if SUPPORTED_LOCALES.iter().any(|locale| values.get(*locale).is_some_and(|text| unresolved_translation(text))) {
        return Err(KnowledgeError::UnresolvedTranslation(card.clone()));
    }
    Ok(())
}

// Catalog prose is plain text. Reject locale markers and common unexpanded
// template delimiters without rejecting ordinary words containing them.
fn unresolved_translation(text: &str) -> bool {
    let text = text.trim();
    matches!(text.to_ascii_lowercase().as_str(), "en" | "ru" | "uk")
        || text.contains("{{") || text.contains("${")
        || text.contains("{locale}") || text.contains("{language}")
}

fn validate_localized_lists(values: &LocalizedList, card: &CardId) -> Result<(), KnowledgeError> {
    if SUPPORTED_LOCALES.iter().any(|locale| values.get(*locale).is_none_or(|items| items.is_empty() || items.iter().any(|item| item.trim().is_empty()))) {
        return Err(KnowledgeError::MissingLocale(card.clone()));
    }
    if SUPPORTED_LOCALES.iter().any(|locale| values.get(*locale).is_some_and(|items| items.iter().any(|text| unresolved_translation(text)))) {
        return Err(KnowledgeError::UnresolvedTranslation(card.clone()));
    }
    Ok(())
}

#[derive(Debug)]
pub enum KnowledgeError {
    InvalidJson(serde_json::Error),
    InvalidCardCatalog(crate::domain::cards::CardValidationError),
    UnsupportedVersion,
    UnknownTradition(String),
    InvalidSourceCatalogReference,
    InvalidRecord(String),
    UnknownCard(CardId),
    DuplicateCard(CardId),
    MissingSources(CardId),
    UnknownSource(CardId),
    MissingLocale(CardId),
    UnresolvedTranslation(CardId),
    UnknownRelationTarget(CardId),
    IncompleteCatalog { expected: usize, found: usize },
}

impl std::fmt::Display for KnowledgeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidJson(error) => write!(formatter, "knowledge catalog JSON is invalid: {error}"),
            Self::InvalidCardCatalog(error) => write!(formatter, "card catalog is invalid: {error}"),
            Self::UnsupportedVersion => write!(formatter, "knowledge catalog schema or catalog version is unsupported"),
            Self::UnknownTradition(id) => write!(formatter, "unknown tarot tradition '{id}'"),
            Self::InvalidSourceCatalogReference => write!(formatter, "knowledge catalog has an invalid source catalog reference"),
            Self::InvalidRecord(id) => write!(formatter, "knowledge record '{id}' has inconsistent identity or version metadata"),
            Self::UnknownCard(id) => write!(formatter, "knowledge record references unknown card '{}'", id.as_str()),
            Self::DuplicateCard(id) => write!(formatter, "knowledge catalog contains card '{}' more than once", id.as_str()),
            Self::MissingSources(id) => write!(formatter, "knowledge record for '{}' has no source references", id.as_str()),
            Self::UnknownSource(id) => write!(formatter, "knowledge record for '{}' references an unknown source", id.as_str()),
            Self::MissingLocale(id) => write!(formatter, "knowledge record for '{}' is missing required localized content", id.as_str()),
            Self::UnresolvedTranslation(id) => write!(formatter, "knowledge record for '{}' contains an unresolved translation", id.as_str()),
            Self::UnknownRelationTarget(id) => write!(formatter, "knowledge record for '{}' has an unknown relation target", id.as_str()),
            Self::IncompleteCatalog { expected, found } => write!(formatter, "knowledge catalog is incomplete: expected {expected} cards, found {found}"),
        }
    }
}

impl std::error::Error for KnowledgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidJson(error) => Some(error),
            Self::InvalidCardCatalog(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::cards::CardCatalog;

    fn localized(value: &str) -> LocalizedText {
        [("en".into(), value.into()), ("ru".into(), value.into()), ("uk".into(), value.into())].into()
    }

    fn localized_list(value: &str) -> LocalizedList {
        [("en".into(), vec![value.into()]), ("ru".into(), vec![value.into()]), ("uk".into(), vec![value.into()])].into()
    }

    fn orientation() -> OrientationKnowledge {
        OrientationKnowledge { keywords: localized_list("theme"), core_meaning: localized("meaning"),
            detailed_meaning: localized("detail"), constructive_expression: localized("constructive"),
            strengths: localized_list("strength"), challenges: localized_list("challenge"),
            reflection: localized("reflect"), reversal_mode: ReversalMode::Mixed }
    }

    fn context() -> ContextPair { ContextPair { upright: localized("upright context"), reversed: localized("reversed context"), reflection: localized("reflect") } }

    fn record(card_id: CardId, arcana: Arcana, suit: Option<Suit>, rank: CardRank) -> CardKnowledge {
        let id = format!("{RWS_TRADITION_ID}:{}", card_id.as_str());
        CardKnowledge { record_id: id, record_version: 1, tradition_id: RWS_TRADITION_ID.into(), card_id, arcana, suit, rank,
            interpretation_origin: InterpretationOrigin::FurryArcanaOriginal,
            sources: vec!["test-source".into()], identity: localized("card"), archetype: localized("archetype"),
            upright: orientation(), reversed: orientation(),
            visual_symbolism: VisualSymbolism { observed: localized_list("visible object"), interpretations: localized_list("association") },
            psychology: localized("psychology"),
            contexts: ContextKnowledge { general: context(), relationships: context(), career: context(), education: context(),
                finances: context(), personal_development: context(), decisions: context(), goals_competition: context() },
            relations: vec![], cautions: localized_list("not a prediction"),
            translation_review: TranslationReview { en: ReviewStatus::NotNativeReviewed,
                ru: ReviewStatus::NotNativeReviewed, uk: ReviewStatus::NotNativeReviewed } }
    }

    fn complete_catalog() -> KnowledgeCatalog {
        let cards = CardCatalog::standard();
        KnowledgeCatalog { schema_version: 1, catalog_version: 1, tradition_id: RWS_TRADITION_ID.into(),
            source_catalog_ref: "../sources/tarot-reference-sources.json".into(),
            records: cards.cards.into_iter().map(|card| record(card.id, card.arcana, card.suit, card.rank)).collect() }
    }

    fn source_ids() -> HashSet<String> { ["test-source".into()].into() }

    #[test]
    fn rejects_an_empty_catalog_as_incomplete() {
        let catalog = KnowledgeCatalog { schema_version: 1, catalog_version: 1,
            tradition_id: RWS_TRADITION_ID.into(), source_catalog_ref: "../sources/tarot-reference-sources.json".into(), records: vec![] };
        assert!(matches!(catalog.validate(&CardCatalog::standard(), &source_ids()), Err(KnowledgeError::IncompleteCatalog { expected: 78, found: 0 })));
    }

    #[test]
    fn rejects_unknown_tradition() {
        let catalog = KnowledgeCatalog { schema_version: 1, catalog_version: 1,
            tradition_id: "invented_tradition".into(), source_catalog_ref: "../sources/tarot-reference-sources.json".into(), records: vec![] };
        assert!(matches!(catalog.validate(&CardCatalog::standard(), &source_ids()), Err(KnowledgeError::UnknownTradition(_))));
    }

    #[test]
    fn locale_validation_rejects_missing_or_blank_translation() {
        let id = CardId::new("major-00-the-fool").unwrap();
        let mut values = LocalizedText::from([("en".into(), "Meaning".into()), ("ru".into(), "Значение".into())]);
        assert!(matches!(validate_locales(&values, &id), Err(KnowledgeError::MissingLocale(_))));
        values.insert("uk".into(), " ".into());
        assert!(matches!(validate_locales(&values, &id), Err(KnowledgeError::MissingLocale(_))));
    }

    #[test]
    fn rejects_literal_translation_markers_in_text_and_lists() {
        let id = CardId::new("major-00-the-fool").unwrap();
        for marker in ["en", "ru", "uk", " EN ", "{{translation}}", "${language}", "{locale}"] {
            assert!(matches!(validate_locales(&localized(marker), &id), Err(KnowledgeError::UnresolvedTranslation(_))));
            assert!(matches!(validate_localized_lists(&localized_list(marker), &id), Err(KnowledgeError::UnresolvedTranslation(_))));
        }
        assert!(validate_locales(&localized("Look for a useful first step."), &id).is_ok());
    }

    #[test]
    fn shipped_catalog_has_no_unresolved_translations() {
        let source_catalog: serde_json::Value = serde_json::from_str(include_str!("../../../content/sources/tarot-reference-sources.json")).unwrap();
        let sources = source_catalog["sources"].as_array().unwrap().iter()
            .map(|source| source["id"].as_str().unwrap().to_owned()).collect::<HashSet<_>>();
        assert!(KnowledgeCatalog::from_json(include_str!("../../../content/knowledge/rider_waite_smith.json"),
            &CardCatalog::standard(), &sources).is_ok());
    }

    #[test]
    fn accepts_all_78_stable_card_ids_once() {
        assert!(complete_catalog().validate(&CardCatalog::standard(), &source_ids()).is_ok());
    }

    #[test]
    fn rejects_duplicate_card_records() {
        let mut catalog = complete_catalog();
        catalog.records[1].card_id = catalog.records[0].card_id.clone();
        catalog.records[1].record_id = catalog.records[0].record_id.clone();
        assert!(matches!(catalog.validate(&CardCatalog::standard(), &source_ids()), Err(KnowledgeError::DuplicateCard(_))));
    }

    #[test]
    fn rejects_unknown_relationship_target() {
        let mut catalog = complete_catalog();
        catalog.records[0].relations.push(CardRelation { target_card_id: CardId::new("major-99-unknown").unwrap(),
            kind: RelationKind::Contrast, basis: localized("contrast") });
        assert!(matches!(catalog.validate(&CardCatalog::standard(), &source_ids()), Err(KnowledgeError::UnknownRelationTarget(_))));
    }

    #[test]
    fn rejects_unknown_source_reference() {
        let mut catalog = complete_catalog();
        catalog.records[0].sources = vec!["missing-source".into()];
        assert!(matches!(catalog.validate(&CardCatalog::standard(), &source_ids()), Err(KnowledgeError::UnknownSource(_))));
    }

    #[test]
    fn serde_round_trip_preserves_the_catalog() {
        let catalog = complete_catalog();
        let json = serde_json::to_string(&catalog).unwrap();
        let restored: KnowledgeCatalog = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, catalog);
    }
}
