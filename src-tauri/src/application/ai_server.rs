//! Owns the one local llama.cpp process and its authenticated backend connection.
use std::{
    fs::File,
    io::Read,
    net::{Ipv4Addr, TcpListener},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    time::{Duration, Instant},
};

use futures_util::StreamExt;
use reqwest::{Client, redirect::Policy};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestMetrics {
    pub http_status: Option<u16>,
    pub finish_reason: Option<&'static str>,
    pub tokens: Option<u64>,
    pub output_chars: usize,
    pub elapsed_ms: u64,
    pub outcome: &'static str,
    pub validation: Option<&'static str>,
    pub busy_slots_after_cancel: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ServiceStatus {
    pub state: &'static str,
    pub error: Option<String>,
    pub process_ms: Option<u64>,
    pub ready_ms: Option<u64>,
    pub first_token_ms: Option<u64>,
    pub response_ms: Option<u64>,
    pub stop_ms: Option<u64>,
    pub request_error: Option<String>,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub lifetime_ms: Option<u64>,
    pub memory_bytes: Option<u64>,
    pub startup_arguments: Vec<String>,
    pub stderr_summary: Vec<String>,
    pub request: Option<RequestMetrics>,
    pub recent_requests: Vec<RequestMetrics>,
}

pub(super) struct Service {
    pub status: ServiceStatus,
    pub generation: u64,
    enabled: bool,
    authorization_generation: u64,
    process: Option<Process>,
}

struct Process {
    child: Child,
    endpoint: Endpoint,
    started: Instant,
    stderr: Arc<Mutex<Vec<String>>>,
    _profile_lock: File,
}

impl Process {
    fn terminate(&mut self) -> Option<i32> {
        if self.child.try_wait().ok().flatten().is_none() { let _ = self.child.kill(); }
        self.child.wait().ok().and_then(|status| status.code())
    }
}

impl Drop for Process {
    fn drop(&mut self) { self.terminate(); }
}

#[derive(Clone)]
pub(super) struct Endpoint {
    address: String,
    key: String,
    client: Client,
    metrics: Arc<Mutex<Option<RequestMetrics>>>,
    history: Arc<Mutex<Vec<RequestMetrics>>>,
    unsettled: Arc<AtomicBool>,
}

// Keep only fixed categories. Runtime output can contain prompts and paths.
fn drain<R: Read + Send + 'static>(mut stream: R, categories: Arc<Mutex<Vec<String>>>, stderr: bool) {
    std::thread::spawn(move || {
        let mut buffer = [0u8; 4096];
        while let Ok(n) = stream.read(&mut buffer) {
            if n == 0 { break; }
            if !stderr { continue; }
            let text = String::from_utf8_lossy(&buffer[..n]).to_ascii_lowercase();
            let category = if text.contains("out of memory") || text.contains("allocation failed") { "memory-error" }
                else if text.contains("bind") && text.contains("fail") { "bind-error" }
                else if text.contains("error") || text.contains("failed") { "runtime-error" }
                else if text.contains("warn") { "warning" } else { "runtime-output" };
            if let Ok(mut items) = categories.lock() {
                if !items.iter().any(|item| item == category) { items.push(category.to_owned()); }
            }
        }
    });
}

#[cfg(windows)]
fn memory_bytes(child: &Child) -> Option<u64> {
    use std::{ffi::c_void, os::windows::io::AsRawHandle};
    #[repr(C)]
    struct Counters { cb: u32, faults: u32, values: [usize; 8] }
    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, size: u32) -> i32;
    }
    let mut counters = Counters { cb: std::mem::size_of::<Counters>() as u32, faults: 0, values: [0; 8] };
    let ok = unsafe { GetProcessMemoryInfo(child.as_raw_handle(), &mut counters, counters_size()) };
    fn counters_size() -> u32 { std::mem::size_of::<Counters>() as u32 }
    (ok != 0).then_some(counters.values[1] as u64)
}

