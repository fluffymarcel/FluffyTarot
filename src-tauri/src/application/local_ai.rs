//! User-started, app-data-only local model and CPU runtime manager.
//! The candidate is experimental and is never enabled for normal readings here.

use super::{ai_diagnostics::{self, DiagnosticResult}, ai_server::{self, Service, ServiceStatus}, ai_storage, yumiko_chat::ChatJobs};
use crate::domain::Locale;

use futures_util::StreamExt;
use reqwest::redirect::Policy;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, OnceLock, RwLock},
    time::{Duration, Instant},
};

const MODEL_NAME: &str = "Qwen3-0.6B-Q2_K.gguf";
const MODEL_SHA256: &str = "c8cda5114c0efab54a3b68b12ff8b2ce1d22582c00653a306ccf5f89c71ddf28";
const MODEL_URL: &str = "https://huggingface.co/unsloth/Qwen3-0.6B-GGUF/resolve/060ae942940c11394cfb1a7313ddcb92c2c4db11/Qwen3-0.6B-Q2_K.gguf";
const MODEL_REVISION: &str = "060ae942940c11394cfb1a7313ddcb92c2c4db11";
const RUNTIME_VERSION: &str = "llama.cpp b13043 (CPU)";
const RUNTIME_MAX_BYTES: u64 = 100_000_000;
const MODEL_MAX_BYTES: u64 = 400_000_000;
const MODEL_MARKER: &str = "models/qwen3-0.6b-installed.sha256";
const RUNTIME_DIRECTORY: &str = "runtime/llama-b13043";
const RUNTIME_MARKER: &str = "fluffytarrot-runtime.sha256";
pub(super) const INFERENCE_BUSY: &str = "A local AI operation is active.";

struct ActiveInference {
    cancel: Arc<AtomicBool>,
    chat: bool,
}

struct ActiveInferenceGuard(Arc<Mutex<Option<ActiveInference>>>);
impl Drop for ActiveInferenceGuard {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

#[derive(Default)]
struct ExperimentalRequests {
    next: Mutex<u64>,
    entries: Mutex<HashMap<String, (Arc<AtomicBool>, bool, bool)>>,
}

/// Owns a claimed reservation through validation and inference, including unwinding.
pub(super) struct ExperimentalRequest {
    id: String,
    cancel: Arc<AtomicBool>,
    registry: Arc<ExperimentalRequests>,
}
impl ExperimentalRequest {
    pub(super) fn is_cancelled(&self) -> bool { self.cancel.load(Ordering::Acquire) }
}
impl Drop for ExperimentalRequest {
    fn drop(&mut self) {
        self.registry.entries.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.id);
    }
}

#[derive(serde::Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StorageLocation {
    schema_version: u32,
    root: PathBuf,
    model_path: PathBuf,
    model_revision: String,
    model_sha256: String,
    runtime_path: PathBuf,
    runtime_version: String,
    runtime_archive_sha256: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiStatus {
    pub model_state: String,
    pub model_received: u64,
    pub model_total: Option<u64>,
    pub model_path: Option<String>,
    pub model_size: Option<u64>,
    pub model_error: Option<String>,
    pub model_sha256: String,
    pub model_revision: String,
    pub model_url: String,
    pub runtime_state: String,
    pub runtime_received: u64,
    pub runtime_total: Option<u64>,
    pub runtime_path: Option<String>,
    pub runtime_error: Option<String>,
    pub runtime_sha256: String,
    pub runtime_version: String,
    pub storage_error: Option<String>,
    pub runtime_url: Option<String>,
    pub local_test_state: String,
    pub diagnostics: Vec<DiagnosticResult>,
    pub qualification_state: String,
    pub inference_state: String,
    pub chat_generating: bool,
    pub experimental_request_id: Option<String>,
    pub diagnostic_request_id: Option<String>,
    service: Option<ServiceStatus>,
    pub storage_path: String,
    pub default_storage_path: String,
    pub runtime_size: Option<u64>,
    pub available_bytes: Option<u64>,
}

#[derive(Clone)]
pub struct LocalAiManager {
    default_root: Arc<PathBuf>,
    legacy_root: Arc<PathBuf>,
    root: Arc<OnceLock<RwLock<PathBuf>>>,
    migration_warning: Arc<Mutex<Option<String>>>,
    service: Arc<Mutex<Service>>,
    execution: Arc<Mutex<()>>,
    status: Arc<OnceLock<Mutex<LocalAiStatus>>>,
    model_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    runtime_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    inference_cancel: Arc<Mutex<Option<ActiveInference>>>,
    experimental_requests: Arc<ExperimentalRequests>,
    pub(super) chat_jobs: Arc<ChatJobs>,
}

impl LocalAiManager {
    pub fn new(legacy_app_data: PathBuf, stable_app_data: PathBuf) -> Self {
        Self {
            default_root: Arc::new(stable_app_data.join("local-ai")),
            legacy_root: Arc::new(legacy_app_data.join("local-ai")),
            root: Default::default(), service: Default::default(), execution: Default::default(),
            migration_warning: Default::default(),
            status: Default::default(),
            model_cancel: Default::default(),
            runtime_cancel: Default::default(),
            inference_cancel: Default::default(),
            experimental_requests: Default::default(),
            chat_jobs: Default::default(),
        }
    }

    fn location_file(&self) -> PathBuf {
        self.default_root.with_file_name("local-ai-location.json")
    }

    fn location(&self) -> &RwLock<PathBuf> {
        self.root.get_or_init(|| RwLock::new(self.initial_location()))
    }

    fn remember_location(&self, root: &Path) -> Result<(), String> {
        let file = self.location_file();
        ai_storage::check_path(&file)?;
        fs::create_dir_all(file.parent().ok_or("Missing local AI data directory.")?).map_err(display_io)?;
        ai_storage::save_location(&file, &StorageLocation {
            schema_version: 1,
            root: root.to_path_buf(),
            model_path: Path::new("models").join(MODEL_NAME),
            model_revision: MODEL_REVISION.into(),
            model_sha256: MODEL_SHA256.into(),
            runtime_path: RUNTIME_DIRECTORY.into(),
            runtime_version: RUNTIME_VERSION.into(),
            runtime_archive_sha256: runtime_release().1,
        })
    }

    fn initial_location(&self) -> PathBuf {
        let config = self.location_file();
        let legacy = self.legacy_root.as_ref();
        let mut fallback = self.default_root.as_ref();
        let mut discover = || -> Result<Option<PathBuf>, String> {
            ai_storage::check_path(&config)?;
            if config.try_exists().map_err(display_io)? {
                let saved: StorageLocation = serde_json::from_slice(&fs::read(&config).map_err(display_io)?)
                    .map_err(|error| format!("The saved AI location could not be read: {error}"))?;
                if saved.schema_version != 1 || !saved.root.is_absolute() {
                    return Err("The saved AI location has an unsupported format.".into());
                }
                return Ok(Some(saved.root));
            }
            if legacy == self.default_root.as_ref() { return Ok(None); }
            let previous = legacy.with_file_name("local-ai-location.json");
            ai_storage::check_path(&previous)?;
            if previous.try_exists().map_err(display_io)? {
                let saved: PathBuf = serde_json::from_slice(&fs::read(previous).map_err(display_io)?)
                    .map_err(|error| format!("The previous AI location could not be read: {error}"))?;
                if !saved.is_absolute() { return Err("The previous AI location is invalid.".into()); }
                if saved.file_name().is_some_and(|name| name != "local-ai") {
                    let _lock = self.profile_lock()?;
                    self.remember_location(&saved)?;
                    return Ok(Some(saved));
                }
            }
            ai_storage::check_path(legacy)?;
            if !legacy.try_exists().map_err(display_io)? { return Ok(None); }
            fallback = legacy;
            // An older Settings visit may have created empty directories.
            if !legacy.join("models").join(MODEL_NAME).exists() && !legacy.join(RUNTIME_DIRECTORY).exists() {
                return Ok(None);
            }
            let _lock = self.profile_lock()?;
            Self::copy_installation(legacy, &self.default_root)?;
            self.remember_location(&self.default_root)?;
            Ok(None)
        };
        match discover() {
            Ok(root) => root.unwrap_or_else(|| (*self.default_root).clone()),
            Err(error) => {
                if let Ok(mut warning) = self.migration_warning.lock() {
                    *warning = Some(format!("Local AI storage migration paused. Existing files were retained. {error}"));
                }
                fallback.clone()
            }
        }
    }

