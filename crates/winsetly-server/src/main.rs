//! WinSetly server: one small binary for a lightweight Linux VM.
//!
//! Serves the Web UI, stores install profiles as JSON files, tracks live
//! installations reported by WinPE agents, and keeps an append-only log.
//! Boot services (DHCP/TFTP/HTTP for iPXE) are handled by dnsmasq + nginx
//! from the `server/` templates; this binary is only the control plane.
//!
//! Configuration (environment):
//!   WINSETLY_BIND            listen address   (default 0.0.0.0:8080)
//!   WINSETLY_DATA_DIR        data directory   (default ./data)
//!   WINSETLY_ADMIN_USER      Web UI user      (default admin)
//!   WINSETLY_ADMIN_PASSWORD  Web UI password  (generated + printed once
//!                            when unset, so the UI is never open by default)

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::Serialize;
use winsetly_core::profile::{is_valid_id, Profile};
use winsetly_protocol::{
    LogCategory, LogEntry, LogLevel, MachineInfo, ProfileSummary, ProgressEvent,
};

const MAX_LOG_ENTRIES: usize = 1000;

#[derive(Clone, Serialize)]
struct MachineStatus {
    info: MachineInfo,
    state: String,
    percent: u8,
    message: String,
    profile_id: Option<String>,
    updated_unix: i64,
}

struct AppState {
    data_dir: PathBuf,
    admin_user: String,
    admin_password: String,
    machines: Mutex<HashMap<String, MachineStatus>>,
    logs: Mutex<Vec<LogEntry>>,
}

type Shared = Arc<AppState>;

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl AppState {
    fn profiles_dir(&self) -> PathBuf {
        self.data_dir.join("profiles")
    }

    fn log(
        &self,
        level: LogLevel,
        category: LogCategory,
        machine: Option<String>,
        message: String,
    ) {
        let entry = LogEntry {
            timestamp_unix: now_unix(),
            level,
            category,
            machine_id: machine,
            message,
        };
        // Append-only file first, then the in-memory ring for the Web UI.
        let path = self.data_dir.join("logs.jsonl");
        if let Ok(line) = serde_json::to_string(&entry) {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(file, "{line}");
            }
        }
        let mut logs = self.logs.lock().unwrap();
        logs.push(entry);
        if logs.len() > MAX_LOG_ENTRIES {
            let excess = logs.len() - MAX_LOG_ENTRIES;
            logs.drain(..excess);
        }
    }

    fn load_profiles(&self) -> Vec<Profile> {
        let mut profiles = Vec::new();
        if let Ok(entries) = std::fs::read_dir(self.profiles_dir()) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "json") {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        if let Ok(profile) = serde_json::from_str::<Profile>(&text) {
                            profiles.push(profile);
                        }
                    }
                }
            }
        }
        profiles.sort_by(|a, b| a.name.cmp(&b.name));
        profiles
    }
}

// --- auth: HTTP Basic against the single admin account -------------------

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values = Vec::new();
    for byte in input.bytes() {
        if byte == b'=' {
            break;
        }
        values.push(TABLE.iter().position(|&c| c == byte)? as u32);
    }
    let mut out = Vec::new();
    for chunk in values.chunks(4) {
        let mut acc: u32 = 0;
        for (i, value) in chunk.iter().enumerate() {
            acc |= value << (18 - 6 * i);
        }
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 {
            out.push((acc >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(acc as u8);
        }
    }
    Some(out)
}

/// Compare without early exit so timing does not leak the password length
/// position by position. Good enough for a LAN-only admin account.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = (a.len() ^ b.len()) as u8;
    for i in 0..a.len().max(b.len()) {
        diff |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    diff == 0
}

fn authorized(state: &AppState, headers: &HeaderMap) -> bool {
    let Some(value) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    let Some(encoded) = value.strip_prefix("Basic ") else {
        return false;
    };
    let Some(decoded) = base64_decode(encoded.trim()) else {
        return false;
    };
    let expected = format!("{}:{}", state.admin_user, state.admin_password);
    constant_time_eq(&decoded, expected.as_bytes())
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, "Basic realm=\"WinSetly\"")],
        Json(serde_json::json!({"error": "unauthorized"})),
    )
        .into_response()
}

fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(serde_json::json!({"error": message.into()}))).into_response()
}

// --- handlers -------------------------------------------------------------

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "winsetly-server",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

/// Lists files the operator placed in a data subfolder (images,
/// drivers, apps). Names and sizes only; content is served by nginx.
async fn list_files(
    State(state): State<Shared>,
    headers: HeaderMap,
    axum::extract::Path(kind): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    if !matches!(kind.as_str(), "images" | "drivers" | "apps") {
        return error(StatusCode::NOT_FOUND, "unknown file collection");
    }
    let dir = state.data_dir.join(&kind);
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    files.push(serde_json::json!({
                        "name": entry.file_name().to_string_lossy(),
                        "size_bytes": meta.len(),
                    }));
                }
            }
        }
    }
    files.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Json(serde_json::json!({ "kind": kind, "files": files })).into_response()
}

async fn list_profiles(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let summaries: Vec<ProfileSummary> = state
        .load_profiles()
        .iter()
        .map(|p| ProfileSummary {
            id: p.id.clone(),
            name: p.name.clone(),
            windows: p.windows.version,
            edition: p.windows.edition.clone(),
            app_count: p.apps.len(),
        })
        .collect();
    Json(summaries).into_response()
}

async fn create_profile(
    State(state): State<Shared>,
    headers: HeaderMap,
    Json(profile): Json<Profile>,
) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    if let Err(err) = profile.validate() {
        return error(StatusCode::BAD_REQUEST, err.to_string());
    }
    let path = state.profiles_dir().join(format!("{}.json", profile.id));
    let existed = path.exists();
    match serde_json::to_string_pretty(&profile)
        .map_err(|e| e.to_string())
        .and_then(|text| std::fs::write(&path, text).map_err(|e| e.to_string()))
    {
        Ok(()) => {
            state.log(
                LogLevel::Info,
                LogCategory::Profile,
                None,
                format!(
                    "Profile '{}' {}",
                    profile.name,
                    if existed { "updated" } else { "created" }
                ),
            );
            let status = if existed {
                StatusCode::OK
            } else {
                StatusCode::CREATED
            };
            (status, Json(serde_json::json!({"id": profile.id}))).into_response()
        }
        Err(err) => error(StatusCode::INTERNAL_SERVER_ERROR, err),
    }
}

async fn delete_profile(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    if !is_valid_id(&id) {
        return error(StatusCode::BAD_REQUEST, "invalid profile id");
    }
    let path = state.profiles_dir().join(format!("{id}.json"));
    match std::fs::remove_file(&path) {
        Ok(()) => {
            state.log(
                LogLevel::Info,
                LogCategory::Profile,
                None,
                format!("Profile '{id}' deleted"),
            );
            StatusCode::NO_CONTENT.into_response()
        }
        Err(_) => error(StatusCode::NOT_FOUND, "profile not found"),
    }
}

async fn list_machines(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let machines = state.machines.lock().unwrap();
    let mut list: Vec<MachineStatus> = machines.values().cloned().collect();
    list.sort_by(|a, b| a.info.hostname.cmp(&b.info.hostname));
    Json(list).into_response()
}

/// Agents report progress here. LAN-only by design; the payload carries no
/// secrets (passwords never leave the installing machine).
async fn report_progress(
    State(state): State<Shared>,
    Json(event): Json<ProgressEvent>,
) -> Response {
    let percent = event.percent.min(100);
    let mut machines = state.machines.lock().unwrap();
    let entry = machines
        .entry(event.machine_id.clone())
        .or_insert_with(|| MachineStatus {
            info: MachineInfo {
                id: event.machine_id.clone(),
                hostname: event.machine_id.clone(),
                mac: event.machine_id.clone(),
                ip: String::new(),
                model: String::new(),
                serial: String::new(),
                firmware: String::new(),
            },
            state: "idle".to_string(),
            percent: 0,
            message: String::new(),
            profile_id: None,
            updated_unix: 0,
        });
    // The bar never moves backwards within one deployment.
    entry.percent = entry.percent.max(percent);
    entry.state = event.state.label().to_string();
    entry.message = event.message.clone();
    entry.profile_id = event.profile_id.clone();
    entry.updated_unix = now_unix();
    drop(machines);
    state.log(
        LogLevel::Info,
        LogCategory::System,
        Some(event.machine_id),
        format!("{} ({}%) {}", event.state.label(), percent, event.message),
    );
    StatusCode::NO_CONTENT.into_response()
}

