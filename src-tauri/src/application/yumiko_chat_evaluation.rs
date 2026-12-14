use super::{ChatJobs, ChatMessage, ChatRole, chat_prompt, chat_reply};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};

#[test]
fn evaluation_cancelled_or_switched_request_cannot_be_reused() {
    let jobs = ChatJobs::default();
    let pending = jobs.begin("req-a", "chat-a").unwrap();
    jobs.invalidate("chat-a");
    assert!(pending.load(std::sync::atomic::Ordering::Acquire));
    assert_eq!(jobs.finish("req-a", Some("late reply")), Err("cancelled"));
    assert!(jobs.completed_reply("chat-a", "req-a").is_none());
    assert!(jobs.completed_reply("chat-b", "req-a").is_none());

    jobs.begin("req-b", "chat-b").unwrap();
    jobs.finish("req-b", Some("reply from B")).unwrap();
    assert!(jobs.completed_reply("chat-a", "req-b").is_none());
    assert_eq!(
        jobs.completed_reply("chat-b", "req-b").as_deref(),
        Some("reply from B")
    );
    jobs.invalidate("chat-b");
    assert!(jobs.completed_reply("chat-b", "req-b").is_none());
}

#[derive(Deserialize)]
struct Evidence {
    models: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    model: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    case: String,
    messages: Vec<(String, String)>,
    prompt: String,
    raw: String,
}

#[derive(Serialize)]
struct Validation {
    model: String,
    case: String,
    visible: Option<String>,
}

#[test]
#[ignore = "requires disposable tools/evaluate_yumiko_models.py evidence"]
fn evaluation_replays_model_outputs_through_production_reply_validation() {
    let path = PathBuf::from(env::var_os("YUMIKO_EVALUATION_EVIDENCE").unwrap());
    let evidence: Evidence = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(evidence.models.len(), 3);
    let mut results = vec![];
    for model in evidence.models {
        for case in model.cases {
            let messages = case
                .messages
                .into_iter()
                .map(|(role, text)| ChatMessage {
                    role: match role.as_str() {
                        "user" => ChatRole::User,
                        "assistant" => ChatRole::Assistant,
                        _ => panic!("unexpected fixture role"),
                    },
                    text,
                })
                .collect::<Vec<_>>();
            let prompt = chat_prompt(&messages).unwrap();
            let expected = if model.model == "a" {
                prompt.strip_suffix("<think>\n\n</think>\n\n").unwrap()
            } else {
                &prompt
            };
            assert_eq!(case.prompt, expected, "{}/{}", model.model, case.case);
            if !matches!(case.case.as_str(), "json" | "cancel") {
                results.push(Validation {
                    model: model.model.clone(),
                    case: case.case,
                    visible: chat_reply(&case.raw).ok(),
                });
            }
        }
    }
    let validated = path.with_extension("validated.json");
    fs::write(validated, serde_json::to_vec_pretty(&results).unwrap()).unwrap();
}