    fn root(&self) -> PathBuf {
        self.location().read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn state(&self) -> &Mutex<LocalAiStatus> {
        self.status.get_or_init(|| Mutex::new(Self::inspect_storage(&self.root())))
    }

    fn inspect_storage(root: &Path) -> LocalAiStatus {
        let storage_error = ai_storage::prepare(root)
            .err()
            .map(|error| format!("{}: {error}", root.display()));
        let model_path = root.join("models").join(MODEL_NAME);
        let model_marker = root.join(MODEL_MARKER);
        let model_installed = storage_error.is_none() && ai_storage::check_path(&model_path).is_ok() && model_path.is_file()
            && (marker_matches(&model_marker, MODEL_SHA256)
                || (verify_model(&model_path).is_ok() && write_marker(&model_marker, MODEL_SHA256).is_ok()));
        let model_size = if model_installed { fs::metadata(&model_path).ok().map(|metadata| metadata.len()) } else { None };
        let (runtime_url, runtime_sha) = runtime_release();
        let runtime_dir = root.join(RUNTIME_DIRECTORY);
        let runtime_marker = runtime_dir.join(RUNTIME_MARKER);
        let runtime_installed = storage_error.is_none() && ai_storage::check_path(&runtime_dir).is_ok()
            && ai_storage::runtime_folder(&runtime_dir).join(server_name()).is_file()
            && (marker_matches(&runtime_marker, &runtime_sha)
                || (ai_storage::verified_server(&runtime_dir).is_ok() && write_marker(&runtime_marker, &runtime_sha).is_ok()));
        LocalAiStatus {
            model_state: if storage_error.is_some() { "unavailable" } else if model_installed { "installed" } else if model_path.is_file() { "downloaded" } else { "not_installed" }.into(),
            model_received: 0, model_total: None,
            model_path: model_installed.then(|| model_path.to_string_lossy().into_owned()), model_size, model_error: None,
            model_sha256: MODEL_SHA256.into(), model_revision: MODEL_REVISION.into(), model_url: MODEL_URL.into(),
            runtime_state: if storage_error.is_some() { "unavailable" } else if runtime_installed { "installed" } else if runtime_dir.is_dir() { "downloaded" } else if runtime_url.is_some() { "not_installed" } else { "unavailable" }.into(),
            runtime_received: 0, runtime_total: None,
            runtime_path: runtime_installed.then(|| runtime_dir.to_string_lossy().into_owned()), runtime_error: None,
            runtime_sha256: runtime_sha, runtime_version: RUNTIME_VERSION.into(), runtime_url,
            local_test_state: "not_run".into(), diagnostics: Vec::new(),
            qualification_state: "rejected".into(), inference_state: "idle".into(), chat_generating: false, experimental_request_id: None, diagnostic_request_id: None, storage_error,
            service: None, storage_path: String::new(), default_storage_path: String::new(),
            runtime_size: runtime_installed.then(|| runtime_size(&runtime_dir)).flatten(), available_bytes: None,
        }
    }

    pub fn status(&self) -> LocalAiStatus {
        let mut snapshot = self.state().lock().map(|mut status| {
            if status.storage_error.is_some() { *status = Self::inspect_storage(&self.root()); }
            status.clone()
        }).unwrap_or_else(|_| LocalAiStatus {
            model_state: "failed".into(), model_received: 0, model_total: None, model_path: None, model_size: None,
            model_error: Some("Local model manager state is unavailable.".into()), model_sha256: MODEL_SHA256.into(),
            model_revision: MODEL_REVISION.into(), model_url: MODEL_URL.into(), runtime_state: "failed".into(),
            runtime_received: 0, runtime_total: None, runtime_path: None, runtime_error: None, runtime_sha256: String::new(),
            runtime_version: RUNTIME_VERSION.into(), runtime_url: None, storage_error: Some("Manager state unavailable".into()), local_test_state: "failed".into(), diagnostics: Vec::new(),
            qualification_state: "rejected".into(), inference_state: "failed".into(), chat_generating: false, experimental_request_id: None, diagnostic_request_id: None,
            service: None, storage_path: String::new(), default_storage_path: String::new(),
            runtime_size: None, available_bytes: None,
        });
        if let Ok(mut service) = self.service.lock() {
            service.poll();
            snapshot.service = Some(service.status.clone());
        }
        snapshot.chat_generating = self.inference_cancel.lock()
            .is_ok_and(|active| active.as_ref().is_some_and(|request| request.chat));
        if let Ok(entries) = self.experimental_requests.entries.lock() {
            snapshot.experimental_request_id = entries.iter().find(|(_, (_, started, diagnostic))| *started && !*diagnostic).map(|(id, _)| id.clone());
            snapshot.diagnostic_request_id = entries.iter().find(|(_, (_, started, diagnostic))| *started && *diagnostic).map(|(id, _)| id.clone());
        }
        let root = self.root();
        snapshot.storage_path = root.to_string_lossy().into_owned();
        snapshot.default_storage_path = self.default_root.to_string_lossy().into_owned();
        snapshot.available_bytes = fs2::available_space(&root).ok();
        if let Ok(warning) = self.migration_warning.lock() {
            if snapshot.model_error.is_none() { snapshot.model_error = warning.clone(); }
        }
        snapshot
    }

    pub fn start_model_download(&self) -> Result<(), String> {
        let _guard = self.lock_execution()?;
        let state = self.state();
        let lock = self.download_lock()?;
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut status = state.lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
            if !matches!(status.model_state.as_str(), "not_installed" | "failed") { return Err("A model download is already active.".into()); }
            status.model_state = "downloading".into(); status.model_received = 0; status.model_total = None; status.model_error = None;
        }
        *self.model_cancel.lock().map_err(|_| "Local model manager state is unavailable.".to_owned())? = Some(cancel.clone());
        let manager = self.clone();
        tauri::async_runtime::spawn(async move {
            manager.download_model(cancel).await;
            drop(lock);
            manager.schedule_auto_start();
        });
        Ok(())
    }

    pub fn cancel_model_download(&self) {
        if let Ok(cancel) = self.model_cancel.lock() { if let Some(cancel) = cancel.as_ref() { cancel.store(true, Ordering::Relaxed); } }
    }

    async fn download_model(&self, cancel: Arc<AtomicBool>) {
        let directory = self.root().join("models");
        let final_path = directory.join(MODEL_NAME);
        let partial = self.root().join("staging").join(format!("{MODEL_NAME}.partial"));
        let result = async {
            fs::create_dir_all(&directory).map_err(display_io)?;
            if final_path.exists() { return Err("A model file already exists. Verify or delete it before retrying.".into()); }
            ai_storage::check_path(&directory)?;
            ai_storage::check_path(&partial)?;
            let _ = fs::remove_file(&partial);
            let client = secure_client()?;
            let response = client.get(MODEL_URL).send().await.map_err(|error| format!("Model request failed: {error}"))?.error_for_status().map_err(|error| format!("Model server returned an error: {error}"))?;
            let total = response.content_length();
            if total.is_some_and(|size| size > MODEL_MAX_BYTES) { return Err("The pinned model response exceeds the 400 MB safety limit.".into()); }
            if let Ok(mut status) = self.state().lock() { status.model_total = total; }
            let mut stream = response.bytes_stream();
            let mut file = File::options().write(true).create_new(true).open(&partial).map_err(display_io)?;
            let mut hasher = Sha256::new();
            let mut received = 0_u64;
            while let Some(chunk) = stream.next().await {
                if cancel.load(Ordering::Relaxed) { return Err("cancelled".into()); }
                let chunk = chunk.map_err(|error| format!("Model transfer failed: {error}"))?;
                received = received.saturating_add(chunk.len() as u64);
                if received > MODEL_MAX_BYTES { return Err("The model response exceeded the 400 MB safety limit.".into()); }
                file.write_all(&chunk).map_err(display_io)?;
                hasher.update(&chunk);
                if let Ok(mut status) = self.state().lock() { status.model_received = received; }
            }
            file.sync_all().map_err(display_io)?;
            if total.is_some_and(|size| size != received) { return Err("The model transfer ended before its declared byte length.".into()); }
            if let Ok(mut status) = self.state().lock() { status.model_state = "verifying".into(); }
            let actual = digest_hex(hasher.finalize().as_slice());
            if actual != MODEL_SHA256 { return Err(format!("Model SHA-256 mismatch: received {actual}. The partial file will be deleted.")); }
            if cancel.load(Ordering::Relaxed) { return Err("cancelled".into()); }
            fs::rename(&partial, &final_path).map_err(display_io)?;
            if let Err(error) = write_marker(&directory.join("qwen3-0.6b-installed.sha256"), MODEL_SHA256) {
                let _ = fs::remove_file(&final_path);
                return Err(error);
            }
            Ok::<u64, String>(received)
        }.await;

        if let Ok(mut active) = self.model_cancel.lock() { *active = None; }
        match result {
            Ok(size) => if let Ok(mut status) = self.state().lock() { status.model_state = "installed".into(); status.model_size = Some(size); status.model_path = Some(final_path.to_string_lossy().into_owned()); status.model_error = None; },
            Err(error) if error == "cancelled" || cancel.load(Ordering::Relaxed) => { let _ = fs::remove_file(&partial); if let Ok(mut status) = self.state().lock() { status.model_state = "not_installed".into(); status.model_error = None; status.model_received = 0; status.model_total = None; } },
            Err(error) => { let _ = fs::remove_file(&partial); if let Ok(mut status) = self.state().lock() { status.model_state = "failed".into(); status.model_error = Some(error); } },
        }

    }

