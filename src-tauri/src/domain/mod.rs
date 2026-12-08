pub mod cards;
pub mod decks;
pub mod readings;
pub mod drawing;
pub mod spreads;
pub mod spread_selection;
pub mod knowledge;
pub mod question_analysis;
pub mod interpretation;

pub use cards::{Arcana, CardCatalog, CardId, CardRank, CardValidationError, LocalizedText, Suit, TarotCard};
pub use decks::{DeckDefinition, DeckValidationError};
pub use readings::{CardOrientation, DrawnCard, ReadingSnapshot, VisualDeckIdentity};
pub use spreads::{PositionRelationship, PositionRelationshipKind, SpreadCatalog, SpreadCatalogError, SpreadCategory, SpreadDefinition, SpreadDifficulty, SpreadLayout, SpreadLayoutKind, SpreadLayoutPosition, SpreadMetadata, SpreadPosition, SpreadValidationError};
pub use spread_selection::{SpreadRecommendation, SpreadRecommendationReason, SpreadSelectionCriteria, SpreadSelectionError, SpreadSelectionService};
pub use question_analysis::{analyze_question, analyze_question_with_follow_up, analyze_question_with_follow_up_and_skip, recommend_spreads, ClassificationConfidence, ContextLens, ContextSource, Locale, QuestionAnalysis, QuestionAnalysisError, QuestionCue, QuestionDomain, QuestionIntent, QuestionRisk, QuestionState, SpreadOrchestrationError};
pub use interpretation::{interpret_reading, InterpretationError, InterpretationOutcome, ReadingInterpretation, PositionInterpretation, EvidenceReference, RelationshipInterpretation, RuntimeObservation};
