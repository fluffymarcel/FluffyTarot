//! Profile recovery copies a selected legacy installation into a separate profile.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use fs2::FileExt;
use rusqlite::{Connection, OpenFlags, backup::Backup};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

const HISTORY: &str = "reading-history.sqlite3";
const CHAT: &str = "yumiko-chat.sqlite3";
const MARKER: &str = "recovery-v1.json";
const WEB_STORES: &[&str] = if cfg!(windows) {
    &[
        "EBWebView/Default/Local Storage",
        "EBWebView/Default/IndexedDB",
    ]
} else {
    &[
        "localstorage",
        "indexeddb",
        "IndexedDB",
        "databases",
        "storage",
    ]
};

#[derive(Clone)]
struct Source {
    data: PathBuf,
    web: PathBuf,
}

pub struct ProfileRecovery {
    root: PathBuf,
    active: String,
    sources: Mutex<Vec<Source>>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Counts {
    readings: i64,
    conversations: i64,
    messages: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    id: String,
    path: PathBuf,
    counts: Counts,
    preferences: bool,
    status: &'static str,
    active: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Recovered {
    source: PathBuf,
    backup: PathBuf,
    counts: Counts,
    hashes: Vec<(String, String)>,
}

#[derive(Debug)]
enum RecoveryError {
    Unavailable,
    NewerSchema,
    Busy,
}

impl From<io::Error> for RecoveryError {
    fn from(_: io::Error) -> Self {
        Self::Unavailable
    }
}

impl From<rusqlite::Error> for RecoveryError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Unavailable
    }
}

impl RecoveryError {
    fn code(&self) -> &'static str {
        match self {
            Self::Unavailable => "unavailable",
            Self::NewerSchema => "newerSchema",
            Self::Busy => "busy",
        }
    }
}

fn select_existing(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path.join("active-v1")) {
        Ok(id) if valid_id(&id) && (id == "default" || path.join(&id).join(MARKER).is_file()) => {
            Ok(id)
        }
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid active profile marker",
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok("default".into()),
        Err(error) => Err(error),
    }
}