    pub fn delete_model(&self) -> Result<(), String> {
        let _guard = self.lock_execution()?;
        self.require_stopped()?;
        ai_storage::check_path(&self.root().join("models"))?;
        let _lock = self.profile_lock()?;
        let mut current = self.state().lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
        if current.model_state == "downloading" || current.model_state == "verifying" || current.local_test_state == "running" {
            return Err("Wait for the local model operation to finish before deleting it.".into());
        }
        current.model_state = "deleting".into();
        let directory = self.root().join("models");
        let removal = (|| {
        for path in [directory.join(MODEL_NAME), directory.join(format!("{MODEL_NAME}.partial")), directory.join("qwen3-0.6b-installed.sha256")] {
            if path.exists() { fs::remove_file(path).map_err(display_io)?; }
        }
        let cache = self.root().join("cache").join("qwen3-0.6b");
        if cache.exists() { fs::remove_dir_all(cache).map_err(display_io)?; }
        Ok::<(), String>(())
        })();
        if let Err(error) = removal {
            current.model_state = "downloaded".into();
            current.model_error = Some(error.clone());
            return Err(error);
        }
        current.model_state = "not_installed".into();
        current.model_received = 0;
        current.model_total = None;
        current.model_path = None;
        current.model_size = None;
        current.model_error = None;
        current.local_test_state = "not_run".into();
        current.diagnostics.clear();
        Ok(())
    }

