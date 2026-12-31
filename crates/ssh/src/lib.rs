//! 纯 Rust 异步 SSH2 会话核心（基于 `russh`）：密钥/密码认证、交互式 PTY 会话、远程命令执行与共享 Tokio 运行时。

pub mod host_info;
pub mod sftp;
pub mod tunnel;

use anyhow::Result;
use airtermis_core::SshHostEntry;
use russh::ChannelMsg;
use russh::client;
use russh::keys::{HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate, load_secret_key};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex, OnceLock, mpsc};
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc as tokio_mpsc;

pub use host_info::{HostSystemProperties, fetch_host_properties, fetch_host_properties_async};

pub use sftp::{
    RemoteFileEntry, set_sftp_keepalive_secs, sftp_chmod, sftp_download_file,
    sftp_download_file_with_progress_async, sftp_list_dir, sftp_mkdir, sftp_read_file, sftp_remove,
    sftp_rename, sftp_upload_file, sftp_upload_file_with_progress_async, sftp_write_file,
};
pub use tunnel::{TunnelHandle, start_local_tunnel};

static TOKIO_RT: OnceLock<Runtime> = OnceLock::new();
static SFTP_RT: OnceLock<Runtime> = OnceLock::new();

/// 获取 SSH 交互终端与端口转发专用的多线程 Tokio 异步运行时（线程名 `airtermis-ssh`）。
///
/// # 返回
/// - `&'static Runtime`
pub fn runtime() -> &'static Runtime {
    TOKIO_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("airtermis-ssh")
            .build()
            .expect("Failed to create Tokio runtime for SSH")
    })
}

/// 获取 SFTP 文件操作与大文件传输专用的独立多线程 Tokio 运行时（线程名 `airtermis-sftp`）。
///
/// 与 `airtermis-ssh` 运行时隔离，避免 SFTP 满速传输或校验抢占交互式 SSH 终端调度。
///
/// # 返回
/// - `&'static Runtime`
pub fn sftp_runtime() -> &'static Runtime {
    SFTP_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("airtermis-sftp")
            .build()
            .expect("Failed to create Tokio runtime for SFTP")
    })
}

/// 在独立 `airtermis-sftp` Tokio 运行时上运行的异步任务句柄。
///
/// 实现了 [`std::future::Future`]，可在 GPUI 的 `cx.spawn` 中直接 `.await`，
/// 无需在 GPUI 后台线程池内调用 `block_on`。
pub struct SftpTask<T>(tokio::sync::oneshot::Receiver<T>);

impl<T> std::future::Future for SftpTask<T> {
    type Output = Result<T>;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        std::pin::Pin::new(&mut self.0).poll(cx).map(|res| {
            res.map_err(|_| anyhow::anyhow!("SFTP background task terminated unexpectedly"))
        })
    }
}

/// 将 SFTP 异步任务投递到独立的 `airtermis-sftp` Tokio 运行时并返回可 `.await` 的句柄。
///
/// # 参数
/// - `fut` (`F`)
///
/// # 返回
/// - `SftpTask<T> where F: std::future::Future<Output = T> + Send + 'static, T: Send + 'static,`
pub fn spawn_sftp<F, T>(fut: F) -> SftpTask<T>
where
    F: std::future::Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel();
    sftp_runtime().spawn(async move {
        let _ = tx.send(fut.await);
    });
    SftpTask(rx)
}

/// 返回用于日志与错误提示的安全主机别名（绝不回退到 IP、端口或用户名）。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
///
/// # 返回
/// - `&str`
pub fn host_alias(host: &SshHostEntry) -> &str {
    let trimmed = host.name.trim();
    if trimmed.is_empty() {
        "SSH host"
    } else {
        trimmed
    }
}