fn valid_id(id: &str) -> bool {
    id == "default" || id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn source_id(path: &Path) -> String {
    let path = path.to_string_lossy();
    let key = if cfg!(windows) {
        path.to_lowercase()
    } else {
        path.into_owned()
    };
    Sha256::digest(key.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn has_web(path: &Path) -> bool {
    WEB_STORES.iter().any(|entry| path.join(entry).is_dir())
}

impl ProfileRecovery {
    pub fn new(
        app: &tauri::AppHandle,
        legacy_data: PathBuf,
        legacy_web: PathBuf,
    ) -> io::Result<Self> {
        let root = legacy_data.join("profiles-v1");
        fs::create_dir_all(&root)?;
        let root = root.canonicalize()?;
        let active = select_existing(&root)?;
        let mut recovery = Self {
            root,
            active,
            sources: Mutex::new(Vec::new()),
        };
        recovery.add_source(legacy_data, Some(legacy_web));
        if let Some(parent) = std::env::current_exe()?.parent() {
            recovery.add_source(parent.join("app-data"), None);
        }
        for parent in [
            app.path().desktop_dir().ok(),
            app.path().download_dir().ok(),
        ]
        .into_iter()
        .flatten()
        {
            for name in ["FluffyTarot", "FluffyTarrot"] {
                recovery.add_source(parent.join(name).join("app-data"), None);
            }
        }
        for entry in fs::read_dir(&recovery.root)?.flatten() {
            if !valid_id(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let Some(profile) = fs::read(entry.path().join(MARKER))
                .ok()
                .and_then(|data| serde_json::from_slice::<Recovered>(&data).ok())
            else {
                continue;
            };
            let sources = recovery.sources.get_mut().expect("profile discovery mutex");
            if !sources.iter().any(|item| item.data == profile.source) {
                sources.push(Source {
                    web: profile.source.clone(),
                    data: profile.source,
                });
            }
        }
        Ok(recovery)
    }

    fn add_source(&mut self, data: PathBuf, web: Option<PathBuf>) {
        if let Some(source) = self.source(data, web) {
            let sources = self.sources.get_mut().expect("profile discovery mutex");
            if !sources.iter().any(|item| item.data == source.data) {
                sources.push(source);
            }
        }
    }

    fn source(&self, folder: PathBuf, web: Option<PathBuf>) -> Option<Source> {
        let has_db = |path: &Path| path.join(HISTORY).is_file() || path.join(CHAT).is_file();
        let folder = if !has_db(&folder) && !has_web(&folder) && folder.join("app-data").is_dir() {
            folder.join("app-data")
        } else {
            folder
        };
        let data = folder.canonicalize().ok()?;
        if data.starts_with(&self.root) {
            return None;
        }
        let web = web
            .filter(|path| has_web(path))
            .unwrap_or_else(|| data.clone());
        (has_db(&data) || has_web(&web)).then_some(Source { data, web })
    }

    pub fn directory(&self) -> PathBuf {
        self.root.join(&self.active)
    }

    pub fn legacy_ai_directory(&self, fallback: PathBuf) -> PathBuf {
        fs::read(self.directory().join(MARKER))
            .ok()
            .and_then(|data| serde_json::from_slice::<Recovered>(&data).ok())
            .map(|recovered| recovered.source)
            .unwrap_or(fallback)
    }

    fn describe(&self, source: &Source) -> Candidate {
        let id = source_id(&source.data);
        let imported = self.root.join(&id).join(MARKER).is_file();
        let stats = if imported {
            profile_counts(&self.root.join(&id))
        } else {
            profile_counts(&source.data)
        };
        let (counts, status) = match stats {
            Ok(counts) => (counts, if imported { "recovered" } else { "available" }),
            Err(error) => (Counts::default(), error.code()),
        };
        let active = id == self.active;
        Candidate {
            id,
            path: source.data.clone(),
            counts,
            preferences: has_web(&source.web),
            status,
            active,
        }
    }

    fn activate(&self, id: &str) -> Result<(), RecoveryError> {
        if !valid_id(id) {
            return Err(RecoveryError::Unavailable);
        }
        let pending = self.root.join(format!("active-{}.tmp", nonce()?));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&pending)?;
        use io::Write;
        file.write_all(id.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(pending, self.root.join("active-v1"))?;
        Ok(())
    }

    fn restore(&self, id: &str) -> Result<(), RecoveryError> {
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.root.join("recovery.lock"))?;
        FileExt::try_lock_exclusive(&lock).map_err(|_| RecoveryError::Busy)?;
        if id == "default" {
            return self.activate(id);
        }
        let source = self
            .sources
            .lock()
            .map_err(|_| RecoveryError::Unavailable)?
            .iter()
            .find(|source| source_id(&source.data) == id)
            .cloned()
            .ok_or(RecoveryError::Unavailable)?;
        let destination = self.root.join(id);
        if destination.join(MARKER).is_file() {
            return self.activate(id);
        }
        let manifest = recover(&self.root, &source, &destination)?;
        // The selected copy becomes active only after backup and verification finish.
        debug_assert!(manifest.backup.is_dir());
        self.activate(id)
    }
}

fn open_readonly(path: &Path) -> Result<Connection, RecoveryError> {
    if !fs::symlink_metadata(path)?.file_type().is_file() {
        return Err(RecoveryError::Unavailable);
    }
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(2))?;
    Ok(db)
}

fn counts(db: &Connection, name: &str) -> Result<Counts, RecoveryError> {
    let version: i64 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let max = if name == HISTORY {
        super::reading_history::SCHEMA_VERSION
    } else {
        super::yumiko_chat_storage::SCHEMA_VERSION
    };
    if version > max {
        return Err(RecoveryError::NewerSchema);
    }
    if version < 1 {
        return Err(RecoveryError::Unavailable);
    }
    Ok(if name == HISTORY {
        Counts {
            readings: db.query_row("SELECT COUNT(*) FROM readings", [], |r| r.get(0))?,
            ..Default::default()
        }
    } else {
        Counts {
            conversations: db.query_row(
                if version == 1 {
                    "SELECT COUNT(*) FROM conversation"
                } else {
                    "SELECT COUNT(*) FROM conversations"
                },
                [],
                |r| r.get(0),
            )?,
            messages: db.query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))?,
            ..Default::default()
        }
    })
}

