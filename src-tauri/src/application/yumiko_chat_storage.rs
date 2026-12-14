//! Yumiko conversations are stored separately from Tarot data.
use std::{path::PathBuf, time::{Duration, SystemTime, UNIX_EPOCH}};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Serialize;

use super::{
    local_ai::LocalAiManager,
    yumiko_chat::{MAX_REPLY_CHARS, MAX_USER_CHARS, valid_request_id},
};

const UNAVAILABLE: &str = "storageUnavailable";
const CHANGED: &str = "conversationChanged";
pub(super) const SCHEMA_VERSION: i64 = 2;
const TITLE_LIMIT: usize = 60;
const MAX_TIMESTAMP_MS: i64 = 8_640_000_000_000_000;

#[derive(Clone)]
pub struct ChatStore(pub PathBuf);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    id: String,
    messages: Vec<StoredMessage>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSummary {
    id: String,
    title: Option<String>,
    created_at_utc_unix_ms: i64,
    updated_at_utc_unix_ms: i64,
    message_count: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredMessage {
    id: String,
    role: String,
    text: String,
    created_at_utc_unix_ms: i64,
    reply_to: Option<String>,
}

fn new_id() -> Result<String, &'static str> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| UNAVAILABLE)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn now() -> Result<i64, &'static str> {
    i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| UNAVAILABLE)?.as_millis())
        .map_err(|_| UNAVAILABLE)
}

fn title_from(text: &str) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= TITLE_LIMIT { return normalized; }
    let shortened: String = normalized.chars().take(TITLE_LIMIT - 1).collect();
    format!("{}…", shortened.trim_end())
}

fn valid_text(text: &str, limit: usize) -> bool {
    !text.is_empty() && text == text.trim() && !text.contains('\0') && text.chars().take(limit + 1).count() <= limit
}

fn read_message(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredMessage> {
    Ok(StoredMessage { id: row.get(0)?, role: row.get(1)?, text: row.get(2)?, created_at_utc_unix_ms: row.get(3)?, reply_to: row.get(4)? })
}

fn validate_message(message: &StoredMessage) -> Result<(), &'static str> {
    let valid = match (message.role.as_str(), message.reply_to.as_deref()) {
        ("user", None) => valid_request_id(&message.id) && valid_text(&message.text, MAX_USER_CHARS),
        ("assistant", Some(user_id)) => valid_request_id(user_id) && message.id == format!("{user_id}:reply")
            && valid_text(&message.text, MAX_REPLY_CHARS),
        _ => false,
    };
    if valid && (0..=MAX_TIMESTAMP_MS).contains(&message.created_at_utc_unix_ms) { Ok(()) } else { Err(UNAVAILABLE) }
}

