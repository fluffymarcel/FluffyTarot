//! User-started, app-data-only local model and CPU runtime manager.
//! The candidate is experimental and is never enabled for normal readings here.

use futures_util::StreamExt;
use reqwest::redirect::Policy;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, OnceLock},
    thread,
    time::{Duration, Instant},
};

const MODEL_NAME: &str = "Qwen3-0.6B-Q2_K.gguf";
const MODEL_SHA256: &str = "c8cda5114c0efab54a3b68b12ff8b2ce1d22582c00653a306ccf5f89c71ddf28";
const MODEL_URL: &str = "https://huggingface.co/unsloth/Qwen3-0.6B-GGUF/resolve/060ae942940c11394cfb1a7313ddcb92c2c4db11/Qwen3-0.6B-Q2_K.gguf";
const MODEL_REVISION: &str = "060ae942940c11394cfb1a7313ddcb92c2c4db11";
const RUNTIME_VERSION: &str = "llama.cpp b13043 (CPU)";
const RUNTIME_MAX_BYTES: u64 = 100_000_000;
const MODEL_MAX_BYTES: u64 = 400_000_000;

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
    pub local_test_detail: Option<String>,
    pub qualification_state: String,
    pub inference_state: String,
}

#[derive(Clone)]
pub struct LocalAiManager {
    root: Arc<PathBuf>,
    execution: Arc<Mutex<()>>,
    status: Arc<OnceLock<Mutex<LocalAiStatus>>>,
    model_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    runtime_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    inference_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
}

impl LocalAiManager {
    pub fn new(app_data: PathBuf) -> Self {
        let root = app_data.join("local-ai");
        Self {
            root: Arc::new(root), execution: Default::default(),
            status: Default::default(),
            model_cancel: Default::default(),
            runtime_cancel: Default::default(),
            inference_cancel: Default::default(),
        }
    }

    fn state(&self) -> &Mutex<LocalAiStatus> {
        self.status.get_or_init(|| Mutex::new(Self::inspect_storage(&self.root)))
    }

    fn inspect_storage(root: &Path) -> LocalAiStatus {
        let storage_error = fs::create_dir_all(root)
            .and_then(|_| fs::read_dir(root).map(drop))
            .err()
            .map(|error| format!("{}: {error}", root.display()));
        let model_path = root.join("models").join(MODEL_NAME);
        let model_marker = root.join("models").join("qwen3-0.6b-installed.sha256");
        let model_installed = storage_error.is_none() && marker_matches(&model_marker, MODEL_SHA256) && model_path.is_file();
        let model_size = if model_installed { fs::metadata(&model_path).ok().map(|metadata| metadata.len()) } else { None };
        let (runtime_url, runtime_sha) = runtime_release();
        let runtime_dir = root.join("runtime").join("llama-b13043");
        let runtime_marker = runtime_dir.join("fluffytarrot-runtime.sha256");
        let runtime_installed = storage_error.is_none() && marker_matches(&runtime_marker, &runtime_sha) && find_cli(&runtime_dir).is_some();
        LocalAiStatus {
            model_state: if storage_error.is_some() { "unavailable" } else if model_installed { "installed" } else if model_path.is_file() { "downloaded" } else { "not_installed" }.into(),
            model_received: 0, model_total: None,
            model_path: model_installed.then(|| model_path.to_string_lossy().into_owned()), model_size, model_error: None,
            model_sha256: MODEL_SHA256.into(), model_revision: MODEL_REVISION.into(), model_url: MODEL_URL.into(),
            runtime_state: if storage_error.is_some() { "unavailable" } else if runtime_installed { "installed" } else if runtime_dir.is_dir() { "downloaded" } else if runtime_url.is_some() { "not_installed" } else { "unavailable" }.into(),
            runtime_received: 0, runtime_total: None,
            runtime_path: runtime_installed.then(|| runtime_dir.to_string_lossy().into_owned()), runtime_error: None,
            runtime_sha256: runtime_sha, runtime_version: RUNTIME_VERSION.into(), runtime_url,
            local_test_state: "not_run".into(), local_test_detail: None,
            qualification_state: "rejected".into(), inference_state: "idle".into(), storage_error,
        }
    }

