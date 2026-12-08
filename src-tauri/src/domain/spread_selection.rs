use super::{SpreadCatalog, SpreadCatalogError, SpreadDifficulty};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpreadSelectionCriteria {
    /// Open-ended tags supplied by an upper layer; this service does not classify questions.
    pub question_categories: Vec<String>,
    pub preferred_difficulty: Option<SpreadDifficulty>,
    pub maximum_card_count: Option<usize>,
    pub available_minutes: Option<u8>,
    /// Explicit user choice takes precedence over recommendation filters.
    pub user_selected_spread_id: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpreadRecommendationReason {
    QuestionCategoryMatch,
    PreferredDifficultyMatch,
    WithinTimeAvailable,
    WithinCardCountPreference,
    UserSelected,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpreadRecommendation {
    pub spread_id: String,
    pub score: u8,
    pub reasons: Vec<SpreadRecommendationReason>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpreadSelectionError {
    InvalidCatalog(String),
    UnknownUserSelectedSpread(String),
    NoMatchingSpread,
}

impl std::fmt::Display for SpreadSelectionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCatalog(detail) => write!(formatter, "cannot recommend from invalid spread catalog: {detail}"),
            Self::UnknownUserSelectedSpread(id) => write!(formatter, "user-selected spread '{id}' does not exist"),
            Self::NoMatchingSpread => formatter.write_str("no spread matches the selected limits and question categories"),
        }
    }
}

impl std::error::Error for SpreadSelectionError {}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpreadSelectionService;

impl SpreadSelectionService {
    pub fn recommend(
        &self,
        catalog: &SpreadCatalog,
        criteria: &SpreadSelectionCriteria,
    ) -> Result<Vec<SpreadRecommendation>, SpreadSelectionError> {
        catalog.validate().map_err(map_catalog_error)?;

        if let Some(selected_id) = &criteria.user_selected_spread_id {
            if catalog.get(selected_id).is_none() {
                return Err(SpreadSelectionError::UnknownUserSelectedSpread(selected_id.clone()));
            }
            return Ok(vec![SpreadRecommendation {
                spread_id: selected_id.clone(),
                score: u8::MAX,
                reasons: vec![SpreadRecommendationReason::UserSelected],
            }]);
        }

        let mut recommendations = Vec::new();
        for spread in &catalog.spreads {
            if criteria.maximum_card_count.is_some_and(|limit| spread.card_count > limit)
                || criteria.available_minutes.is_some_and(|minutes| spread.metadata.estimated_minutes > minutes)
            {
                continue;
            }

            let category_match = criteria.question_categories.is_empty()
                || criteria.question_categories.iter().any(|category| {
                    spread.metadata.suitable_question_categories.iter().any(|tag| tag == category)
                });
            if !category_match {
                continue;
            }

            let mut score = 0;
            let mut reasons = Vec::new();
            if !criteria.question_categories.is_empty() {
                score += 4;
                reasons.push(SpreadRecommendationReason::QuestionCategoryMatch);
            }
            // Prefer a spread designed for an explicit goal over broad spreads that
            // happen to share a secondary tag such as personal_growth.
            if criteria.question_categories.iter().any(|category| category == "goals")
                && spread.metadata.suitable_question_categories.iter().any(|tag| tag == "goals")
            {
                score += 2;
            }
            if criteria.question_categories.iter().any(|category| category == "gaming_progress")
                && spread.metadata.suitable_question_categories.iter().any(|tag| tag == "gaming_progress")
            {
                score += 3;
            }
            if criteria.preferred_difficulty == Some(spread.metadata.difficulty) {
                score += 2;
                reasons.push(SpreadRecommendationReason::PreferredDifficultyMatch);
            }
            if criteria.available_minutes.is_some() {
                reasons.push(SpreadRecommendationReason::WithinTimeAvailable);
            }
            if criteria.maximum_card_count.is_some() {
                reasons.push(SpreadRecommendationReason::WithinCardCountPreference);
            }
            recommendations.push(SpreadRecommendation { spread_id: spread.id.clone(), score, reasons });
        }

        if recommendations.is_empty() {
            return Err(SpreadSelectionError::NoMatchingSpread);
        }
        recommendations.sort_by(|left, right| {
            right.score.cmp(&left.score).then_with(|| left.spread_id.cmp(&right.spread_id))
        });
        Ok(recommendations)
    }
}