/// 对底层错误文本进行脱敏，抹除主机的 IP/主机名、端口、用户名、私钥路径与密码/口令。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `raw` (`&str`)
///
/// # 返回
/// - `String`
pub fn sanitize_host_error(host: &SshHostEntry, raw: &str) -> String {
    let alias = host_alias(host);
    let mut s = raw.to_string();
    let host_port = format!("{}:{}", host.hostname, host.port);
    if !host.hostname.is_empty() {
        s = s.replace(&host_port, alias);
        s = s.replace(&host.hostname, alias);
    }
    if !host.username.is_empty() {
        let user_at = format!("{}@", host.username);
        s = s.replace(&user_at, "");
    }
    if let Some(ref key_raw) = host.identity_file {
        let trimmed = key_raw.trim();
        if !trimmed.is_empty() {
            s = s.replace(trimmed, "<private-key>");
            let expanded = expand_tilde(trimmed);
            let exp_str = expanded.to_string_lossy();
            if !exp_str.is_empty() {
                s = s.replace(exp_str.as_ref(), "<private-key>");
            }
        }
    }
    if let Some(ref pw) = host.password {
        if !pw.is_empty() {
            s = s.replace(pw, "***");
        }
    }
    if let Some(ref pp) = host.passphrase {
        if !pp.is_empty() {
            s = s.replace(pp, "***");
        }
    }
    s
}

static KNOWN_HOSTS_CACHE: OnceLock<StdMutex<HashMap<String, String>>> = OnceLock::new();

fn known_hosts_file_path() -> PathBuf {
    airtermis_core::config_dir().join("known_hosts.json")
}

fn known_hosts_store() -> &'static StdMutex<HashMap<String, String>> {
    KNOWN_HOSTS_CACHE.get_or_init(|| {
        let path = known_hosts_file_path();
        let loaded = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<HashMap<String, String>>(&raw).ok())
            .unwrap_or_default();
        StdMutex::new(loaded)
    })
}

fn persist_known_hosts(map: &HashMap<String, String>) {
    let path = known_hosts_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(map) {
        let _ = std::fs::write(path, json);
    }
}

/// TOFU（首次信任）校验远程 SSH 服务端公钥指纹；若指纹发生变更则拒绝连接以阻断中间人攻击。
pub(crate) fn verify_tofu_server_key(
    endpoint_id: &str,
    server_public_key: &PublicKeyOrCertificate,
) -> bool {
    let pubkey = server_public_key.public_key();
    let fp = format!(
        "{} {}",
        pubkey.algorithm().as_str(),
        pubkey.fingerprint(HashAlg::Sha256)
    );
    let Ok(mut guard) = known_hosts_store().lock() else {
        return false;
    };
    match guard.get(endpoint_id) {
        Some(recorded) => recorded == &fp,
        None => {
            guard.insert(endpoint_id.to_string(), fp);
            persist_known_hosts(&guard);
            true
        }
    }
}

/// 清除某台已保存主机的本地 TOFU 公钥指纹记录（供重装系统后重新信任主机密钥）。
pub fn forget_known_host(host: &SshHostEntry) {
    let key = format!("{}:{}", host.hostname.trim(), host.port);
    if let Ok(mut guard) = known_hosts_store().lock() {
        if guard.remove(&key).is_some() {
            persist_known_hosts(&guard);
        }
    }
}

pub(crate) struct SshClientHandler {
    endpoint_id: String,
    key_mismatch: Arc<std::sync::atomic::AtomicBool>,
}

impl SshClientHandler {
    pub(crate) fn for_host(host: &SshHostEntry) -> (Self, Arc<std::sync::atomic::AtomicBool>) {
        let mismatch = Arc::new(std::sync::atomic::AtomicBool::new(false));
        (
            Self {
                endpoint_id: format!("{}:{}", host.hostname.trim(), host.port),
                key_mismatch: mismatch.clone(),
            },
            mismatch,
        )
    }
}

impl client::Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let ok = verify_tofu_server_key(&self.endpoint_id, server_public_key);
        if !ok {
            self.key_mismatch
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(ok)
    }
}

pub(crate) fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(raw)
}