    pub fn status(&self) -> LocalAiStatus {
        self.state().lock().map(|mut status| {
            if status.storage_error.is_some() { *status = Self::inspect_storage(&self.root); }
            status.clone()
        }).unwrap_or_else(|_| LocalAiStatus {
            model_state: "failed".into(), model_received: 0, model_total: None, model_path: None, model_size: None,
            model_error: Some("Local model manager state is unavailable.".into()), model_sha256: MODEL_SHA256.into(),
            model_revision: MODEL_REVISION.into(), model_url: MODEL_URL.into(), runtime_state: "failed".into(),
            runtime_received: 0, runtime_total: None, runtime_path: None, runtime_error: None, runtime_sha256: String::new(),
            runtime_version: RUNTIME_VERSION.into(), runtime_url: None, storage_error: Some("Manager state unavailable".into()), local_test_state: "failed".into(), local_test_detail: None,
            qualification_state: "rejected".into(), inference_state: "failed".into(),
        })
    }

    pub fn start_model_download(&self) -> Result<(), String> {
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut status = self.state().lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
            if !matches!(status.model_state.as_str(), "not_installed" | "failed") { return Err("A model download is already active.".into()); }
            status.model_state = "downloading".into(); status.model_received = 0; status.model_total = None; status.model_error = None;
        }
        *self.model_cancel.lock().map_err(|_| "Local model manager state is unavailable.".to_owned())? = Some(cancel.clone());
        let manager = self.clone();
        tauri::async_runtime::spawn(async move { manager.download_model(cancel).await; });
        Ok(())
    }

    pub fn cancel_model_download(&self) {
        if let Ok(cancel) = self.model_cancel.lock() { if let Some(cancel) = cancel.as_ref() { cancel.store(true, Ordering::Relaxed); } }
    }

    async fn download_model(&self, cancel: Arc<AtomicBool>) {
        let directory = self.root.join("models");
        let final_path = directory.join(MODEL_NAME);
        let partial = directory.join(format!("{MODEL_NAME}.partial"));
        let result = async {
            fs::create_dir_all(&directory).map_err(display_io)?;
            if final_path.exists() { return Err("A model file already exists. Verify or delete it before retrying.".into()); }
            let _ = fs::remove_file(&partial);
            let client = secure_client()?;
            let response = client.get(MODEL_URL).send().await.map_err(|error| format!("Model request failed: {error}"))?.error_for_status().map_err(|error| format!("Model server returned an error: {error}"))?;
            let total = response.content_length();
            if total.is_some_and(|size| size > MODEL_MAX_BYTES) { return Err("The pinned model response exceeds the 400 MB safety limit.".into()); }
            if let Ok(mut status) = self.state().lock() { status.model_total = total; }
            let mut stream = response.bytes_stream();
            let mut file = File::create(&partial).map_err(display_io)?;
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
        let _guard = self.execution.try_lock().map_err(|_| "A local AI operation is active.")?;
        let mut current = self.state().lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
        if current.model_state == "downloading" || current.model_state == "verifying" || current.local_test_state == "running" {
            return Err("Wait for the local model operation to finish before deleting it.".into());
        }
        current.model_state = "deleting".into();
        let directory = self.root.join("models");
        let removal = (|| {
        for path in [directory.join(MODEL_NAME), directory.join(format!("{MODEL_NAME}.partial")), directory.join("qwen3-0.6b-installed.sha256")] {
            if path.exists() { fs::remove_file(path).map_err(display_io)?; }
        }
        let cache = self.root.join("cache").join("qwen3-0.6b");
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
        current.local_test_detail = None;
        Ok(())
    }

    pub fn start_runtime_download(&self) -> Result<(), String> {
        let (Some(url), hash) = runtime_release() else { return Err("No pinned CPU runtime is available for this platform.".into()); };
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut status = self.state().lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
            if !matches!(status.runtime_state.as_str(), "not_installed" | "failed") { return Err("A runtime download is already active.".into()); }
            status.runtime_state = "downloading".into(); status.runtime_received = 0; status.runtime_total = None; status.runtime_error = None;
        }
        *self.runtime_cancel.lock().map_err(|_| "Local model manager state is unavailable.".to_owned())? = Some(cancel.clone());
        let manager = self.clone();
        tauri::async_runtime::spawn(async move { manager.download_runtime(url, hash, cancel).await; });
        Ok(())
    }

    pub fn cancel_runtime_download(&self) {
        if let Ok(cancel) = self.runtime_cancel.lock() { if let Some(cancel) = cancel.as_ref() { cancel.store(true, Ordering::Relaxed); } }
    }

    async fn download_runtime(&self, url: String, expected_hash: String, cancel: Arc<AtomicBool>) {
        let parent = self.root.join("runtime");
        let final_dir = parent.join("llama-b13043");
        let archive = parent.join("llama-b13043.partial.archive");
        let unpack_dir = parent.join("llama-b13043.partial.unpack");
        let result = async {
            fs::create_dir_all(&parent).map_err(display_io)?;
            if final_dir.exists() { return Err("A runtime directory already exists. Delete it before reinstalling.".into()); }
            let _ = fs::remove_file(&archive); if unpack_dir.exists() { fs::remove_dir_all(&unpack_dir).map_err(display_io)?; }
            let client = secure_client()?;
            let response = client.get(&url).send().await.map_err(|error| format!("Runtime request failed: {error}"))?.error_for_status().map_err(|error| format!("Runtime server returned an error: {error}"))?;
            let total = response.content_length();
            if total.is_some_and(|size| size > RUNTIME_MAX_BYTES) { return Err("The runtime archive exceeds the 100 MB safety limit.".into()); }
            if let Ok(mut status) = self.state().lock() { status.runtime_total = total; }
            let mut stream = response.bytes_stream(); let mut file = File::create(&archive).map_err(display_io)?; let mut hasher = Sha256::new(); let mut received = 0_u64;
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
            if find_cli(&unpack_dir).is_none() { return Err("The verified runtime archive contains no llama-cli executable.".into()); }
            write_marker(&unpack_dir.join("fluffytarrot-runtime.sha256"), &expected_hash)?;
            if cancel.load(Ordering::Relaxed) { return Err("cancelled".into()); }
            fs::rename(&unpack_dir, &final_dir).map_err(display_io)?;
            let _ = fs::remove_file(&archive);
            Ok::<(), String>(())
        }.await;
        if let Ok(mut active) = self.runtime_cancel.lock() { *active = None; }
        match result {
            Ok(()) => if let Ok(mut status) = self.state().lock() { status.runtime_state = "installed".into(); status.runtime_path = Some(final_dir.to_string_lossy().into_owned()); status.runtime_error = None; },
            Err(error) if error == "cancelled" || cancel.load(Ordering::Relaxed) => { let _ = fs::remove_file(&archive); if unpack_dir.exists() { let _ = fs::remove_dir_all(&unpack_dir); } if let Ok(mut status) = self.state().lock() { status.runtime_state = "not_installed".into(); status.runtime_received = 0; status.runtime_total = None; status.runtime_error = None; } },
            Err(error) => { let _ = fs::remove_file(&archive); if unpack_dir.exists() { let _ = fs::remove_dir_all(&unpack_dir); } if let Ok(mut status) = self.state().lock() { status.runtime_state = "failed".into(); status.runtime_error = Some(error); } },
        }

    }

    pub fn delete_runtime(&self) -> Result<(), String> {
        let _guard = self.execution.try_lock().map_err(|_| "A local AI operation is active.")?;
        let mut status = self.state().lock().map_err(|_| "Local model manager state is unavailable.".to_owned())?;
        if status.runtime_state == "downloading" || status.runtime_state == "verifying" || status.local_test_state == "running" {
            return Err("Wait for the local model operation to finish before deleting it.".into());
        }
        status.runtime_state = "deleting".into();
        let removal = (|| {
        let runtime = self.root.join("runtime").join("llama-b13043");
        if runtime.exists() { fs::remove_dir_all(runtime).map_err(display_io)?; }
        let parent = self.root.join("runtime");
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
        status.runtime_received = 0;
        status.runtime_total = None;
        status.runtime_error = None;
        status.local_test_state = "not_run".into();
        status.local_test_detail = None;
        Ok(())
    }

    fn check_model(&self, model: &Path) -> Result<(), String> {
        if hash_file(model)? == MODEL_SHA256 { return Ok(()); }
        let message = "Model integrity check failed. Delete the model and download it again.";
        if let Ok(mut status) = self.state().lock() {
            status.model_state = "downloaded".into();
            status.model_error = Some(message.into());
        }
        Err(message.into())
    }

    pub fn run_local_test(&self) -> Result<LocalAiStatus, String> {
        let _guard = self.execution.try_lock().map_err(|_| "A local AI operation is active.")?;
        let status = self.status();
        if status.model_state != "installed" { return Err("Download and verify the experimental model before testing it.".into()); }
        let runtime_dir = self.root.join("runtime").join("llama-b13043");
        let runtime_marker = runtime_dir.join("fluffytarrot-runtime.sha256");
        if !marker_matches(&runtime_marker, &status.runtime_sha256) { return Err("Install and verify the pinned CPU runtime before testing the model.".into()); }
        let executable = find_cli(&runtime_dir).ok_or_else(|| "The verified local runtime executable is missing.".to_owned())?;
        let model = self.root.join("models").join(MODEL_NAME);
        self.check_model(&model)?;
        if let Ok(mut current) = self.state().lock() { current.local_test_state = "running".into(); current.local_test_detail = None; }
        let prompts = [
            ("ru", "Ответь одним коротким предложением по-русски: почему полезно сначала уточнить вопрос?"),
            ("uk", "Відповідай одним коротким реченням українською: чому корисно спочатку уточнити запитання?"),
        ];
        let test_result = (|| {
            let mut summaries = Vec::new();
            for (locale, prompt) in prompts {
                let output = run_llama(&executable, &model, prompt)?;
                let cyrillic = output.chars().any(|character| ('\u{0400}'..='\u{052f}').contains(&character));
                if output.trim().is_empty() || !cyrillic {
                    return Err(format!("The local model did not produce a recognizable {locale} response."));
                }
                summaries.push(format!("{locale}: {}", output.trim().chars().take(180).collect::<String>()));
            }
            Ok::<String, String>(summaries.join("\n"))
        })();
        match test_result {
            Ok(details) => {
                if let Ok(mut current) = self.state().lock() { current.local_test_state = "passed".into(); current.local_test_detail = Some(details); }
                Ok(self.status())
            }
            Err(error) => {
                if let Ok(mut current) = self.state().lock() { current.local_test_state = "failed".into(); current.local_test_detail = Some(error.clone()); }
                Err(error)
            }
        }
    }

    /// Run one explicit per-reading experimental generation. It is never used by Classic Tarot.
    pub fn generate_experimental_interpretation<T>(
        &self,
        system_prompt: &str,
        user_json: &str,
        schema: &str,
        resolve: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        let _guard = self.execution.try_lock().map_err(|_| "A local AI operation is active.")?;
        let status = self.status();
        if status.model_state != "installed" { return Err("The experimental model is not installed.".into()); }
        let runtime_dir = self.root.join("runtime").join("llama-b13043");
        if !marker_matches(&runtime_dir.join("fluffytarrot-runtime.sha256"), &status.runtime_sha256) {
            return Err("The pinned local CPU runtime is not installed and verified.".into());
        }
        let executable = find_cli(&runtime_dir).ok_or_else(|| "The verified local runtime executable is missing.".to_owned())?;
        let model = self.root.join("models").join(MODEL_NAME);
        self.check_model(&model)?;
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut active = self.inference_cancel.lock().map_err(|_| "The experimental inference state is unavailable.".to_owned())?;
            if active.is_some() { return Err("An experimental interpretation is already running.".into()); }
            *active = Some(cancel.clone());
        }
        if let Ok(mut status) = self.state().lock() { status.inference_state = "running".into(); }
        // Keep user-controlled JSON from emitting Qwen chat-template delimiters.
        let user_json = user_json.replace('<', "\\u003c");
        let prompt = format!(
            "<|im_start|>system\n{system_prompt}\nReturn a short JSON answer and cite a supplied position/card ID pair.<|im_end|>\n<|im_start|>user\n{user_json}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n"
        );
        let result = run_llama_cancellable(&executable, &model, &prompt, &cancel, 768, Some(schema))
            .and_then(|output| resolve(&output));
        let inference_state = match &result {
            Ok(_) => "completed",
            Err(error) if error == "The experimental interpretation was cancelled." || cancel.load(Ordering::Relaxed) => "cancelled",
            Err(_) => "failed",
        };
        if let Ok(mut status) = self.state().lock() { status.inference_state = inference_state.into(); }
        if let Ok(mut active) = self.inference_cancel.lock() { *active = None; }
        result
    }

    pub fn cancel_experimental_interpretation(&self) {
        if let Ok(active) = self.inference_cancel.lock() {
            if let Some(cancel) = active.as_ref() { cancel.store(true, Ordering::Relaxed); }
        }
    }
}

#[tauri::command]
pub fn get_local_ai_status(state: tauri::State<'_, LocalAiManager>) -> LocalAiStatus { state.status() }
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
pub async fn run_local_ai_test(state: tauri::State<'_, LocalAiManager>) -> Result<LocalAiStatus, String> {
    let manager = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || manager.run_local_test()).await.map_err(|error| error.to_string())?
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
        let manager = LocalAiManager::new(dir.clone());
        assert_eq!(manager.status().model_state, "downloaded");
        assert!(manager.start_model_download().is_err());
        manager.delete_model().unwrap();
        assert_eq!(manager.status().model_state, "not_installed");
        assert_eq!(manager.status().runtime_state, "downloaded");
        manager.delete_runtime().unwrap();
        assert_eq!(LocalAiManager::new(dir.clone()).status().model_state, "not_installed");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_conflicting_and_repaired_storage() {
        let dir = std::env::temp_dir().join(format!("fluffy-storage-{}", getrandom::u64().unwrap()));
        fs::create_dir(&dir).unwrap();
        let root = dir.join("local-ai");
        fs::write(&root, b"preserve").unwrap();
        let manager = LocalAiManager::new(dir.clone());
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
}

fn secure_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().redirect(Policy::custom(|attempt| if attempt.url().scheme() == "https" { attempt.follow() } else { attempt.stop() })).build().map_err(|error| error.to_string())
}

fn digest_hex(bytes: &[u8]) -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() }
fn hash_file(path: &Path) -> Result<String, String> {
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
fn marker_matches(path: &Path, expected: &str) -> bool { fs::read_to_string(path).ok().is_some_and(|value| value.trim() == expected) }
fn write_marker(path: &Path, content: &str) -> Result<(), String> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, content).map_err(display_io)?;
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

fn find_cli(root: &Path) -> Option<PathBuf> {
    let name = if cfg!(target_os = "windows") { "llama-completion.exe" } else { "llama-completion" };
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = fs::read_dir(directory).ok()?;
        for entry in entries.flatten() {
            let path = entry.path();
            let kind = entry.file_type().ok()?;
            if kind.is_symlink() { continue; }
            if kind.is_dir() { pending.push(path); }
            else if path.file_name().is_some_and(|file| file == name) { return Some(path); }
        }
    }
    None
}