fn profile_counts(path: &Path) -> Result<Counts, RecoveryError> {
    let mut result = Counts::default();
    for name in [HISTORY, CHAT] {
        let file = path.join(name);
        if !file.try_exists()? {
            continue;
        }
        let current = counts(&open_readonly(&file)?, name)?;
        result.readings += current.readings;
        result.conversations += current.conversations;
        result.messages += current.messages;
    }
    Ok(result)
}

fn verify(db: &Connection) -> Result<(), RecoveryError> {
    let mut statement = db.prepare("PRAGMA integrity_check")?;
    let mut rows = statement.query([])?;
    if rows
        .next()?
        .map(|row| row.get::<_, String>(0))
        .transpose()?
        .as_deref()
        != Some("ok")
        || rows.next()?.is_some()
    {
        return Err(RecoveryError::Unavailable);
    }
    Ok(())
}

fn hash(path: &Path) -> Result<String, RecoveryError> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let size = file.read(&mut buffer)?;
        if size == 0 {
            return Ok(hash
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect());
        }
        hash.update(&buffer[..size]);
    }
}

fn nonce() -> Result<String, RecoveryError> {
    getrandom::u64()
        .map(|value| format!("{value:016x}"))
        .map_err(|_| RecoveryError::Unavailable)
}

fn web_files(
    path: &Path,
    relative: &Path,
    files: &mut Vec<(PathBuf, String)>,
) -> Result<(), RecoveryError> {
    let directory = path.join(relative);
    if !directory.try_exists()? {
        return Ok(());
    }
    if !fs::symlink_metadata(&directory)?.file_type().is_dir() {
        return Err(RecoveryError::Unavailable);
    }
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let relative = relative.join(entry.file_name());
        if kind.is_dir() {
            web_files(path, &relative, files)?;
        } else if kind.is_file() && entry.file_name() == "LOCK" {
            // WebView recreates its own lock when it opens the copied profile.
        } else if kind.is_file() {
            files.push((relative, hash(&entry.path())?));
        } else {
            return Err(RecoveryError::Unavailable);
        }
    }
    Ok(())
}

fn web_snapshot(root: &Path) -> Result<Vec<(PathBuf, String)>, RecoveryError> {
    let mut result = Vec::new();
    for name in WEB_STORES {
        web_files(root, Path::new(name), &mut result)?;
    }
    result.sort_unstable();
    Ok(result)
}

fn copy_web(source: &Path, backup: &Path, staged: &Path) -> Result<(), RecoveryError> {
    let before = web_snapshot(source)?;
    for (relative, digest) in &before {
        let file = backup.join(relative);
        fs::create_dir_all(file.parent().ok_or(RecoveryError::Unavailable)?)?;
        fs::copy(source.join(relative), &file)?;
        if hash(&file)? != *digest {
            return Err(RecoveryError::Busy);
        }
        let live = staged.join(relative);
        fs::create_dir_all(live.parent().ok_or(RecoveryError::Unavailable)?)?;
        fs::copy(&file, &live)?;
        if hash(&live)? != *digest {
            return Err(RecoveryError::Unavailable);
        }
    }
    if web_snapshot(source)? != before {
        return Err(RecoveryError::Busy);
    }
    Ok(())
}

