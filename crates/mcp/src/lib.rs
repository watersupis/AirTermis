//! 内置 HTTP/JSON-RPC MCP 服务器（基于 `axum`）：向外部 AI 客户端安全暴露主机别名列表（隐去 IP/端口）、远程/本地命令执行与 SFTP 文件操作。

use anyhow::Result;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use airtermis_core::{McpSettings, SshHostEntry, detect_local_shells};
use airtermis_ssh::{
    exec_ssh_command_async, sanitize_host_error,
    sftp::{
        sftp_download_file_async, sftp_list_dir_async, sftp_read_file_async,
        sftp_upload_file_async, sftp_write_file_async,
    },
};
use airtermis_storage::Storage;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::Instant;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;

static MCP_RT: OnceLock<Runtime> = OnceLock::new();

/// 获取 MCP HTTP/JSON-RPC 服务专用的独立多线程 Tokio 运行时（线程名 `airtermis-mcp`）。
fn mcp_runtime() -> &'static Runtime {
    MCP_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .thread_name("airtermis-mcp")
            .build()
            .expect("Failed to create Tokio runtime for MCP")
    })
}

/// 将命令中的连续空白折叠为单空格并转小写，降低多空格绕过拒绝规则的风险。
fn normalize_command_for_match(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// 检查命令是否命中 MCP 指令拒绝规则（忽略空行与 `#` 注释，不区分大小写且规整连续空白）。
fn match_denied_command(command: &str, rules: &[String]) -> Option<String> {
    let cmd_lower = command.to_lowercase();
    let cmd_norm = normalize_command_for_match(command);
    for raw_rule in rules {
        let rule = raw_rule.trim();
        if rule.is_empty() || rule.starts_with('#') {
            continue;
        }
        let rule_lower = rule.to_lowercase();
        let rule_norm = normalize_command_for_match(rule);
        if cmd_lower.contains(&rule_lower) || (!rule_norm.is_empty() && cmd_norm.contains(&rule_norm))
        {
            return Some(rule.to_string());
        }
    }
    None
}

struct McpAppState {
    storage: Storage,
    settings: McpSettings,
    /// 按客户端会话标识（`mcp-session-id` / `x-client-name` / `user-agent`）分别记录客户端名称，避免多 AI 并发串号。
    clients_by_key: std::sync::Mutex<HashMap<String, String>>,
    fallback_client: std::sync::Mutex<String>,
}

/// 后台运行中的 MCP HTTP 服务器控制句柄（支持优雅停机）。
pub struct McpServerHandle {
    /// 服务器实际绑定的 `host:port` 地址。
    pub bind_addr: String,
    stop_tx: Option<oneshot::Sender<()>>,
}

impl McpServerHandle {
    /// 优雅关闭后台运行中的 MCP HTTP 服务器。
    pub fn stop(&mut self) {
        if let Some(tx) = self.stop_tx.take() {
            let _ = tx.send(());
        }
    }
}

impl Drop for McpServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 在后台 Tokio 任务中启动 MCP HTTP/JSON-RPC 服务并返回控制句柄。
///
/// # 参数
/// - `storage` (`Storage`)
/// - `settings` (`McpSettings`)
///
/// # 返回
/// - `McpServerHandle`
pub fn spawn_mcp_server_background(storage: Storage, settings: McpSettings) -> McpServerHandle {
    let bind_addr = format!("{}:{}", settings.host, settings.port);
    let addr_for_task = bind_addr.clone();
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    mcp_runtime().spawn(async move {
        let _ = storage.append_log(
            "INFO",
            "mcp",
            &format!("MCP server listening on http://{addr_for_task}/mcp"),
            None,
        );
        if let Err(err) = run_mcp_server_with_shutdown(storage.clone(), settings, stop_rx).await {
            let _ = storage.append_log("ERROR", "mcp", &format!("MCP server error: {err:#}"), None);
        }
    });

    McpServerHandle {
        bind_addr,
        stop_tx: Some(stop_tx),
    }
}

/// 以阻塞方式运行无界面 MCP HTTP/JSON-RPC 服务（供 `--mcp-only` 与 `airtermis-mcp` 使用）。
///
/// # 参数
/// - `storage` (`Storage`)
/// - `settings` (`McpSettings`)
///
/// # 返回
/// - `Result<()>`
pub async fn run_mcp_server_blocking(storage: Storage, settings: McpSettings) -> Result<()> {
    let (_tx, rx) = oneshot::channel::<()>();
    run_mcp_server_with_shutdown(storage, settings, rx).await
}

/// 在 `airtermis-mcp` 专用独立 Tokio 运行时上以阻塞方式启动无界面 MCP 服务。
pub fn run_mcp_server_on_dedicated_runtime(storage: Storage, settings: McpSettings) -> Result<()> {
    mcp_runtime().block_on(run_mcp_server_blocking(storage, settings))
}

async fn run_mcp_server_with_shutdown(
    storage: Storage,
    settings: McpSettings,
    stop_rx: oneshot::Receiver<()>,
) -> Result<()> {
    let bind_addr = format!("{}:{}", settings.host, settings.port);
    let state = Arc::new(McpAppState {
        storage,
        settings,
        clients_by_key: std::sync::Mutex::new(HashMap::new()),
        fallback_client: std::sync::Mutex::new("未知客户端".to_string()),
    });

    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/mcp", post(mcp_handler))
        .with_state(state);

    let listener = TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = stop_rx.await;
        })
        .await?;
    Ok(())
}