fn run_llama(executable: &Path, model: &Path, prompt: &str) -> Result<String, String> {
    run_llama_cancellable(executable, model, prompt, &AtomicBool::new(false), 96, None)
}

fn run_llama_cancellable(executable: &Path, model: &Path, prompt: &str, cancel: &AtomicBool, max_tokens: u32, schema: Option<&str>) -> Result<String, String> {
    let mut command = Command::new(executable);
    if let Some(schema) = schema { command.arg("--json-schema").arg(schema); }
    let threads = thread::available_parallelism().map_or(2, |n| n.get().min(6));
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x08000000);
    let mut child = command
        .arg("--model").arg(model).arg("--prompt").arg(prompt).arg("--predict").arg(max_tokens.to_string())
        .args(["--no-conversation", "--offline", "--no-warmup", "--no-context-shift", "--no-display-prompt", "--temp", "0", "--ctx-size", "8192", "--threads"]).arg(threads.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|error| format!("Could not start llama.cpp locally: {error}"))?;
    let pipe = child.stdout.take().expect("stdout configured as a pipe");
    let reader = thread::spawn(move || {
        let mut output = Vec::new();
        pipe.take(128 * 1024 + 1).read_to_end(&mut output).map_err(display_io)?;
        if output.len() > 128 * 1024 { return Err("Local output exceeded its limit.".into()); }
        String::from_utf8(output).map_err(|e| e.to_string())
    });
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|error| format!("Could not inspect the local runtime: {error}"))? {
            if !status.success() { return Err(format!("llama.cpp exited with status {status}.")); }
            let output = reader.join().map_err(|_| "Local output reader failed.")??;
            let output = output.trim();
            return Ok(output.strip_suffix("[end of text]").unwrap_or(output).trim_end().to_owned());
        }
        if cancel.load(Ordering::Relaxed) { let _ = child.kill(); let _ = child.wait(); return Err("The experimental interpretation was cancelled.".into()); }
        if started.elapsed() > Duration::from_secs(90) { let _ = child.kill(); let _ = child.wait(); return Err("The local model response exceeded its 90 second limit.".into()); }
        thread::sleep(Duration::from_millis(200));
    }
}
