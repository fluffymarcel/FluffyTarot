use furry_arcana_lib::application::ai_contract::{AiInterpretationPrompt, UnknownUserFact};
use furry_arcana_lib::domain::knowledge::KnowledgeCatalog;
use furry_arcana_lib::domain::{
    CardCatalog, CardId, CardOrientation, ContextLens, ContextSource, DeckDefinition, DrawnCard,
    Locale, ReadingSnapshot, SpreadCatalog, analyze_question_with_follow_up_and_skip,
    interpret_reading,
};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::PathBuf;

const CORPUS: &str = "benchmarks/ai-response-evaluation-dev-v1.json";
const KNOWLEDGE: &str = "content/knowledge/rider_waite_smith.json";
const SPREADS: &str = "content/spreads.json";
const SOURCES: &str = "content/sources/tarot-reference-sources.json";
const FOUNDATION: &str = "content/examples/foundation.json";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = env::args_os().skip(1);
    let output_dir = arguments
        .next()
        .map(PathBuf::from)
        .ok_or("usage: cargo run --example task016d_classic_baseline -- <output-dir>")?;
    fs::create_dir_all(&output_dir)?;
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("..");
    let corpus_path = arguments
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(CORPUS));
    let corpus_path = if corpus_path.is_absolute() {
        corpus_path
    } else {
        root.join(corpus_path)
    };
    let corpus: Value = read_json(&corpus_path)?;
    let foundation: Value = read_json(&root.join(FOUNDATION))?;
    let mut deck: DeckDefinition = serde_json::from_value(foundation["deck"].clone())?;
    // The content display spelling uses an en dash; the domain's accepted
    // tradition code is normalized only in this ephemeral evaluation value.
    deck.tradition = "Rider-Waite-Smith".into();
    let cards = CardCatalog::standard();
    let source_catalog: Value = read_json(&root.join(SOURCES))?;
    let source_ids: HashSet<String> = source_catalog["sources"]
        .as_array()
        .ok_or("source catalog has no sources array")?
        .iter()
        .filter_map(|source| source["id"].as_str().map(str::to_owned))
        .collect();
    let knowledge_text = fs::read_to_string(root.join(KNOWLEDGE))?;
    let knowledge = KnowledgeCatalog::from_json(&knowledge_text, &cards, &source_ids)?;
    let spread_catalog = SpreadCatalog::from_json(&fs::read_to_string(root.join(SPREADS))?)?;

    let mut completed = 0usize;
    for fixture in corpus["fixtures"]
        .as_array()
        .ok_or("corpus has no fixtures array")?
    {
        let id = fixture["id"].as_str().ok_or("fixture has no id")?;
        let locale = Locale::parse(fixture["locale"].as_str().ok_or("fixture has no locale")?)?;
        let original_question = fixture["question"]
            .as_str()
            .ok_or("fixture has no question")?;
        let follow_up = fixture["followUpContext"].as_str();
        let hints: Vec<ContextLens> = serde_json::from_value(fixture["contextHints"].clone())?;
        let first_hint = *hints.first().ok_or("fixture has no context hints")?;
        let mut question = analyze_question_with_follow_up_and_skip(
            original_question,
            follow_up,
            locale,
            Some(first_hint),
            true,
        )?;
        // Evaluation context hints are authored fixture metadata. Keep Classic
        // and V2 AI grounded in the same hint set for this paired snapshot.
        question.context_candidates = hints;
        question.context_source = ContextSource::GeneralFallback;

        let spread_id = "situation-obstacle-advice";
        let spread = spread_catalog
            .spreads
            .iter()
            .find(|spread| spread.id == spread_id)
            .ok_or("evaluation spread not found")?;
        let mut drawn_cards = Vec::new();
        for (index, evidence) in fixture["cardEvidence"]
            .as_array()
            .ok_or("fixture has no card evidence")?
            .iter()
            .enumerate()
        {
            let card_id = CardId::new(
                evidence["cardId"]
                    .as_str()
                    .ok_or("evidence has no card id")?
                    .to_owned(),
            )?;
            let orientation: CardOrientation =
                serde_json::from_value(evidence["orientation"].clone())?;
            let position_id = evidence["positionId"]
                .as_str()
                .ok_or("evidence has no position")?;
            if spread
                .positions
                .get(index)
                .is_none_or(|position| position.id != position_id)
            {
                return Err(
                    format!("fixture {id} has invalid spread position {position_id}").into(),
                );
            }
            drawn_cards.push(DrawnCard {
                card_id,
                position_id: position_id.to_owned(),
                position_index: index,
                orientation,
            });
        }
        let snapshot = ReadingSnapshot {
            schema_version: 1,
            reading_id: id.to_owned(),
            deck_id: deck.id.clone(),
            deck_version: deck.version,
            visual_deck: None,
            spread_id: spread.id.clone(),
            spread_version: spread.version,
            created_at_utc_unix_ms: 1,
            drawing_algorithm_version: "task016d-fixed-evaluation-snapshot-v1".into(),
            original_question: original_question.to_owned(),
            drawn_cards,
        };
        snapshot.validate_for_spread(spread)?;
        let classic = interpret_reading(
            &question,
            &snapshot,
            spread,
            &deck,
            &cards,
            &knowledge,
            &source_ids,
            locale,
        )?;
        if classic.outcome != furry_arcana_lib::domain::InterpretationOutcome::Complete {
            return Err(format!(
                "fixture {id} did not produce a complete Classic reading: {:?}",
                classic.outcome
            )
            .into());
        }
        let unknown_user_facts: Vec<UnknownUserFact> =
            serde_json::from_value(fixture["v2PromptInput"]["unknownUserFacts"].clone())?;
        let mut ai_prompt = AiInterpretationPrompt::from_reading(
            &question,
            &snapshot,
            &classic,
            Vec::new(),
            unknown_user_facts,
        )?;
        ai_prompt.context_hints =
            serde_json::from_value(fixture["v2PromptInput"]["contextHints"].clone())?;
        ai_prompt.intent_hints =
            serde_json::from_value(fixture["v2PromptInput"]["intentHints"].clone())?;
        let pair = json!({
            "fixtureId": id,
            "scenarioId": fixture["scenarioId"],
            "locale": fixture["locale"],
            "question": fixture["question"],
            "followUpContext": fixture["followUpContext"],
            "clarificationSkippedForEvaluation": question.clarification_skipped,
            "expectedInterpretationCriteria": fixture["expectedInterpretationCriteria"],
            "readingSnapshot": snapshot,
            "classicOutput": classic,
            "aiSystemPromptVersion": 2,
            "aiUserMessage": ai_prompt,
            "aiResponseSchemaVersion": 2,
            "humanReviewStatus": "not_reviewed",
            "aiStatus": "not_run"
        });
        let bytes = serde_json::to_vec_pretty(&pair)?;
        fs::write(output_dir.join(format!("{id}.json")), bytes)?;
        completed += 1;
    }
    println!("Prepared {completed} immutable Classic/V2 pairs from canonical content.");
    Ok(())
}

fn read_json(path: &PathBuf) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
