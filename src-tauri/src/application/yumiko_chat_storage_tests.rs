use super::*;

const LEGACY: &str = "0123456789abcdef0123456789abcdef";
const FIRST: &str = "00000000-0000-0000-0000-000000000001";
const SECOND: &str = "00000000-0000-0000-0000-000000000002";

struct Fixture(PathBuf);

impl Fixture {
    fn v1() -> (Self, Connection) {
        let path = std::env::temp_dir().join(format!(
            "fluffytarrot-chat-migration-{}.sqlite3",
            new_id().unwrap()
        ));
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE conversation (singleton INTEGER PRIMARY KEY CHECK (singleton = 1), revision TEXT NOT NULL) STRICT;
             CREATE TABLE messages (
                 position INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
                 role TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
                 text TEXT NOT NULL CHECK (length(text) BETWEEN 1 AND 1200),
                 created_at_utc_unix_ms INTEGER NOT NULL CHECK (created_at_utc_unix_ms >= 0),
                 reply_to TEXT UNIQUE REFERENCES messages(id) ON DELETE CASCADE,
                 CHECK ((role = 'user' AND reply_to IS NULL) OR (role = 'assistant' AND reply_to IS NOT NULL))
             ) STRICT;
             PRAGMA user_version = 1;",
        )
        .unwrap();
        db.execute("INSERT INTO conversation VALUES (1, ?1)", [LEGACY])
            .unwrap();
        (Self(path), db)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn v1_migration_preserves_identity_order_and_messages_across_reopens() {
    let (fixture, db) = Fixture::v1();
    let reply_id = format!("{FIRST}:reply");
    db.execute(
        "INSERT INTO messages VALUES (3, ?1, 'user', 'Reflect today', 30, NULL),
         (8, ?2, 'assistant', 'Pause first', 20, ?1)",
        params![FIRST, reply_id],
    )
    .unwrap();
    drop(db);

    let store = ChatStore(fixture.0.clone());
    let conversations = store.list().unwrap();
    assert_eq!(conversations.len(), 1);
    let original = &conversations[0];
    assert_eq!(original.id, LEGACY);
    assert_eq!(original.title.as_deref(), Some("Reflect today"));
    assert_eq!(original.created_at_utc_unix_ms, 20);
    assert_eq!(original.updated_at_utc_unix_ms, 30);
    assert_eq!(original.message_count, 2);
    let old = store.load(LEGACY.into()).unwrap();
    assert_eq!(old.id, LEGACY);
    let observed: Vec<_> = old
        .messages
        .iter()
        .map(|message| {
            (
                message.id.as_str(),
                message.role.as_str(),
                message.text.as_str(),
                message.created_at_utc_unix_ms,
                message.reply_to.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        observed,
        [
            (FIRST, "user", "Reflect today", 30, None),
            (
                reply_id.as_str(),
                "assistant",
                "Pause first",
                20,
                Some(FIRST)
            ),
        ]
    );

    let other = store.create().unwrap();
    assert_ne!(other, LEGACY);
    assert!(store.load(other.clone()).unwrap().messages.is_empty());
    store
        .save(&other, SECOND.into(), Some("A second chat".into()), false)
        .unwrap();
    assert!(matches!(
        store.context_for_user(LEGACY, SECOND, 3),
        Err(CHANGED)
    ));
    assert!(matches!(
        store.save(&other, SECOND.into(), None, true),
        Err("replyUnavailable")
    ));
    let db = store.open().unwrap();
    assert!(
        db.execute(
            "INSERT INTO messages (id, role, text, created_at_utc_unix_ms, reply_to, conversation_id)
             VALUES ('cross-chat', 'assistant', 'wrong chat', 50, ?1, ?2)",
            params![FIRST, other],
        )
        .is_err()
    );
    let positions: Vec<i64> = db
        .prepare("SELECT position FROM messages WHERE conversation_id = ?1 ORDER BY position")
        .unwrap()
        .query_map([LEGACY], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(positions, [3, 8]);
    drop(db);
    store
        .save(
            &other,
            SECOND.into(),
            Some("A finished answer".into()),
            true,
        )
        .unwrap();
    drop(store);

    let reopened = ChatStore(fixture.0.clone());
    assert_eq!(reopened.list().unwrap().len(), 2);
    assert_eq!(reopened.load(other.clone()).unwrap().messages.len(), 2);
    assert_eq!(reopened.load(LEGACY.into()).unwrap().messages.len(), 2);
    assert_eq!(reopened.delete(&other).unwrap(), LEGACY);
    assert!(matches!(reopened.load(other.clone()), Err(CHANGED)));
    assert!(matches!(
        reopened.save(&other, SECOND.into(), Some("Late answer".into()), true),
        Err(CHANGED)
    ));
    let db = reopened.open().unwrap();
    let foreign_key_violations: i64 = db
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(foreign_key_violations, 0);
    let deleted_messages: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM messages WHERE conversation_id = ?1",
            [other],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(deleted_messages, 0);
}

#[test]
fn failed_v1_migration_rolls_back_schema_and_message_changes() {
    let (fixture, db) = Fixture::v1();
    db.pragma_update(None, "foreign_keys", "OFF").unwrap();
    db.execute(
        "INSERT INTO messages VALUES (9, ?1, 'assistant', 'Orphan fixture', 50, ?2)",
        params![format!("{FIRST}:reply"), FIRST],
    )
    .unwrap();
    drop(db);

    assert!(matches!(
        ChatStore(fixture.0.clone()).open(),
        Err(UNAVAILABLE)
    ));

    let db = Connection::open(&fixture.0).unwrap();
    let version: i64 = db
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 1);
    let added_schema: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name IN ('conversations', 'messages_conversation_order', 'message_requires_conversation')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(added_schema, 0);
    let migrated_column: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('messages') WHERE name = 'conversation_id'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(migrated_column, 0);
    let retained: (String, String, String, i64, String) = db
        .query_row(
            "SELECT id, role, text, created_at_utc_unix_ms, reply_to FROM messages WHERE position = 9",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        )
        .unwrap();
    assert_eq!(
        retained,
        (
            format!("{FIRST}:reply"),
            "assistant".into(),
            "Orphan fixture".into(),
            50,
            FIRST.into()
        )
    );
}
