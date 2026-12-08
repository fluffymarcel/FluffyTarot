use super::cards::CardId;
use super::spreads::SpreadDefinition;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardOrientation {
    Upright,
    Reversed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawnCard {
    pub card_id: CardId,
    pub position_id: String,
    pub position_index: usize,
    pub orientation: CardOrientation,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingSnapshot {
    pub schema_version: u32,
    pub reading_id: String,
    pub deck_id: String,
    pub deck_version: u32,
    /// Optional visual preference metadata; absent on snapshots created before deck selection.
    #[serde(default = "legacy_visual_deck")]
    pub visual_deck: Option<VisualDeckIdentity>,
    pub spread_id: String,
    pub spread_version: u32,
    pub created_at_utc_unix_ms: u64,
    pub drawing_algorithm_version: String,
    pub original_question: String,
    pub drawn_cards: Vec<DrawnCard>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualDeckIdentity {
    pub id: String,
    pub version: u32,
}

fn legacy_visual_deck() -> Option<VisualDeckIdentity> {
    Some(VisualDeckIdentity { id: "heartspun_tarot".into(), version: 1 })
}

impl ReadingSnapshot {
    pub fn validate(&self, expected_card_count: usize) -> Result<(), ReadingValidationError> {
        if self.reading_id.trim().is_empty()
            || self.deck_id.trim().is_empty()
            || self.spread_id.trim().is_empty()
            || self.schema_version != 1
            || self.deck_version == 0
            || self.spread_version == 0
            || self.drawing_algorithm_version.trim().is_empty()
            || self.visual_deck.as_ref().is_some_and(|deck| deck.id.trim().is_empty() || deck.version == 0)
        {
            return Err(ReadingValidationError::MissingIdentity);
        }
        if self.drawn_cards.len() != expected_card_count {
            return Err(ReadingValidationError::CardCountMismatch);
        }

        let mut cards = HashSet::with_capacity(self.drawn_cards.len());
        let mut positions = HashSet::with_capacity(self.drawn_cards.len());
        let mut indexes = HashSet::with_capacity(self.drawn_cards.len());
        for drawn in &self.drawn_cards {
            if drawn.position_id.trim().is_empty()
                || drawn.position_index >= expected_card_count
                || !cards.insert(drawn.card_id.clone())
                || !positions.insert(drawn.position_id.as_str())
                || !indexes.insert(drawn.position_index)
            {
                return Err(ReadingValidationError::DuplicateCardOrPosition);
            }
        }
        Ok(())
    }

    pub fn validate_for_spread(&self, spread: &SpreadDefinition) -> Result<(), ReadingValidationError> {
        spread.validate().map_err(|_| ReadingValidationError::SpreadMismatch)?;
        if self.spread_id != spread.id || self.spread_version != spread.version || self.validate(spread.card_count).is_err() {
            return Err(ReadingValidationError::SpreadMismatch);
        }
        for (index, drawn) in self.drawn_cards.iter().enumerate() {
            if drawn.position_index != index || spread.positions[index].id != drawn.position_id {
                return Err(ReadingValidationError::SpreadMismatch);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadingValidationError {
    MissingIdentity,
    CardCountMismatch,
    DuplicateCardOrPosition,
    SpreadMismatch,
}

impl std::fmt::Display for ReadingValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::MissingIdentity => "reading needs a reading, deck, and spread ID",
            Self::CardCountMismatch => "reading card count does not match its spread",
            Self::DuplicateCardOrPosition => "reading contains a repeated card or spread position",
            Self::SpreadMismatch => "reading positions do not match the selected spread",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ReadingValidationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{SpreadCategory, SpreadDefinition, SpreadDifficulty, SpreadMetadata, SpreadPosition};

    fn localized(en: &str, ru: &str, uk: &str) -> std::collections::BTreeMap<String, String> {
        [("en".into(), en.into()), ("ru".into(), ru.into()), ("uk".into(), uk.into())].into()
    }

    fn spread(version: u32) -> SpreadDefinition {
        SpreadDefinition {
            id: "test-spread".into(),
            version,
            name: localized("Test spread", "Тестовый расклад", "Тестовий розклад"),
            category: SpreadCategory::Reflection,
            tradition_id: None,
            metadata: SpreadMetadata {
                description: localized("A test", "Тест", "Тест"),
                purpose: localized("Check mapping", "Проверить связь", "Перевірити зв'язок"),
                suitable_question_categories: vec!["general_reflection".into()],
                recommended_card_count: 1,
                difficulty: SpreadDifficulty::Beginner,
                estimated_minutes: 3,
                usage_recommendation: None,
            },
            card_count: 1,
            positions: vec![SpreadPosition {
                id: "central-theme".into(),
                order: 0,
                name: localized("Central theme", "Главная тема", "Головна тема"),
                description: localized("A focus", "Фокус", "Фокус"),
                semantic_meaning: localized("A theme", "Тема", "Тема"),
                interpretation_guidance: localized("Reflect", "Размышляйте", "Розмірковуйте"),
                reading_role: localized("Anchors the reading", "Основа расклада", "Основа розкладу"),
            }],
            relationships: vec![],
            layout: None,
        }
    }

    fn snapshot() -> ReadingSnapshot {
        ReadingSnapshot {
            schema_version: 1,
            reading_id: "reading-1".into(),
            deck_id: "standard-deck".into(),
            deck_version: 1,
            visual_deck: None,
            spread_id: "test-spread".into(),
            spread_version: 2,
            created_at_utc_unix_ms: 1,
            drawing_algorithm_version: "fisher-yates-rejection-v1".into(),
            original_question: String::new(),
            drawn_cards: vec![DrawnCard {
                card_id: CardId::new("major-00-the-fool").unwrap(),
                position_id: "central-theme".into(),
                position_index: 0,
                orientation: CardOrientation::Upright,
            }],
        }
    }

    #[test]
    fn snapshot_requires_the_exact_spread_version_and_position_mapping() {
        let saved = snapshot();
        assert!(saved.validate_for_spread(&spread(2)).is_ok());
        assert_eq!(saved.validate_for_spread(&spread(1)), Err(ReadingValidationError::SpreadMismatch));

        let mut wrong_position = saved;
        wrong_position.drawn_cards[0].position_id = "other-position".into();
        assert_eq!(wrong_position.validate_for_spread(&spread(2)), Err(ReadingValidationError::SpreadMismatch));
    }

    #[test]
    fn visual_deck_metadata_round_trips_and_legacy_snapshots_remain_readable() {
        let mut saved = snapshot();
        saved.visual_deck = Some(VisualDeckIdentity { id: "heartspun_tarot".into(), version: 1 });
        let serialized = serde_json::to_value(&saved).unwrap();
        let restored: ReadingSnapshot = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(restored, saved);

        let mut legacy = serialized;
        legacy.as_object_mut().unwrap().remove("visualDeck");
        let restored_legacy: ReadingSnapshot = serde_json::from_value(legacy).unwrap();
        assert_eq!(restored_legacy.visual_deck, legacy_visual_deck());
    }
}