impl ChatStore {
    fn open(&self) -> Result<Connection, &'static str> {
        if let Some(parent) = self.0.parent() { std::fs::create_dir_all(parent).map_err(|_| UNAVAILABLE)?; }
        let mut db = Connection::open(&self.0).map_err(|_| UNAVAILABLE)?;
        db.busy_timeout(Duration::from_secs(5)).map_err(|_| UNAVAILABLE)?;
        db.pragma_update(None, "foreign_keys", "ON").map_err(|_| UNAVAILABLE)?;
        db.pragma_update(None, "synchronous", "FULL").map_err(|_| UNAVAILABLE)?;
        let version = |db: &Connection| db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0)).map_err(|_| UNAVAILABLE);
        if version(&db)? == 0 {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
            if version(&tx)? == 0 {
                let occupied: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*')",
                    [], |row| row.get(0)).map_err(|_| UNAVAILABLE)?;
                if occupied { return Err(UNAVAILABLE); }
                tx.execute_batch(
                    "CREATE TABLE conversation (singleton INTEGER PRIMARY KEY CHECK (singleton = 1), revision TEXT NOT NULL) STRICT;
                     CREATE TABLE messages (
                         position INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
                         role TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
                         text TEXT NOT NULL CHECK (length(text) BETWEEN 1 AND 1200),
                         created_at_utc_unix_ms INTEGER NOT NULL CHECK (created_at_utc_unix_ms >= 0),
                         reply_to TEXT UNIQUE REFERENCES messages(id) ON DELETE CASCADE,
                         CHECK ((role = 'user' AND reply_to IS NULL) OR (role = 'assistant' AND reply_to IS NOT NULL))
                     ) STRICT;"
                ).map_err(|_| UNAVAILABLE)?;
                tx.execute("INSERT INTO conversation VALUES (1, ?1)", [new_id()?]).map_err(|_| UNAVAILABLE)?;
                tx.pragma_update(None, "user_version", 1_i64).map_err(|_| UNAVAILABLE)?;
            }
            tx.commit().map_err(|_| UNAVAILABLE)?;
        }
        if version(&db)? == 1 {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
            if version(&tx)? == 1 {
                let id: String = tx.query_row("SELECT revision FROM conversation WHERE singleton = 1", [], |row| row.get(0))
                    .map_err(|_| UNAVAILABLE)?;
                if !valid_id(&id) { return Err(UNAVAILABLE); }
                tx.execute_batch(
                    "CREATE TABLE conversations (
                         id TEXT PRIMARY KEY NOT NULL, title TEXT CHECK (length(title) BETWEEN 1 AND 60),
                         created_at_utc_unix_ms INTEGER NOT NULL CHECK (created_at_utc_unix_ms >= 0),
                         updated_at_utc_unix_ms INTEGER NOT NULL CHECK (updated_at_utc_unix_ms >= created_at_utc_unix_ms)
                     ) STRICT;
                     ALTER TABLE messages ADD COLUMN conversation_id TEXT REFERENCES conversations(id) ON DELETE CASCADE;"
                ).map_err(|_| UNAVAILABLE)?;
                tx.execute(
                    "INSERT INTO conversations
                     SELECT ?1, NULL, COALESCE(MIN(created_at_utc_unix_ms), ?2), COALESCE(MAX(created_at_utc_unix_ms), ?2) FROM messages",
                    params![id, now()?],
                ).map_err(|_| UNAVAILABLE)?;
                tx.execute("UPDATE messages SET conversation_id = ?1", [&id]).map_err(|_| UNAVAILABLE)?;
                let broken_links: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)", [],
                    |row| row.get(0)).map_err(|_| UNAVAILABLE)?;
                if broken_links { return Err(UNAVAILABLE); }
                Self::update_title(&tx, &id)?;
                tx.execute_batch(
                    "CREATE INDEX messages_conversation_order ON messages(conversation_id, position);
                     CREATE TRIGGER message_requires_conversation BEFORE INSERT ON messages
                     WHEN NEW.conversation_id IS NULL OR (NEW.reply_to IS NOT NULL AND NOT EXISTS (
                         SELECT 1 FROM messages AS parent WHERE parent.id = NEW.reply_to
                             AND parent.conversation_id = NEW.conversation_id AND parent.role = 'user'
                     )) BEGIN SELECT RAISE(ABORT, 'Invalid conversation or reply'); END;
                     CREATE TRIGGER message_links_immutable BEFORE UPDATE OF conversation_id, reply_to, role ON messages
                     BEGIN SELECT RAISE(ABORT, 'Message links are immutable'); END;"
                ).map_err(|_| UNAVAILABLE)?;
                tx.pragma_update(None, "user_version", SCHEMA_VERSION).map_err(|_| UNAVAILABLE)?;
            }
            tx.commit().map_err(|_| UNAVAILABLE)?;
        }
        if version(&db)? != SCHEMA_VERSION { return Err(UNAVAILABLE); }
        Ok(db)
    }

    fn require_conversation(db: &Connection, id: &str) -> Result<(), &'static str> {
        if !valid_id(id) { return Err("invalidInput"); }
        let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM conversations WHERE id = ?1)", [id], |row| row.get(0))
            .map_err(|_| UNAVAILABLE)?;
        if exists { Ok(()) } else { Err(CHANGED) }
    }

    fn list(&self) -> Result<Vec<ConversationSummary>, &'static str> {
        let db = self.open()?;
        let mut statement = db.prepare(
            "SELECT c.id, c.title, c.created_at_utc_unix_ms, c.updated_at_utc_unix_ms, COUNT(m.id)
             FROM conversations c LEFT JOIN messages m ON m.conversation_id = c.id
             GROUP BY c.id ORDER BY c.updated_at_utc_unix_ms DESC, c.rowid DESC"
        ).map_err(|_| UNAVAILABLE)?;
        let rows = statement.query_map([], |row| Ok(ConversationSummary {
            id: row.get(0)?, title: row.get(1)?, created_at_utc_unix_ms: row.get(2)?,
            updated_at_utc_unix_ms: row.get(3)?, message_count: row.get(4)?,
        })).map_err(|_| UNAVAILABLE)?;
        let mut conversations = Vec::new();
        for row in rows {
            let entry = row.map_err(|_| UNAVAILABLE)?;
            if !valid_id(&entry.id) || entry.created_at_utc_unix_ms < 0
                || !(entry.created_at_utc_unix_ms..=MAX_TIMESTAMP_MS).contains(&entry.updated_at_utc_unix_ms)
                || entry.title.as_ref().is_some_and(|title| !valid_text(title, TITLE_LIMIT)) {
                return Err(UNAVAILABLE);
            }
            conversations.push(entry);
        }
        Ok(conversations)
    }

    fn insert_conversation(db: &Connection) -> Result<String, &'static str> {
        let id = new_id()?;
        db.execute("INSERT INTO conversations VALUES (?1, NULL, ?2, ?2)", params![id, now()?]).map_err(|_| UNAVAILABLE)?;
        Ok(id)
    }

    fn create(&self) -> Result<String, &'static str> {
        let mut db = self.open()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
        let id = Self::insert_conversation(&tx)?;
        tx.commit().map_err(|_| UNAVAILABLE)?;
        Ok(id)
    }

    fn update_title(db: &Connection, id: &str) -> Result<Option<String>, &'static str> {
        Self::require_conversation(db, id)?;
        let title: Option<String> = db.query_row("SELECT title FROM conversations WHERE id = ?1", [id], |row| row.get(0))
            .map_err(|_| UNAVAILABLE)?;
        if title.is_some() { return Ok(title); }
        let first: Option<String> = db.query_row(
            "SELECT text FROM messages WHERE conversation_id = ?1 AND role = 'user' ORDER BY position LIMIT 1",
            [id], |row| row.get(0),
        ).optional().map_err(|_| UNAVAILABLE)?;
        let Some(first) = first else { return Ok(None); };
        if !valid_text(&first, MAX_USER_CHARS) { return Err(UNAVAILABLE); }
        let title = title_from(&first);
        db.execute("UPDATE conversations SET title = ?1 WHERE id = ?2 AND title IS NULL", params![title, id])
            .map_err(|_| UNAVAILABLE)?;
        Ok(Some(title))
    }

    fn load(&self, id: String) -> Result<Conversation, &'static str> {
        let mut db = self.open()?;
        // Read the conversation and messages from the same SQLite snapshot.
        let tx = db.transaction().map_err(|_| UNAVAILABLE)?;
        Self::require_conversation(&tx, &id)?;
        let mut statement = tx.prepare(
            "SELECT id, role, text, created_at_utc_unix_ms, reply_to FROM messages WHERE conversation_id = ?1 ORDER BY position")
            .map_err(|_| UNAVAILABLE)?;
        let rows = statement.query_map([&id], read_message).map_err(|_| UNAVAILABLE)?;
        let mut messages: Vec<StoredMessage> = Vec::new();
        for row in rows {
            let message = row.map_err(|_| UNAVAILABLE)?;
            validate_message(&message)?;
            if let Some(parent) = &message.reply_to {
                if !messages.last().is_some_and(|previous| previous.role == "user" && &previous.id == parent) {
                    return Err(UNAVAILABLE);
                }
            }
            messages.push(message);
        }
        Ok(Conversation { id, messages })
    }

    fn message(db: &Connection, conversation_id: &str, id: &str) -> Result<Option<StoredMessage>, &'static str> {
        let message = db.query_row("SELECT id, role, text, created_at_utc_unix_ms, reply_to FROM messages WHERE conversation_id = ?1 AND id = ?2",
            [conversation_id, id], read_message).optional().map_err(|_| UNAVAILABLE)?;
        if let Some(message) = &message { validate_message(message)?; }
        Ok(message)
    }

    fn latest_is_user(db: &Connection, conversation_id: &str, user_id: &str) -> Result<bool, &'static str> {
        let latest = db.query_row("SELECT id, role FROM messages WHERE conversation_id = ?1 ORDER BY position DESC LIMIT 1", [conversation_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).optional().map_err(|_| UNAVAILABLE)?;
        Ok(latest.is_some_and(|(id, role)| id == user_id && role == "user"))
    }

    pub(super) fn context_for_user(&self, conversation_id: &str, id: &str, pair_limit: i64)
        -> Result<(String, Vec<(String, String)>), &'static str>
    {
        let mut db = self.open()?;
        let tx = db.transaction().map_err(|_| UNAVAILABLE)?;
        Self::require_conversation(&tx, conversation_id)?;
        if !Self::latest_is_user(&tx, conversation_id, id)? { return Err(CHANGED); }
        let current = Self::message(&tx, conversation_id, id)?.ok_or(CHANGED)?;
        let mut statement = tx.prepare(
            "SELECT prompt.text, reply.text FROM messages reply JOIN messages prompt ON reply.reply_to = prompt.id
             WHERE reply.conversation_id = ?1 AND prompt.conversation_id = ?1 AND prompt.role = 'user' AND reply.role = 'assistant'
             ORDER BY reply.position DESC LIMIT ?2"
        ).map_err(|_| UNAVAILABLE)?;
        let rows = statement.query_map(params![conversation_id, pair_limit],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).map_err(|_| UNAVAILABLE)?;
        let mut pairs = Vec::new();
        for pair in rows {
            let (user, reply) = pair.map_err(|_| UNAVAILABLE)?;
            if !valid_text(&user, MAX_USER_CHARS) || !valid_text(&reply, MAX_REPLY_CHARS) { return Err(UNAVAILABLE); }
            pairs.push((user, reply));
        }
        Ok((current.text, pairs))
    }

    fn save(&self, conversation_id: &str, user_id: String, text: Option<String>, assistant: bool) -> Result<StoredMessage, &'static str> {
        if !valid_request_id(&user_id) { return Err("invalidInput"); }
        let role = if assistant { "assistant" } else { "user" };
        let id = if assistant { format!("{user_id}:reply") } else { user_id.clone() };
        let mut db = self.open()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
        Self::require_conversation(&tx, conversation_id)?;
        if let Some(existing) = Self::message(&tx, conversation_id, &id)? {
            if existing.role == role && text.as_ref().is_none_or(|text| &existing.text == text) {
                return Ok(existing);
            }
            return Err(CHANGED);
        }
        let text = text.ok_or("replyUnavailable")?;
        let limit = if assistant { MAX_REPLY_CHARS } else { MAX_USER_CHARS };
        if !valid_text(&text, limit) { return Err("invalidInput"); }
        if assistant && !Self::latest_is_user(&tx, conversation_id, &user_id)? { return Err(CHANGED); }
        let created_at_utc_unix_ms = now()?;
        let reply_to = assistant.then_some(user_id);
        tx.execute("INSERT INTO messages (id, role, text, created_at_utc_unix_ms, reply_to, conversation_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, role, text, created_at_utc_unix_ms, reply_to, conversation_id]).map_err(|_| UNAVAILABLE)?;
        tx.execute("UPDATE conversations SET updated_at_utc_unix_ms = MAX(updated_at_utc_unix_ms, ?1) WHERE id = ?2",
            params![created_at_utc_unix_ms, conversation_id]).map_err(|_| UNAVAILABLE)?;
        if !assistant { Self::update_title(&tx, conversation_id)?; }
        tx.commit().map_err(|_| UNAVAILABLE)?;
        Ok(StoredMessage { id, role: role.into(), text, created_at_utc_unix_ms, reply_to })
    }

    fn delete(&self, id: &str) -> Result<String, &'static str> {
        let mut db = self.open()?;
        db.pragma_update(None, "secure_delete", "ON").map_err(|_| UNAVAILABLE)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
        Self::require_conversation(&tx, id)?;
        tx.execute("DELETE FROM conversations WHERE id = ?1", [id]).map_err(|_| UNAVAILABLE)?;
        let latest: Option<String> = tx.query_row(
            "SELECT id FROM conversations ORDER BY updated_at_utc_unix_ms DESC, rowid DESC LIMIT 1", [], |row| row.get(0),
        ).optional().map_err(|_| UNAVAILABLE)?;
        let fallback = match latest {
            Some(id) => id,
            None => Self::insert_conversation(&tx)?,
        };
        tx.commit().map_err(|_| UNAVAILABLE)?;
        Ok(fallback)
    }
}

