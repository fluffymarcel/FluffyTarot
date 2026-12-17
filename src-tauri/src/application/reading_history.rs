//! Durable, single-user reading history stored in the Tauri application-data directory.
use crate::domain::{interpretation::ReadingInterpretation, QuestionAnalysis, ReadingSnapshot, SpreadDefinition};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::{Arc, Mutex}, time::Duration};

pub(super) const SCHEMA_VERSION: i64 = 2;

#[derive(Clone)]
pub struct ReadingHistoryRepository(Arc<Mutex<Connection>>);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredReading {
    pub request_id: String,
    pub analysis: QuestionAnalysis,
    pub snapshot: ReadingSnapshot,
    pub spread: SpreadDefinition,
    pub title: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub reading_id: String,
    pub request_id: String,
    pub question: String,
    pub title: String,
    pub created_at_utc_unix_ms: u64,
    pub spread_id: String,
    pub spread_name: String,
    pub spread_version: u32,
    pub card_count: usize,
    pub context: String,
    pub locale: String,
    pub status: String,
}

#[derive(Clone, Debug)]
pub enum Reservation { Owner, Existing(StoredReading), Busy, Interrupted }

#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct UnknownReservation{pub request_id:String,pub question:String,pub context:String,pub spread_name:String,pub created_at_utc_unix_ms:u64}

#[derive(Debug)]
pub enum HistoryError { Sql(rusqlite::Error), Data(String), UnsupportedSchema(i64), Unavailable }
impl std::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::Sql(e) => write!(f, "database operation failed: {e}"), Self::Data(e) => write!(f, "stored reading is invalid: {e}"), Self::UnsupportedSchema(v) => write!(f, "database schema version {v} is unsupported"), Self::Unavailable => f.write_str("database connection is unavailable") }
    }
}
impl std::error::Error for HistoryError {}
impl From<rusqlite::Error> for HistoryError { fn from(value: rusqlite::Error) -> Self { Self::Sql(value) } }