#[cfg(target_os = "linux")]
fn memory_bytes(child: &Child) -> Option<u64> {
    let status = std::fs::read_to_string(format!("/proc/{}/status", child.id())).ok()?;
    let rss = status.lines().find_map(|line| line.strip_prefix("VmRSS:"))?;
    rss.split_whitespace().next()?.parse::<u64>().ok().map(|kb| kb * 1024)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn memory_bytes(_: &Child) -> Option<u64> { None }

impl Default for Service {
    fn default() -> Self {
        Self {
            status: ServiceStatus {
                state: "stopped", error: None, process_ms: None, ready_ms: None,
                first_token_ms: None, response_ms: None, stop_ms: None, request_error: None,
                pid: None, exit_code: None, lifetime_ms: None, memory_bytes: None,
                startup_arguments: Vec::new(), stderr_summary: Vec::new(), request: None, recent_requests: Vec::new(),
            },
            generation: 0, enabled: false, authorization_generation: 0, process: None,
        }
    }
}

pub(super) fn milliseconds(started: Instant) -> u64 { started.elapsed().as_millis() as u64 }

impl Service {
    pub fn set_enabled(&mut self, enabled: bool) -> bool {
        if self.enabled == enabled { return false; }
        self.enabled = enabled;
        self.authorization_generation += 1;
        true
    }
    pub fn authorization(&self) -> Result<u64, String> {
        if self.enabled { Ok(self.authorization_generation) } else { Err("Yumiko AI is disabled.".into()) }
    }
    pub fn check_authorization(&self, generation: u64) -> Result<(), String> {
        if self.authorization()? == generation { Ok(()) } else { Err("Yumiko AI authorization changed.".into()) }
    }
    pub fn begin(&mut self) -> Result<u64, String> {
        self.poll();
        if !matches!(self.status.state, "stopped" | "failed") { return Err("Stop the existing model service first.".into()); }
        self.generation += 1;
        self.status = Self::default().status;
        self.status.state = "starting";
        Ok(self.generation)
    }
    pub fn launch(&mut self, generation: u64, executable: &Path, model: &Path, profile_lock: File, started: Instant) -> Result<Endpoint, String> {
        if generation != self.generation { return Err("Model start was cancelled.".into()); }
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .and_then(|listener| listener.local_addr()).map_err(|e| e.to_string())?.port();
        let mut key = [0_u8; 32];
        getrandom::fill(&mut key).map_err(|e| e.to_string())?;
        let key = key.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let endpoint = Endpoint {
            address: format!("http://127.0.0.1:{port}"), key,
            client: Client::builder().no_proxy().redirect(Policy::none())
                .connect_timeout(Duration::from_secs(2)).timeout(Duration::from_secs(90))
                .build().map_err(|e| e.to_string())?,
            metrics: Arc::new(Mutex::new(None)), history: Arc::new(Mutex::new(Vec::new())), unsettled: Arc::new(AtomicBool::new(false)),
        };
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
        let flags = ["--offline", "--no-webui", "--no-agent", "--slots", "--no-cache-prompt",
            "--no-context-shift", "--no-warmup", "--ctx-size", "8192", "--batch-size", "512", "--ubatch-size", "128", "--parallel", "1", "--threads"];
        let mut command = Command::new(executable);
        command.current_dir(executable.parent().ok_or("Missing runtime directory")?)
            .env_clear().args(["--host", "127.0.0.1", "--port"]).arg(port.to_string())
            .args(flags).arg(threads.to_string()).arg("--model").arg(model)
            .env("LLAMA_API_KEY", &endpoint.key)
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
            if let Some(root) = std::env::var_os("SystemRoot") { command.env("SystemRoot", root); }
        }
        let mut child = command.spawn().map_err(|_| "Could not launch the verified runtime.")?;
        let stderr = Arc::new(Mutex::new(Vec::new()));
        if let Some(out) = child.stdout.take() { drain(out, stderr.clone(), false); }
        if let Some(err) = child.stderr.take() { drain(err, stderr.clone(), true); }
        self.status.pid = Some(child.id());
        self.status.startup_arguments = ["--host", "127.0.0.1", "--port", "<ephemeral>"].into_iter()
            .chain(flags).chain([threads.to_string().as_str(), "--model", "<redacted>"])
            .map(str::to_owned).collect();
        self.process = Some(Process { child, endpoint: endpoint.clone(), started, stderr, _profile_lock: profile_lock });
        self.status.process_ms = Some(milliseconds(started));
        self.status.state = "loading";
        Ok(endpoint)
    }
    pub fn poll(&mut self) {
        if let Some(process) = &mut self.process {
            self.status.lifetime_ms = Some(milliseconds(process.started));
            self.status.memory_bytes = memory_bytes(&process.child);
            if let Ok(stderr) = process.stderr.lock() { self.status.stderr_summary = stderr.clone(); }
            if let Ok(metrics) = process.endpoint.metrics.lock() {
                self.status.request = metrics.clone();
                if let Ok(history) = process.endpoint.history.lock() {
                    self.status.recent_requests = history.clone();
                    if let Some(metric) = metrics.as_ref() { self.status.recent_requests.push(metric.clone()); }
                }
            }
            match process.child.try_wait() {
                Ok(None) => (),
                Ok(Some(exit)) => {
                    self.status.exit_code = exit.code();
                    self.fail(format!("Local model service exited ({exit})."));
                }
                Err(_) => self.fail("Could not supervise the local model service.".into()),
            }
        }
    }
    pub fn fail(&mut self, error: String) {
        self.finish_process();
        self.status.state = "failed";
        self.status.error = Some(error);
    }
    fn finish_process(&mut self) {
        if let Some(mut process) = self.process.take() {
            self.status.lifetime_ms = Some(milliseconds(process.started));
            self.status.exit_code = process.terminate();
            if let Ok(stderr) = process.stderr.lock() { self.status.stderr_summary = stderr.clone(); }
            if let Ok(metrics) = process.endpoint.metrics.lock() {
                self.status.request = metrics.clone();
                if let Ok(history) = process.endpoint.history.lock() {
                    self.status.recent_requests = history.clone();
                    if let Some(metric) = metrics.as_ref() { self.status.recent_requests.push(metric.clone()); }
                }
            }
        }
    }
    pub fn stop(&mut self) {
        let started = Instant::now();
        self.generation += 1;
        self.status.state = "stopping";
        self.finish_process();
        self.status.state = "stopped";
        self.status.error = None;
        self.status.stop_ms = Some(milliseconds(started));
    }
    pub fn endpoint(&mut self) -> Result<Endpoint, String> {
        self.poll();
        self.process.as_ref().filter(|_| matches!(self.status.state, "ready" | "degraded"))
            .map(|process| process.endpoint.clone()).ok_or_else(|| "Start the local model and wait until it is ready.".into())
    }
}