#[tauri::command]
pub async fn list_yumiko_conversations(store: tauri::State<'_, ChatStore>) -> Result<Vec<ConversationSummary>, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.list()).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn create_yumiko_conversation(store: tauri::State<'_, ChatStore>) -> Result<String, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.create()).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn load_yumiko_conversation(
    store: tauri::State<'_, ChatStore>, conversation_id: String,
) -> Result<Conversation, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.load(conversation_id)).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn save_yumiko_user_message(
    store: tauri::State<'_, ChatStore>, conversation_id: String, request_id: String, text: String,
) -> Result<StoredMessage, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.save(&conversation_id, request_id, Some(text.trim().into()), false)).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn save_yumiko_assistant_message(
    store: tauri::State<'_, ChatStore>, ai: tauri::State<'_, LocalAiManager>, conversation_id: String, request_id: String,
) -> Result<StoredMessage, &'static str> {
    let text = ai.chat_jobs.completed_reply(&conversation_id, &request_id);
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.save(&conversation_id, request_id, text, true)).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn delete_yumiko_conversation(
    store: tauri::State<'_, ChatStore>, ai: tauri::State<'_, LocalAiManager>, conversation_id: String,
) -> Result<String, &'static str> {
    let store = store.inner().clone();
    let jobs = ai.chat_jobs.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let next = store.delete(&conversation_id)?;
        jobs.invalidate(&conversation_id);
        Ok(next)
    }).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn update_yumiko_conversation_title(
    store: tauri::State<'_, ChatStore>, conversation_id: String,
) -> Result<Option<String>, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut db = store.open()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
        let title = ChatStore::update_title(&tx, &conversation_id)?;
        tx.commit().map_err(|_| UNAVAILABLE)?;
        Ok(title)
    }).await.map_err(|_| UNAVAILABLE)?
}

#[cfg(test)]
#[path = "yumiko_chat_storage_tests.rs"]
mod tests;