pub(crate) async fn connect_and_auth_with_handler<H>(
    host: &SshHostEntry,
    inactivity_secs: Option<u64>,
    keepalive_secs: Option<u64>,
    handler: H,
    key_mismatch_flag: Option<&std::sync::atomic::AtomicBool>,
) -> Result<client::Handle<H>>
where
    H: client::Handler<Error = russh::Error> + Send + 'static,
{
    let config = Arc::new(client::Config {
        inactivity_timeout: inactivity_secs.filter(|&s| s > 0).map(Duration::from_secs),
        keepalive_interval: keepalive_secs.filter(|&s| s > 0).map(Duration::from_secs),
        ..Default::default()
    });

    let alias = host_alias(host);
    let mut session = tokio::time::timeout(
        Duration::from_secs(15),
        client::connect(config, (host.hostname.as_str(), host.port), handler),
    )
    .await
    .map_err(|_| anyhow::anyhow!("Timed out connecting to '{alias}'"))?
    .map_err(|e| {
        if key_mismatch_flag
            .map(|f| f.load(std::sync::atomic::Ordering::Relaxed))
            .unwrap_or(false)
        {
            anyhow::anyhow!(
                "Host public key changed for '{alias}' (MITM protection rejected connection; update known_hosts.json if server was reinstalled)"
            )
        } else {
            anyhow::anyhow!(
                "Failed to connect to '{alias}': {}",
                sanitize_host_error(host, &e.to_string())
            )
        }
    })?;

    let mut authenticated = false;

    if let Some(ref key_raw) = host.identity_file {
        let trimmed = key_raw.trim();
        if !trimmed.is_empty() {
            let key_path = expand_tilde(trimmed);
            if key_path.exists() {
                let key_pair = load_secret_key(&key_path, host.passphrase.as_deref())
                    .map_err(|_| anyhow::anyhow!("Failed to load SSH private key for '{alias}'"))?;
                let hash_alg = session
                    .best_supported_rsa_hash()
                    .await
                    .map_err(|e| anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string())))?
                    .flatten();
                let res = session
                    .authenticate_publickey(
                        host.username.clone(),
                        PrivateKeyWithHashAlg::new(Arc::new(key_pair), hash_alg),
                    )
                    .await
                    .map_err(|e| {
                        anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string()))
                    })?;
                authenticated = res.success();
            }
        }
    }

    if !authenticated {
        if let Some(ref password) = host.password {
            if !password.is_empty() {
                let res = session
                    .authenticate_password(host.username.clone(), password.clone())
                    .await
                    .map_err(|e| {
                        anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string()))
                    })?;
                authenticated = res.success();
            }
        }
    }

    if !authenticated {
        anyhow::bail!("SSH authentication failed for '{alias}'");
    }

    Ok(session)
}

pub(crate) async fn connect_and_auth(
    host: &SshHostEntry,
) -> Result<client::Handle<SshClientHandler>> {
    let (handler, mismatch) = SshClientHandler::for_host(host);
    connect_and_auth_with_handler(host, Some(300), Some(30), handler, Some(&mismatch)).await
}

/// 远程 SSH 单次命令执行的输出结果（标准输出、标准错误与退出码）。
#[derive(Debug, Clone)]
pub struct ExecOutput {
    /// 命令标准输出内容。
    pub stdout: String,
    /// 命令标准错误内容。
    pub stderr: String,
    /// 进程退出状态码。
    pub exit_code: u32,
}

/// 在远程 SSH 主机上异步执行单条命令并返回标准输出、标准错误与退出码。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `command` (`&str`)
/// - `imeout_secs` (`u64`)
///
/// # 返回
/// - `Result<ExecOutput>`
pub async fn exec_ssh_command_async(
    host: &SshHostEntry,
    command: &str,
    timeout_secs: u64,
) -> Result<ExecOutput> {
    let session = connect_and_auth(host).await?;
    let mut channel = session.channel_open_session().await?;
    channel.exec(true, command).await?;

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut exit_code: u32 = 0;

    let read_fut = async {
        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { ref data } => stdout.extend_from_slice(data),
                ChannelMsg::ExtendedData { ref data, ext } => {
                    if ext == 1 {
                        stderr.extend_from_slice(data);
                    }
                }
                ChannelMsg::ExitStatus { exit_status } => {
                    exit_code = exit_status;
                }
                ChannelMsg::Eof | ChannelMsg::Close => break,
                _ => {}
            }
        }
    };

    let timed = tokio::time::timeout(Duration::from_secs(timeout_secs.max(5)), read_fut).await;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "done", "en")
        .await;
    if timed.is_err() {
        anyhow::bail!(
            "SSH command timed out after {}s on '{}'",
            timeout_secs.max(5),
            host_alias(host)
        );
    }

    Ok(ExecOutput {
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
        exit_code,
    })
}

