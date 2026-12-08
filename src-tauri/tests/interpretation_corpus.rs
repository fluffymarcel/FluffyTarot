use furry_arcana_lib::domain::{
    analyze_question_with_follow_up, Locale,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    id: String,
    locale: String,
    question: String,
    follow_up_context: Option<String>,
    expected: Expected,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expected {
    context_lens: String,
    intent: String,
    state: String,
    clarification_needed: bool,
}

#[test]
fn deterministic_question_analysis_matches_multilingual_evaluation_corpus() {
    let corpus: Corpus = serde_json::from_str(include_str!("../../benchmarks/interpretation-evaluation-v1.json"))
        .expect("the interpretation evaluation corpus must be valid JSON");

    assert_eq!(corpus.cases.len(), 48, "the development corpus count should remain stable");
    for case in corpus.cases {
        let locale = Locale::parse(&case.locale).expect("the corpus locale must be supported");
        let actual = analyze_question_with_follow_up(
            &case.question,
            case.follow_up_context.as_deref(),
            locale,
            None,
        )
        .unwrap_or_else(|error| panic!("{}: {error}", case.id));
        let serialized = serde_json::to_value(&actual).expect("analysis should serialize for corpus comparison");

        assert_eq!(serialized["contextLens"], case.expected.context_lens, "{} context", case.id);
        assert_eq!(serialized["intent"], case.expected.intent, "{} intent", case.id);
        assert_eq!(serialized["state"], case.expected.state, "{} state", case.id);
        assert_eq!(
            serialized["clarification"].is_null(),
            !case.expected.clarification_needed,
            "{} clarification presence",
            case.id,
        );
        if case.id == "dota-titan-en" {
            assert_eq!(serialized["originalQuestion"].as_str(), Some(case.question.as_str()));
            assert!(!serialized["clarification"].is_null(), "rank progress needs a baseline before a contextual reading");
            assert_eq!(serialized["intent"], "goal_progress");
            assert_eq!(serialized["contextLens"], "goalsCompetition");
            assert!(serialized["unknownUserFacts"].as_array().unwrap().iter().any(|fact| fact == "current rank or MMR"));
            assert!(serialized["unknownUserFacts"].as_array().unwrap().iter().any(|fact| fact == "approximate games played per week"));
            assert!(serialized["assumptions"].as_array().unwrap().is_empty());
            assert!(serialized["goalContext"].is_null(), "analysis must not invent game-specific progress facts");
        }
    }
}
