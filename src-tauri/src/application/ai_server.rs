//! Owns the one local llama.cpp process and the authenticated backend connection.
use std::{
    fs::File,
    net::{Ipv4Addr, TcpListener},
    path::Path,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use futures_util::StreamExt;
use reqwest::{Client, redirect::Policy};
use serde::Serialize;
use serde_json::{Value, json};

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
    _profile_lock: File,
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Clone)]
pub(super) struct Endpoint {
    address: String,
    key: String,
    client: Client,
}

impl Default for Service {
    fn default() -> Self {
        Self {
            status: ServiceStatus {
                state: "stopped", error: None, process_ms: None, ready_ms: None,
                first_token_ms: None, response_ms: None, stop_ms: None, request_error: None,
            },
            generation: 0,
            enabled: false,
            authorization_generation: 0,
            process: None,
        }
    }
}

pub(super) fn milliseconds(started: Instant) -> u64 {
    started.elapsed().as_millis() as u64
}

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
        if !matches!(self.status.state, "stopped" | "failed") {
            return Err("Stop the existing model service first.".into());
        }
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
            address: format!("http://127.0.0.1:{port}"),
            key,
            client: Client::builder().no_proxy().redirect(Policy::none())
                .connect_timeout(Duration::from_secs(2)).timeout(Duration::from_secs(90))
                .build().map_err(|e| e.to_string())?,
        };
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
        let mut command = Command::new(executable);
        command.current_dir(executable.parent().ok_or("Missing runtime directory")?)
            .env_clear()
            .args(["--host", "127.0.0.1", "--port"]).arg(port.to_string())
            .args(["--offline", "--no-webui", "--no-agent", "--no-slots", "--no-cache-prompt",
                "--no-context-shift", "--no-warmup", "--ctx-size", "8192", "--parallel", "1", "--threads"])
            .arg(threads.to_string()).arg("--model").arg(model)
            .env("LLAMA_API_KEY", &endpoint.key)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
            if let Some(root) = std::env::var_os("SystemRoot") { command.env("SystemRoot", root); }
        }
        let child = command.spawn().map_err(|e| format!("Could not launch the verified runtime: {e}"))?;
        self.process = Some(Process { child, endpoint: endpoint.clone(), _profile_lock: profile_lock });
        self.status.process_ms = Some(milliseconds(started));
        self.status.state = "loading";
        Ok(endpoint)
    }

    pub fn poll(&mut self) {
        if let Some(process) = &mut self.process {
            match process.child.try_wait() {
                Ok(None) => (),
                Ok(Some(exit)) => self.fail(format!("Local model service exited ({exit}).")),
                Err(error) => self.fail(format!("Could not supervise the local model service: {error}")),
            }
        }
    }

    pub fn fail(&mut self, error: String) {
        self.process.take();
        self.status.state = "failed";
        self.status.error = Some(error);
    }

    pub fn stop(&mut self) {
        let started = Instant::now();
        self.generation += 1;
        self.status.state = "stopping";
        self.process.take();
        self.status.state = "stopped";
        self.status.error = None;
        self.status.stop_ms = Some(milliseconds(started));
    }

    pub fn endpoint(&mut self) -> Result<Endpoint, String> {
        self.poll();
        self.process.as_ref().filter(|_| self.status.state == "ready")
            .map(|process| process.endpoint.clone()).ok_or_else(|| "Start the local model and wait until it is ready.".into())
    }
}

impl Endpoint {
    pub async fn ready(&self) -> bool {
        let health = self.client.get(format!("{}/health", self.address))
            .timeout(Duration::from_secs(2)).send().await;
        if !health.is_ok_and(|response| response.status().is_success()) { return false; }
        // Verify the server rejects an unauthenticated request to a protected route.
        let route = format!("{}/props", self.address);
        let unauthorized = self.client.get(&route).timeout(Duration::from_secs(2)).send().await;
        if !unauthorized.is_ok_and(|response| response.status() == 401) { return false; }
        self.client.get(route).bearer_auth(&self.key).timeout(Duration::from_secs(2))
            .send().await.is_ok_and(|response| response.status().is_success())
    }

    pub async fn complete(&self, prompt: &str, schema: Option<&str>, limit: usize, cancel: &AtomicBool, chat: bool) -> Result<(String, Option<u64>, u64), String> {
        let started = Instant::now();
        let mut body = json!({"prompt":prompt,"stream":true,"n_predict":limit,"temperature":0,"cache_prompt":false});
        if chat {
            body["temperature"] = json!(0.65);
            body["top_p"] = json!(0.9);
            body["repeat_penalty"] = json!(1.1);
            // Keep the pinned model sampler reproducible across identical conversations.
            body["seed"] = json!(123);
            body["stop"] = json!(["<|im_end|>", "<|im_start|>"]);
        }
        if let Some(schema) = schema {
            body["json_schema"] = serde_json::from_str(schema).map_err(|_| "Invalid local response schema.")?;
        }
        let request = async {
            let response = self.client.post(format!("{}/completion", self.address))
                .bearer_auth(&self.key).header("content-type", "application/json").body(body.to_string())
                .send().await.map_err(|_| "Local model request failed.")?;
            if !response.status().is_success() {
                return Err(format!("Local model request failed (HTTP {}).", response.status().as_u16()));
            }
            let mut stream = response.bytes_stream();
            let mut lines = Vec::new();
            let mut output = String::new();
            let mut first = None;
            let mut total = 0;
            while let Some(chunk) = stream.next().await {
                let chunk = chunk.map_err(|_| "Local model response was interrupted.")?;
                total += chunk.len();
                if total > 1024 * 1024 { return Err("Local model output exceeded its limit.".into()); }
                lines.extend_from_slice(&chunk);
                while let Some(end) = lines.iter().position(|byte| *byte == b'\n') {
                    let line: Vec<_> = lines.drain(..=end).collect();
                    let Some(payload) = line.strip_prefix(b"data: ") else { continue };
                    if payload.trim_ascii() == b"[DONE]" { break; }
                    let event: Value = serde_json::from_slice(payload).map_err(|_| "Invalid response from local model.")?;
                    if event.get("error").is_some() { return Err("The runtime could not generate a response.".into()); }
                    if let Some(content) = event["content"].as_str().filter(|s| !s.is_empty()) {
                        first.get_or_insert_with(|| milliseconds(started));
                        output.push_str(content);
                    }
                    if event["stop"].as_bool() == Some(true) {
                        if chat && !matches!(event["stop_type"].as_str(), Some("eos" | "word")) {
                            return Err("The chat reply ended before completion.".into());
                        }
                        return Ok((output, first, milliseconds(started)));
                    }
                }
            }
            Err("Local model response ended before completion.".into())
        };
        let cancellation = async {
            while !cancel.load(Ordering::Acquire) { tokio::time::sleep(Duration::from_millis(40)).await; }
        };
        tokio::select! {
            biased;
            _ = cancellation => Err("Local generation was cancelled.".into()),
            result = request => result,
        }
    }
}