/// 同步阻塞版远程 SSH 命令执行入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `command` (`&str`)
/// - `imeout_secs` (`u64`)
///
/// # 返回
/// - `Result<ExecOutput>`
pub fn exec_ssh_command(host: &SshHostEntry, command: &str, timeout_secs: u64) -> Result<ExecOutput> {
    runtime().block_on(exec_ssh_command_async(host, command, timeout_secs))
}

enum SshControl {
    Data(Vec<u8>),
    Resize(u32, u32),
    Close,
}

/// 交互式 SSH 会话的阻塞读取端适配器（实现 `std::io::Read`）。
pub struct SshStreamReader {
    rx: mpsc::Receiver<Vec<u8>>,
    buf: Vec<u8>,
    pos: usize,
}

impl Read for SshStreamReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos < self.buf.len() {
            let n = (self.buf.len() - self.pos).min(out.len());
            out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
            self.pos += n;
            if self.pos >= self.buf.len() {
                self.buf.clear();
                self.pos = 0;
            }
            return Ok(n);
        }

        match self.rx.recv() {
            Ok(chunk) => {
                if chunk.is_empty() {
                    return Ok(0);
                }
                let n = chunk.len().min(out.len());
                out[..n].copy_from_slice(&chunk[..n]);
                if n < chunk.len() {
                    self.buf = chunk;
                    self.pos = n;
                }
                Ok(n)
            }
            Err(_) => Ok(0),
        }
    }
}

/// 交互式 SSH 会话的写入端适配器（实现 `std::io::Write`）。
pub struct SshStreamWriter {
    tx: tokio_mpsc::UnboundedSender<SshControl>,
}

impl Write for SshStreamWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.tx
            .send(SshControl::Data(buf.to_vec()))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "SSH channel closed"))?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for SshStreamWriter {
    fn drop(&mut self) {
        let _ = self.tx.send(SshControl::Close);
    }
}

/// 交互式 SSH PTY 会话的读写流与终端尺寸变更回调集合。
pub struct SshStreams {
    /// 终端输入写入流。
    pub writer: SshStreamWriter,
    /// 终端输出读取流。
    pub reader: SshStreamReader,
    /// 窗口行列尺寸变更回调函数。
    pub resizer: Box<dyn Fn(usize, usize) + Send + Sync>,
}

/// 交互式 SSH 终端会话的高级连接参数（保活间隔、空闲超时、环境变量与断线自动重连）。
#[derive(Debug, Clone, Default)]
pub struct SshSessionOptions {
    /// 保活心跳秒数（`Some(0)` 为关闭，`None` 使用默认 30 秒）。
    pub keepalive_secs: Option<u32>,
    /// 空闲无数据超时断线秒数（`None` 或 `Some(0)` 为不限制）。
    pub idle_timeout_secs: Option<u64>,
    /// 会话建立后请求注入的环境变量。
    pub env_vars: Vec<(String, String)>,
    /// 意外断线后是否自动尝试重连。
    pub auto_reconnect: bool,
}

