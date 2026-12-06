use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub type LocalizedText = BTreeMap<String, String>;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CardId(String);

impl CardId {
    pub fn new(value: impl Into<String>) -> Result<Self, CardValidationError> {
        let value = value.into();
        let valid = value.split('-').all(|part| {
            !part.is_empty()
                && part.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
        });

        if valid {
            Ok(Self(value))
        } else {
            Err(CardValidationError::InvalidId(value))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CardId {
    type Error = CardValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<CardId> for String {
    fn from(value: CardId) -> Self {
        value.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arcana {
    Major,
    Minor,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Suit {
    Wands,
    Cups,
    Swords,
    Pentacles,
}

impl Suit {
    pub const ALL: [Self; 4] = [Self::Wands, Self::Cups, Self::Swords, Self::Pentacles];

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Wands => "wands",
            Self::Cups => "cups",
            Self::Swords => "swords",
            Self::Pentacles => "pentacles",
        }
    }

    fn localized(self) -> [&'static str; 3] {
        match self {
            Self::Wands => ["Wands", "Жезлов", "Жезлів"],
            Self::Cups => ["Cups", "Кубков", "Кубків"],
            Self::Swords => ["Swords", "Мечей", "Мечів"],
            Self::Pentacles => ["Pentacles", "Пентаклей", "Пентаклів"],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardRank {
    Major,
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Page,
    Knight,
    Queen,
    King,
}

impl CardRank {
    pub const MINOR: [Self; 14] = [
        Self::Ace, Self::Two, Self::Three, Self::Four, Self::Five, Self::Six, Self::Seven,
        Self::Eight, Self::Nine, Self::Ten, Self::Page, Self::Knight, Self::Queen, Self::King,
    ];

    pub const fn order(self) -> Option<u8> {
        match self {
            Self::Major => None,
            Self::Ace => Some(1),
            Self::Two => Some(2),
            Self::Three => Some(3),
            Self::Four => Some(4),
            Self::Five => Some(5),
            Self::Six => Some(6),
            Self::Seven => Some(7),
            Self::Eight => Some(8),
            Self::Nine => Some(9),
            Self::Ten => Some(10),
            Self::Page => Some(11),
            Self::Knight => Some(12),
            Self::Queen => Some(13),
            Self::King => Some(14),
        }
    }

    const fn slug(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Ace => "ace",
            Self::Two => "two",
            Self::Three => "three",
            Self::Four => "four",
            Self::Five => "five",
            Self::Six => "six",
            Self::Seven => "seven",
            Self::Eight => "eight",
            Self::Nine => "nine",
            Self::Ten => "ten",
            Self::Page => "page",
            Self::Knight => "knight",
            Self::Queen => "queen",
            Self::King => "king",
        }
    }

    fn localized(self) -> [&'static str; 3] {
        match self {
            Self::Major => ["Major Arcana", "Старший аркан", "Старший аркан"],
            Self::Ace => ["Ace", "Туз", "Туз"],
            Self::Two => ["Two", "Двойка", "Двійка"],
            Self::Three => ["Three", "Тройка", "Трійка"],
            Self::Four => ["Four", "Четвёрка", "Четвірка"],
            Self::Five => ["Five", "Пятёрка", "П'ятірка"],
            Self::Six => ["Six", "Шестёрка", "Шістка"],
            Self::Seven => ["Seven", "Семёрка", "Сімка"],
            Self::Eight => ["Eight", "Восьмёрка", "Вісімка"],
            Self::Nine => ["Nine", "Девятка", "Дев'ятка"],
            Self::Ten => ["Ten", "Десятка", "Десятка"],
            Self::Page => ["Page", "Паж", "Паж"],
            Self::Knight => ["Knight", "Рыцарь", "Лицар"],
            Self::Queen => ["Queen", "Королева", "Королева"],
            Self::King => ["King", "Король", "Король"],
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TarotCard {
    pub id: CardId,
    pub arcana: Arcana,
    pub suit: Option<Suit>,
    pub rank: CardRank,
    pub order: u8,
    pub name: LocalizedText,
}

impl TarotCard {
    pub fn validate(&self) -> Result<(), CardValidationError> {
        if self.name.values().any(|name| name.trim().is_empty()) || !self.name.contains_key("en") {
            return Err(CardValidationError::MissingLocalizedName(self.id.clone()));
        }

        match (self.arcana, self.suit, self.rank) {
            (Arcana::Major, None, CardRank::Major) if self.order <= 21 => {
                let expected = format!("major-{:02}-{}", self.order, slug(&self.name["en"]));
                if self.id.as_str() != expected {
                    return Err(CardValidationError::InconsistentCard(self.id.clone()));
                }
            }
            (Arcana::Minor, Some(suit), rank) if rank.order() == Some(self.order) => {
                let expected = format!("minor-{}-{}", suit.slug(), rank.slug());
                if self.id.as_str() != expected {
                    return Err(CardValidationError::InconsistentCard(self.id.clone()));
                }
            }
            _ => return Err(CardValidationError::InconsistentCard(self.id.clone())),
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CardCatalog {
    pub cards: Vec<TarotCard>,
}

impl CardCatalog {
    pub const CARD_COUNT: usize = 78;

    pub fn standard() -> Self {
        let mut cards = Vec::with_capacity(Self::CARD_COUNT);
        cards.extend(major_cards());

        for suit in Suit::ALL {
            for rank in CardRank::MINOR {
                cards.push(minor_card(suit, rank));
            }
        }

        Self { cards }
    }

    pub fn validate(&self) -> Result<(), CardValidationError> {
        if self.cards.len() != Self::CARD_COUNT {
            return Err(CardValidationError::WrongCardCount { found: self.cards.len() });
        }

        let mut ids = HashSet::with_capacity(Self::CARD_COUNT);
        let mut majors = [false; 22];
        let mut suits = [0_u8; 4];

        for card in &self.cards {
            card.validate()?;
            if !ids.insert(card.id.clone()) {
                return Err(CardValidationError::DuplicateId(card.id.clone()));
            }

            match (card.arcana, card.suit) {
                (Arcana::Major, None) => {
                    let slot = &mut majors[card.order as usize];
                    if *slot {
                        return Err(CardValidationError::DuplicateMajorOrder(card.order));
                    }
                    *slot = true;
                }
                (Arcana::Minor, Some(suit)) => {
                    let index = Suit::ALL.iter().position(|candidate| *candidate == suit).unwrap();
                    suits[index] += 1;
                }
                _ => return Err(CardValidationError::InconsistentCard(card.id.clone())),
            }
        }

        if majors.iter().any(|present| !present) {
            return Err(CardValidationError::IncompleteMajorArcana);
        }
        if suits.iter().any(|count| *count != 14) {
            return Err(CardValidationError::InvalidSuitDistribution(suits));
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CardValidationError {
    InvalidId(String),
    WrongCardCount { found: usize },
    DuplicateId(CardId),
    DuplicateMajorOrder(u8),
    IncompleteMajorArcana,
    InvalidSuitDistribution([u8; 4]),
    InconsistentCard(CardId),
    MissingLocalizedName(CardId),
}

impl std::fmt::Display for CardValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(value) => write!(formatter, "card ID '{value}' is not a lowercase hyphenated ID"),
            Self::WrongCardCount { found } => write!(formatter, "expected 78 cards, found {found}"),
            Self::DuplicateId(id) => write!(formatter, "duplicate card ID '{}'", id.as_str()),
            Self::DuplicateMajorOrder(order) => write!(formatter, "duplicate Major Arcana order {order}"),
            Self::IncompleteMajorArcana => formatter.write_str("Major Arcana must contain orders 0 through 21"),
            Self::InvalidSuitDistribution(counts) => write!(formatter, "each Minor Arcana suit must contain 14 cards; counts are {counts:?}"),
            Self::InconsistentCard(id) => write!(formatter, "card '{}' has an inconsistent ID, arcana, suit, rank, or order", id.as_str()),
            Self::MissingLocalizedName(id) => write!(formatter, "card '{}' needs a non-empty English name", id.as_str()),
        }
    }
}

impl std::error::Error for CardValidationError {}

fn localized_name(en: &str, ru: &str, uk: &str) -> LocalizedText {
    [("en", en), ("ru", ru), ("uk", uk)]
        .into_iter()
        .map(|(locale, name)| (locale.to_owned(), name.to_owned()))
        .collect()
}

fn slug(value: &str) -> String {
    value.to_ascii_lowercase().replace(' ', "-")
}

fn major_cards() -> Vec<TarotCard> {
    let names = [
        ("the-fool", "The Fool", "Шут", "Блазень"),
        ("the-magician", "The Magician", "Маг", "Маг"),
        ("the-high-priestess", "The High Priestess", "Верховная Жрица", "Верховна Жриця"),
        ("the-empress", "The Empress", "Императрица", "Імператриця"),
        ("the-emperor", "The Emperor", "Император", "Імператор"),
        ("the-hierophant", "The Hierophant", "Иерофант", "Ієрофант"),
        ("the-lovers", "The Lovers", "Влюблённые", "Закохані"),
        ("the-chariot", "The Chariot", "Колесница", "Колісниця"),
        ("strength", "Strength", "Сила", "Сила"),
        ("the-hermit", "The Hermit", "Отшельник", "Самітник"),
        ("wheel-of-fortune", "Wheel of Fortune", "Колесо Фортуны", "Колесо Фортуни"),
        ("justice", "Justice", "Справедливость", "Справедливість"),
        ("the-hanged-man", "The Hanged Man", "Повешенный", "Повішений"),
        ("death", "Death", "Смерть", "Смерть"),
        ("temperance", "Temperance", "Умеренность", "Помірність"),
        ("the-devil", "The Devil", "Дьявол", "Диявол"),
        ("the-tower", "The Tower", "Башня", "Вежа"),
        ("the-star", "The Star", "Звезда", "Зірка"),
        ("the-moon", "The Moon", "Луна", "Місяць"),
        ("the-sun", "The Sun", "Солнце", "Сонце"),
            ("judgment", "Judgment", "Суд", "Страшний суд"),
        ("the-world", "The World", "Мир", "Світ"),
    ];

    names.into_iter().enumerate().map(|(order, (slug, en, ru, uk))| TarotCard {
        id: CardId::new(format!("major-{order:02}-{slug}")).unwrap(),
        arcana: Arcana::Major,
        suit: None,
        rank: CardRank::Major,
        order: order as u8,
        name: localized_name(en, ru, uk),
    }).collect()
}

fn minor_card(suit: Suit, rank: CardRank) -> TarotCard {
    let [suit_en, suit_ru, suit_uk] = suit.localized();
    let [rank_en, rank_ru, rank_uk] = rank.localized();
    let name = localized_name(
        &format!("{rank_en} of {suit_en}"),
        &format!("{rank_ru} {suit_ru}"),
        &format!("{rank_uk} {suit_uk}"),
    );
    let order = rank.order().expect("minor cards have a numbered rank");

    TarotCard {
        id: CardId::new(format!("minor-{}-{}", suit.slug(), rank.slug())).unwrap(),
        arcana: Arcana::Minor,
        suit: Some(suit),
        rank,
        order,
        name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_catalog_has_the_complete_78_card_structure() {
        let catalog = CardCatalog::standard();
        assert_eq!(catalog.cards.len(), 78);
        assert!(catalog.validate().is_ok());
        assert_eq!(catalog.cards.iter().filter(|card| card.arcana == Arcana::Major).count(), 22);
        assert!(Suit::ALL.iter().all(|suit| catalog.cards.iter().filter(|card| card.suit == Some(*suit)).count() == 14));
    }

    #[test]
    fn catalog_rejects_missing_cards() {
        let mut catalog = CardCatalog::standard();
        catalog.cards.pop();
        assert!(matches!(catalog.validate(), Err(CardValidationError::WrongCardCount { found: 77 })));
    }

    #[test]
    fn catalog_rejects_duplicate_ids() {
        let mut catalog = CardCatalog::standard();
        catalog.cards[1] = catalog.cards[0].clone();
        assert!(matches!(catalog.validate(), Err(CardValidationError::DuplicateId(_))));
    }

    #[test]
    fn card_rejects_suit_and_rank_mismatches() {
        let mut card = CardCatalog::standard().cards.remove(22);
        card.suit = Some(Suit::Cups);
        assert!(matches!(card.validate(), Err(CardValidationError::InconsistentCard(_))));
    }
}