    pub fn start_runtime_download(&self) -> Result<(), String> {
        let _guard = self.lock_execution()?;
        let (Some(url), hash) = runtime_release() else { return Err("No pinned CPU runtime is available for this platform.".into()); };
        let state = self.state();
        let lock = self.download_lock()?;
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut status = state.lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
            if !matches!(status.runtime_state.as_str(), "not_installed" | "failed") { return Err("A runtime download is already active.".into()); }
            status.runtime_state = "downloading".into(); status.runtime_received = 0; status.runtime_total = None; status.runtime_error = None;
        }
        *self.runtime_cancel.lock().map_err(|_| "Local model manager state is unavailable.".to_owned())? = Some(cancel.clone());
        let manager = self.clone();
        tauri::async_runtime::spawn(async move {
            manager.download_runtime(url, hash, cancel).await;
            drop(lock);
            manager.schedule_auto_start();
        });
        Ok(())
    }

    pub fn cancel_runtime_download(&self) {
        if let Ok(cancel) = self.runtime_cancel.lock() { if let Some(cancel) = cancel.as_ref() { cancel.store(true, Ordering::Relaxed); } }
    }

    async fn download_runtime(&self, url: String, expected_hash: String, cancel: Arc<AtomicBool>) {
        let parent = self.root().join("runtime");
        let final_dir = parent.join("llama-b13043");
        let archive = self.root().join("staging/llama-b13043.partial.archive");
        let unpack_dir = self.root().join("staging/llama-b13043.partial.unpack");
        let result = async {
            fs::create_dir_all(&parent).map_err(display_io)?;
            if final_dir.exists() { return Err("A runtime directory already exists. Delete it before reinstalling.".into()); }
            ai_storage::check_path(&archive)?;
            ai_storage::check_path(&unpack_dir)?;
            let _ = fs::remove_file(&archive); if unpack_dir.exists() { fs::remove_dir_all(&unpack_dir).map_err(display_io)?; }
            let client = secure_client()?;
            let response = client.get(&url).send().await.map_err(|error| format!("Runtime request failed: {error}"))?.error_for_status().map_err(|error| format!("Runtime server returned an error: {error}"))?;
            let total = response.content_length();
            if total.is_some_and(|size| size > RUNTIME_MAX_BYTES) { return Err("The runtime archive exceeds the 100 MB safety limit.".into()); }
            if let Ok(mut status) = self.state().lock() { status.runtime_total = total; }
            let mut stream = response.bytes_stream(); let mut file = File::options().write(true).create_new(true).open(&archive).map_err(display_io)?; let mut hasher = Sha256::new(); let mut received = 0_u64;
            while let Some(chunk) = stream.next().await {
                if cancel.load(Ordering::Relaxed) { return Err("cancelled".into()); }
                let chunk = chunk.map_err(|error| format!("Runtime transfer failed: {error}"))?;
                received = received.saturating_add(chunk.len() as u64);
                if received > RUNTIME_MAX_BYTES { return Err("The runtime archive exceeded the 100 MB safety limit.".into()); }
                file.write_all(&chunk).map_err(display_io)?; hasher.update(&chunk);
                if let Ok(mut status) = self.state().lock() { status.runtime_received = received; }
            }
            file.sync_all().map_err(display_io)?;
            if total.is_some_and(|size| size != received) { return Err("The runtime transfer ended before its declared byte length.".into()); }
            if let Ok(mut status) = self.state().lock() { status.runtime_state = "verifying".into(); }
            let actual = digest_hex(hasher.finalize().as_slice());
            if actual != expected_hash { return Err(format!("Runtime SHA-256 mismatch: received {actual}.")); }
            fs::create_dir_all(&unpack_dir).map_err(display_io)?;
            let extract = Command::new("tar").arg("-xf").arg(&archive).arg("-C").arg(&unpack_dir).status().map_err(|error| format!("Could not start the platform archive extractor: {error}"))?;
            if !extract.success() { return Err("The verified llama.cpp archive could not be extracted.".into()); }
            ai_storage::verified_server(&unpack_dir)?;
            write_marker(&unpack_dir.join("fluffytarrot-runtime.sha256"), &expected_hash)?;
            if cancel.load(Ordering::Relaxed) { return Err("cancelled".into()); }
            fs::rename(&unpack_dir, &final_dir).map_err(display_io)?;
            let _ = fs::remove_file(&archive);
            Ok::<(), String>(())
        }.await;
        if let Ok(mut active) = self.runtime_cancel.lock() { *active = None; }
        match result {
            Ok(()) => if let Ok(mut status) = self.state().lock() { status.runtime_state = "installed".into(); status.runtime_path = Some(final_dir.to_string_lossy().into_owned()); status.runtime_size = runtime_size(&final_dir); status.runtime_error = None; },
            Err(error) if error == "cancelled" || cancel.load(Ordering::Relaxed) => { let _ = fs::remove_file(&archive); if unpack_dir.exists() { let _ = fs::remove_dir_all(&unpack_dir); } if let Ok(mut status) = self.state().lock() { status.runtime_state = "not_installed".into(); status.runtime_received = 0; status.runtime_total = None; status.runtime_error = None; } },
            Err(error) => { let _ = fs::remove_file(&archive); if unpack_dir.exists() { let _ = fs::remove_dir_all(&unpack_dir); } if let Ok(mut status) = self.state().lock() { status.runtime_state = "failed".into(); status.runtime_error = Some(error); } },
        }

    }

    pub fn delete_runtime(&self) -> Result<(), String> {
        let _guard = self.lock_execution()?;
        self.require_stopped()?;
        ai_storage::check_path(&self.root().join("runtime"))?;
        let _lock = self.profile_lock()?;
        let mut status = self.state().lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
        if status.runtime_state == "downloading" || status.runtime_state == "verifying" || status.local_test_state == "running" {
            return Err("Wait for the local model operation to finish before deleting it.".into());
        }
        status.runtime_state = "deleting".into();
        let removal = (|| {
        let runtime = self.root().join("runtime").join("llama-b13043");
        if runtime.exists() { fs::remove_dir_all(runtime).map_err(display_io)?; }
        let parent = self.root().join("runtime");
        for partial in [parent.join("llama-b13043.partial.archive"), parent.join("llama-b13043.partial.unpack")] {
            if partial.is_file() { fs::remove_file(partial).map_err(display_io)?; } else if partial.is_dir() { fs::remove_dir_all(partial).map_err(display_io)?; }
        }
        Ok::<(), String>(())
        })();
        if let Err(error) = removal {
            status.runtime_state = "downloaded".into();
            status.runtime_error = Some(error.clone());
            return Err(error);
        }
        status.runtime_state = "not_installed".into();
        status.runtime_path = None;
        status.runtime_size = None;
        status.runtime_received = 0;
        status.runtime_total = None;
        status.runtime_error = None;
        status.local_test_state = "not_run".into();
        status.diagnostics.clear();
        Ok(())
    }

    fn check_model(&self, model: &Path) -> Result<(), String> {
        if verify_model(model).is_ok() { return Ok(()); }
        let message = "Model integrity check failed. Delete the model and download it again.";
        if let Ok(mut status) = self.state().lock() {
            status.model_state = "downloaded".into();
            status.model_error = Some(message.into());
        }
        Err(message.into())
    }

    fn profile_lock(&self) -> Result<File, String> {
        let path = self.default_root.with_file_name("local-ai-operation.lock");
        ai_storage::check_path(&path)?;
        fs::create_dir_all(path.parent().ok_or("Missing local AI data directory.")?).map_err(display_io)?;
        let file = File::options().read(true).write(true).create(true).truncate(false).open(path).map_err(display_io)?;
        file.try_lock().map_err(|_| "Another FluffyTarrot instance is using the local runtime.")?;
        Ok(file)
    }

    fn download_lock(&self) -> Result<File, String> {
        let root = self.root();
        if root == *self.legacy_root && self.legacy_root != self.default_root {
            return Err("Choose a persistent AI location before downloading additional assets.".into());
        }
        let lock = self.profile_lock()?;
        if !self.location_file().try_exists().map_err(display_io)? {
            self.remember_location(&root)?;
        }
        Ok(lock)
    }

    fn require_stopped(&self) -> Result<(), String> {
        let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
        service.poll();
        if matches!(service.status.state, "stopped" | "failed") { Ok(()) }
        else { Err("Stop the local model before changing its files.".into()) }
    }

    fn change_location(&self, destination: PathBuf) -> Result<(), String> {
        let _guard = self.lock_execution()?;
        self.require_stopped()?;
        let status = self.status();
        let _lock = self.profile_lock()?;
        if [status.model_state.as_str(), status.runtime_state.as_str()].iter()
            .any(|state| matches!(*state, "downloading" | "verifying" | "deleting")) {
            return Err("Wait for the download or deletion to finish before changing storage.".into());
        }
        let source = self.root();
        let restoring_unavailable = destination == *self.default_root
            && status.storage_error.is_some()
            && (ai_storage::check_path(&source).is_err() || !source.is_dir());
        if !restoring_unavailable {
            Self::copy_installation(&source, &destination)?;
        }
        let next = Self::inspect_storage(&destination);
        if let Some(error) = &next.storage_error { return Err(error.clone()); }
        self.remember_location(&destination)?;
        let mut status = self.state().lock().map_err(|_| "Local AI status unavailable.")?;
        *self.location().write().map_err(|_| "Local AI location unavailable.")? = destination;
        *status = next;
        if let Ok(mut warning) = self.migration_warning.lock() {
            *warning = restoring_unavailable.then(|| {
                "The previous AI location is unavailable. Its files were left in place.".into()
            });
        }
        Ok(())
    }

    fn copy_installation(source: &Path, destination: &Path) -> Result<(), String> {
        ai_storage::check_path(&destination)?;
        if destination == source || (destination.exists() && destination.canonicalize().ok() == source.canonicalize().ok()) {
            return Ok(());
        }
        if destination.starts_with(&source) || source.starts_with(&destination) {
            return Err("Choose a folder outside the current local AI directory.".into());
        }
        let old_model = source.join("models").join(MODEL_NAME);
        let old_runtime = source.join(RUNTIME_DIRECTORY);
        ai_storage::check_path(&old_model)?;
        ai_storage::check_path(&old_runtime)?;
        let model_present = old_model.exists();
        let runtime_present = old_runtime.exists();
        let (_, runtime_pin) = runtime_release();
        if model_present { verify_model(&old_model)?; }
        let runtime_bytes = if runtime_present {
            ai_storage::verified_server(&old_runtime)?.1
        } else { 0 };

        ai_storage::prepare(&destination)?;
        let new_model = destination.join("models").join(MODEL_NAME);
        let new_marker = destination.join(MODEL_MARKER);
        let new_runtime = destination.join(RUNTIME_DIRECTORY);
        let new_runtime_marker = new_runtime.join(RUNTIME_MARKER);
        for path in [&new_model, &new_marker, &new_runtime, &new_runtime_marker] {
            ai_storage::check_path(path)?;
        }
        if new_model.exists() {
            verify_model(&new_model).map_err(|_| "The destination contains a different model file.")?;
        }
        if new_runtime.exists() {
            ai_storage::verified_server(&new_runtime)?;
        }
        let copy_model = model_present && !new_model.exists();
        let copy_runtime = runtime_present && !new_runtime.exists();
        let required = if copy_model { fs::metadata(&old_model).map_err(display_io)?.len() } else { 0 }
            + if copy_runtime { runtime_bytes } else { 0 };
        if fs2::available_space(&destination).map_err(display_io)? < required {
            return Err("There is not enough space at the selected location.".into());
        }
        if copy_model || copy_runtime {
            let nonce = getrandom::u64().map_err(|e| e.to_string())?;
            let staged = destination.join("staging").join(format!("migration-{nonce}"));
            fs::create_dir(&staged).map_err(display_io)?;
            if copy_model {
                let file = staged.join(MODEL_NAME);
                fs::copy(&old_model, &file).map_err(display_io)?;
                File::options().write(true).open(&file).and_then(|f| f.sync_all()).map_err(display_io)?;
                if hash_file(&file)? != MODEL_SHA256 { return Err("Copied model failed SHA-256 verification.".into()); }
                fs::rename(file, &new_model).map_err(display_io)?;
            }
            if copy_runtime {
                let runtime = staged.join("runtime");
                ai_storage::copy_runtime(&old_runtime, &runtime)?;
                ai_storage::verified_server(&runtime)?;
                write_marker(&runtime.join(RUNTIME_MARKER), &runtime_pin)?;
                fs::rename(runtime, &new_runtime).map_err(display_io)?;
            }
            let _ = fs::remove_dir(&staged);
        }
        if new_model.exists() && !marker_matches(&new_marker, MODEL_SHA256) {
            write_marker(&new_marker, MODEL_SHA256)?;
        }
        if new_runtime.exists() && !marker_matches(&new_runtime_marker, &runtime_pin) {
            write_marker(&new_runtime_marker, &runtime_pin)?;
        }
        let next = Self::inspect_storage(&destination);
        if (model_present && next.model_state != "installed") || (runtime_present && next.runtime_state != "installed")
            || next.storage_error.is_some() {
            return Err("The new storage could not be verified. The previous location was retained.".into());
        }
        Ok(())
    }

    pub(crate) fn authorization(&self) -> Result<u64, String> {
        self.service.lock().map_err(|_| "Model service unavailable.")?.authorization()
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), String> {
        let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
        if service.set_enabled(enabled) && !enabled {
            self.stop_process(&mut service);
            service.status.first_token_ms = None;
            service.status.response_ms = None;
            service.status.request_error = None;
            if let Some(Ok(mut status)) = self.status.get().map(Mutex::lock) {
                status.inference_state = "idle".into();
                status.local_test_state = "not_run".into();
                status.diagnostics.clear();
            }
        }
        Ok(())
    }

    fn schedule_auto_start(&self) {
        let Ok(service) = self.service.lock() else { return };
        let Ok(authorization) = service.authorization() else { return };
        let generation = service.generation;
        drop(service);

        let manager = self.clone();
        tauri::async_runtime::spawn_blocking(move || {
            // Wait for a cancelled request to unwind before trying again after a new opt-in.
            let Ok(_guard) = manager.execution.lock() else { return };
            let _ = manager.start_service_locked(authorization, Some(generation));
        });
    }

    fn start_service(&self, authorization: u64) -> Result<(), String> {
        let _guard = self.lock_execution()?;
        self.start_service_locked(authorization, None)
    }

    fn start_service_locked(&self, authorization: u64, automatic_generation: Option<u64>) -> Result<(), String> {
        let status = self.status();
        if status.model_state != "installed" || status.runtime_state != "installed" {
            return if automatic_generation.is_some() { Ok(()) } else { Err("Install the verified model and runtime first.".into()) };
        }
        let generation = {
            let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
            service.check_authorization(authorization)?;
            if automatic_generation.is_some_and(|generation| {
                generation != service.generation || !matches!(service.status.state, "stopped" | "failed")
            }) {
                return Ok(());
            }
            service.begin()?
        };
        let started = Instant::now();
        let result: Result<(), String> = (|| {
            let root = self.root();
            let model = root.join("models").join(MODEL_NAME);
            let runtime = root.join("runtime/llama-b13043");
            let lock = self.profile_lock()?;
            self.check_model(&model)?;
            let (executable, _) = ai_storage::verified_server(&runtime)?;
            let endpoint = self.service.lock().map_err(|_| "Model service unavailable.")?
                .launch(generation, &executable, &model, lock, started)?;
            let deadline = Instant::now() + Duration::from_secs(60);
            while Instant::now() < deadline {
                {
                    let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
                    service.poll();
                    if service.generation != generation { return Err("Model start was cancelled.".into()); }
                    if let Some(error) = &service.status.error { return Err(error.clone()); }
                }
                if tauri::async_runtime::block_on(endpoint.ready()) {
                    let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
                    service.poll();
                    if service.generation != generation { return Err("Model start was cancelled.".into()); }
                    if let Some(error) = &service.status.error { return Err(error.clone()); }
                    service.status.state = "ready";
                    service.status.ready_ms = Some(ai_server::milliseconds(started));
                    let supervisor = Arc::downgrade(&self.service);
                    tauri::async_runtime::spawn(async move {
                        loop {
                            tokio::time::sleep(Duration::from_secs(2)).await;
                            let Some(shared) = supervisor.upgrade() else { break };
                            if !shared.lock().is_ok_and(|mut current| {
                                current.poll();
                                current.generation == generation && matches!(current.status.state, "ready" | "degraded")
                            }) { break; }
                        }
                    });
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err("The local service did not pass its readiness check within 60 seconds.".into())
        })();
        if let Err(error) = &result {
            if let Ok(mut service) = self.service.lock() {
                if service.generation == generation { service.fail(error.clone()); }
            }
        }
        result
    }

    pub(crate) fn stop_service(&self) {
        if let Ok(mut service) = self.service.lock() { self.stop_process(&mut service); }
        if let Ok(mut status) = self.state().lock() {
            if status.inference_state != "running" { status.inference_state = "idle".into(); }
        }
    }

    fn stop_process(&self, service: &mut Service) {
        self.chat_jobs.cancel_active();
        if let Ok(mut entries) = self.experimental_requests.entries.lock() {
            entries.retain(|_, (cancel, started, _)| { cancel.store(true, Ordering::Release); *started });
        }
        self.cancel_inference(true);
        service.stop();
    }

    pub(crate) fn shutdown(&self) {
        self.cancel_model_download();
        self.cancel_runtime_download();
        if let Ok(mut service) = self.service.lock() { self.stop_process(&mut service); }
    }

    fn lock_execution(&self) -> Result<std::sync::MutexGuard<'_, ()>, String> {
        match self.execution.try_lock() {
            Ok(guard) => Ok(guard),
            Err(std::sync::TryLockError::Poisoned(error)) => {
                self.execution.clear_poison();
                Ok(error.into_inner())
            }
            Err(std::sync::TryLockError::WouldBlock) => Err(INFERENCE_BUSY.into()),
        }
    }

    fn with_generation<T>(&self, authorization: u64, chat_cancel: Option<Arc<AtomicBool>>,
        generate: impl FnOnce(&ai_server::Endpoint, &AtomicBool) -> Result<T, String>,
    ) -> Result<T, String> {
        self.with_generation_token(authorization, chat_cancel, None, generate)
    }

    fn with_generation_token<T>(&self, authorization: u64, chat_cancel: Option<Arc<AtomicBool>>,
        token: Option<Arc<AtomicBool>>,
        generate: impl FnOnce(&ai_server::Endpoint, &AtomicBool) -> Result<T, String>,
    ) -> Result<T, String> {
        let _guard = self.lock_execution()?;
        let chat = chat_cancel.is_some();
        let cancel = chat_cancel.or(token).unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        if cancel.load(Ordering::Acquire) { return Err("Local generation was cancelled.".into()); }
        let endpoint = {
            let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
            service.check_authorization(authorization)?;
            let endpoint = service.endpoint()?;
            *self.inference_cancel.lock().map_err(|_| "Local generation is unavailable.")? =
                Some(ActiveInference { cancel: cancel.clone(), chat });
            endpoint
        };
        let _active = ActiveInferenceGuard(self.inference_cancel.clone());
        let result = generate(&endpoint, &cancel);
        let service = self.service.lock().map_err(|_| "Model service unavailable.")?;
        service.check_authorization(authorization)?;
        result
    }

    fn request<T>(&self, authorization: u64, prompt: &str, schema: Option<&str>, limit: usize,
        chat_cancel: Option<Arc<AtomicBool>>, resolve: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        let chat = chat_cancel.is_some();
        self.with_generation(authorization, chat_cancel, |endpoint, cancel| {
            self.complete_request(authorization, endpoint, prompt, schema, limit, cancel, chat, resolve)
        })
    }

    fn complete_request<T>(&self, authorization: u64, endpoint: &ai_server::Endpoint, prompt: &str,
        schema: Option<&str>, limit: usize, cancel: &AtomicBool, chat: bool, resolve: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        {
            let service = self.service.lock().map_err(|_| "Model service unavailable.")?;
            service.check_authorization(authorization)?;
            if cancel.load(Ordering::Acquire) { return Err("Local generation was cancelled.".into()); }
            if let Ok(mut status) = self.state().lock() { status.inference_state = "running".into(); }
        }
        let result = tauri::async_runtime::block_on(endpoint.complete(prompt, schema, limit, cancel, chat));
        let (first, elapsed) = match &result {
            Ok((_, first, elapsed)) => (*first, Some(*elapsed)),
            Err(_) => (None, None),
        };
        let result = result.and_then(|(answer, _, _)| {
            if cancel.load(Ordering::Acquire) { Err("Local generation was cancelled.".into()) }
            else { let resolved = resolve(answer.trim()); endpoint.validation(resolved.as_ref().map(|_| ()).map_err(String::as_str)); resolved }
        });
        let mut service = self.service.lock().map_err(|_| "Model service unavailable.")?;
        service.check_authorization(authorization)?;
        service.poll();
        let cancelled = cancel.load(Ordering::Acquire);
        let result = if cancelled { Err("Local generation was cancelled.".into()) }
            else if service.status.state == "failed" { Err("Local model service exited.".into()) }
            else { result };
        if !cancelled && matches!(service.status.state, "ready" | "degraded") {
            service.status.state = if result.is_ok() { "ready" } else { "degraded" };
        }
        service.status.first_token_ms = first;
        service.status.response_ms = elapsed;
        service.status.request_error = result.as_ref().err().map(|error| {
            if error.contains("cancelled") { "Local generation was cancelled." }
            else if error.contains("timed out") { "Local model request timed out." }
            else if error.contains("before completion") { "Local model output was incomplete." }
            else { "Local model request or response validation failed." }
        }.to_owned());
        if let Ok(mut status) = self.state().lock() {
            status.inference_state = if cancelled { "cancelled" }
                else if result.is_ok() { "completed" } else { "failed" }.into();
        }
        result
    }

    fn run_diagnostics(&self, authorization: u64, locale: Locale, request: Option<&ExperimentalRequest>) -> Result<LocalAiStatus, String> {
        self.with_generation_token(authorization, None, request.map(|r| r.cancel.clone()), |endpoint, cancel| {
            let cases = ai_diagnostics::cases(locale);
            {
                let service = self.service.lock().map_err(|_| "Model service unavailable.")?;
                service.check_authorization(authorization)?;
                let mut status = self.state().lock().map_err(|_| "Manager state unavailable.")?;
                status.local_test_state = "running".into();
                status.diagnostics = cases.clone();
            }
            ai_diagnostics::run(locale, cases, cancel, |prompt| {
                let input = qwen_prompt(ai_diagnostics::SYSTEM, prompt);
                self.complete_request(authorization, endpoint, &input, None, 112, cancel, false, |text| Ok(text.to_owned()))
            }, |index, result| {
                if result.state == ai_diagnostics::DiagnosticState::QualityFailed {
                    endpoint.validation(Err("language-content"));
                }
                if let Ok(service) = self.service.lock() {
                    if service.check_authorization(authorization).is_err() { return; }
                    if let Ok(mut status) = self.state().lock() {
                        if let Some(case) = status.diagnostics.get_mut(index) { *case = result; }
                    }
                }
            });
            {
                let service = self.service.lock().map_err(|_| "Model service unavailable.")?;
                service.check_authorization(authorization)?;
                let mut status = self.state().lock().map_err(|_| "Manager state unavailable.")?;
                status.local_test_state = if cancel.load(Ordering::Acquire) { "cancelled" } else { "completed" }.into();
                if status.diagnostics.iter().any(|case| case.state != ai_diagnostics::DiagnosticState::Response)
                    && !cancel.load(Ordering::Acquire) {
                    // A live server can be retried, but a failed screen is never reported as ready.
                    drop(status);
                    drop(service);
                    if let Ok(mut service) = self.service.lock() {
                        if service.status.state == "ready" { service.status.state = "degraded"; }
                    }
                }
            }
            Ok(self.status())
        })
    }

    /// The default reading remains Classic. This uses the already-running service.
    pub(super) fn generate_experimental_interpretation<T>(
        &self, authorization: u64, request: &ExperimentalRequest, system_prompt: &str, user_json: &str, schema: &str,
        resolve: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        let concise = format!("{system_prompt}\nWrite one or two concise sentences. Never include card or position labels in the answer.");
        let prompt = qwen_prompt(&concise, &user_json.replace('<', "\\u003c"));
        self.with_generation_token(authorization, None, Some(request.cancel.clone()), |endpoint, cancel| {
            self.complete_request(authorization, endpoint, &prompt, Some(schema), 768, cancel, false, resolve)
        })
    }

    pub(super) fn reserve_experimental(&self) -> Result<String, String> {
        self.authorization()?;
        self.reserve_experimental_token()
    }

    fn reserve_experimental_token(&self) -> Result<String, String> {
        self.reserve_token(false)
    }

    pub(super) fn reserve_diagnostics(&self) -> Result<String, String> {
        self.authorization()?;
        self.reserve_token(true)
    }

    fn reserve_token(&self, diagnostic: bool) -> Result<String, String> {
        let mut next = self.experimental_requests.next.lock().map_err(|_| "Local generation is unavailable.")?;
        *next = next.checked_add(1).ok_or("Local generation is unavailable.")?;
        let id = next.to_string();
        let mut entries = self.experimental_requests.entries.lock().map_err(|_| "Local generation is unavailable.")?;
        if entries.len() >= 64 { return Err(INFERENCE_BUSY.into()); }
        entries.insert(id.clone(), (Arc::new(AtomicBool::new(false)), false, diagnostic));
        Ok(id)
    }

    pub(super) fn claim_experimental(&self, id: &str) -> Result<ExperimentalRequest, String> {
        self.claim_request(id, false)
    }

    fn claim_request(&self, id: &str, diagnostic: bool) -> Result<ExperimentalRequest, String> {
        let mut entries = self.experimental_requests.entries.lock().map_err(|_| "Local generation is unavailable.")?;
        let (cancel, started, kind) = entries.get_mut(id).ok_or("Local generation was cancelled.")?;
        if *kind != diagnostic || *started || cancel.load(Ordering::Acquire) { return Err("Local generation was cancelled.".into()); }
        *started = true;
        Ok(ExperimentalRequest { id: id.into(), cancel: cancel.clone(), registry: self.experimental_requests.clone() })
    }

    pub(super) fn cancel_experimental_interpretation(&self, id: &str) {
        if let Ok(mut entries) = self.experimental_requests.entries.lock() {
            if let Some((cancel, started, diagnostic)) = entries.get(id) {
                if *diagnostic { return; }
                cancel.store(true, Ordering::Release);
                if !started { entries.remove(id); }
            }
        }
    }

    pub(super) fn cancel_diagnostics(&self, id: &str) {
        if let Ok(mut entries) = self.experimental_requests.entries.lock() {
            if let Some((cancel, started, diagnostic)) = entries.get(id) {
                if !*diagnostic { return; }
                cancel.store(true, Ordering::Release);
                if !started { entries.remove(id); }
            }
        }
    }

    fn cancel_inference(&self, include_chat: bool) {
        if let Ok(active) = self.inference_cancel.lock() {
            if let Some(request) = active.as_ref().filter(|request| include_chat || !request.chat) {
                request.cancel.store(true, Ordering::Release);
            }
        }
    }

    pub(super) fn chat_authorization(&self) -> Result<u64, &'static str> {
        let mut service = self.service.lock().map_err(|_| "unavailable")?;
        let authorization = service.authorization().map_err(|_| "disabled")?;
        service.endpoint().map_err(|_| "unavailable")?;
        Ok(authorization)
    }

    pub(super) fn generate_chat(
        &self, authorization: u64, prompt: &str, cancel: Arc<AtomicBool>, limit: usize,
        resolve: impl FnOnce(&str) -> Result<String, String>,
    ) -> Result<String, String> {
        self.request(authorization, prompt, None, limit, Some(cancel), resolve)
    }
}