fn map_catalog_error(error: SpreadCatalogError) -> SpreadSelectionError {
    SpreadSelectionError::InvalidCatalog(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::spreads::{SpreadCategory, SpreadMetadata, SpreadPosition};
    use crate::domain::LocalizedText;

    fn localized(en: &str, ru: &str, uk: &str) -> LocalizedText {
        [("en".into(), en.into()), ("ru".into(), ru.into()), ("uk".into(), uk.into())].into()
    }

    fn spread(id: &str, tag: &str, difficulty: SpreadDifficulty, count: usize, minutes: u8) -> crate::domain::SpreadDefinition {
        let positions = (0..count).map(|index| SpreadPosition {
            id: format!("position-{index}"), order: index,
            name: localized("Position", "Позиция", "Позиція"),
            description: localized("What is here", "Что здесь", "Що тут"),
            semantic_meaning: localized("A theme", "Тема", "Тема"),
            interpretation_guidance: localized("Reflect", "Размышляйте", "Розмірковуйте"),
            reading_role: localized("Part of the reading", "Часть чтения", "Частина читання"),
        }).collect::<Vec<_>>();
        crate::domain::SpreadDefinition {
            id: id.into(), version: 1, name: localized("Spread", "Расклад", "Розклад"), category: SpreadCategory::Reflection, tradition_id: None,
            metadata: SpreadMetadata {
                description: localized("Description", "Описание", "Опис"), purpose: localized("Purpose", "Цель", "Мета"),
                suitable_question_categories: vec![tag.into()], recommended_card_count: count,
                difficulty, estimated_minutes: minutes, usage_recommendation: None,
            }, card_count: count, positions, relationships: vec![], layout: None,
        }
    }

    fn catalog() -> SpreadCatalog {
        SpreadCatalog { version: 1, spreads: vec![
            spread("single-card-reflection", "general_reflection", SpreadDifficulty::Beginner, 1, 3),
            spread("relationship-five-card", "relationships", SpreadDifficulty::Intermediate, 5, 8),
            spread("two-paths", "decision_making", SpreadDifficulty::Advanced, 6, 12),
        ] }
    }

    #[test]
    fn filters_and_ranks_matches_deterministically() {
        let result = SpreadSelectionService.recommend(&catalog(), &SpreadSelectionCriteria {
            question_categories: vec!["relationships".into()], preferred_difficulty: Some(SpreadDifficulty::Intermediate),
            maximum_card_count: Some(5), available_minutes: Some(8), user_selected_spread_id: None,
        }).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].spread_id, "relationship-five-card");
        assert_eq!(result[0].score, 6);
    }

    #[test]
    fn explicit_user_choice_overrides_automatic_filters() {
        let result = SpreadSelectionService.recommend(&catalog(), &SpreadSelectionCriteria {
            question_categories: vec!["relationships".into()], preferred_difficulty: None,
            maximum_card_count: Some(1), available_minutes: Some(1), user_selected_spread_id: Some("two-paths".into()),
        }).unwrap();
        assert_eq!(result[0].spread_id, "two-paths");
        assert_eq!(result[0].reasons, vec![SpreadRecommendationReason::UserSelected]);
    }

    #[test]
    fn rejects_unknown_overrides_and_empty_matches() {
        let unknown = SpreadSelectionCriteria { user_selected_spread_id: Some("missing".into()), ..Default::default() };
        assert_eq!(SpreadSelectionService.recommend(&catalog(), &unknown), Err(SpreadSelectionError::UnknownUserSelectedSpread("missing".into())));
        let impossible = SpreadSelectionCriteria { question_categories: vec!["unknown".into()], ..Default::default() };
        assert_eq!(SpreadSelectionService.recommend(&catalog(), &impossible), Err(SpreadSelectionError::NoMatchingSpread));
    }
}