async fn health_handler() -> Json<Value> {
    Json(json!({ "status": "ok", "server": "airtermis-mcp" }))
}

fn is_loopback_bind_host(host: &str) -> bool {
    matches!(host.trim(), "127.0.0.1" | "::1" | "[::1]" | "localhost")
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn check_auth(headers: &HeaderMap, expected_token: &str, bind_host: &str) -> bool {
    let expected = expected_token.trim();
    if expected.is_empty() {
        // 非回环监听（如 0.0.0.0 局域网暴露）严禁无令牌裸奔
        return is_loopback_bind_host(bind_host);
    }
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|tok| constant_time_eq(tok.trim().as_bytes(), expected.as_bytes()))
        .unwrap_or(false)
}

fn client_session_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("mcp-session-id")
        .or_else(|| headers.get("x-session-id"))
        .or_else(|| headers.get("x-client-name"))
        .or_else(|| headers.get("user-agent"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

async fn mcp_handler(
    State(state): State<Arc<McpAppState>>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    if !check_auth(&headers, &state.settings.token, &state.settings.host) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Unauthorized: invalid or missing Bearer token" })),
        );
    }

    let id = payload.get("id").cloned().unwrap_or(Value::Null);
    let method = payload
        .get("method")
        .and_then(|m| m.as_str())
        .unwrap_or("");
    let params = payload.get("params").cloned().unwrap_or(json!({}));

    let header_client = headers
        .get("x-client-name")
        .or_else(|| headers.get("user-agent"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let sess_key = client_session_key(&headers);

    let result = match method {
        "initialize" => {
            if let Some(ci) = params.get("clientInfo") {
                let cname = ci.get("name").and_then(|v| v.as_str()).unwrap_or("MCP Client");
                let cver = ci.get("version").and_then(|v| v.as_str()).unwrap_or("");
                let label = if cver.is_empty() {
                    cname.to_string()
                } else {
                    format!("{cname} {cver}")
                };
                if let Some(ref key) = sess_key {
                    if let Ok(mut map) = state.clients_by_key.lock() {
                        map.insert(key.clone(), label.clone());
                    }
                }
                if let Ok(mut guard) = state.fallback_client.lock() {
                    *guard = label.clone();
                }
                let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                let _ = state.storage.append_log(
                    "INFO",
                    "mcp",
                    &format!("[{label}] initialize 建立 MCP 会话"),
                    Some(&format!(
                        "时间: {ts}\n客户端 CLI: {label}\nUser-Agent: {}\n方法: initialize\n参数: {}",
                        header_client.as_deref().unwrap_or("-"),
                        serde_json::to_string_pretty(&params).unwrap_or_default()
                    )),
                );
            }
            Ok(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "airtermis-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }))
        }
        "notifications/initialized" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let client_label = sess_key
                .as_ref()
                .and_then(|k| {
                    state
                        .clients_by_key
                        .lock()
                        .ok()
                        .and_then(|m| m.get(k).cloned())
                })
                .or(header_client)
                .or_else(|| {
                    state
                        .fallback_client
                        .lock()
                        .ok()
                        .map(|g| g.clone())
                        .filter(|s| !s.is_empty() && s != "未知客户端")
                })
                .unwrap_or_else(|| "MCP Client".to_string());
            handle_tool_call(&state, &params, &client_label).await
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    match result {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": res
            })),
        ),
        Err((code, message)) => (
            StatusCode::OK,
            Json(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": code, "message": message }
            })),
        ),
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_hosts",
            "description": "List saved SSH host aliases in AirTermis (id, name, and group only; never exposes IPs, ports, usernames, passwords, or private keys).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "exec_command",
            "description": "Execute a shell command on a saved SSH host by hostId or hostName.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hostId": { "type": "string" },
                    "command": { "type": "string" },
                    "timeoutSecs": { "type": "integer" }
                },
                "required": ["hostId", "command"]
            }
        },
        {
            "name": "list_files",
            "description": "List files in a remote directory via SFTP.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hostId": { "type": "string" },
                    "remotePath": { "type": "string" }
                },
                "required": ["hostId", "remotePath"]
            }
        },
        {
            "name": "read_remote_file",
            "description": "Read UTF-8 text contents of a remote file via SFTP.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hostId": { "type": "string" },
                    "remotePath": { "type": "string" }
                },
                "required": ["hostId", "remotePath"]
            }
        },
        {
            "name": "write_remote_file",
            "description": "Write UTF-8 text contents to a remote file via SFTP.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hostId": { "type": "string" },
                    "remotePath": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["hostId", "remotePath", "content"]
            }
        },
        {
            "name": "upload_file",
            "description": "Upload a local file to a remote SSH host via SFTP.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hostId": { "type": "string" },
                    "localPath": { "type": "string" },
                    "remotePath": { "type": "string" }
                },
                "required": ["hostId", "localPath", "remotePath"]
            }
        },
        {
            "name": "download_file",
            "description": "Download a remote file to the local machine via SFTP.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hostId": { "type": "string" },
                    "remotePath": { "type": "string" },
                    "localPath": { "type": "string" }
                },
                "required": ["hostId", "remotePath", "localPath"]
            }
        },
        {
            "name": "list_local_shells",
            "description": "List detected local shells (PowerShell, CMD, WSL, Bash, etc.).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "exec_local_command",
            "description": "Execute a command in a local shell on the host machine.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "command": { "type": "string" },
                    "shellId": { "type": "string" },
                    "cwd": { "type": "string" }
                },
                "required": ["command"]
            }
        }
    ])
}