#[tauri::command]
pub async fn get_local_ai_status(state: tauri::State<'_, LocalAiManager>) -> Result<LocalAiStatus, String> {
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || manager.status()).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_yumiko_ai_enabled(state: tauri::State<'_, LocalAiManager>, enabled: bool) -> Result<(), String> {
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        manager.set_enabled(enabled)?;
        if enabled { manager.schedule_auto_start(); }
        Ok(())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn start_local_model(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> {
    let authorization = state.authorization()?;
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || manager.start_service(authorization)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stop_local_model(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> {
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || manager.stop_service()).await.map_err(|e| e.to_string())
}
#[tauri::command]
pub fn download_experimental_model(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> { state.start_model_download() }
#[tauri::command]
pub fn cancel_experimental_model_download(state: tauri::State<'_, LocalAiManager>) { state.cancel_model_download(); }
#[tauri::command]
pub fn delete_experimental_model(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> { state.delete_model() }
#[tauri::command]
pub fn download_local_ai_runtime(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> { state.start_runtime_download() }
#[tauri::command]
pub fn cancel_local_ai_runtime_download(state: tauri::State<'_, LocalAiManager>) { state.cancel_runtime_download(); }
#[tauri::command]
pub fn delete_local_ai_runtime(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> { state.delete_runtime() }
#[tauri::command]
pub async fn check_local_ai_model(state: tauri::State<'_, LocalAiManager>, locale: Locale, operation_id: String) -> Result<LocalAiStatus, String> {
    let request = state.claim_request(&operation_id, true)?;
    let authorization = state.authorization()?;
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || manager.run_diagnostics(authorization, locale, Some(&request))).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn choose_local_ai_location(app: tauri::AppHandle, state: tauri::State<'_, LocalAiManager>) -> Result<(), String> {
    use tauri_plugin_dialog::DialogExt;
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app.dialog().file().set_title("FluffyTarrot").blocking_pick_folder() else { return Ok(()) };
        let path = folder.into_path().map_err(|error| error.to_string())?;
        let destination = path.join("FluffyTarrot-local-ai");
        if app.config().app.app_directories_override.is_some() {
            ai_storage::check_path(&destination)?;
            let executable = std::env::current_exe().map_err(display_io)?;
            let portable = executable.parent().ok_or("Missing portable application folder.")?
                .canonicalize().map_err(display_io)?;
            let selected = path.canonicalize().map_err(display_io)?.join("FluffyTarrot-local-ai");
            if selected.starts_with(portable) {
                return Err("Choose an AI location outside the portable application folder.".into());
            }
        }
        manager.change_location(destination)
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn restore_local_ai_location(state: tauri::State<'_, LocalAiManager>) -> Result<(), String> {
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || manager.change_location((*manager.default_root).clone()))
        .await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn open_local_ai_location(app: tauri::AppHandle, state: tauri::State<'_, LocalAiManager>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let root = state.root();
    ai_storage::check_path(&root)?;
    if !root.is_dir() { return Err("Local AI storage is unavailable.".into()); }
    app.opener().open_path(root.to_string_lossy().into_owned(), None::<String>).map_err(|error| error.to_string())
}

#[cfg(test)]
mod storage_tests {
    use super::*;

    #[test]
    fn orphaned_install_can_be_removed_without_removing_the_other_asset() {
        let dir = std::env::temp_dir().join(format!("fluffy-lifecycle-{}", getrandom::u64().unwrap()));
        let root = dir.join("local-ai");
        fs::create_dir_all(root.join("models")).unwrap();
        fs::create_dir_all(root.join("runtime/llama-b13043")).unwrap();
        fs::write(root.join("models").join(MODEL_NAME), b"incomplete").unwrap();
        let manager = LocalAiManager::new(dir.clone(), dir.clone());
        assert_eq!(manager.status().model_state, "downloaded");
        assert!(manager.start_model_download().is_err());
        manager.delete_model().unwrap();
        assert_eq!(manager.status().model_state, "not_installed");
        assert_eq!(manager.status().runtime_state, "downloaded");
        manager.delete_runtime().unwrap();
        assert_eq!(LocalAiManager::new(dir.clone(), dir.clone()).status().model_state, "not_installed");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn verified_assets_migrate_and_serve_when_fixture_is_supplied() {
        let Some(fixture) = std::env::var_os("FLUFFYTARROT_AI_TEST_FIXTURE") else { return; };
        let fixture = PathBuf::from(fixture);
        let temp = std::env::temp_dir().join(format!("fluffy-e2e-{}", getrandom::u64().unwrap()));
        let profile = temp.join("profile");
        let manager = LocalAiManager::new(profile.clone(), profile.clone());
        assert_eq!(manager.status().model_state, "not_installed");
        let root = manager.root();
        let model = root.join("models").join(MODEL_NAME);
        fs::copy(fixture.join("models").join(MODEL_NAME), &model).unwrap();
        assert_eq!(hash_file(&model).unwrap(), MODEL_SHA256);
        write_marker(&root.join("models/qwen3-0.6b-installed.sha256"), MODEL_SHA256).unwrap();
        let runtime = root.join("runtime/llama-b13043");
        ai_storage::copy_runtime(&fixture.join("runtime/llama-b13043"), &runtime).unwrap();
        write_marker(&runtime.join("fluffytarrot-runtime.sha256"), &runtime_release().1).unwrap();
        let manager = LocalAiManager::new(profile.clone(), profile.clone());
        assert_eq!(manager.status().runtime_state, "installed");
        let destination = temp.join("relocated");
        manager.change_location(destination.clone()).unwrap();
        assert!(model.is_file());
        assert_eq!(LocalAiManager::new(profile.clone(), profile.clone()).root(), destination);
        assert!(manager.authorization().is_err());
        assert_eq!(manager.chat_authorization(), Err("disabled"));
        assert!(manager.start_service(0).is_err());
        manager.set_enabled(true).unwrap();
        let authorization = manager.authorization().unwrap();
        assert_eq!(manager.chat_authorization(), Err("unavailable"));
        manager.start_service(authorization).unwrap();
        assert_eq!(manager.chat_authorization(), Ok(authorization));
        assert!(manager.delete_model().is_err());
        assert!(manager.change_location(root.clone()).is_err());
        assert_eq!(manager.status().service.unwrap().state, "ready");
        let tested = manager.run_diagnostics(authorization, Locale::En, None).unwrap();
        assert_eq!(tested.local_test_state, "completed");
        assert_eq!(tested.diagnostics.len(), 3);
        assert!(tested.diagnostics.iter().any(|case| case.state == ai_diagnostics::DiagnosticState::Response));
        assert_eq!(tested.qualification_state, "rejected");
        assert!(tested.service.as_ref().unwrap().first_token_ms.is_some());
        let address = manager.service.lock().unwrap().endpoint().unwrap();
        let stopped = manager.with_generation(authorization, None, |_, cancel| {
            manager.set_enabled(false).unwrap();
            assert!(cancel.load(Ordering::Acquire));
            Ok(())
        });
        assert!(stopped.is_err());
        assert_eq!(manager.chat_authorization(), Err("disabled"));
        assert!(manager.status().diagnostics.is_empty());
        manager.stop_service();
        assert_eq!(manager.status().service.unwrap().state, "stopped");
        assert!(!tauri::async_runtime::block_on(address.ready()));
        manager.change_location(root.clone()).unwrap();
        assert_eq!(LocalAiManager::new(profile.clone(), profile.clone()).root(), root);
        assert!(destination.join("models").join(MODEL_NAME).is_file());
        let corrupt = destination.join("models").join(MODEL_NAME);
        fs::write(corrupt, b"corrupt fixture").unwrap();
        assert!(manager.change_location(destination).is_err());
        assert_eq!(LocalAiManager::new(profile.clone(), profile).root(), root);
        drop(manager);
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn missing_conflicting_and_repaired_storage() {
        let dir = std::env::temp_dir().join(format!("fluffy-storage-{}", getrandom::u64().unwrap()));
        fs::create_dir(&dir).unwrap();
        let root = dir.join("local-ai");
        fs::write(&root, b"preserve").unwrap();
        let manager = LocalAiManager::new(dir.clone(), dir.clone());
        let unavailable = manager.status();
        assert!(unavailable.storage_error.is_some());
        assert_eq!(unavailable.model_state, "unavailable");
        assert_eq!(fs::read(&root).unwrap(), b"preserve");
        fs::rename(&root, dir.join("owner-file")).unwrap();
        let recovered = manager.status();
        assert!(recovered.storage_error.is_none());
        assert_eq!(recovered.model_state, "not_installed");
        assert!(root.is_dir());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn upgraded_install_and_custom_location_survive_portable_relocation() {
        let Some(fixture) = std::env::var_os("FLUFFYTARROT_AI_TEST_FIXTURE") else { return; };
        let fixture = PathBuf::from(fixture);
        let temp = std::env::temp_dir().join(format!("fluffy-relocation-{}", getrandom::u64().unwrap()));
        let old_app_data = temp.join("portable/app-data");
        let stable_app_data = temp.join("user-data/FluffyTarrot");
        let legacy = old_app_data.join("local-ai");
        ai_storage::prepare(&legacy).unwrap();
        let old_model = legacy.join("models").join(MODEL_NAME);
        fs::copy(fixture.join("models").join(MODEL_NAME), &old_model).unwrap();
        ai_storage::copy_runtime(&fixture.join(RUNTIME_DIRECTORY), &legacy.join(RUNTIME_DIRECTORY)).unwrap();
        let manager = LocalAiManager::new(old_app_data.clone(), stable_app_data.clone());
        let migrated = manager.status();
        assert_eq!(migrated.model_state, "installed");
        assert_eq!(migrated.runtime_state, "installed");
        assert_eq!(manager.root(), stable_app_data.join("local-ai"));
        assert_eq!(hash_file(&old_model).unwrap(), MODEL_SHA256);
        assert!(!legacy.join(MODEL_MARKER).exists());
        assert!(!legacy.join(RUNTIME_DIRECTORY).join(RUNTIME_MARKER).exists());
        let moved_app_data = temp.join("moved/app-data");
        fs::create_dir_all(moved_app_data.parent().unwrap()).unwrap();
        fs::rename(&old_app_data, &moved_app_data).unwrap();
        let relocated = LocalAiManager::new(moved_app_data.clone(), stable_app_data.clone());
        assert_eq!(relocated.status().model_state, "installed");
        assert_eq!(relocated.status().runtime_state, "installed");
        let alternate = temp.join("FluffyTarrot-local-ai");
        relocated.change_location(alternate.clone()).unwrap();
        let newer = LocalAiManager::new(temp.join("elsewhere/app-data"), stable_app_data.clone());
        assert_eq!(newer.root(), alternate);
        assert_eq!(newer.status().model_state, "installed");
        let old_custom_config = moved_app_data.join("local-ai-location.json");
        ai_storage::save_location(&old_custom_config, &alternate).unwrap();
        let reused = LocalAiManager::new(moved_app_data, temp.join("another-user"));
        assert_eq!(reused.status().runtime_state, "installed");
        assert_eq!(reused.root(), alternate);
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn an_unavailable_custom_location_can_be_restored_without_touching_it() {
        let dir = std::env::temp_dir().join(format!("fluffy-unavailable-ai-{}", getrandom::u64().unwrap()));
        fs::create_dir(&dir).unwrap();
        let blocked = dir.join("blocked");
        let stable = dir.join("stable");
        fs::write(&blocked, b"keep owner data").unwrap();
        let manager = LocalAiManager::new(dir.clone(), stable.clone());
        manager.remember_location(&blocked).unwrap();
        assert!(manager.status().storage_error.is_some());
        manager.change_location(stable.join("local-ai")).unwrap();
        assert!(manager.status().storage_error.is_none());
        assert_eq!(fs::read(blocked).unwrap(), b"keep owner data");
        assert_eq!(LocalAiManager::new(dir.clone(), stable.clone()).root(), stable.join("local-ai"));
        fs::remove_dir_all(dir).unwrap();
    }
}

fn secure_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().redirect(Policy::custom(|attempt| if attempt.url().scheme() == "https" { attempt.follow() } else { attempt.stop() })).build().map_err(|error| error.to_string())
}

fn digest_hex(bytes: &[u8]) -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() }
pub(super) fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(display_io)?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = file.read(&mut buffer).map_err(display_io)?;
        if n == 0 { break; }
        hash.update(&buffer[..n]);
    }
    Ok(digest_hex(&hash.finalize()))
}
fn verify_model(path: &Path) -> Result<(), String> {
    ai_storage::check_path(path)?;
    let size = fs::metadata(path).map_err(display_io)?.len();
    if size == 0 || size > MODEL_MAX_BYTES || hash_file(path)? != MODEL_SHA256 {
        return Err("The pinned model failed SHA-256 verification.".into());
    }
    Ok(())
}

fn marker_matches(path: &Path, expected: &str) -> bool {
    ai_storage::check_path(path).is_ok()
        && fs::read_to_string(path).ok().is_some_and(|value| value.trim() == expected)
}
fn write_marker(path: &Path, content: &str) -> Result<(), String> {
    ai_storage::check_path(path)?;
    let nonce = getrandom::u64().map_err(|e| e.to_string())?;
    let temp = path.with_extension(format!("{nonce}.tmp"));
    let mut file = File::options().write(true).create_new(true).open(&temp).map_err(display_io)?;
    file.write_all(content.as_bytes()).and_then(|_| file.sync_all()).map_err(display_io)?;
    drop(file);
    fs::rename(temp, path).map_err(display_io)
}
fn display_io(error: std::io::Error) -> String { error.to_string() }

#[cfg(target_os = "windows")]
fn runtime_release() -> (Option<String>, String) {
    (Some("https://github.com/ggml-org/llama.cpp/releases/download/b13043/llama-b13043-bin-win-cpu-x64.zip".into()), "cda6bd83045242f4d1490bc7ff7bf44720db61e71175d23a67c7a86cc5d57886".into())
}
#[cfg(target_os = "linux")]
fn runtime_release() -> (Option<String>, String) {
    (Some("https://github.com/ggml-org/llama.cpp/releases/download/b13043/llama-b13043-bin-ubuntu-x64.tar.gz".into()), "97afa2b9ca26cbec258f5dccd9f1dc05a0d3ec2b498fef13df67a8ab12a16831".into())
}
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn runtime_release() -> (Option<String>, String) { (None, String::new()) }

fn server_name() -> &'static str {
    if cfg!(windows) { "llama-server.exe" } else { "llama-server" }
}

fn runtime_size(root: &Path) -> Option<u64> {
    fs::read_dir(ai_storage::runtime_folder(root)).ok()?.try_fold(0_u64, |total, entry| {
        let meta = entry?.path().symlink_metadata()?;
        Ok::<_, std::io::Error>(total + if meta.is_file() { meta.len() } else { 0 })
    }).ok()
}

fn qwen_prompt(system: &str, user: &str) -> String {
    format!("<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n")
}

#[cfg(test)]
mod runtime_comparison {
    use super::*;
    use super::super::yumiko_chat::{chat_prompt, chat_reply, ChatMessage, ChatRole};
    use std::sync::atomic::AtomicBool;

    #[test]
    #[ignore = "requires an installed pinned fixture; uses an isolated temporary profile"]
    fn compare_pinned_runtime_through_manager() {
        let source = PathBuf::from(std::env::var_os("FLUFFYTARROT_AI_TEST_FIXTURE").expect("fixture required"));
        let temp = std::env::temp_dir().join(format!("fluffy-runtime-compare-{}", getrandom::u64().unwrap()));
        fs::create_dir(&temp).unwrap();
        let profile = temp.join("profile");
        let root = profile.join("local-ai");
        fs::create_dir_all(root.join("models")).unwrap();
        let model = root.join("models").join(MODEL_NAME);
        fs::copy(source.join("models").join(MODEL_NAME), &model).unwrap();
        assert_eq!(hash_file(&model).unwrap(), MODEL_SHA256);
        write_marker(&root.join(MODEL_MARKER), MODEL_SHA256).unwrap();
        ai_storage::copy_runtime(&source.join(RUNTIME_DIRECTORY), &root.join(RUNTIME_DIRECTORY)).unwrap();
        write_marker(&root.join(RUNTIME_DIRECTORY).join(RUNTIME_MARKER), &runtime_release().1).unwrap();
        let manager = LocalAiManager::new(profile.clone(), profile);
        manager.set_enabled(true).unwrap();
        let authorization = manager.authorization().unwrap();
        manager.start_service(authorization).unwrap();
        let cases = [
            ("en", "Hello Yumiko!", false),
            ("ru", "Привет, Юмико!", false),
            ("uk", "Привіт, Юміко!", false),
            ("single", "I drew The Hermit. Give a brief symbolic meaning and one reflective question.", true),
            ("multi", "I drew The Star and Eight of Pentacles. Explain how they work together.", true),
        ];
        let tarot = "You are Yumiko, an experimental Tarot assistant. Interpret cards, symbolism, orientation, positions, spreads and card combinations. Use the user's language. Be brief and avoid repetition.";
        for (label, text, is_tarot) in cases.into_iter().chain([("sequential", "Hello Yumiko!", false)]) {
            let prompt = if is_tarot {
                format!("<|im_start|>system\n{tarot}<|im_end|>\n<|im_start|>user\n{text}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n")
            } else {
                chat_prompt(&[ChatMessage { role: ChatRole::User, text: text.into() }]).unwrap()
            };
            let result = manager.generate_chat(authorization, &prompt, Arc::new(AtomicBool::new(false)), 256, |raw| {
                let cyrillic = raw.chars().filter(|c| ('\u{0400}'..='\u{04ff}').contains(c)).count();
                println!("case={label} raw_chars={} cyrillic={cyrillic}", raw.chars().count());
                chat_reply(raw)
            });
            let status = manager.status();
            let service = status.service.unwrap();
            println!("case={label} accepted={} state={} pid={:?} metrics={:?} memory={:?}", result.is_ok(), service.state, service.pid, service.request, service.memory_bytes);
            assert!(matches!(service.state, "ready" | "degraded"));
        }
        let prompt = chat_prompt(&[ChatMessage { role: ChatRole::User, text: "Hello Yumiko!".into() }]).unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let trigger = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(100)); signal.store(true, Ordering::Release); });
        let result = manager.generate_chat(authorization, &prompt, cancel, 256, chat_reply);
        trigger.join().unwrap();
        let status = manager.status().service.unwrap();
        println!("cancel rejected={} state={} pid={:?} metrics={:?}", result.is_err(), status.state, status.pid, status.request);
        assert!(result.is_err());
        assert_eq!(status.state, "ready");
        let followup = manager.generate_chat(authorization, &prompt, Arc::new(AtomicBool::new(false)), 256, chat_reply);
        println!("after_cancel accepted={} state={}", followup.is_ok(), manager.status().service.unwrap().state);
        manager.set_enabled(false).unwrap();
        let stopped = manager.status().service.unwrap();
        println!("stop exit={:?} lifetime_ms={:?} stderr={:?}", stopped.exit_code, stopped.lifetime_ms, stopped.stderr_summary);
        drop(manager);
        // Only the uniquely created disposable fixture is removed.
        assert!(temp.file_name().unwrap().to_string_lossy().starts_with("fluffy-runtime-compare-"));
        fs::remove_dir_all(temp).unwrap();
    }
}

// These tests use the real reservation/ownership machinery and a controlled
// stand-in for the runtime. No model or service is started.
#[cfg(test)]
mod experimental_lifecycle_tests {
    use super::*;
    use std::sync::{mpsc, Barrier};

    fn manager() -> LocalAiManager {
        LocalAiManager::new(PathBuf::new(), PathBuf::new())
    }
    fn empty(m: &LocalAiManager) -> bool {
        m.experimental_requests.entries.lock().unwrap().is_empty()
    }

    #[test]
    fn a_cancel_before_runtime_registration() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        m.cancel_experimental_interpretation(&a);
        assert!(m.claim_experimental(&a).is_err());
        assert!(empty(&m));
    }

    #[test]
    fn b_cancel_after_claim_before_runtime() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let job = m.claim_experimental(&a).unwrap();
        m.cancel_experimental_interpretation(&a);
        assert!(job.cancel.load(Ordering::Acquire));
        drop(job);
        assert!(empty(&m));
    }

    #[test]
    fn c_cancel_during_controlled_inference() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let job = m.claim_experimental(&a).unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = barrier.clone();
        let worker = std::thread::spawn(move || {
            worker_barrier.wait();
            worker_barrier.wait();
            job.cancel.load(Ordering::Acquire)
        });
        barrier.wait();
        m.cancel_experimental_interpretation(&a);
        barrier.wait();
        assert!(worker.join().unwrap());
        assert!(empty(&m));
    }

    #[test]
    fn d_cancel_is_scoped_and_stale_completion_cannot_own_b() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let b = m.reserve_experimental_token().unwrap();
        let first = m.claim_experimental(&a).unwrap();
        let second = m.claim_experimental(&b).unwrap();
        m.cancel_experimental_interpretation(&a);
        assert!(first.cancel.load(Ordering::Acquire));
        assert!(!second.cancel.load(Ordering::Acquire));
        drop(first);
        m.cancel_experimental_interpretation(&a);
        assert!(!second.cancel.load(Ordering::Acquire));
        drop(second);
        assert!(empty(&m));
    }

    #[test]
    fn e_repeated_cancel_and_terminal_cancel_are_idempotent() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let job = m.claim_experimental(&a).unwrap();
        m.cancel_experimental_interpretation(&a);
        m.cancel_experimental_interpretation(&a);
        assert!(job.cancel.load(Ordering::Acquire));
        drop(job);
        m.cancel_experimental_interpretation(&a);
        assert!(m.claim_experimental(&a).is_err());
        assert!(empty(&m));
    }

    #[test]
    fn f_failure_releases_reservation_and_retry_has_new_identity() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let failed = { let _job = m.claim_experimental(&a).unwrap(); Err::<(), _>("mock failure") };
        assert!(failed.is_err());
        assert!(empty(&m));
        let b = m.reserve_experimental_token().unwrap();
        assert_ne!(a, b);
        let retry = m.claim_experimental(&b).unwrap();
        m.cancel_experimental_interpretation(&a);
        assert!(!retry.cancel.load(Ordering::Acquire));
    }

    #[test]
    fn g_rapid_switching_respects_single_runtime_lock() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let b = m.reserve_experimental_token().unwrap();
        let c = m.reserve_experimental_token().unwrap();
        let (started_tx, started_rx) = mpsc::channel();
        let (finish_tx, finish_rx) = mpsc::channel();
        let worker_manager = m.clone();
        let worker_a = a.clone();
        let worker = std::thread::spawn(move || {
            let job = worker_manager.claim_experimental(&worker_a).unwrap();
            let _execution = worker_manager.lock_execution().unwrap();
            started_tx.send(()).unwrap();
            finish_rx.recv().unwrap();
            assert!(job.cancel.load(Ordering::Acquire));
        });
        started_rx.recv().unwrap();
        m.cancel_experimental_interpretation(&a);
        assert!(m.lock_execution().is_err());
        m.cancel_experimental_interpretation(&b);
        assert!(m.claim_experimental(&b).is_err());
        finish_tx.send(()).unwrap();
        worker.join().unwrap();
        let _execution = m.lock_execution().unwrap();
        let last = m.claim_experimental(&c).unwrap();
        assert!(!last.cancel.load(Ordering::Acquire));
        drop(last);
        assert!(empty(&m));
    }

    #[test]
    fn h_unwind_releases_request_and_execution_ownership() {
        let m = manager();
        let a = m.reserve_experimental_token().unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _job = m.claim_experimental(&a).unwrap();
            let _execution = m.lock_execution().unwrap();
            let _active = ActiveInferenceGuard(m.inference_cancel.clone());
            panic!("controlled worker failure");
        }));
        assert!(result.is_err());
        assert!(empty(&m));
        assert!(m.inference_cancel.lock().unwrap().is_none());
        assert!(m.lock_execution().is_ok());
    }
}