impl ReadingHistoryRepository {
    pub fn open(path: &Path) -> Result<Self, HistoryError> {
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| HistoryError::Data(format!("cannot create app data directory: {e}")))?; }
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version < 0 { return Err(HistoryError::Data("database schema version is invalid".into())); }
        if version > SCHEMA_VERSION { return Err(HistoryError::UnsupportedSchema(version)); }
        if version == 0 {
            let tx = connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let current:i64=tx.pragma_query_value(None,"user_version",|row|row.get(0))?;
            if current < 0 { return Err(HistoryError::Data("database schema version is invalid".into())); }
            if current==0 {
                tx.execute_batch("CREATE TABLE readings (reading_id TEXT PRIMARY KEY NOT NULL, request_id TEXT NOT NULL UNIQUE, original_question TEXT NOT NULL, normalized_question TEXT NOT NULL, question_analysis_json TEXT NOT NULL, context TEXT NOT NULL, context_source TEXT NOT NULL, deck_id TEXT NOT NULL, deck_version INTEGER NOT NULL, tradition_id TEXT NOT NULL, spread_id TEXT NOT NULL, spread_version INTEGER NOT NULL, created_at_utc_unix_ms INTEGER NOT NULL, status TEXT NOT NULL, title TEXT NOT NULL, card_count INTEGER NOT NULL, original_locale TEXT NOT NULL); CREATE TABLE reading_snapshots (reading_id TEXT PRIMARY KEY NOT NULL REFERENCES readings(reading_id) ON DELETE CASCADE, schema_version INTEGER NOT NULL, snapshot_json TEXT NOT NULL, spread_definition_json TEXT NOT NULL); CREATE TABLE interpretations (reading_id TEXT NOT NULL REFERENCES readings(reading_id) ON DELETE CASCADE, locale TEXT NOT NULL, engine_version TEXT NOT NULL, knowledge_version INTEGER NOT NULL, outcome TEXT NOT NULL, completeness_json TEXT NOT NULL, result_json TEXT NOT NULL, created_at_utc_unix_ms INTEGER NOT NULL, PRIMARY KEY(reading_id, locale, engine_version, knowledge_version)); CREATE INDEX readings_created_idx ON readings(created_at_utc_unix_ms DESC);")?;
                tx.pragma_update(None, "user_version", 1_i64)?;
            } else if current>SCHEMA_VERSION { return Err(HistoryError::UnsupportedSchema(current)); }
            tx.commit()?;
        }
        let migrated: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if migrated < 2 {
            let tx=connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let current:i64=tx.pragma_query_value(None,"user_version",|row|row.get(0))?;
            if current < 0 { return Err(HistoryError::Data("database schema version is invalid".into())); }
            if current==1 {
                tx.execute_batch("CREATE TABLE reading_requests (request_id TEXT PRIMARY KEY NOT NULL, owner_token TEXT NOT NULL, state TEXT NOT NULL CHECK(state IN ('reserved','completed','interrupted')), created_at_utc_unix_ms INTEGER NOT NULL, analysis_json TEXT NOT NULL, spread_definition_json TEXT NOT NULL); CREATE INDEX reading_requests_state_idx ON reading_requests(state,created_at_utc_unix_ms);")?;
                tx.pragma_update(None,"user_version",2_i64)?;
            } else if current>SCHEMA_VERSION { return Err(HistoryError::UnsupportedSchema(current)); }
            tx.commit()?;
        }
        let compatible: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if compatible < 0 { return Err(HistoryError::Data("database schema version is invalid".into())); }
        if compatible > SCHEMA_VERSION { return Err(HistoryError::UnsupportedSchema(compatible)); }
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "FULL")?;
        Ok(Self(Arc::new(Mutex::new(connection))))
    }
    fn connection(&self) -> Result<std::sync::MutexGuard<'_, Connection>, HistoryError> { self.0.lock().map_err(|_| HistoryError::Unavailable) }

    pub fn reserve(&self, request_id:&str, owner:&str, analysis:&QuestionAnalysis, spread:&SpreadDefinition)->Result<Reservation,HistoryError>{
        let analysis_json=serde_json::to_string(analysis).map_err(|e|HistoryError::Data(e.to_string()))?;
        let spread_json=serde_json::to_string(spread).map_err(|e|HistoryError::Data(e.to_string()))?;
        let mut conn=self.connection()?;
        let tx=conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let inserted=tx.execute("INSERT OR IGNORE INTO reading_requests(request_id,owner_token,state,created_at_utc_unix_ms,analysis_json,spread_definition_json) VALUES(?1,?2,'reserved',?3,?4,?5)",params![request_id,owner,now_ms() as i64,analysis_json,spread_json])?;
        let state:String=tx.query_row("SELECT state FROM reading_requests WHERE request_id=?1",[request_id],|r|r.get(0))?;
        tx.commit()?;
        drop(conn);
        Ok(if inserted==1 {Reservation::Owner} else if state=="interrupted" {Reservation::Interrupted} else if state=="completed" {Reservation::Existing(self.load(request_id)?.ok_or_else(||HistoryError::Data("completed reservation has no reading row".into()))?)} else {Reservation::Busy})
    }

    pub fn create(&self, record: &StoredReading, owner:&str) -> Result<StoredReading, HistoryError> {
        let mut conn = self.connection()?;
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let reservation:Option<(String,String,String,String)>=tx.query_row("SELECT owner_token,state,analysis_json,spread_definition_json FROM reading_requests WHERE request_id=?1",[&record.request_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional()?;
        let Some((reservation_owner,reservation_state,reserved_analysis,reserved_spread))=reservation else{return Err(HistoryError::Data("reading creation reservation does not exist".into()))};
        let analysis_json=serde_json::to_string(&record.analysis).map_err(|e|HistoryError::Data(e.to_string()))?;
        let spread_json=serde_json::to_string(&record.spread).map_err(|e|HistoryError::Data(e.to_string()))?;
        if reservation_state=="completed" {
            let existing=load_by_request(&tx,&record.request_id)?.ok_or_else(||HistoryError::Data("completed reservation has no reading row".into()))?;
            if existing.snapshot!=record.snapshot||existing.analysis!=record.analysis||existing.spread!=record.spread{return Err(HistoryError::Data("idempotency key was already used for different reading input".into()));}
            tx.commit()?;
            return Ok(existing);
        }
        if reservation_owner!=owner||reservation_state!="reserved" { return Err(HistoryError::Data("reading creation reservation is not owned by this operation".into())); }
        if reserved_analysis!=analysis_json||reserved_spread!=spread_json{return Err(HistoryError::Data("reserved request inputs do not match the reading being saved".into()));}
        if let Some(existing) = load_by_request(&tx, &record.request_id)? {
            if existing.snapshot != record.snapshot || existing.analysis != record.analysis || existing.spread != record.spread {
                return Err(HistoryError::Data("idempotency key was already used for different reading input".into()));
            }
            tx.commit()?;
            return Ok(existing);
        }
        let snapshot_json = serde_json::to_string(&record.snapshot).map_err(|e| HistoryError::Data(e.to_string()))?;
        tx.execute("INSERT INTO readings(reading_id,request_id,original_question,normalized_question,question_analysis_json,context,context_source,deck_id,deck_version,tradition_id,spread_id,spread_version,created_at_utc_unix_ms,status,title,card_count,original_locale) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)", params![record.snapshot.reading_id,record.request_id,record.analysis.original_question,record.analysis.normalized_question,analysis_json,record.analysis.context_lens.key(),format!("{:?}",record.analysis.context_source),record.snapshot.deck_id,record.snapshot.deck_version,record.spread.tradition_id.as_deref().unwrap_or(""),record.snapshot.spread_id,record.snapshot.spread_version,record.snapshot.created_at_utc_unix_ms as i64,record.status,record.title,record.snapshot.drawn_cards.len() as i64,record.analysis.locale.code()])?;
        tx.execute("INSERT INTO reading_snapshots(reading_id,schema_version,snapshot_json,spread_definition_json) VALUES(?1,?2,?3,?4)", params![record.snapshot.reading_id,record.snapshot.schema_version,snapshot_json,spread_json])?;
        let completed=tx.execute("UPDATE reading_requests SET state='completed' WHERE request_id=?1 AND owner_token=?2 AND state='reserved'",params![record.request_id,owner])?;
        if completed!=1{return Err(HistoryError::Data("reading reservation could not be completed by its owner".into()));}
        tx.commit()?;
        Ok(record.clone())
    }

    pub fn list_unknown_reservations(&self,locale:&str)->Result<Vec<UnknownReservation>,HistoryError>{
        let conn=self.connection()?;let mut stmt=conn.prepare("SELECT request_id,created_at_utc_unix_ms,analysis_json,spread_definition_json FROM reading_requests WHERE state IN ('reserved','interrupted') ORDER BY created_at_utc_unix_ms DESC")?;
        let rows=stmt.query_map([],|row|{let analysis_json:String=row.get(2)?;let spread_json:String=row.get(3)?;let analysis:QuestionAnalysis=serde_json::from_str(&analysis_json).map_err(|e|rusqlite::Error::FromSqlConversionFailure(2,rusqlite::types::Type::Text,Box::new(e)))?;let spread:SpreadDefinition=serde_json::from_str(&spread_json).map_err(|e|rusqlite::Error::FromSqlConversionFailure(3,rusqlite::types::Type::Text,Box::new(e)))?;Ok(UnknownReservation{request_id:row.get(0)?,created_at_utc_unix_ms:row.get::<_,i64>(1)? as u64,question:analysis.original_question,context:analysis.context_lens.key().into(),spread_name:spread.name.get(locale).cloned().unwrap_or_default()})})?;
        rows.collect::<Result<Vec<_>,_>>().map_err(HistoryError::from)
    }

    pub fn load(&self, request_id: &str) -> Result<Option<StoredReading>, HistoryError> {
        let connection = self.connection()?;
        load_by_request(&connection, request_id)
    }
    pub fn load_by_reading_id(&self, id: &str) -> Result<Option<StoredReading>, HistoryError> {
        let conn = self.connection()?;
        let request: Option<String> = conn.query_row("SELECT request_id FROM readings WHERE reading_id=?1", [id], |r| r.get(0)).optional()?;
        request.map(|key| load_by_request(&conn, &key)).transpose().map(Option::flatten)
    }
    pub fn list(&self, locale:&str) -> Result<Vec<HistoryEntry>, HistoryError> {
        let conn = self.connection()?;
        let mut statement = conn.prepare("SELECT r.reading_id,r.request_id,r.original_question,r.title,r.created_at_utc_unix_ms,r.spread_id,r.spread_version,r.card_count,r.context,r.original_locale,r.status,s.spread_definition_json FROM readings r JOIN reading_snapshots s USING(reading_id) ORDER BY r.created_at_utc_unix_ms DESC,r.reading_id DESC")?;
        let rows = statement.query_map([], |row| {
            let json: String = row.get(11)?;
            let spread: SpreadDefinition = serde_json::from_str(&json).map_err(|e| rusqlite::Error::FromSqlConversionFailure(11, rusqlite::types::Type::Text, Box::new(e)))?;
            Ok(HistoryEntry { reading_id:row.get(0)?,request_id:row.get(1)?,question:row.get(2)?,title:row.get(3)?,created_at_utc_unix_ms:row.get::<_,i64>(4)? as u64,spread_id:row.get(5)?,spread_version:row.get::<_,i64>(6)? as u32,card_count:row.get::<_,i64>(7)? as usize,context:row.get(8)?,locale:row.get(9)?,status:row.get(10)?,spread_name:spread.name.get(locale).cloned().unwrap_or_default() })
        })?;
        rows.collect::<Result<Vec<_>,_>>().map_err(HistoryError::from)
    }
    pub fn save_interpretation(&self, result: &ReadingInterpretation) -> Result<(), HistoryError> {
        let json = serde_json::to_string(result).map_err(|e| HistoryError::Data(e.to_string()))?;
        let complete = serde_json::to_string(&result.incomplete_reasons).map_err(|e| HistoryError::Data(e.to_string()))?;
        let mut conn=self.connection()?;
        let tx=conn.transaction()?;
        tx.execute("INSERT OR IGNORE INTO interpretations(reading_id,locale,engine_version,knowledge_version,outcome,completeness_json,result_json,created_at_utc_unix_ms) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)", params![result.reading_id,result.locale.code(),result.engine_version,result.knowledge_catalog_version,format!("{:?}",result.outcome),complete,json,now_ms() as i64])?;
        tx.execute("UPDATE readings SET status=?2 WHERE reading_id=?1",params![result.reading_id,format!("{:?}",result.outcome)])?;
        tx.commit()?;
        Ok(())
    }
    pub fn interpretation(&self, id: &str, locale: &str, engine: &str, knowledge: u32) -> Result<Option<ReadingInterpretation>, HistoryError> {
        let conn=self.connection()?;
        let row: Option<(String,String,i64,String)>=conn.query_row("SELECT locale,engine_version,knowledge_version,result_json FROM interpretations WHERE reading_id=?1 AND locale=?2 AND engine_version=?3 AND knowledge_version=?4",params![id,locale,engine,knowledge],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional()?;
        row.map(|(stored_locale,stored_engine,stored_knowledge,text)|{
            let result:ReadingInterpretation=serde_json::from_str(&text).map_err(|e|HistoryError::Data(e.to_string()))?;
            if result.locale.code()!=stored_locale||result.engine_version!=stored_engine||result.knowledge_catalog_version as i64!=stored_knowledge{return Err(HistoryError::Data("interpretation metadata does not match its database row".into()))}
            Ok(result)
        }).transpose()
    }
    /// Read the most recent saved result for this locale, regardless of version.
    /// A result in another locale is returned only to distinguish it from no result.
    pub fn saved_interpretation(&self, id: &str, locale: &str) -> Result<Option<ReadingInterpretation>, HistoryError> {
        let conn = self.connection()?;
        let row: Option<(String, String, i64, String)> = conn.query_row(
            "SELECT locale,engine_version,knowledge_version,result_json FROM interpretations WHERE reading_id=?1 ORDER BY (locale=?2) DESC, created_at_utc_unix_ms DESC, engine_version DESC, knowledge_version DESC LIMIT 1",
            params![id, locale], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))
        ).optional()?;
        row.map(|(locale, engine, knowledge, json)| {
            let result: ReadingInterpretation = serde_json::from_str(&json).map_err(|e| HistoryError::Data(e.to_string()))?;
            if result.locale.code() != locale || result.engine_version != engine || i64::from(result.knowledge_catalog_version) != knowledge {
                return Err(HistoryError::Data("interpretation metadata does not match its database row".into()));
            }
            Ok(result)
        }).transpose()
    }
    pub fn rename(&self,id:&str,title:&str)->Result<(),HistoryError>{let changed=self.connection()?.execute("UPDATE readings SET title=?2 WHERE reading_id=?1",params![id,title])?;if changed==0{return Err(HistoryError::Data("reading not found".into()))}Ok(())}
    pub fn delete(&self,id:&str)->Result<(),HistoryError>{
        let mut connection=self.connection()?;
        let transaction=connection.transaction()?;
        let changed=transaction.execute("DELETE FROM readings WHERE reading_id=?1",[id])?;
        if changed==0{return Err(HistoryError::Data("reading not found".into()))}
        transaction.commit()?;
        Ok(())
    }
}