fn find_host(storage: &Storage, key: &str) -> Result<SshHostEntry, (i32, String)> {
    let hosts = storage
        .list_hosts()
        .map_err(|e| (-32000, format!("Failed to read hosts: {e}")))?;
    hosts
        .into_iter()
        .find(|h| h.id == key || h.name.eq_ignore_ascii_case(key))
        .ok_or_else(|| (-32002, format!("Host not found: {key}")))
}

async fn handle_tool_call(
    state: &McpAppState,
    params: &Value,
    client_label: &str,
) -> Result<Value, (i32, String)> {
    let call_ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let name = params
        .get("name")
        .and_then(|n| n.as_str())
        .ok_or((-32602, "Missing tool name".to_string()))?;
    let args = params.get("arguments").cloned().unwrap_or(json!({}));
    let started = Instant::now();

    let call_res: Result<Value, (i32, String)> = match name {
        "list_hosts" => {
            let hosts = state
                .storage
                .list_hosts()
                .map_err(|e| (-32000, e.to_string()))?;
            let sanitized: Vec<Value> = hosts
                .into_iter()
                .map(|h| {
                    json!({
                        "id": h.id,
                        "name": h.name,
                        "group": h.group_name
                    })
                })
                .collect();
            Ok(json!({ "hosts": sanitized }))
        }
        "exec_command" => {
            if !state.settings.allow_remote_exec {
                return Err((-32003, "Remote exec is disabled in MCP settings".into()));
            }
            let host_id = args.get("hostId").and_then(|v| v.as_str()).unwrap_or("");
            let command = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rule) = match_denied_command(command, &state.settings.denied_commands) {
                return Err((
                    -32003,
                    format!("Command rejected by MCP denylist rule: '{rule}'"),
                ));
            }
            let timeout = args
                .get("timeoutSecs")
                .and_then(|v| v.as_u64())
                .unwrap_or(state.settings.timeout_secs);
            let host = find_host(&state.storage, host_id)?;
            let out = exec_ssh_command_async(&host, command, timeout)
                .await
                .map_err(|e| (-32000, sanitize_host_error(&host, &e.to_string())))?;
            Ok(json!({
                "stdout": out.stdout,
                "stderr": out.stderr,
                "exitCode": out.exit_code
            }))
        }
        "list_files" => {
            if !state.settings.allow_file_read {
                return Err((-32003, "Remote file read is disabled in MCP settings".into()));
            }
            let host_id = args.get("hostId").and_then(|v| v.as_str()).unwrap_or("");
            let remote_path = args.get("remotePath").and_then(|v| v.as_str()).unwrap_or("/");
            let host = find_host(&state.storage, host_id)?;
            let entries = sftp_list_dir_async(&host, remote_path)
                .await
                .map_err(|e| (-32000, sanitize_host_error(&host, &e.to_string())))?;
            Ok(json!({ "path": remote_path, "entries": entries }))
        }
        "read_remote_file" => {
            if !state.settings.allow_file_read {
                return Err((-32003, "Remote file read is disabled in MCP settings".into()));
            }
            let host_id = args.get("hostId").and_then(|v| v.as_str()).unwrap_or("");
            let remote_path = args.get("remotePath").and_then(|v| v.as_str()).unwrap_or("");
            let host = find_host(&state.storage, host_id)?;
            let bytes = sftp_read_file_async(&host, remote_path)
                .await
                .map_err(|e| (-32000, sanitize_host_error(&host, &e.to_string())))?;
            Ok(json!({
                "path": remote_path,
                "content": String::from_utf8_lossy(&bytes).into_owned()
            }))
        }
        "write_remote_file" => {
            if !state.settings.allow_file_write {
                return Err((-32003, "Remote file write is disabled in MCP settings".into()));
            }
            let host_id = args.get("hostId").and_then(|v| v.as_str()).unwrap_or("");
            let remote_path = args.get("remotePath").and_then(|v| v.as_str()).unwrap_or("");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            let host = find_host(&state.storage, host_id)?;
            sftp_write_file_async(&host, remote_path, content.as_bytes())
                .await
                .map_err(|e| (-32000, sanitize_host_error(&host, &e.to_string())))?;
            Ok(json!({ "ok": true, "bytesWritten": content.len() }))
        }
        "upload_file" => {
            if !state.settings.allow_file_write {
                return Err((-32003, "Remote file write is disabled in MCP settings".into()));
            }
            let host_id = args.get("hostId").and_then(|v| v.as_str()).unwrap_or("");
            let local_path = args.get("localPath").and_then(|v| v.as_str()).unwrap_or("");
            let remote_path = args.get("remotePath").and_then(|v| v.as_str()).unwrap_or("");
            let host = find_host(&state.storage, host_id)?;
            let bytes = sftp_upload_file_async(&host, Path::new(local_path), remote_path)
                .await
                .map_err(|e| (-32000, sanitize_host_error(&host, &e.to_string())))?;
            Ok(json!({ "ok": true, "bytesUploaded": bytes }))
        }
        "download_file" => {
            if !state.settings.allow_file_read {
                return Err((-32003, "Remote file read is disabled in MCP settings".into()));
            }
            let host_id = args.get("hostId").and_then(|v| v.as_str()).unwrap_or("");
            let remote_path = args.get("remotePath").and_then(|v| v.as_str()).unwrap_or("");
            let local_path = args.get("localPath").and_then(|v| v.as_str()).unwrap_or("");
            let host = find_host(&state.storage, host_id)?;
            let bytes = sftp_download_file_async(&host, remote_path, Path::new(local_path))
                .await
                .map_err(|e| (-32000, sanitize_host_error(&host, &e.to_string())))?;
            Ok(json!({ "ok": true, "bytesDownloaded": bytes }))
        }
        "list_local_shells" => {
            let shells = detect_local_shells();
            let list: Vec<Value> = shells
                .into_iter()
                .map(|s| json!({ "id": s.id, "label": s.label, "program": s.program }))
                .collect();
            Ok(json!({ "shells": list }))
        }
        "exec_local_command" => {
            if !state.settings.allow_local_exec {
                return Err((-32003, "Local command execution is disabled in MCP settings".into()));
            }
            let command = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(rule) = match_denied_command(command, &state.settings.denied_commands) {
                return Err((
                    -32003,
                    format!("Command rejected by MCP denylist rule: '{rule}'"),
                ));
            }
            let shell_id = args
                .get("shellId")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let cwd = args.get("cwd").and_then(|v| v.as_str());
            let detected = detect_local_shells();
            let chosen = if let Some(req_id) = shell_id {
                Some(
                    detected
                        .iter()
                        .find(|s| s.id.eq_ignore_ascii_case(req_id))
                        .ok_or_else(|| (-32602, format!("Requested local shellId not found: {req_id}")))?,
                )
            } else {
                detected.first()
            };

            let mut cmd = if let Some(profile) = chosen {
                let mut c = tokio::process::Command::new(&profile.program);
                let id_lower = profile.id.to_ascii_lowercase();
                if id_lower == "pwsh" || id_lower == "powershell" {
                    c.args(["-NoLogo", "-NoProfile", "-Command", command]);
                } else if id_lower == "cmd" {
                    c.args(["/C", command]);
                } else if id_lower.starts_with("wsl") {
                    for arg in &profile.args {
                        c.arg(arg);
                    }
                    c.args(["--", "sh", "-c", command]);
                } else {
                    c.args(["-c", command]);
                }
                c
            } else if cfg!(windows) {
                let mut c = tokio::process::Command::new("powershell.exe");
                c.args(["-NoLogo", "-NoProfile", "-Command", command]);
                c
            } else {
                let mut c = tokio::process::Command::new("/bin/sh");
                c.args(["-c", command]);
                c
            };
            cmd.stdin(std::process::Stdio::null());
            #[cfg(windows)]
            {
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            if let Some(dir) = cwd {
                cmd.current_dir(dir);
            }
            let out = tokio::time::timeout(
                std::time::Duration::from_secs(state.settings.timeout_secs.max(5)),
                cmd.output(),
            )
            .await
            .map_err(|_| (-32004, "Local command timed out".to_string()))?
            .map_err(|e| (-32000, e.to_string()))?;

            Ok(json!({
                "stdout": String::from_utf8_lossy(&out.stdout).into_owned(),
                "stderr": String::from_utf8_lossy(&out.stderr).into_owned(),
                "exitCode": out.status.code().unwrap_or(-1)
            }))
        }
        _ => Err((-32601, format!("Unknown tool: {name}"))),
    };

    let elapsed_ms = started.elapsed().as_millis();
    let truncate_str = |s: &str, max_chars: usize| -> String {
        if s.chars().count() <= max_chars {
            s.to_string()
        } else {
            let cut: String = s.chars().take(max_chars).collect();
            format!("{cut}...(已截断，共 {} 字符)", s.chars().count())
        }
    };
    let args_pretty = truncate_str(
        &serde_json::to_string_pretty(&args).unwrap_or_else(|_| "{}".into()),
        2000,
    );
    let brief_ctx = args
        .get("command")
        .and_then(|v| v.as_str())
        .or_else(|| args.get("remotePath").and_then(|v| v.as_str()))
        .or_else(|| args.get("hostId").and_then(|v| v.as_str()))
        .map(|s| format!(" · {}", truncate_str(s, 80)))
        .unwrap_or_default();

    match &call_res {
        Ok(val) => {
            let result_pretty = truncate_str(
                &serde_json::to_string_pretty(val).unwrap_or_default(),
                4000,
            );
            let detail = format!(
                "时间: {call_ts}\n耗时: {elapsed_ms} ms\n客户端 CLI: {client_label}\n调用工具: {name}\n状态: 成功\n--- 输入参数 / 上下文 ---\n{args_pretty}\n--- 返回结果 ---\n{result_pretty}"
            );
            let _ = state.storage.append_log(
                "INFO",
                "mcp",
                &format!("[{client_label}] {name} 成功 ({elapsed_ms}ms){brief_ctx}"),
                Some(&detail),
            );
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string_pretty(val).unwrap_or_default()
                }]
            }))
        }
        Err((code, msg)) => {
            let detail = format!(
                "时间: {call_ts}\n耗时: {elapsed_ms} ms\n客户端 CLI: {client_label}\n调用工具: {name}\n状态: 失败 (code={code})\n--- 输入参数 / 上下文 ---\n{args_pretty}\n--- 错误结果 ---\n{msg}"
            );
            let _ = state.storage.append_log(
                "ERROR",
                "mcp",
                &format!("[{client_label}] {name} 失败 ({elapsed_ms}ms){brief_ctx}: {msg}"),
                Some(&detail),
            );
            Err((*code, msg.clone()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lan_bind_rejects_empty_token_while_loopback_allows_it() {
        let headers = HeaderMap::new();
        assert!(check_auth(&headers, "", "127.0.0.1"));
        assert!(check_auth(&headers, "   ", "localhost"));
        assert!(!check_auth(&headers, "", "0.0.0.0"));

        let mut authed = HeaderMap::new();
        authed.insert("authorization", "Bearer hs_secret_tok".parse().unwrap());
        assert!(check_auth(&authed, "hs_secret_tok", "0.0.0.0"));
        assert!(!check_auth(&authed, "hs_wrong_tok", "0.0.0.0"));
    }

    #[test]
    fn denylist_catches_extra_whitespace_bypass() {
        let rules = vec!["rm -rf /".to_string(), "# comment".to_string()];
        assert!(match_denied_command("sudo rm   -rf   /", &rules).is_some());
        assert!(match_denied_command("ls -la /tmp", &rules).is_none());
    }
}
