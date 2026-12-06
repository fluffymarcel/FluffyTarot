use super::cards::LocalizedText;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const REQUIRED_LOCALES: [&str; 3] = ["en", "ru", "uk"];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpreadCategory {
    Reflection,
    Situation,
    Timeline,
    Decision,
    Relationship,
    GoalProgress,
    Classic,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpreadDifficulty {
    Beginner,
    Intermediate,
    Advanced,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadMetadata {
    pub description: LocalizedText,
    pub purpose: LocalizedText,
    pub suitable_question_categories: Vec<String>,
    pub recommended_card_count: usize,
    pub difficulty: SpreadDifficulty,
    pub estimated_minutes: u8,
    pub usage_recommendation: Option<LocalizedText>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadPosition {
    pub id: String,
    pub order: usize,
    pub name: LocalizedText,
    pub description: LocalizedText,
    pub semantic_meaning: LocalizedText,
    pub interpretation_guidance: LocalizedText,
    pub reading_role: LocalizedText,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PositionRelationshipKind {
    Supports,
    Challenges,
    Clarifies,
    Contrasts,
    Develops,
    Influences,
    PotentialOutcomeOfPath,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PositionRelationship {
    pub from_position_id: String,
    pub to_position_id: String,
    pub kind: PositionRelationshipKind,
    pub explanation: LocalizedText,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpreadLayoutKind {
    Linear,
    Cross,
    CelticCross,
    Branches,
    Grid,
    Custom,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadLayoutPosition {
    pub position_id: String,
    pub row: usize,
    pub column: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadLayout {
    pub kind: SpreadLayoutKind,
    pub rows: usize,
    pub columns: usize,
    pub positions: Vec<SpreadLayoutPosition>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadDefinition {
    pub id: String,
    pub version: u32,
    pub name: LocalizedText,
    pub category: SpreadCategory,
    #[serde(default)]
    pub tradition_id: Option<String>,
    pub metadata: SpreadMetadata,
    pub card_count: usize,
    pub positions: Vec<SpreadPosition>,
    pub relationships: Vec<PositionRelationship>,
    pub layout: Option<SpreadLayout>,
}

impl SpreadDefinition {
    pub fn validate(&self) -> Result<(), SpreadValidationError> {
        if !is_stable_id(&self.id) {
            return Err(SpreadValidationError::InvalidSpreadId);
        }
        if self.version == 0 {
            return Err(SpreadValidationError::InvalidVersion);
        }
        if self.tradition_id.as_ref().is_some_and(|id| !is_stable_id(id)) {
            return Err(SpreadValidationError::InvalidTraditionId);
        }
        validate_localized(&self.name, "name")?;
        validate_localized(&self.metadata.description, "metadata.description")?;
        validate_localized(&self.metadata.purpose, "metadata.purpose")?;
        if let Some(recommendation) = &self.metadata.usage_recommendation {
            validate_localized(recommendation, "metadata.usageRecommendation")?;
        }
        if self.metadata.suitable_question_categories.is_empty()
            || self.metadata.suitable_question_categories.iter().any(|tag| !is_stable_tag(tag))
            || self.metadata.suitable_question_categories.iter().collect::<HashSet<_>>().len()
                != self.metadata.suitable_question_categories.len()
            || self.metadata.estimated_minutes == 0
            || self.metadata.estimated_minutes > 240
        {
            return Err(SpreadValidationError::InvalidMetadata);
        }
        if self.card_count == 0 || self.card_count > 78 || self.positions.len() != self.card_count {
            return Err(SpreadValidationError::PositionCountMismatch);
        }
        if self.metadata.recommended_card_count != self.card_count {
            return Err(SpreadValidationError::RecommendedCountMismatch);
        }

        let mut position_ids = HashSet::with_capacity(self.positions.len());
        for (expected_order, position) in self.positions.iter().enumerate() {
            if !is_stable_id(&position.id) || !position_ids.insert(position.id.as_str()) {
                return Err(SpreadValidationError::InvalidPositionId);
            }
            if position.order != expected_order {
                return Err(SpreadValidationError::InvalidPositionOrder);
            }
            validate_localized(&position.name, "position.name")?;
            validate_localized(&position.description, "position.description")?;
            validate_localized(&position.semantic_meaning, "position.semanticMeaning")?;
            validate_localized(&position.interpretation_guidance, "position.interpretationGuidance")?;
            validate_localized(&position.reading_role, "position.readingRole")?;
        }

        let mut relationship_keys = HashSet::with_capacity(self.relationships.len());
        for relationship in &self.relationships {
            if relationship.from_position_id == relationship.to_position_id
                || !position_ids.contains(relationship.from_position_id.as_str())
                || !position_ids.contains(relationship.to_position_id.as_str())
            {
                return Err(SpreadValidationError::InvalidRelationshipTarget);
            }
            if !relationship_keys.insert((
                relationship.from_position_id.as_str(),
                relationship.to_position_id.as_str(),
                relationship.kind,
            )) {
                return Err(SpreadValidationError::DuplicateRelationship);
            }
            validate_localized(&relationship.explanation, "relationship.explanation")?;
        }

        if let Some(layout) = &self.layout {
            validate_layout(layout, &position_ids)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadCatalog {
    pub version: u32,
    pub spreads: Vec<SpreadDefinition>,
}

impl SpreadCatalog {
    pub fn from_json(json: &str) -> Result<Self, SpreadCatalogError> {
        let catalog: Self = serde_json::from_str(json)
            .map_err(|error| SpreadCatalogError::InvalidContent(error.to_string()))?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn validate(&self) -> Result<(), SpreadCatalogError> {
        if self.version == 0 || self.spreads.is_empty() {
            return Err(SpreadCatalogError::InvalidCatalogVersionOrEmpty);
        }
        let mut ids = HashSet::with_capacity(self.spreads.len());
        for (index, spread) in self.spreads.iter().enumerate() {
            if !ids.insert(spread.id.as_str()) {
                return Err(SpreadCatalogError::DuplicateSpreadId(spread.id.clone()));
            }
            spread.validate().map_err(|error| SpreadCatalogError::InvalidSpread {
                index,
                detail: error.to_string(),
            })?;
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&SpreadDefinition> {
        self.spreads.iter().find(|spread| spread.id == id)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpreadValidationError {
    InvalidSpreadId,
    InvalidVersion,
    InvalidTraditionId,
    MissingLocalization(&'static str, &'static str),
    InvalidLocalization(&'static str),
    InvalidMetadata,
    PositionCountMismatch,
    RecommendedCountMismatch,
    InvalidPositionId,
    InvalidPositionOrder,
    InvalidRelationshipTarget,
    DuplicateRelationship,
    InvalidLayout,
}

impl std::fmt::Display for SpreadValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSpreadId => formatter.write_str("spread ID must be a lowercase stable slug"),
            Self::InvalidVersion => formatter.write_str("spread version must be greater than zero"),
            Self::InvalidTraditionId => formatter.write_str("spread tradition ID must be a lowercase stable slug"),
            Self::MissingLocalization(field, locale) => write!(formatter, "{field} needs non-empty {locale} text"),
            Self::InvalidLocalization(field) => write!(formatter, "{field} contains an invalid locale key or blank text"),
            Self::InvalidMetadata => formatter.write_str("spread metadata needs unique question categories and a positive time estimate"),
            Self::PositionCountMismatch => formatter.write_str("spread card count must match its 1–78 positions"),
            Self::RecommendedCountMismatch => formatter.write_str("recommended card count must equal the position count"),
            Self::InvalidPositionId => formatter.write_str("spread positions need unique lowercase stable IDs"),
            Self::InvalidPositionOrder => formatter.write_str("spread position order must be contiguous and match its array order"),
            Self::InvalidRelationshipTarget => formatter.write_str("position relationship targets must reference two different positions in this spread"),
            Self::DuplicateRelationship => formatter.write_str("spread contains a duplicate position relationship"),
            Self::InvalidLayout => formatter.write_str("layout must map each spread position to one unique in-bounds cell"),
        }
    }
}

impl std::error::Error for SpreadValidationError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpreadCatalogError {
    InvalidCatalogVersionOrEmpty,
    DuplicateSpreadId(String),
    InvalidSpread { index: usize, detail: String },
    InvalidContent(String),
}

impl std::fmt::Display for SpreadCatalogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCatalogVersionOrEmpty => formatter.write_str("spread catalog must have a positive version and at least one spread"),
            Self::DuplicateSpreadId(id) => write!(formatter, "spread catalog contains duplicate ID '{id}'"),
            Self::InvalidSpread { index, detail } => write!(formatter, "spread at index {index} is invalid: {detail}"),
            Self::InvalidContent(detail) => write!(formatter, "spread catalog content is invalid: {detail}"),
        }
    }
}

impl std::error::Error for SpreadCatalogError {}

fn is_stable_id(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|part| {
            !part.is_empty()
                && part.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
        })
}

fn is_stable_tag(value: &str) -> bool {
    !value.is_empty()
        && value.split('_').all(|part| {
            !part.is_empty()
                && part.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
        })
}

fn validate_localized(value: &LocalizedText, field: &'static str) -> Result<(), SpreadValidationError> {
    for locale in REQUIRED_LOCALES {
        if value.get(locale).is_none_or(|text| text.trim().is_empty()) {
            return Err(SpreadValidationError::MissingLocalization(field, locale));
        }
    }
    if value.iter().any(|(locale, text)| !is_locale_code(locale) || text.trim().is_empty()) {
        return Err(SpreadValidationError::InvalidLocalization(field));
    }
    Ok(())
}

fn is_locale_code(value: &str) -> bool {
    let mut parts = value.split('-');
    let language = parts.next().unwrap_or_default();
    if language.len() != 2 || !language.chars().all(|character| character.is_ascii_lowercase()) {
        return false;
    }
    match parts.next() {
        None => true,
        Some(region) => region.len() == 2
            && region.chars().all(|character| character.is_ascii_uppercase())
            && parts.next().is_none(),
    }
}

fn validate_layout(
    layout: &SpreadLayout,
    position_ids: &HashSet<&str>,
) -> Result<(), SpreadValidationError> {
    if layout.rows == 0 || layout.columns == 0 || layout.positions.len() != position_ids.len() {
        return Err(SpreadValidationError::InvalidLayout);
    }
    let mut ids = HashSet::with_capacity(layout.positions.len());
    let mut cells = HashSet::with_capacity(layout.positions.len());
    for position in &layout.positions {
        if !position_ids.contains(position.position_id.as_str())
            || !ids.insert(position.position_id.as_str())
            || position.row >= layout.rows
            || position.column >= layout.columns
            || !cells.insert((position.row, position.column))
        {
            return Err(SpreadValidationError::InvalidLayout);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn localized(en: &str, ru: &str, uk: &str) -> LocalizedText {
        [("en".into(), en.into()), ("ru".into(), ru.into()), ("uk".into(), uk.into())].into()
    }

    fn one_position_spread(id: &str) -> SpreadDefinition {
        let position = SpreadPosition {
            id: "theme".into(),
            order: 0,
            name: localized("Theme", "Тема", "Тема"),
            description: localized("A focus", "Фокус", "Фокус"),
            semantic_meaning: localized("Central theme", "Центральная тема", "Центральна тема"),
            interpretation_guidance: localized("Reflect without certainty", "Размышляйте без уверенности", "Розмірковуйте без певності"),
            reading_role: localized("Anchors the reading", "Задаёт основу чтения", "Задає основу читання"),
        };
        SpreadDefinition {
            id: id.into(), version: 1, name: localized("Single card", "Одна карта", "Одна карта"),
            category: SpreadCategory::Reflection,
            tradition_id: None,
            metadata: SpreadMetadata {
                description: localized("One-card reflection", "Размышление по одной карте", "Роздум за однією картою"),
                purpose: localized("Focus a moment", "Сосредоточиться на моменте", "Зосередитися на моменті"),
                suitable_question_categories: vec!["general_reflection".into()], recommended_card_count: 1,
                difficulty: SpreadDifficulty::Beginner, estimated_minutes: 3, usage_recommendation: None,
            },
            card_count: 1, positions: vec![position], relationships: vec![], layout: None,
        }
    }

    #[test]
    fn validates_localized_spread_and_complete_catalog() {
        let spread = one_position_spread("single-card-reflection");
        assert!(spread.validate().is_ok());
        let catalog = SpreadCatalog { version: 1, spreads: vec![spread] };
        assert!(catalog.validate().is_ok());
        assert!(catalog.get("single-card-reflection").is_some());
    }

    #[test]
    fn rejects_duplicate_spread_ids_versions_and_missing_localizations() {
        let spread = one_position_spread("single-card-reflection");
        let duplicate = SpreadCatalog { version: 1, spreads: vec![spread.clone(), spread.clone()] };
        assert_eq!(duplicate.validate(), Err(SpreadCatalogError::DuplicateSpreadId("single-card-reflection".into())));
        let mut invalid = spread.clone();
        invalid.version = 0;
        assert_eq!(invalid.validate(), Err(SpreadValidationError::InvalidVersion));
        let mut invalid_tradition = spread.clone();
        invalid_tradition.tradition_id = Some("RWS".into());
        assert_eq!(invalid_tradition.validate(), Err(SpreadValidationError::InvalidTraditionId));
        let mut missing_locale = spread;
        missing_locale.positions[0].name.remove("uk");
        assert!(matches!(missing_locale.validate(), Err(SpreadValidationError::MissingLocalization("position.name", "uk"))));

        let mut duplicate_position = one_position_spread("duplicate-position-test");
        duplicate_position.card_count = 2;
        duplicate_position.metadata.recommended_card_count = 2;
        let repeated_position = duplicate_position.positions[0].clone();
        duplicate_position.positions.push(repeated_position);
        assert_eq!(duplicate_position.validate(), Err(SpreadValidationError::InvalidPositionId));

        let mut mismatched_count = one_position_spread("count-mismatch-test");
        mismatched_count.card_count = 2;
        assert_eq!(mismatched_count.validate(), Err(SpreadValidationError::PositionCountMismatch));
    }

    #[test]
    fn rejects_bad_order_relationship_and_layout_targets() {
        let mut bad_order = one_position_spread("single-card-reflection");
        bad_order.positions[0].order = 1;
        assert_eq!(bad_order.validate(), Err(SpreadValidationError::InvalidPositionOrder));
        let mut bad_layout = one_position_spread("single-card-reflection");
        bad_layout.layout = Some(SpreadLayout { kind: SpreadLayoutKind::Grid, rows: 1, columns: 1, positions: vec![] });
        assert_eq!(bad_layout.validate(), Err(SpreadValidationError::InvalidLayout));
        let mut bad_relationship = one_position_spread("single-card-reflection");
        bad_relationship.relationships.push(PositionRelationship {
            from_position_id: "missing".into(), to_position_id: "theme".into(),
            kind: PositionRelationshipKind::Clarifies,
            explanation: localized("Clarifies", "Уточняет", "Уточнює"),
        });
        assert_eq!(bad_relationship.validate(), Err(SpreadValidationError::InvalidRelationshipTarget));
        let mut bad_count = one_position_spread("single-card-reflection");
        bad_count.metadata.recommended_card_count = 2;
        assert_eq!(bad_count.validate(), Err(SpreadValidationError::RecommendedCountMismatch));
        let mut blank_extra_locale = one_position_spread("single-card-reflection");
        blank_extra_locale.positions[0].description.insert("fr".into(), " ".into());
        assert_eq!(blank_extra_locale.validate(), Err(SpreadValidationError::InvalidLocalization("position.description")));
    }

    #[test]
    fn loads_catalog_json_and_rejects_malformed_content() {
        let catalog = SpreadCatalog { version: 1, spreads: vec![one_position_spread("single-card-reflection")] };
        let json = serde_json::to_string(&catalog).unwrap();
        assert_eq!(SpreadCatalog::from_json(&json).unwrap(), catalog);
        assert!(matches!(SpreadCatalog::from_json("{}"), Err(SpreadCatalogError::InvalidContent(_))));
    }

    #[test]
    fn bundled_seven_spread_library_has_complete_ordered_positions() {
        let catalog = SpreadCatalog::from_json(include_str!("../../../content/spreads.json")).unwrap();
        let expected = [
            ("single-card-reflection", 1),
            ("situation-obstacle-advice", 3),
            ("past-present-possible-development", 3),
            ("two-paths-reflection", 6),
            ("relationship-reflection", 5),
            ("celtic-cross", 10),
            ("goal-progress", 5),
        ];
        assert_eq!(catalog.spreads.len(), expected.len());
        for (spread, (expected_id, expected_count)) in catalog.spreads.iter().zip(expected) {
            assert_eq!(spread.id, expected_id);
            assert_eq!(spread.card_count, expected_count);
            assert_eq!(spread.positions.len(), expected_count);
            assert!(spread.positions.iter().enumerate().all(|(index, position)| position.order == index));
            assert!(spread.validate().is_ok());
        }
        assert!(catalog.get("goal-progress").unwrap().metadata.suitable_question_categories.contains(&"gaming_progress".into()));
    }
}