fn recover(root: &Path, source: &Source, destination: &Path) -> Result<Recovered, RecoveryError> {
    let token = nonce()?;
    let backup = root.join("backups").join(&token);
    fs::create_dir_all(root.join("backups"))?;
    fs::create_dir(&backup)?;
    let stage = root.join(format!("recovering-{token}"));
    fs::create_dir(&stage)?;
    let mut manifest = Recovered {
        source: source.data.clone(),
        backup: backup.clone(),
        counts: Counts::default(),
        hashes: Vec::new(),
    };
    for name in [HISTORY, CHAT] {
        let path = source.data.join(name);
        if !path.try_exists()? {
            continue;
        }
        let db = open_readonly(&path)?;
        let tx = db.unchecked_transaction()?;
        verify(&tx)?;
        let expected = counts(&tx, name)?;
        let saved = backup.join(name);
        {
            let mut out = Connection::open(&saved)?;
            Backup::new(&tx, &mut out)?.run_to_completion(128, Duration::from_millis(25), None)?;
            verify(&out)?;
            if counts(&out, name)? != expected {
                return Err(RecoveryError::Unavailable);
            }
        }
        let digest = hash(&saved)?;
        let target = stage.join(name);
        fs::copy(&saved, &target)?;
        OpenOptions::new().write(true).open(&target)?.sync_all()?;
        if hash(&target)? != digest {
            return Err(RecoveryError::Unavailable);
        }
        manifest.hashes.push((name.into(), digest));
        manifest.counts.readings += expected.readings;
        manifest.counts.conversations += expected.conversations;
        manifest.counts.messages += expected.messages;
    }
    copy_web(&source.web, &backup.join("webview"), &stage.join("webview"))?;
    if manifest.hashes.is_empty() && !has_web(&stage.join("webview")) {
        return Err(RecoveryError::Unavailable);
    }
    let marker = serde_json::to_vec_pretty(&manifest).map_err(|_| RecoveryError::Unavailable)?;
    fs::write(backup.join(MARKER), &marker)?;
    fs::write(stage.join(MARKER), marker)?;
    fs::rename(stage, destination)?;
    Ok(manifest)
}

#[tauri::command]
pub async fn list_profile_recovery(app: tauri::AppHandle) -> Result<Vec<Candidate>, &'static str> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<ProfileRecovery>();
        let sources = state.sources.lock().map_err(|_| "unavailable")?.clone();
        let mut items: Vec<_> = sources
            .iter()
            .map(|source| state.describe(source))
            .collect();
        if state.active != "default" {
            let path = state.root.join("default");
            let counts = profile_counts(&path).unwrap_or_default();
            items.push(Candidate {
                id: "default".into(),
                counts,
                preferences: has_web(&path.join("webview")),
                path,
                status: "recovered",
                active: false,
            });
        }
        Ok(items)
    })
    .await
    .map_err(|_| "unavailable")?
}

#[tauri::command]
pub async fn choose_profile_recovery(
    app: tauri::AppHandle,
) -> Result<Option<Candidate>, &'static str> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app.dialog().file().blocking_pick_folder() else {
            return Ok(None);
        };
        let state = app.state::<ProfileRecovery>();
        let source = state
            .source(folder.into_path().map_err(|_| "unavailable")?, None)
            .ok_or("unavailable")?;
        let candidate = state.describe(&source);
        let mut sources = state.sources.lock().map_err(|_| "unavailable")?;
        if !sources.iter().any(|item| item.data == source.data) {
            sources.push(source);
        }
        Ok(Some(candidate))
    })
    .await
    .map_err(|_| "unavailable")?
}

#[tauri::command]
pub async fn restore_profile_copy(app: tauri::AppHandle, id: String) -> Result<(), &'static str> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<ProfileRecovery>()
            .restore(&id)
            .map_err(|error| error.code())
    })
    .await
    .map_err(|_| "unavailable")?
}

