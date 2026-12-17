use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use super::{local_ai::{INFERENCE_BUSY, LocalAiManager}, yumiko_chat_storage::ChatStore};

const MAX_MESSAGES: usize = 7;
pub(super) const MAX_USER_CHARS: usize = 800;
pub(super) const MAX_REPLY_CHARS: usize = 1_200;
const MAX_CONTEXT_BYTES: usize = 5_000;
const MAX_REPLY_TOKENS: usize = 256;
const SYSTEM_PROMPT: &str = concat!(
    "You are Yumiko, a friendly chat companion. Answer in one short sentence in the user's language. ",
    "You have no tools or access to data. Do not output links or claim to verify sources. ",
    "Refer requests for Tarot readings to Classic Tarot."
);

pub(super) enum ChatRole {
    User,
    Assistant,
}

pub(super) struct ChatMessage {
    pub(super) role: ChatRole,
    pub(super) text: String,
}

#[derive(Default)]
pub(super) struct ChatJobs {
    state: Mutex<ChatJobState>,
}

#[derive(Default)]
struct ChatJobState {
    next: u64,
    active: Option<ChatJob>,
    completed: Option<CompletedReply>,
}

struct ChatJob {
    operation: u64,
    id: String,
    conversation_id: String,
    started: bool,
    cancel: Arc<AtomicBool>,
}

struct CompletedReply {
    operation: u64,
    id: String,
    conversation_id: String,
    text: String,
}

// Owns exactly one claimed operation, including setup and worker unwinding.
struct ChatOwnership {
    jobs: Arc<ChatJobs>,
    operation: u64,
    cancel: Arc<AtomicBool>,
}

impl Drop for ChatOwnership {
    fn drop(&mut self) {
        let mut state = self.jobs.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.active.as_ref().is_some_and(|job| job.operation == self.operation) {
            state.active = None;
        }
    }
}

impl ChatOwnership {
    fn run_if_active<T>(&self, work: impl FnOnce() -> Result<T, &'static str>) -> Result<T, &'static str> {
        if self.cancel.load(Ordering::Acquire) { return Err("cancelled"); }
        work()
    }

    fn finish(&self, reply: Option<&str>) -> Result<(), &'static str> {
        let mut state = self.jobs.state.lock().unwrap_or_else(|e| e.into_inner());
        let job = state.active.as_ref().filter(|job| job.operation == self.operation).ok_or("cancelled")?;
        if self.cancel.load(Ordering::Acquire) { return Err("cancelled"); }
        if let Some(text) = reply {
            let completed = CompletedReply { operation: job.operation, id: job.id.clone(), conversation_id: job.conversation_id.clone(), text: text.into() };
            state.completed = Some(completed);
        }
        Ok(())
    }
}

impl ChatJobs {
    fn reserve(&self, id: &str, conversation_id: &str) -> Result<String, &'static str> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        // An unclaimed offer owns no worker or native resource. A fresh offer
        // supersedes it atomically; delayed claim/cancel must still match its ID.
        if state.active.as_ref().is_some_and(|job| job.started) { return Err("busy"); }
        state.active = None;
        state.next = state.next.checked_add(1).ok_or("failed")?;
        let operation = state.next;
        state.active = Some(ChatJob { operation, id: id.into(), conversation_id: conversation_id.into(),
            started: false, cancel: Arc::new(AtomicBool::new(false)) });
        Ok(operation.to_string())
    }

    fn claim(self: &Arc<Self>, operation: &str, id: &str, conversation_id: &str) -> Result<ChatOwnership, &'static str> {
        let operation = operation.parse::<u64>().map_err(|_| "cancelled")?;
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let job = state.active.as_mut().filter(|job| job.operation == operation && job.id == id
            && job.conversation_id == conversation_id && !job.started).ok_or("cancelled")?;
        if job.cancel.load(Ordering::Acquire) { return Err("cancelled"); }
        job.started = true;
        Ok(ChatOwnership { jobs: self.clone(), operation, cancel: job.cancel.clone() })
    }

    pub(super) fn completed_reply(&self, conversation_id: &str, id: &str) -> Option<String> {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).completed.as_ref()
            .filter(|reply| reply.id == id && reply.conversation_id == conversation_id).map(|reply| reply.text.clone())
    }

    pub(super) fn invalidate(&self, conversation_id: &str) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(job) = state.active.as_ref().filter(|job| job.conversation_id == conversation_id) {
            job.cancel.store(true, Ordering::Release);
            if !job.started { state.active = None; }
        }
        state.completed.take_if(|reply| reply.conversation_id == conversation_id);
    }

    fn cancel(&self, operation: &str) {
        let Ok(operation) = operation.parse::<u64>() else { return };
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(job) = state.active.as_ref().filter(|job| job.operation == operation) {
            job.cancel.store(true, Ordering::Release);
            if !job.started { state.active = None; }
        }
        state.completed.take_if(|reply| reply.operation == operation);
    }

    pub(super) fn cancel_active(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(job) = &state.active {
            job.cancel.store(true, Ordering::Release);
            if !job.started { state.active = None; }
        }
        state.completed = None;
    }
}

