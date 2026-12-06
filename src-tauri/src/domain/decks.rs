use super::cards::{CardCatalog, CardId, CardValidationError, LocalizedText};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckDefinition {
    pub id: String,
    pub version: u32,
    pub name: LocalizedText,
    pub creator: String,
    pub tradition: String,
    pub card_ids: Vec<CardId>,
    pub artwork_refs: BTreeMap<CardId, String>,
    pub artwork_license_ref: Option<String>,
}

impl DeckDefinition {
    pub fn validate(&self, catalog: &CardCatalog) -> Result<(), DeckValidationError> {
        catalog.validate().map_err(DeckValidationError::InvalidCardCatalog)?;
        if !is_stable_id(&self.id)
            || self.version == 0
            || self.name.get("en").is_none_or(String::is_empty)
            || self.creator.trim().is_empty()
            || self.tradition.trim().is_empty()
        {
            return Err(DeckValidationError::MissingIdentity);
        }

        if self.card_ids.len() != CardCatalog::CARD_COUNT {
            return Err(DeckValidationError::IncompleteCardSet);
        }

        let known: HashSet<CardId> = catalog.cards.iter().map(|card| card.id.clone()).collect();
        let mut assigned = HashSet::with_capacity(self.card_ids.len());
        for card_id in &self.card_ids {
            if !known.contains(card_id) {
                return Err(DeckValidationError::UnknownCard(card_id.clone()));
            }
            if !assigned.insert(card_id.clone()) {
                return Err(DeckValidationError::DuplicateCard(card_id.clone()));
            }
        }

        if assigned.len() != known.len() || known.iter().any(|card_id| !assigned.contains(card_id)) {
            return Err(DeckValidationError::IncompleteCardSet);
        }

        for (card_id, artwork_ref) in &self.artwork_refs {
            if !known.contains(card_id) || artwork_ref.trim().is_empty() {
                return Err(DeckValidationError::InvalidArtworkReference(card_id.clone()));
            }
        }
        if !self.artwork_refs.is_empty() && self.artwork_license_ref.as_deref().is_none_or(str::is_empty) {
            return Err(DeckValidationError::ArtworkLicenseRequired);
        }

        Ok(())
    }
}

fn is_stable_id(value: &str) -> bool {
    value.split('-').all(|part| {
        !part.is_empty()
            && part.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeckValidationError {
    InvalidCardCatalog(CardValidationError),
    MissingIdentity,
    IncompleteCardSet,
    DuplicateCard(CardId),
    UnknownCard(CardId),
    InvalidArtworkReference(CardId),
    ArtworkLicenseRequired,
}

impl std::fmt::Display for DeckValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCardCatalog(error) => write!(formatter, "card catalog is invalid: {error}"),
            Self::MissingIdentity => formatter.write_str("deck needs a stable ID, English name, creator, and tradition"),
            Self::IncompleteCardSet => formatter.write_str("deck must reference every card in the 78-card catalog exactly once"),
            Self::DuplicateCard(card_id) => write!(formatter, "deck contains card '{}' more than once", card_id.as_str()),
            Self::UnknownCard(card_id) => write!(formatter, "deck references unknown card '{}'", card_id.as_str()),
            Self::InvalidArtworkReference(card_id) => write!(formatter, "deck has an invalid artwork reference for '{}'", card_id.as_str()),
            Self::ArtworkLicenseRequired => formatter.write_str("deck artwork requires a recorded license reference"),
        }
    }
}

impl std::error::Error for DeckValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete_deck(catalog: &CardCatalog) -> DeckDefinition {
        DeckDefinition {
            id: "rws-foundation".into(),
            version: 1,
            name: [("en".into(), "Rider–Waite–Smith".into())].into(),
            creator: "Public-domain tradition reference; card art not included".into(),
            tradition: "Rider-Waite-Smith".into(),
            card_ids: catalog.cards.iter().map(|card| card.id.clone()).collect(),
            artwork_refs: BTreeMap::new(),
            artwork_license_ref: None,
        }
    }

    #[test]
    fn deck_must_reference_the_complete_card_catalog() {
        let catalog = CardCatalog::standard();
        let mut deck = complete_deck(&catalog);
        assert!(deck.validate(&catalog).is_ok());
        deck.card_ids.pop();
        assert_eq!(deck.validate(&catalog), Err(DeckValidationError::IncompleteCardSet));
    }

    #[test]
    fn deck_artwork_requires_a_license_reference() {
        let catalog = CardCatalog::standard();
        let mut deck = complete_deck(&catalog);
        deck.artwork_refs.insert(catalog.cards[0].id.clone(), "art-fool".into());
        assert_eq!(deck.validate(&catalog), Err(DeckValidationError::ArtworkLicenseRequired));
    }
}
