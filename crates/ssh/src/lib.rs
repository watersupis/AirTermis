//! 纯 Rust 异步 SSH2 会话核心（基于 `russh`）：密钥/密码认证、交互式 PTY 会话、远程命令执行与共享 Tokio 运行时。

pub mod host_info;
pub mod sftp;
pub mod tunnel;

use anyhow::Result;
use oxtermis_core::SshHostEntry;
use russh::ChannelMsg;
use russh::client;
use russh::keys::{PrivateKeyWithHashAlg, PublicKeyOrCertificate, load_secret_key};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, mpsc};
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc as tokio_mpsc;

pub use host_info::{HostSystemProperties, fetch_host_properties, fetch_host_properties_async};

pub use sftp::{
    RemoteFileEntry, sftp_chmod, sftp_download_file, sftp_download_file_with_progress_async,
    sftp_list_dir, sftp_mkdir, sftp_read_file, sftp_remove, sftp_rename, sftp_upload_file,
    sftp_upload_file_with_progress_async, sftp_write_file,
};
pub use tunnel::{TunnelHandle, start_local_tunnel};

static TOKIO_RT: OnceLock<Runtime> = OnceLock::new();
static SFTP_RT: OnceLock<Runtime> = OnceLock::new();

/// 获取 SSH 交互终端与端口转发专用的多线程 Tokio 异步运行时（线程名 `oxtermis-ssh`）。
///
/// # 返回
/// - `&'static Runtime`
pub fn runtime() -> &'static Runtime {
    TOKIO_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("oxtermis-ssh")
            .build()
            .expect("Failed to create Tokio runtime for SSH")
    })
}

/// 获取 SFTP 文件操作与大文件传输专用的独立多线程 Tokio 运行时（线程名 `oxtermis-sftp`）。
///
/// 与 `oxtermis-ssh` 运行时隔离，避免 SFTP 满速传输或校验抢占交互式 SSH 终端调度。
///
/// # 返回
/// - `&'static Runtime`
pub fn sftp_runtime() -> &'static Runtime {
    SFTP_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("oxtermis-sftp")
            .build()
            .expect("Failed to create Tokio runtime for SFTP")
    })
}

/// 在独立 `oxtermis-sftp` Tokio 运行时上运行的异步任务句柄。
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

/// 将 SFTP 异步任务投递到独立的 `oxtermis-sftp` Tokio 运行时并返回可 `.await` 的句柄。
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

pub(crate) struct SshClientHandler;

impl client::Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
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

pub(crate) async fn connect_and_auth(
    host: &SshHostEntry,
) -> Result<client::Handle<SshClientHandler>> {
    let config = Arc::new(client::Config {
        inactivity_timeout: Some(Duration::from_secs(300)),
        keepalive_interval: Some(Duration::from_secs(30)),
        ..Default::default()
    });

    let alias = host_alias(host);
    let mut session = tokio::time::timeout(
        Duration::from_secs(15),
        client::connect(config, (host.hostname.as_str(), host.port), SshClientHandler),
    )
    .await
    .map_err(|_| anyhow::anyhow!("Timed out connecting to '{alias}'"))?
    .map_err(|e| {
        anyhow::anyhow!(
            "Failed to connect to '{alias}': {}",
            sanitize_host_error(host, &e.to_string())
        )
    })?;

    let mut authenticated = false;

    if let Some(ref key_raw) = host.identity_file {
        let trimmed = key_raw.trim();
        if !trimmed.is_empty() {
            let key_path = expand_tilde(trimmed);
            if key_path.exists() {
                let key_pair = load_secret_key(&key_path, host.passphrase.as_deref())
                    .map_err(|_| anyhow::anyhow!("Failed to load SSH private key for '{alias}'"))?;
                let hash_alg = session.best_supported_rsa_hash().await?.flatten();
                let res = session
                    .authenticate_publickey(
                        host.username.clone(),
                        PrivateKeyWithHashAlg::new(Arc::new(key_pair), hash_alg),
                    )
                    .await?;
                authenticated = res.success();
            }
        }
    }

    if !authenticated {
        if let Some(ref password) = host.password {
            if !password.is_empty() {
                let res = session
                    .authenticate_password(host.username.clone(), password.clone())
                    .await?;
                authenticated = res.success();
            }
        }
    }

    if !authenticated {
        anyhow::bail!("SSH authentication failed for '{alias}'");
    }

    Ok(session)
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

    let _ = tokio::time::timeout(Duration::from_secs(timeout_secs.max(5)), read_fut).await;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "done", "en")
        .await;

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

async fn run_ssh_session(
    host: SshHostEntry,
    cols: u32,
    rows: u32,
    out_tx: mpsc::Sender<Vec<u8>>,
    mut ctrl_rx: tokio_mpsc::UnboundedReceiver<SshControl>,
) -> Result<()> {
    let display_target = if host.name.trim().is_empty() {
        "SSH host"
    } else {
        host.name.trim()
    };
    let banner = format!(
        "\x1b[36m[OxTermis russh]\x1b[0m Connecting to {}...\r\n",
        display_target
    );
    let _ = out_tx.send(banner.into_bytes());

    let session = connect_and_auth(&host).await?;
    let mut channel = session.channel_open_session().await?;
    channel
        .request_pty(false, "xterm-256color", cols, rows, 0, 0, &[])
        .await?;
    channel.request_shell(true).await?;

    let _ = out_tx.send(b"\x1b[32m[Connected]\x1b[0m\r\n".to_vec());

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
                        let _ = channel.window_change(new_cols, new_rows, 0, 0).await;
                    }
                    Some(SshControl::Close) | None => {
                        let _ = channel.eof().await;
                        break;
                    }
                }
            }
            msg = channel.wait() => {
                match msg {
                    Some(ChannelMsg::Data { ref data }) => {
                        if out_tx.send(data.to_vec()).is_err() {
                            break;
                        }
                    }
                    Some(ChannelMsg::ExtendedData { ref data, .. }) => {
                        if out_tx.send(data.to_vec()).is_err() {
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

    let _ = out_tx.send(b"\r\n\x1b[33m[SSH session closed]\x1b[0m\r\n".to_vec());
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "closed", "en")
        .await;
    Ok(())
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
    let (out_tx, out_rx) = mpsc::channel::<Vec<u8>>();
    let (ctrl_tx, ctrl_rx) = tokio_mpsc::unbounded_channel::<SshControl>();

    let err_tx = out_tx.clone();
    runtime().spawn(async move {
        if let Err(err) = run_ssh_session(host, cols as u32, rows as u32, out_tx, ctrl_rx).await {
            let msg = format!("\r\n\x1b[31m[SSH Error] {err:#}\x1b[0m\r\n");
            let _ = err_tx.send(msg.into_bytes());
        }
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