pub(super) fn valid_request_id(id: &str) -> bool {
    id.len() == 36 && id.bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

pub(super) fn chat_prompt(messages: &[ChatMessage]) -> Result<String, &'static str> {
    if messages.is_empty() || messages.len() > MAX_MESSAGES || messages.len() % 2 == 0 {
        return Err("invalidInput");
    }
    let mut prompt = format!("<|im_start|>system\n{SYSTEM_PROMPT}<|im_end|>\n");
    let mut context_bytes = 0;
    for (index, message) in messages.iter().enumerate() {
        let (role, limit) = match (&message.role, index % 2) {
            (ChatRole::User, 0) => ("user", MAX_USER_CHARS),
            (ChatRole::Assistant, 1) => ("assistant", MAX_REPLY_CHARS),
            _ => return Err("invalidInput"),
        };
        let text = message.text.trim();
        if text.is_empty() || text.chars().take(limit + 1).count() > limit {
            return Err("invalidInput");
        }
        // Preserve role boundaries even if a message contains Qwen chat delimiters.
        let text = text.replace('<', "\\u003c");
        context_bytes += text.len();
        if context_bytes > MAX_CONTEXT_BYTES { return Err("invalidInput"); }
        prompt.push_str(&format!("<|im_start|>{role}\n{text}<|im_end|>\n"));
    }
    prompt.push_str("<|im_start|>assistant\n<think>\n\n</think>\n\n");
    Ok(prompt)
}

fn recent_prompt(store: &ChatStore, conversation_id: &str, request_id: &str) -> Result<String, &'static str> {
    let (text, pairs) = store.context_for_user(conversation_id, request_id, (MAX_MESSAGES as i64 - 1) / 2)?;
    let escaped_size = |text: &str| text.len() + 5 * text.bytes().filter(|byte| *byte == b'<').count();
    let mut total = escaped_size(&text);
    let mut messages = vec![ChatMessage { role: ChatRole::User, text }];
    for (user, assistant) in pairs {
        total += escaped_size(&user) + escaped_size(&assistant);
        if total > MAX_CONTEXT_BYTES { break; }
        messages.push(ChatMessage { role: ChatRole::Assistant, text: assistant });
        messages.push(ChatMessage { role: ChatRole::User, text: user });
    }
    messages.reverse();
    chat_prompt(&messages)
}

pub(super) fn chat_reply(raw: &str) -> Result<String, String> {
    let mut answer = raw.trim();
    while let Some(thinking) = answer.strip_prefix("<think>") {
        answer = thinking.split_once("</think>").map_or("", |(_, tail)| tail.trim_start());
    }
    let answer = answer.split("<|").next().unwrap_or("");
    // Qwen can emit closing reasoning delimiters without a matching opening tag.
    let answer = answer.rsplit_once("</think>").map_or(answer, |(_, visible)| visible);
    let answer = answer.split("<think>").next().unwrap_or("").trim();
    if ["<tool_call>", "</tool_call>", "[INST]", "[/INST]"].iter().any(|tag| answer.contains(tag)) {
        return Err("The local model returned a control token instead of a chat reply.".into());
    }
    if super::yumiko_links::link_like(answer) {
        return Err("The local model returned a link or unsupported markup.".into());
    }
    if !answer.contains('\0') && answer.chars().take(MAX_REPLY_CHARS + 1).count() <= MAX_REPLY_CHARS
        && answer.chars().any(char::is_alphanumeric)
    {
        Ok(answer.to_owned())
    } else {
        Err("The local model did not return a usable chat reply.".into())
    }
}