async fn run_single_ssh_attempt(
    host: &SshHostEntry,
    cols: &mut u32,
    rows: &mut u32,
    opts: &SshSessionOptions,
    out_tx: &mpsc::Sender<Vec<u8>>,
    ctrl_rx: &mut tokio_mpsc::UnboundedReceiver<SshControl>,
) -> Result<bool> {
    let display_target = host_alias(host);
    let banner = format!(
        "\x1b[36m[AirTermis russh]\x1b[0m Connecting to {}...\r\n",
        display_target
    );
    let _ = out_tx.send(banner.into_bytes());

    let keepalive = opts.keepalive_secs.map(|s| s as u64).or(Some(30));
    let idle = opts.idle_timeout_secs.filter(|&s| s > 0);
    let (handler, mismatch) = SshClientHandler::for_host(host);
    let session =
        connect_and_auth_with_handler(host, idle, keepalive, handler, Some(&mismatch)).await?;
    let mut channel = session
        .channel_open_session()
        .await
        .map_err(|e| anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string())))?;
    for (k, v) in &opts.env_vars {
        let key = k.trim();
        if !key.is_empty() {
            let _ = channel.set_env(false, key, v).await;
        }
    }
    channel
        .request_pty(false, "xterm-256color", *cols, *rows, 0, 0, &[])
        .await
        .map_err(|e| anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string())))?;
    channel
        .request_shell(true)
        .await
        .map_err(|e| anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string())))?;

    let _ = out_tx.send(b"\x1b[32m[Connected]\x1b[0m\r\n".to_vec());

    let mut user_closed = false;
    loop {
        tokio::select! {
            ctrl = ctrl_rx.recv() => {
                match ctrl {
                    Some(SshControl::Data(bytes)) => {
                        if channel.data(&bytes[..]).await.is_err() {
                            break;
                        }
                    }
                    Some(SshControl::Resize(new_cols, new_rows)) => {
                        *cols = new_cols;
                        *rows = new_rows;
                        let _ = channel.window_change(new_cols, new_rows, 0, 0).await;
                    }
                    Some(SshControl::Close) | None => {
                        user_closed = true;
                        let _ = channel.eof().await;
                        break;
                    }
                }
            }
            msg = channel.wait() => {
                match msg {
                    Some(ChannelMsg::Data { ref data }) => {
                        if out_tx.send(data.to_vec()).is_err() {
                            user_closed = true;
                            break;
                        }
                    }
                    Some(ChannelMsg::ExtendedData { ref data, .. }) => {
                        if out_tx.send(data.to_vec()).is_err() {
                            user_closed = true;
                            break;
                        }
                    }
                    Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => {
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "closed", "en")
        .await;
    Ok(user_closed)
}

async fn run_ssh_session(
    host: SshHostEntry,
    mut cols: u32,
    mut rows: u32,
    opts: SshSessionOptions,
    out_tx: mpsc::Sender<Vec<u8>>,
    mut ctrl_rx: tokio_mpsc::UnboundedReceiver<SshControl>,
) {
    loop {
        match run_single_ssh_attempt(&host, &mut cols, &mut rows, &opts, &out_tx, &mut ctrl_rx)
            .await
        {
            Ok(true) => {
                let _ = out_tx.send(b"\r\n\x1b[33m[SSH session closed]\x1b[0m\r\n".to_vec());
                break;
            }
            Ok(false) => {
                let _ = out_tx.send(b"\r\n\x1b[33m[SSH session closed]\x1b[0m\r\n".to_vec());
                if !opts.auto_reconnect {
                    break;
                }
                let _ = out_tx
                    .send(b"\x1b[36m[AirTermis]\x1b[0m Reconnecting in 3s...\r\n".to_vec());
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
            Err(err) => {
                let clean = sanitize_host_error(&host, &format!("{err:#}"));
                let msg = format!("\r\n\x1b[31m[SSH Error] {clean}\x1b[0m\r\n");
                if out_tx.send(msg.into_bytes()).is_err() || !opts.auto_reconnect {
                    break;
                }
                let _ = out_tx
                    .send(b"\x1b[36m[AirTermis]\x1b[0m Reconnecting in 3s...\r\n".to_vec());
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}

/// 启动带高级配置选项的交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。
pub fn spawn_ssh_session_with_options(
    host: SshHostEntry,
    cols: u16,
    rows: u16,
    opts: SshSessionOptions,
) -> SshStreams {
    let (out_tx, out_rx) = mpsc::channel::<Vec<u8>>();
    let (ctrl_tx, ctrl_rx) = tokio_mpsc::unbounded_channel::<SshControl>();

    runtime().spawn(async move {
        run_ssh_session(host, cols as u32, rows as u32, opts, out_tx, ctrl_rx).await;
    });

    let resize_tx = ctrl_tx.clone();
    let resizer = Box::new(move |new_cols: usize, new_rows: usize| {
        let _ = resize_tx.send(SshControl::Resize(new_cols as u32, new_rows as u32));
    });

    SshStreams {
        writer: SshStreamWriter { tx: ctrl_tx },
        reader: SshStreamReader {
            rx: out_rx,
            buf: Vec::new(),
            pos: 0,
        },
        resizer,
    }
}

/// 启动交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。
///
/// # 参数
/// - `host` (`SshHostEntry`)
/// - `cols` (`u16`)
/// - `rows` (`u16`)
///
/// # 返回
/// - `SshStreams`
pub fn spawn_ssh_session(host: SshHostEntry, cols: u16, rows: u16) -> SshStreams {
    spawn_ssh_session_with_options(host, cols, rows, SshSessionOptions::default())
}