impl Endpoint {
    pub async fn ready(&self) -> bool {
        let health = self.client.get(format!("{}/health", self.address))
            .timeout(Duration::from_secs(2)).send().await;
        if !health.is_ok_and(|response| response.status().is_success()) { return false; }
        let route = format!("{}/props", self.address);
        let unauthorized = self.client.get(&route).timeout(Duration::from_secs(2)).send().await;
        if !unauthorized.is_ok_and(|response| response.status() == 401) { return false; }
        self.client.get(route).bearer_auth(&self.key).timeout(Duration::from_secs(2))
            .send().await.is_ok_and(|response| response.status().is_success())
    }

    async fn busy_slots(&self) -> Option<u64> {
        let response = self.client.get(format!("{}/slots", self.address)).bearer_auth(&self.key)
            .timeout(Duration::from_secs(2)).send().await.ok()?.error_for_status().ok()?;
        let slots: Vec<Value> = serde_json::from_slice(&response.bytes().await.ok()?).ok()?;
        if slots.is_empty() { return None; }
        let states: Option<Vec<bool>> = slots.iter().map(|slot| slot["is_processing"].as_bool()).collect();
        Some(states?.iter().filter(|&&busy| busy).count() as u64)
    }

    pub fn validation(&self, result: Result<(), &str>) {
        if let Ok(mut current) = self.metrics.lock() {
            if let Some(metric) = current.as_mut() {
                metric.validation = Some(match result {
                    Ok(()) => "accepted",
                    Err(error) if error.contains("language-content") => "language-content",
                    Err(error) if error.contains("link") => "unsupported-link",
                    Err(error) if error.contains("control") => "control-token",
                    Err(_) => "unusable-output",
                });
                if metric.validation != Some("accepted") { metric.outcome = "validation-rejected"; }
            }
        }
    }

