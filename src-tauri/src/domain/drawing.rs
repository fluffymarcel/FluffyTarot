use super::{CardCatalog, CardOrientation, DeckDefinition, DrawnCard, ReadingSnapshot, SpreadDefinition};
use getrandom::fill;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrientationPolicy { pub reversed_percent: u8 }

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DrawError { InvalidCatalog, InvalidDeck, InvalidSpread, InvalidOrientationPolicy, EmptyDeck, InvalidCount, RandomSource, Snapshot }

pub(crate) trait RandomSource { fn fill(&mut self, bytes: &mut [u8]) -> Result<(), DrawError>; }
pub struct OsRandom;
impl RandomSource for OsRandom { fn fill(&mut self, bytes: &mut [u8]) -> Result<(), DrawError> { fill(bytes).map_err(|_| DrawError::RandomSource) } }

pub struct DrawService<R: RandomSource = OsRandom> { random: R }
impl Default for DrawService<OsRandom> { fn default() -> Self { Self { random: OsRandom } } }
impl<R: RandomSource> DrawService<R> {
    pub(crate) fn with_random_source(random: R) -> Self { Self { random } }

    pub fn draw(&mut self, catalog: &CardCatalog, deck: &DeckDefinition, spread: &SpreadDefinition, reading_id: String, orientation: OrientationPolicy) -> Result<ReadingSnapshot, DrawError> {
        catalog.validate().map_err(|_| DrawError::InvalidCatalog)?;
        if deck.card_ids.is_empty() { return Err(DrawError::EmptyDeck); }
        deck.validate(catalog).map_err(|_| DrawError::InvalidDeck)?;
        if spread.card_count == 0 { return Err(DrawError::InvalidCount); }
        spread.validate().map_err(|_| DrawError::InvalidSpread)?;
        if orientation.reversed_percent > 100 { return Err(DrawError::InvalidOrientationPolicy); }
        let count = spread.card_count;
        if count == 0 || count > deck.card_ids.len() { return Err(DrawError::InvalidCount); }
        let mut pool = deck.card_ids.clone();
        for i in (1..pool.len()).rev() {
            let j = self.index(i + 1)?;
            pool.swap(i, j);
        }
        let mut drawn_cards = Vec::with_capacity(count);
        for (index, position) in spread.positions.iter().enumerate() {
            let reversed = self.index(100)? < orientation.reversed_percent as usize;
            drawn_cards.push(DrawnCard { card_id: pool[index].clone(), position_id: position.id.clone(), position_index: index, orientation: if reversed { CardOrientation::Reversed } else { CardOrientation::Upright } });
        }
        let created_at_utc_unix_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).map_err(|_| DrawError::Snapshot)?
            .as_millis().try_into().map_err(|_| DrawError::Snapshot)?;
        let snapshot = ReadingSnapshot { schema_version: 1, reading_id, deck_id: deck.id.clone(), deck_version: deck.version,
            visual_deck: None,
            spread_id: spread.id.clone(), spread_version: spread.version, created_at_utc_unix_ms,
            drawing_algorithm_version: "fisher-yates-rejection-v1".into(), original_question: String::new(), drawn_cards };
        snapshot.validate_for_spread(spread).map_err(|_| DrawError::Snapshot)?;
        Ok(snapshot)
    }

    fn index(&mut self, upper: usize) -> Result<usize, DrawError> {
        let upper = u64::try_from(upper).map_err(|_| DrawError::InvalidCount)?;
        let threshold = upper.wrapping_neg() % upper;
        loop { let mut bytes=[0u8;8]; self.random.fill(&mut bytes)?; let value=u64::from_ne_bytes(bytes); if value >= threshold { return Ok((value % upper) as usize); } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct Sequence(VecDeque<u64>);
    impl RandomSource for Sequence { fn fill(&mut self, bytes: &mut [u8]) -> Result<(), DrawError> {
        let value=self.0.pop_front().unwrap_or(u64::MAX).to_ne_bytes(); bytes.copy_from_slice(&value[..bytes.len()]); Ok(())
    }}
    fn setup(count: usize) -> (CardCatalog, DeckDefinition, SpreadDefinition) {
        let catalog=CardCatalog::standard();
        let deck=DeckDefinition { id:"test-deck".into(), version:1, name:[("en".into(),"Test".into())].into(), creator:"test".into(), tradition:"RWS".into(), card_ids:catalog.cards.iter().map(|c|c.id.clone()).collect(), artwork_refs:Default::default(), artwork_license_ref:None };
        let texts = |en: String, ru: String, uk: String| -> super::super::LocalizedText {
            [("en".into(), en), ("ru".into(), ru), ("uk".into(), uk)].into()
        };
        let positions=(0..count).map(|i| super::super::SpreadPosition { id:format!("p{i}"), order:i,
            name:texts(format!("Position {i}"), format!("Позиция {i}"), format!("Позиція {i}")),
            description:texts("A reading focus".into(), "Фокус чтения".into(), "Фокус читання".into()),
            semantic_meaning:texts("A theme".into(), "Тема".into(), "Тема".into()),
            interpretation_guidance:texts("Reflect in context".into(), "Размышляйте в контексте".into(), "Розмірковуйте в контексті".into()),
            reading_role:texts("Part of the whole".into(), "Часть целого".into(), "Частина цілого".into()) }).collect();
        let spread=SpreadDefinition { id:"test-spread".into(), version:1, name:texts("Test".into(), "Тест".into(), "Тест".into()),
            category:super::super::SpreadCategory::Reflection,
            tradition_id:None,
            metadata:super::super::SpreadMetadata { description:texts("A test spread".into(), "Тестовый расклад".into(), "Тестовий розклад".into()),
                purpose:texts("Test the draw".into(), "Проверка вытягивания".into(), "Перевірка витягування".into()),
                suitable_question_categories:vec!["general_reflection".into()], recommended_card_count:count,
                difficulty:super::super::SpreadDifficulty::Beginner, estimated_minutes:3, usage_recommendation:None },
            card_count:count, positions, relationships:vec![], layout:None };
        (catalog,deck,spread)
    }
    fn service(values: &[u64]) -> DrawService<Sequence> { DrawService::with_random_source(Sequence(values.iter().copied().collect())) }

    #[test] fn draws_requested_unique_known_cards_and_maps_positions() {
        let (c,d,s)=setup(5); let result=service(&[]).draw(&c,&d,&s,"r1".into(),OrientationPolicy{reversed_percent:0}).unwrap();
        assert_eq!(result.drawn_cards.len(),5); assert_eq!(result.drawn_cards.iter().map(|x|x.card_id.clone()).collect::<std::collections::HashSet<_>>().len(),5);
        for (i,card) in result.drawn_cards.iter().enumerate(){ assert!(d.card_ids.contains(&card.card_id)); assert_eq!(card.position_id,s.positions[i].id); assert_eq!(card.orientation,CardOrientation::Upright); }
    }
    #[test] fn orientation_policy_handles_zero_and_one_hundred_percent() {
        let (c,d,s)=setup(2); let a=service(&[]).draw(&c,&d,&s,"a".into(),OrientationPolicy{reversed_percent:0}).unwrap(); assert!(a.drawn_cards.iter().all(|x|x.orientation==CardOrientation::Upright));
        let b=service(&[]).draw(&c,&d,&s,"b".into(),OrientationPolicy{reversed_percent:100}).unwrap(); assert!(b.drawn_cards.iter().all(|x|x.orientation==CardOrientation::Reversed));
    }
    #[test] fn rejects_invalid_requests_and_definitions() {
        let (c,d,s)=setup(1); let mut zero=s.clone(); zero.card_count=0; assert_eq!(service(&[]).draw(&c,&d,&zero,"r".into(),OrientationPolicy{reversed_percent:0}),Err(DrawError::InvalidCount));
        let (c,d,s)=setup(2); assert_eq!(service(&[]).draw(&c,&d,&s,"r".into(),OrientationPolicy{reversed_percent:101}),Err(DrawError::InvalidOrientationPolicy));
        let mut bad=d.clone(); bad.card_ids[1]=bad.card_ids[0].clone(); assert_eq!(service(&[]).draw(&c,&bad,&s,"r".into(),OrientationPolicy{reversed_percent:0}),Err(DrawError::InvalidDeck));
        let mut bad_version=d.clone(); bad_version.version=0; assert_eq!(service(&[]).draw(&c,&bad_version,&s,"r".into(),OrientationPolicy{reversed_percent:0}),Err(DrawError::InvalidDeck));
        let mut bad_spread=s.clone(); bad_spread.positions[0].id.clear(); assert_eq!(service(&[]).draw(&c,&d,&bad_spread,"r".into(),OrientationPolicy{reversed_percent:0}),Err(DrawError::InvalidSpread));
        let mut empty=d.clone(); empty.card_ids.clear(); assert_eq!(service(&[]).draw(&c,&empty,&s,"r".into(),OrientationPolicy{reversed_percent:0}),Err(DrawError::EmptyDeck));
        let mut excessive=s.clone(); excessive.card_count=79; assert_eq!(service(&[]).draw(&c,&d,&excessive,"r".into(),OrientationPolicy{reversed_percent:0}),Err(DrawError::InvalidSpread));
    }
    #[test] fn snapshot_round_trips_without_drawing_again() {
        let (c,d,s)=setup(3); let result=service(&[]).draw(&c,&d,&s,"r".into(),OrientationPolicy{reversed_percent:50}).unwrap();
        let json=serde_json::to_string(&result).unwrap(); let restored:ReadingSnapshot=serde_json::from_str(&json).unwrap(); assert_eq!(result,restored); restored.validate_for_spread(&s).unwrap();
        assert_eq!(restored.schema_version,1); assert_eq!(restored.deck_version,d.version); assert_eq!(restored.spread_version,s.version); assert_eq!(restored.drawing_algorithm_version,"fisher-yates-rejection-v1");
        let mut invalid=restored; invalid.deck_version=0; assert!(invalid.validate_for_spread(&s).is_err());
    }
    #[test] fn bundled_spread_draws_the_declared_order_and_version() {
        let (catalog, deck, _) = setup(1);
        let spreads = super::super::SpreadCatalog::from_json(include_str!("../../../content/spreads.json")).unwrap();
        let spread = spreads.get("situation-obstacle-advice").unwrap();
        let result = service(&[]).draw(&catalog, &deck, spread, "spread-reading".into(), OrientationPolicy { reversed_percent: 0 }).unwrap();
        assert_eq!(result.drawn_cards.len(), 3);
        assert_eq!(result.spread_id, spread.id);
        assert_eq!(result.spread_version, spread.version);
        for (index, drawn) in result.drawn_cards.iter().enumerate() {
            assert_eq!(drawn.position_index, index);
            assert_eq!(drawn.position_id, spread.positions[index].id);
        }
    }

    #[test] fn bounded_sampler_rejects_threshold_values_without_modulo_bias() {
        let threshold=7u64.wrapping_neg()%7; let rng=Sequence([threshold-1,threshold+6].into()); let mut draw=DrawService::with_random_source(rng); assert_eq!(draw.index(7).unwrap(),((threshold+6)%7) as usize);
    }
}