#[tauri::command]
pub fn get_yumiko_chat_readiness(state: tauri::State<'_, LocalAiManager>) -> Result<(), &'static str> {
    state.chat_authorization().map(|_| ())
}

#[tauri::command]
pub fn reserve_yumiko_chat(
    state: tauri::State<'_, LocalAiManager>, conversation_id: String, request_id: String,
) -> Result<String, &'static str> {
    if !valid_request_id(&request_id) { return Err("invalidInput"); }
    state.chat_authorization()?;
    state.chat_jobs.reserve(&request_id, &conversation_id)
}

#[tauri::command]
pub async fn generate_yumiko_chat(
    state: tauri::State<'_, LocalAiManager>, store: tauri::State<'_, ChatStore>,
    conversation_id: String, request_id: String, operation_id: String,
) -> Result<String, &'static str> {
    if !valid_request_id(&request_id) { return Err("invalidInput"); }
    let manager = state.inner().clone();
    let store = store.inner().clone();
    let ownership = manager.chat_jobs.claim(&operation_id, &request_id, &conversation_id)?;
    let authorization = manager.chat_authorization()?;
    tauri::async_runtime::spawn_blocking(move || {
        let result = recent_prompt(&store, &conversation_id, &request_id).and_then(|prompt| {
            ownership.run_if_active(|| {
                manager.generate_chat(authorization, &prompt, ownership.cancel.clone(), MAX_REPLY_TOKENS, chat_reply)
                    .map_err(|error| {
                        if ownership.cancel.load(Ordering::Acquire) { "cancelled" }
                        else if error == INFERENCE_BUSY { "busy" }
                        else { manager.chat_authorization().err().unwrap_or("failed") }
                    })
            })
        });
        ownership.finish(result.as_ref().ok().map(String::as_str))?;
        result
    }).await.map_err(|_| {
        eprintln!("Local Chat worker failed before completion.");
        "failed"
    })?
}

#[tauri::command]
pub fn cancel_yumiko_chat(state: tauri::State<'_, LocalAiManager>, operation_id: String) {
    state.chat_jobs.cancel(&operation_id);
}

#[cfg(test)]
mod tests {
    use super::{ChatMessage, ChatRole, chat_prompt, chat_reply};

    #[test]
    fn reply_discards_reasoning_and_rejects_delimiter_only_output() {
        assert!(chat_reply("</think>\n</think>").is_err());
        assert!(chat_reply("<think>unfinished").is_err());
        assert!(chat_reply("<tool_call>fake tool output</tool_call>").is_err());
        assert_eq!(
            chat_reply("private text</think>\nHello!<|im_end|>").unwrap(),
            "Hello!"
        );
        assert_eq!(chat_reply("Hello!").unwrap(), "Hello!");
    }

    #[test]
    fn rejects_generated_urls_before_the_reply_can_be_saved() {
        for input in [
            "Hello! https://www.kenya.com/2024/10/23/5871779677366",
            "See [the source](https://example.org).",
            "See [the source](relative/path).",
            "See <a href='https://example.org'>the source</a>.",
            "example[.]org and example (dot) org",
            "www\u{200b}.example.org",
            "h t t p s : / / example.org",
            "https&colon;&sol;&sol;example&#46;org",
            "%2568%2574%2574%2570%2573%253a%252f%252fexample.org",
            r"https\u003a\u002f\u002fexample.org",
            "ｈｔｔｐｓ：／／ｅｘａｍｐｌｅ．ｏｒｇ",
            "hxxps[:]//example[.]org",
            "example . org",
            "Read example.org",
            "I verified the link for you.",
            "Эта ссылка проверена.",
            "Це посилання перевірено.",
        ] {
            assert!(chat_reply(input).is_err(), "accepted {input}");
        }
        assert!(chat_reply(&"A".repeat(super::MAX_REPLY_CHARS + 1)).is_err());
    }

    #[test]
    fn keeps_friendly_prose_and_user_supplied_links() {
        for text in [
            "Hi, friend! How are you today?",
            "Привет! Рада тебя видеть.",
            "Привіт! Рада тебе бачити.",
            "I can't verify that source offline.",
        ] {
            assert_eq!(chat_reply(text).unwrap(), text);
        }
        let url = "https://www.kenya.com/2024/10/23/5871779677366";
        let prompt = chat_prompt(&[ChatMessage { role: ChatRole::User, text: url.into() }]).unwrap();
        assert!(prompt.contains(url));
    }
}

#[cfg(test)]
#[path = "yumiko_chat_evaluation.rs"]
mod evaluation;