    pub async fn complete(&self, prompt: &str, schema: Option<&str>, limit: usize, cancel: &AtomicBool, chat: bool) -> Result<(String, Option<u64>, u64), String> {
        if self.unsettled.load(Ordering::Acquire) {
            if self.busy_slots().await != Some(0) {
                return Err("The previous local generation has not released its slot.".into());
            }
            self.unsettled.store(false, Ordering::Release);
        }
        let started = Instant::now();
        let mut metric = RequestMetrics { outcome: "running", ..Default::default() };
        if let Ok(mut current) = self.metrics.lock() {
            if let Some(previous) = current.take() {
                if let Ok(mut history) = self.history.lock() {
                    if history.len() == 15 { history.remove(0); }
                    history.push(previous);
                }
            }
            *current = Some(metric.clone());
        }
        let mut body = json!({"prompt":prompt,"stream":true,"n_predict":limit.min(768),"temperature":0,"cache_prompt":false});
        if chat {
            body["temperature"] = json!(0.65);
            body["top_p"] = json!(0.9);
            body["repeat_penalty"] = json!(1.1);
            body["seed"] = json!(123);
            body["stop"] = json!(["<|im_end|>", "<|im_start|>"]);
        }
        if let Some(schema) = schema {
            body["json_schema"] = serde_json::from_str(schema).map_err(|_| "Invalid local response schema.")?;
        }
        let request = async {
            let response = self.client.post(format!("{}/completion", self.address))
                .bearer_auth(&self.key).header("content-type", "application/json").body(body.to_string())
                .send().await.map_err(|error| if error.is_timeout() { "Local model request timed out." } else { "Local model request failed." })?;
            metric.http_status = Some(response.status().as_u16());
            if !response.status().is_success() {
                return Err(format!("Local model request failed (HTTP {}).", response.status().as_u16()));
            }
            let mut stream = response.bytes_stream();
            let mut lines = Vec::new();
            let mut output = String::new();
            let mut first = None;
            let mut total = 0;
            while let Some(chunk) = stream.next().await {
                let chunk = chunk.map_err(|error| if error.is_timeout() { "Local model request timed out." } else { "Local model response was interrupted." })?;
                total += chunk.len();
                if total > 1024 * 1024 { return Err("Local model output exceeded its limit.".into()); }
                lines.extend_from_slice(&chunk);
                while let Some(end) = lines.iter().position(|byte| *byte == b'\n') {
                    let line: Vec<_> = lines.drain(..=end).collect();
                    let Some(payload) = line.strip_prefix(b"data: ") else { continue; };
                    if payload.trim_ascii() == b"[DONE]" { continue; }
                    let event: Value = serde_json::from_slice(payload).map_err(|_| "Invalid response from local model.")?;
                    if event.get("error").is_some() { return Err("The runtime could not generate a response.".into()); }
                    if let Some(content) = event["content"].as_str().filter(|s| !s.is_empty()) {
                        first.get_or_insert_with(|| milliseconds(started));
                        output.push_str(content);
                        metric.output_chars = output.chars().count();
                    }
                    if event["stop"].as_bool() == Some(true) {
                        metric.finish_reason = Some(match event["stop_type"].as_str() {
                            Some("eos") => "eos", Some("word") => "word", Some("limit") => "limit", _ => "other",
                        });
                        metric.tokens = event["tokens_predicted"].as_u64().or_else(|| event["timings"]["predicted_n"].as_u64());
                        if !matches!(metric.finish_reason, Some("eos" | "word")) {
                            return Err("The local model reply ended before completion.".into());
                        }
                        if output.trim().is_empty() { return Err("The local model returned empty output.".into()); }
                        return Ok((output, first, milliseconds(started)));
                    }
                }
            }
            Err("Local model response ended before completion.".into())
        };
        let cancellation = async {
            while !cancel.load(Ordering::Acquire) { tokio::time::sleep(Duration::from_millis(40)).await; }
        };
        // A panic or dropped future after dispatch must not make the slot reusable.
        self.unsettled.store(true, Ordering::Release);
        let result = tokio::select! {
            biased;
            _ = cancellation => Err("Local generation was cancelled.".into()),
            result = request => result,
        };
        metric.elapsed_ms = milliseconds(started);
        metric.outcome = match &result {
            Ok(_) => "completed",
            Err(_) if cancel.load(Ordering::Acquire) => "cancelled",
            Err(error) if error.contains("timed out") => "timeout",
            Err(error) if error.contains("empty") => "empty",
            Err(error) if error.contains("before completion") => "incomplete",
            Err(error) if error.contains("Invalid response") => "malformed",
            Err(_) => "request-error",
        };
        if result.is_ok() {
            self.unsettled.store(false, Ordering::Release);
        } else {
            self.unsettled.store(true, Ordering::Release);
            // Dropping the HTTP stream signals cancellation. Observe the slot
            // until the server releases it, with a bounded wait.
            for _ in 0..20 {
                metric.busy_slots_after_cancel = self.busy_slots().await;
                if metric.busy_slots_after_cancel == Some(0) {
                    self.unsettled.store(false, Ordering::Release);
                    break;
                }
                if metric.busy_slots_after_cancel.is_none() { break; }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
        if let Ok(mut current) = self.metrics.lock() { *current = Some(metric); }
        result
    }
}
