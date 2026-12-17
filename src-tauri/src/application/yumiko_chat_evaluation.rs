use super::{ChatJobs, ChatMessage, ChatRole, chat_prompt, chat_reply};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};

#[test]
fn evaluation_cancelled_or_switched_request_cannot_be_reused() {
    let jobs = std::sync::Arc::new(ChatJobs::default());
    let a = jobs.reserve("req-a", "chat-a").unwrap();
    let pending = jobs.claim(&a, "req-a", "chat-a").unwrap();
    jobs.invalidate("chat-a");
    assert!(pending.cancel.load(std::sync::atomic::Ordering::Acquire));
    assert_eq!(pending.finish(Some("late reply")), Err("cancelled"));
    drop(pending);
    assert!(jobs.completed_reply("chat-a", "req-a").is_none());
    assert!(jobs.completed_reply("chat-b", "req-a").is_none());

    let b = jobs.reserve("req-b", "chat-b").unwrap();
    let pending = jobs.claim(&b, "req-b", "chat-b").unwrap();
    pending.finish(Some("reply from B")).unwrap();
    drop(pending);
    assert!(jobs.completed_reply("chat-a", "req-b").is_none());
    assert_eq!(jobs.completed_reply("chat-b", "req-b").as_deref(), Some("reply from B"));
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


#[test]
fn chat_ownership_a_cancel_before_claim() {
    use std::sync::Arc;
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    jobs.cancel(&a);
    assert!(jobs.claim(&a, "a", "chat").is_err());
    assert!(jobs.state.lock().unwrap().active.is_none());
}

#[test]
fn chat_ownership_b_cancel_after_claim_before_inference() {
    use std::sync::{Arc, Barrier, atomic::Ordering};
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    let owner = jobs.claim(&a, "a", "chat").unwrap();
    let gate = Arc::new(Barrier::new(2));
    let worker_gate = gate.clone();
    let worker = std::thread::spawn(move || {
        worker_gate.wait();
        worker_gate.wait();
        let invoked = std::sync::atomic::AtomicBool::new(false);
        let result = owner.run_if_active(|| {
            invoked.store(true, Ordering::Release);
            Ok(())
        });
        result == Err("cancelled") && !invoked.load(Ordering::Acquire)
    });
    gate.wait();
    jobs.cancel(&a);
    gate.wait();
    assert!(worker.join().unwrap());
    assert!(jobs.state.lock().unwrap().active.is_none());
}

#[test]
fn chat_ownership_c_stale_cancel_and_cleanup_do_not_touch_new_owner() {
    use std::sync::{Arc, atomic::Ordering};
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    let old = jobs.claim(&a, "a", "chat").unwrap();
    jobs.cancel(&a);
    drop(old);
    let b = jobs.reserve("b", "chat").unwrap();
    let owner = jobs.claim(&b, "b", "chat").unwrap();
    jobs.cancel(&a);
    assert!(!owner.cancel.load(Ordering::Acquire));
    owner.finish(Some("reply")).unwrap();
    drop(owner);
    jobs.cancel(&a);
    assert_eq!(jobs.completed_reply("chat", "b").as_deref(), Some("reply"));
}

#[test]
fn chat_ownership_d_retry_gets_a_new_operation() {
    use std::sync::Arc;
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    jobs.cancel(&a);
    jobs.cancel(&a);
    let b = jobs.reserve("b", "chat").unwrap();
    assert_ne!(a, b);
    assert!(jobs.claim(&a, "a", "chat").is_err());
    let owner = jobs.claim(&b, "b", "chat").unwrap();
    owner.finish(Some("ok")).unwrap();
    drop(owner);
    assert_eq!(jobs.completed_reply("chat", "b").as_deref(), Some("ok"));
}

#[test]
fn chat_ownership_i_panic_releases_claim() {
    use std::{sync::Arc, panic::{catch_unwind, AssertUnwindSafe}};
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let _owner = jobs.claim(&a, "a", "chat").unwrap();
        panic!("controlled chat worker panic");
    }));
    assert!(outcome.is_err());
    assert!(jobs.state.lock().unwrap().active.is_none());
}

#[test]
fn chat_ownership_j_retry_after_panic() {
    use std::{sync::Arc, panic::{catch_unwind, AssertUnwindSafe}};
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| {
        let _owner = jobs.claim(&a, "a", "chat").unwrap();
        panic!("controlled worker panic");
    })).is_err());
    let b = jobs.reserve("b", "chat").unwrap();
    jobs.cancel(&a);
    let owner = jobs.claim(&b, "b", "chat").unwrap();
    owner.finish(Some("retry")).unwrap();
    drop(owner);
    assert_eq!(jobs.completed_reply("chat", "b").as_deref(), Some("retry"));
}

#[test]
fn chat_ownership_k_cleanup_recovers_poisoned_state() {
    use std::{sync::Arc, panic::{catch_unwind, AssertUnwindSafe}};
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a", "chat").unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| {
        let _owner = jobs.claim(&a, "a", "chat").unwrap();
        let _state = jobs.state.lock().unwrap();
        panic!("controlled failure while state is locked");
    })).is_err());
    let b = jobs.reserve("b", "chat").unwrap();
    let owner = jobs.claim(&b, "b", "chat").unwrap();
    owner.finish(Some("ok")).unwrap();
    drop(owner);
    assert_eq!(jobs.completed_reply("chat", "b").as_deref(), Some("ok"));
}


#[test]
fn chat_abandonment_unclaimed_offers_are_replaceable_but_workers_are_not() {
    use std::sync::Arc;
    let jobs = Arc::new(ChatJobs::default());
    let a = jobs.reserve("a","chat").unwrap();
    // The reservation response is lost; no worker is created.
    let b = jobs.reserve("b","chat").unwrap();
    assert!(jobs.claim(&a,"a","chat").is_err());
    jobs.cancel(&a);
    let owner = jobs.claim(&b,"b","chat").unwrap();
    assert!(jobs.reserve("c","chat").is_err());
    jobs.cancel(&a);
    owner.finish(Some("ok")).unwrap();
    drop(owner);
    assert_eq!(jobs.completed_reply("chat","b").as_deref(),Some("ok"));
}

#[test]
fn chat_abandonment_cancel_setup_failure_and_panic_allow_retry() {
    use std::{sync::Arc,panic::{catch_unwind,AssertUnwindSafe}};
    let jobs = Arc::new(ChatJobs::default());
    let a=jobs.reserve("a","chat").unwrap();
    jobs.cancel(&a); jobs.cancel(&a);
    let b=jobs.reserve("b","chat").unwrap();
    // Failed setup before claim leaves only a replaceable offer.
    assert!(jobs.claim(&b,"wrong","chat").is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| { panic!("controlled setup failure") })).is_err());
    let c=jobs.reserve("c","chat").unwrap();
    jobs.cancel(&b);
    let owner=jobs.claim(&c,"c","chat").unwrap();
    drop(owner); // Worker dropped before executing inference.
    let d=jobs.reserve("d","chat").unwrap();
    let owner=jobs.claim(&d,"d","chat").unwrap();
    owner.finish(Some("retry")).unwrap();
}