async fn register_machine(State(state): State<Shared>, Json(info): Json<MachineInfo>) -> Response {
    let mut machines = state.machines.lock().unwrap();
    let entry = machines
        .entry(info.id.clone())
        .or_insert_with(|| MachineStatus {
            info: info.clone(),
            state: "idle".to_string(),
            percent: 0,
            message: String::new(),
            profile_id: None,
            updated_unix: now_unix(),
        });
    entry.info = info.clone();
    entry.updated_unix = now_unix();
    drop(machines);
    state.log(
        LogLevel::Info,
        LogCategory::Network,
        Some(info.id),
        format!(
            "Machine {} ({}) connected via WinPE",
            info.hostname, info.model
        ),
    );
    StatusCode::NO_CONTENT.into_response()
}

async fn list_logs(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let logs = state.logs.lock().unwrap();
    let recent: Vec<LogEntry> = logs.iter().rev().take(200).cloned().collect();
    Json(recent).into_response()
}

fn generate_password() -> String {
    let mut bytes = [0u8; 12];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = file.read_exact(&mut bytes);
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::main]
async fn main() {
    let bind = std::env::var("WINSETLY_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let data_dir =
        PathBuf::from(std::env::var("WINSETLY_DATA_DIR").unwrap_or_else(|_| "data".to_string()));
    let admin_user = std::env::var("WINSETLY_ADMIN_USER").unwrap_or_else(|_| "admin".to_string());
    let (admin_password, generated) = match std::env::var("WINSETLY_ADMIN_PASSWORD") {
        Ok(password) if !password.is_empty() => (password, false),
        _ => (generate_password(), true),
    };

    for sub in ["profiles", "images", "drivers", "apps"] {
        std::fs::create_dir_all(data_dir.join(sub)).expect("create data directory");
    }

    let state = Arc::new(AppState {
        data_dir,
        admin_user: admin_user.clone(),
        admin_password: admin_password.clone(),
        machines: Mutex::new(HashMap::new()),
        logs: Mutex::new(Vec::new()),
    });
    state.log(
        LogLevel::Info,
        LogCategory::Server,
        None,
        format!(
            "WinSetly server {} started on {bind}",
            env!("CARGO_PKG_VERSION")
        ),
    );

    let app = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/app.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../web/app.css"),
                )
            }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route("/api/health", get(health))
        .route("/api/profiles", get(list_profiles).post(create_profile))
        .route("/api/profiles/{id}", delete(delete_profile))
        .route("/api/machines", get(list_machines).post(register_machine))
        .route("/api/machines/{id}/progress", post(report_progress))
        .route("/api/logs", get(list_logs))
        .route("/api/files/{kind}", get(list_files))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .unwrap_or_else(|err| panic!("cannot bind {bind}: {err}"));
    println!("WinSetly server listening on http://{bind}");
    if generated {
        println!("Admin user: {admin_user}");
        println!("Generated admin password (shown once): {admin_password}");
        println!("Set WINSETLY_ADMIN_PASSWORD to choose your own.");
    }
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_decodes_basic_credentials() {
        // "admin:secret"
        assert_eq!(
            base64_decode("YWRtaW46c2VjcmV0").unwrap(),
            b"admin:secret".to_vec()
        );
        assert_eq!(base64_decode("YQ==").unwrap(), b"a".to_vec());
        assert!(base64_decode("!!!").is_none());
    }

    #[test]
    fn constant_time_eq_works() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
    }
}