fn load_by_request(conn: &Connection, key: &str) -> Result<Option<StoredReading>, HistoryError> {
    let row: Option<(String,String,String,String,String,i64,String,i64,String,i64,i64,i64,String,String,String,String,String,String,String)> = conn.query_row("SELECT r.question_analysis_json,r.reading_id,r.title,r.status,s.snapshot_json,s.schema_version,r.deck_id,r.deck_version,r.spread_id,r.spread_version,r.created_at_utc_unix_ms,r.card_count,s.spread_definition_json,r.original_question,r.normalized_question,r.context,r.context_source,r.original_locale,r.tradition_id FROM readings r JOIN reading_snapshots s USING(reading_id) WHERE r.request_id=?1",[key],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?,r.get(9)?,r.get(10)?,r.get(11)?,r.get(12)?,r.get(13)?,r.get(14)?,r.get(15)?,r.get(16)?,r.get(17)?,r.get(18)?))).optional()?;
    let Some((analysis_json,id,title,status,snapshot_json,row_schema,deck_id,deck_version,spread_id,spread_version,created_at,card_count,spread_json,row_question,row_normalized,row_context,row_context_source,row_locale,row_tradition))=row else{return Ok(None)};
    let analysis: QuestionAnalysis=serde_json::from_str(&analysis_json).map_err(|e|HistoryError::Data(e.to_string()))?;
    let snapshot: ReadingSnapshot=serde_json::from_str(&snapshot_json).map_err(|e|HistoryError::Data(e.to_string()))?;
    let spread:SpreadDefinition=serde_json::from_str(&spread_json).map_err(|e|HistoryError::Data(e.to_string()))?;
    if snapshot.reading_id!=id||snapshot.schema_version as i64!=row_schema||snapshot.deck_id!=deck_id||snapshot.deck_version as i64!=deck_version||snapshot.spread_id!=spread_id||snapshot.spread_version as i64!=spread_version||snapshot.created_at_utc_unix_ms==0||created_at<0||snapshot.created_at_utc_unix_ms as i64!=created_at||snapshot.drawn_cards.len() as i64!=card_count||spread.id!=spread_id||spread.version as i64!=spread_version||spread.tradition_id.as_deref().unwrap_or("")!=row_tradition||analysis.original_question!=row_question||analysis.normalized_question!=row_normalized||analysis.context_lens.key()!=row_context||format!("{:?}",analysis.context_source)!=row_context_source||analysis.locale.code()!=row_locale||snapshot.original_question!=row_question {
        return Err(HistoryError::Data("reading row metadata does not match the stored analysis, snapshot, or spread".into()));
    }
    snapshot.validate_for_spread(&spread).map_err(|e|HistoryError::Data(e.to_string()))?;
    Ok(Some(StoredReading{request_id:key.into(),analysis,snapshot,spread,title,status}))
}
fn now_ms()->u64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        analyze_question,
        interpretation::InterpretationOutcome,
        CardCatalog, CardOrientation, DrawnCard, Locale, SpreadCatalog,
    };
    fn temporary_database(label:&str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("furry-arcana-history-{label}-{}-{}.sqlite3",std::process::id(),now_ms()))
    }
    fn request_fixture() -> (QuestionAnalysis, SpreadDefinition) {
        let analysis=analyze_question("What should I reflect on?",Locale::En,None).expect("test question should classify");
        let catalog=SpreadCatalog::from_json(include_str!("../../../content/spreads.json")).expect("bundled spreads should parse");
        let spread=catalog.spreads.into_iter().find(|spread|spread.card_count>0).expect("catalog should contain a spread");
        (analysis,spread)
    }
    fn stored_fixture(request_id:&str,analysis:QuestionAnalysis,spread:SpreadDefinition)->StoredReading {
        let cards=CardCatalog::standard();
        let drawn_cards=spread.positions.iter().enumerate().map(|(index,position)|DrawnCard{
            card_id:cards.cards[index].id.clone(),position_id:position.id.clone(),position_index:index,orientation:CardOrientation::Upright,
        }).collect();
        StoredReading{
            request_id:request_id.into(),
            snapshot:ReadingSnapshot{schema_version:1,reading_id:format!("reading-{request_id}"),deck_id:"foundation-deck".into(),deck_version:1,visual_deck:None,spread_id:spread.id.clone(),spread_version:spread.version,created_at_utc_unix_ms:now_ms(),drawing_algorithm_version:"test-fixture".into(),original_question:analysis.original_question.clone(),drawn_cards},
            analysis,spread,title:"Test reading".into(),status:"draw_saved".into(),
        }
    }
    #[test]
    fn first_open_migrates_and_lists_empty_history() {
        let path=temporary_database("migration");
        let repository=ReadingHistoryRepository::open(&path).expect("schema v1 should initialize");
        assert!(repository.list("en").expect("empty history should list").is_empty());
        drop(repository);
        let _=std::fs::remove_file(path);
    }
    #[test]
    fn v1_reading_database_reopens_with_legacy_visual_deck() {
        let path = temporary_database("legacy-v1");
        let (analysis, spread) = request_fixture();
        let repository = ReadingHistoryRepository::open(&path).unwrap();
        let record = stored_fixture("legacy", analysis.clone(), spread.clone());
        assert!(matches!(
            repository.reserve("legacy", "owner", &analysis, &spread),
            Ok(Reservation::Owner)
        ));
        repository.create(&record, "owner").unwrap();
        drop(repository);

        let db = Connection::open(&path).unwrap();
        let mut legacy = serde_json::to_value(&record.snapshot).unwrap();
        legacy.as_object_mut().unwrap().remove("visualDeck");
        db.execute(
            "UPDATE reading_snapshots SET snapshot_json = ?1 WHERE reading_id = ?2",
            params![legacy.to_string(), record.snapshot.reading_id],
        )
        .unwrap();
        // The request journal was the sole schema addition in v2.
        db.execute_batch("DROP TABLE reading_requests; PRAGMA user_version = 1;")
            .unwrap();
        drop(db);

        let migrated = ReadingHistoryRepository::open(&path).unwrap();
        let restored = migrated.load("legacy").unwrap().unwrap();
        let visual = restored.snapshot.visual_deck.as_ref().unwrap();
        assert_eq!(visual.id, "heartspun_tarot");
        assert_eq!(visual.version, 1);
        let mut expected = record.snapshot;
        expected.visual_deck = restored.snapshot.visual_deck.clone();
        assert_eq!(restored.snapshot, expected);
        assert_eq!(migrated.list("en").unwrap().len(), 1);
        let db = migrated.connection().unwrap();
        let version: i64 = db
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 2);
        let violations: i64 = db
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(violations, 0);
        drop(db);
        drop(migrated);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn future_schema_is_rejected_without_recovery() {
        let path=temporary_database("future-version");
        let connection=Connection::open(&path).expect("test database should open");
        connection.pragma_update(None,"journal_mode","DELETE").expect("test journal mode should be set");
        connection.pragma_update(None,"user_version",SCHEMA_VERSION+1).expect("future version should be written");
        drop(connection);
        assert!(matches!(ReadingHistoryRepository::open(&path),Err(HistoryError::UnsupportedSchema(_))));
        let connection=Connection::open(&path).expect("future database should remain readable");
        let mode:String=connection.pragma_query_value(None,"journal_mode",|row|row.get(0)).expect("journal mode should remain readable");
        let version:i64=connection.pragma_query_value(None,"user_version",|row|row.get(0)).expect("schema version should remain readable");
        assert_eq!(mode,"delete");
        assert_eq!(version,SCHEMA_VERSION+1);
        let _=std::fs::remove_file(path);
    }

    #[test]
    fn reservation_survives_restart_as_unknown_and_never_grants_a_second_owner() {
        let path=temporary_database("reservation-restart");
        let (analysis,spread)=request_fixture();
        let repository=ReadingHistoryRepository::open(&path).expect("repository should migrate");
        assert!(matches!(repository.reserve("request-1","owner-a",&analysis,&spread),Ok(Reservation::Owner)));
        drop(repository);
        let reopened=ReadingHistoryRepository::open(&path).expect("repository should reopen");
        assert!(matches!(reopened.reserve("request-1","owner-b",&analysis,&spread),Ok(Reservation::Busy)));
        assert_eq!(reopened.list_unknown_reservations("en").expect("unknown request should list").len(),1);
        drop(reopened);
        let _=std::fs::remove_file(path);
    }

    #[test]
    fn independent_connections_racing_for_one_request_have_one_owner() {
        let path=temporary_database("concurrent-reservation");
        let (analysis,spread)=request_fixture();
        let first=ReadingHistoryRepository::open(&path).expect("repository should migrate");
        let second=ReadingHistoryRepository::open(&path).expect("second repository should share the schema");
        let gate=std::sync::Arc::new(std::sync::Barrier::new(2));
        let left_gate=gate.clone();
        let left_analysis=analysis.clone();
        let left_spread=spread.clone();
        let left=std::thread::spawn(move||{left_gate.wait();first.reserve("request-race","owner-left",&left_analysis,&left_spread).expect("left reservation should resolve")});
        let right_gate=gate.clone();
        let right=std::thread::spawn(move||{right_gate.wait();second.reserve("request-race","owner-right",&analysis,&spread).expect("right reservation should resolve")});
        let outcomes=[left.join().expect("left worker should finish"),right.join().expect("right worker should finish")];
        assert_eq!(outcomes.iter().filter(|outcome|matches!(outcome,Reservation::Owner)).count(),1);
        assert_eq!(outcomes.iter().filter(|outcome|matches!(outcome,Reservation::Busy)).count(),1);
        let _=std::fs::remove_file(path);
    }

    #[test]
    fn completed_request_returns_the_original_saved_snapshot() {
        let path=temporary_database("completed-reservation");
        let (analysis,spread)=request_fixture();
        let repository=ReadingHistoryRepository::open(&path).expect("repository should migrate");
        assert!(matches!(repository.reserve("request-2","owner-a",&analysis,&spread),Ok(Reservation::Owner)));
        let record=stored_fixture("request-2",analysis.clone(),spread.clone());
        let saved=repository.create(&record,"owner-a").expect("reserved reading should save");
        assert_eq!(repository.create(&record,"owner-a").expect("same-snapshot retry should return committed result").snapshot,saved.snapshot);
        match repository.reserve("request-2","owner-b",&analysis,&spread).expect("repeated request should be resolved") {
            Reservation::Existing(existing)=>assert_eq!(existing.snapshot,saved.snapshot),
            _=>panic!("completed request must return its existing saved reading"),
        }
        drop(repository);
        let _=std::fs::remove_file(path);
    }

    #[test]
    fn inconsistent_database_timestamp_is_rejected_on_restore() {
        let path=temporary_database("metadata-mismatch");
        let (analysis,spread)=request_fixture();
        let repository=ReadingHistoryRepository::open(&path).expect("repository should migrate");
        assert!(matches!(repository.reserve("request-3","owner-a",&analysis,&spread),Ok(Reservation::Owner)));
        let record=stored_fixture("request-3",analysis,spread);
        repository.create(&record,"owner-a").expect("test reading should save");
        Connection::open(&path).expect("database should open for fixture tampering")
            .execute("UPDATE readings SET created_at_utc_unix_ms=created_at_utc_unix_ms+1 WHERE request_id='request-3'",[])
            .expect("test row should be made inconsistent");
        assert!(matches!(repository.load("request-3"),Err(HistoryError::Data(_))));
        drop(repository);
        let _=std::fs::remove_file(path);
    }

    #[test]
    fn exact_interpretation_lookup_rejects_json_metadata_not_matching_database_key() {
        let path=temporary_database("interpretation-row-mismatch");
        let (analysis,spread)=request_fixture();
        let repository=ReadingHistoryRepository::open(&path).expect("repository should migrate");
        assert!(matches!(repository.reserve("request-4","owner-a",&analysis,&spread),Ok(Reservation::Owner)));
        let record=stored_fixture("request-4",analysis.clone(),spread.clone());
        repository.create(&record,"owner-a").expect("test reading should save");
        let result=ReadingInterpretation{
            response_schema_version:1,engine_version:"wrong-engine".into(),outcome:InterpretationOutcome::Incomplete,locale:Locale::En,
            reading_id:record.snapshot.reading_id.clone(),deck_id:record.snapshot.deck_id.clone(),deck_version:record.snapshot.deck_version,
            spread_id:record.snapshot.spread_id.clone(),spread_version:record.snapshot.spread_version,question_analysis_version:analysis.analysis_version,
            tradition_id:"Rider-Waite-Smith".into(),knowledge_catalog_version:1,question_context:analysis.context_lens,summary:String::new(),spread_synthesis:String::new(),
            positions:vec![],relationships:vec![],observations:vec![],practical_guidance:vec![],follow_up_questions:vec![],notices:vec![],incomplete_reasons:vec![],
        };
        let json=serde_json::to_string(&result).expect("fixture interpretation should serialize");
        repository.connection().expect("connection should be available").execute(
            "INSERT INTO interpretations(reading_id,locale,engine_version,knowledge_version,outcome,completeness_json,result_json,created_at_utc_unix_ms) VALUES(?1,'en','expected-engine',1,'Incomplete','[]',?2,1)",
            params![record.snapshot.reading_id,json],
        ).expect("mismatched fixture should insert");
        assert!(matches!(repository.interpretation(&record.snapshot.reading_id,"en","expected-engine",1),Err(HistoryError::Data(_))));
        drop(repository);
        let _=std::fs::remove_file(path);
    }
}

