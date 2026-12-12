//! The single Yumiko conversation has its own app-data database and revision.
use std::{path::PathBuf, time::{Duration, SystemTime, UNIX_EPOCH}};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Serialize;

use super::{
    local_ai::LocalAiManager,
    yumiko_chat::{MAX_REPLY_CHARS, MAX_USER_CHARS, valid_request_id},
};

const UNAVAILABLE: &str = "storageUnavailable";
const CHANGED: &str = "conversationChanged";
const SCHEMA_VERSION: i64 = 1;

#[derive(Clone)]
pub struct ChatStore(pub PathBuf);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    revision: String,
    messages: Vec<StoredMessage>,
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

fn new_revision() -> Result<String, &'static str> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| UNAVAILABLE)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn valid_revision(revision: &str) -> bool {
    revision.len() == 32 && revision.bytes().all(|byte| byte.is_ascii_hexdigit())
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
    if valid && message.created_at_utc_unix_ms >= 0 { Ok(()) } else { Err(UNAVAILABLE) }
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
                tx.execute("INSERT INTO conversation VALUES (1, ?1)", [new_revision()?]).map_err(|_| UNAVAILABLE)?;
                tx.pragma_update(None, "user_version", SCHEMA_VERSION).map_err(|_| UNAVAILABLE)?;
            }
            tx.commit().map_err(|_| UNAVAILABLE)?;
        }
        if version(&db)? != SCHEMA_VERSION { return Err(UNAVAILABLE); }
        Ok(db)
    }

    fn revision(db: &Connection) -> Result<String, &'static str> {
        let revision: String = db.query_row("SELECT revision FROM conversation WHERE singleton = 1", [], |row| row.get(0))
            .map_err(|_| UNAVAILABLE)?;
        if valid_revision(&revision) { Ok(revision) } else { Err(UNAVAILABLE) }
    }

    fn matches_revision(db: &Connection, expected: &str) -> Result<(), &'static str> {
        if Self::revision(db)? == expected { Ok(()) } else { Err(CHANGED) }
    }

    fn load(&self) -> Result<Conversation, &'static str> {
        let mut db = self.open()?;
        // Read the revision and messages from the same SQLite snapshot.
        let tx = db.transaction().map_err(|_| UNAVAILABLE)?;
        let revision = Self::revision(&tx)?;
        let mut statement = tx.prepare("SELECT id, role, text, created_at_utc_unix_ms, reply_to FROM messages ORDER BY position")
            .map_err(|_| UNAVAILABLE)?;
        let rows = statement.query_map([], read_message).map_err(|_| UNAVAILABLE)?;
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
        Ok(Conversation { revision, messages })
    }

    fn message(db: &Connection, id: &str) -> Result<Option<StoredMessage>, &'static str> {
        let message = db.query_row("SELECT id, role, text, created_at_utc_unix_ms, reply_to FROM messages WHERE id = ?1",
            [id], read_message).optional().map_err(|_| UNAVAILABLE)?;
        if let Some(message) = &message { validate_message(message)?; }
        Ok(message)
    }

    fn latest_is_user(db: &Connection, user_id: &str) -> Result<bool, &'static str> {
        let latest = db.query_row("SELECT id, role FROM messages ORDER BY position DESC LIMIT 1", [],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).optional().map_err(|_| UNAVAILABLE)?;
        Ok(latest.is_some_and(|(id, role)| id == user_id && role == "user"))
    }

    pub(super) fn require_current_user(&self, revision: &str, id: &str, text: &str) -> Result<(), &'static str> {
        let mut db = self.open()?;
        let tx = db.transaction().map_err(|_| UNAVAILABLE)?;
        Self::matches_revision(&tx, revision)?;
        if Self::latest_is_user(&tx, id)? && Self::message(&tx, id)?.is_some_and(|message| message.text == text) {
            Ok(())
        } else {
            Err(CHANGED)
        }
    }

    fn save(&self, revision: &str, user_id: String, text: Option<String>, assistant: bool) -> Result<StoredMessage, &'static str> {
        if !valid_request_id(&user_id) { return Err("invalidInput"); }
        let role = if assistant { "assistant" } else { "user" };
        let id = if assistant { format!("{user_id}:reply") } else { user_id.clone() };
        let mut db = self.open()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
        Self::matches_revision(&tx, revision)?;
        if let Some(existing) = Self::message(&tx, &id)? {
            if existing.role == role && text.as_ref().is_none_or(|text| &existing.text == text) {
                return Ok(existing);
            }
            return Err(CHANGED);
        }
        let text = text.ok_or("replyUnavailable")?;
        let limit = if assistant { MAX_REPLY_CHARS } else { MAX_USER_CHARS };
        if !valid_text(&text, limit) { return Err("invalidInput"); }
        if assistant && !Self::latest_is_user(&tx, &user_id)? { return Err(CHANGED); }
        let created_at_utc_unix_ms = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|_| UNAVAILABLE)?.as_millis()).map_err(|_| UNAVAILABLE)?;
        let reply_to = assistant.then_some(user_id);
        tx.execute("INSERT INTO messages (id, role, text, created_at_utc_unix_ms, reply_to) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, role, text, created_at_utc_unix_ms, reply_to]).map_err(|_| UNAVAILABLE)?;
        tx.commit().map_err(|_| UNAVAILABLE)?;
        Ok(StoredMessage { id, role: role.into(), text, created_at_utc_unix_ms, reply_to })
    }

    fn clear(&self, expected: &str) -> Result<String, &'static str> {
        let mut db = self.open()?;
        db.pragma_update(None, "secure_delete", "ON").map_err(|_| UNAVAILABLE)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| UNAVAILABLE)?;
        Self::matches_revision(&tx, expected)?;
        let revision = new_revision()?;
        tx.execute("DELETE FROM messages", []).map_err(|_| UNAVAILABLE)?;
        tx.execute("UPDATE conversation SET revision = ?1 WHERE singleton = 1", [&revision]).map_err(|_| UNAVAILABLE)?;
        tx.commit().map_err(|_| UNAVAILABLE)?;
        Ok(revision)
    }
}

#[tauri::command]
pub async fn load_yumiko_conversation(store: tauri::State<'_, ChatStore>) -> Result<Conversation, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.load()).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn save_yumiko_user_message(
    store: tauri::State<'_, ChatStore>, revision: String, request_id: String, text: String,
) -> Result<StoredMessage, &'static str> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.save(&revision, request_id, Some(text.trim().into()), false)).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn save_yumiko_assistant_message(
    store: tauri::State<'_, ChatStore>, ai: tauri::State<'_, LocalAiManager>, revision: String, request_id: String,
) -> Result<StoredMessage, &'static str> {
    let text = ai.chat_jobs.completed_reply(&revision, &request_id);
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.save(&revision, request_id, text, true)).await.map_err(|_| UNAVAILABLE)?
}

#[tauri::command]
pub async fn clear_yumiko_conversation(
    store: tauri::State<'_, ChatStore>, ai: tauri::State<'_, LocalAiManager>, revision: String,
) -> Result<String, &'static str> {
    let store = store.inner().clone();
    let jobs = ai.chat_jobs.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let next = store.clear(&revision)?;
        jobs.invalidate(&revision);
        Ok(next)
    }).await.map_err(|_| UNAVAILABLE)?
}