#[tauri::command]
pub fn restart_after_recovery(app: tauri::AppHandle) {
    app.state::<super::local_ai::LocalAiManager>().shutdown();
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let dir =
                std::env::temp_dir().join(format!("fluffytarrot-recovery-{}", nonce().unwrap()));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn copies_wal_data_and_preferences_without_replacing_either_profile() {
        let fixture = Fixture::new();
        let legacy = fixture.0.join("legacy");
        let root = fixture.0.join("profiles");
        fs::create_dir(&legacy).unwrap();
        fs::create_dir(&root).unwrap();
        let db = Connection::open(legacy.join(HISTORY)).unwrap();
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA user_version=2;
            CREATE TABLE readings(id TEXT PRIMARY KEY, snapshot TEXT);
            INSERT INTO readings VALUES('r1','synthetic snapshot');",
        )
        .unwrap();
        let chat = Connection::open(legacy.join(CHAT)).unwrap();
        chat.execute_batch(
            "PRAGMA user_version=1; CREATE TABLE conversation(singleton INTEGER);
            CREATE TABLE messages(id INTEGER); INSERT INTO conversation VALUES(1);
            INSERT INTO messages VALUES(9);",
        )
        .unwrap();
        let store = legacy.join(WEB_STORES[0]);
        fs::create_dir_all(&store).unwrap();
        fs::write(store.join("synthetic"), b"settings").unwrap();

        let original_db = hash(&legacy.join(HISTORY)).unwrap();
        let original_wal = hash(&legacy.join(format!("{HISTORY}-wal"))).unwrap();
        let source = Source {
            data: legacy.clone(),
            web: legacy.clone(),
        };
        let id = source_id(&legacy);
        let recovery = ProfileRecovery {
            root: root.clone(),
            active: "default".into(),
            sources: Mutex::new(vec![source]),
        };
        assert_eq!(select_existing(&root).unwrap(), "default");
        recovery.restore(&id).unwrap();
        assert_eq!(select_existing(&root).unwrap(), id);
        assert_eq!(
            profile_counts(&root.join(&id)).unwrap(),
            Counts {
                readings: 1,
                conversations: 1,
                messages: 1
            }
        );
        assert_eq!(
            fs::read(
                root.join(&id)
                    .join("webview")
                    .join(WEB_STORES[0])
                    .join("synthetic")
            )
            .unwrap(),
            b"settings"
        );
        let restored = open_readonly(&root.join(&id).join(HISTORY)).unwrap();
        assert_eq!(
            restored
                .query_row("SELECT snapshot FROM readings", [], |r| r
                    .get::<_, String>(0))
                .unwrap(),
            "synthetic snapshot"
        );
        recovery.restore(&id).unwrap();
        assert_eq!(fs::read_dir(root.join("backups")).unwrap().count(), 1);
        assert_eq!(hash(&legacy.join(HISTORY)).unwrap(), original_db);
        assert_eq!(
            hash(&legacy.join(format!("{HISTORY}-wal"))).unwrap(),
            original_wal
        );
        recovery.restore("default").unwrap();
        assert_eq!(select_existing(&root).unwrap(), "default");
    }

    #[test]
    fn leaves_a_future_schema_unselected() {
        let fixture = Fixture::new();
        let legacy = fixture.0.join("legacy");
        fs::create_dir(&legacy).unwrap();
        let root = fixture.0.join("profiles");
        fs::create_dir(&root).unwrap();
        let db = Connection::open(legacy.join(HISTORY)).unwrap();
        db.pragma_update(
            None,
            "user_version",
            super::super::reading_history::SCHEMA_VERSION + 1,
        )
        .unwrap();
        drop(db);
        let before = hash(&legacy.join(HISTORY)).unwrap();
        let id = source_id(&legacy);
        let source = Source {
            data: legacy.clone(),
            web: legacy.clone(),
        };
        let recovery = ProfileRecovery {
            root: root.clone(),
            active: "default".into(),
            sources: Mutex::new(vec![source]),
        };
        assert!(matches!(
            recovery.restore(&id),
            Err(RecoveryError::NewerSchema)
        ));
        assert_eq!(select_existing(&root).unwrap(), "default");
        assert!(!root.join(&id).exists());
        assert_eq!(hash(&legacy.join(HISTORY)).unwrap(), before);
    }
}
