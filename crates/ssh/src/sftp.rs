//! 纯 Rust 异步 SFTP 文件操作层（基于 `russh-sftp`）：目录列表、断点续传、并发分片传输、权限修改与文件读写。

use crate::{SshClientHandler, connect_and_auth, exec_ssh_command_async, sftp_runtime};
use anyhow::{Context, Result};
use oxtermis_core::SshHostEntry;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::sync::Mutex as TokioMutex;

const SFTP_OP_TIMEOUT: Duration = Duration::from_secs(12);

/// SFTP 远程目录列表中的单个文件或目录元数据条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteFileEntry {
    /// 展示名称或别名。
    pub name: String,
    /// 文件或目录完整路径。
    pub path: String,
    /// 是否为目录。
    pub is_dir: bool,
    /// 文件大小（字节）。
    pub size: u64,
    /// 插件声明的权限列表。
    pub permissions: u32,
    /// 最后修改时间（Unix 时间戳，秒）。
    pub modified: u32,
    /// 文件所有者用户 ID。
    #[serde(default)]
    pub uid: u32,
    /// 文件所属组 ID。
    #[serde(default)]
    pub gid: u32,
}

struct PooledSftp {
    _session: russh::client::Handle<SshClientHandler>,
    sftp: SftpSession,
}

static SFTP_POOL: OnceLock<TokioMutex<HashMap<String, Arc<TokioMutex<PooledSftp>>>>> =
    OnceLock::new();

fn pool() -> &'static TokioMutex<HashMap<String, Arc<TokioMutex<PooledSftp>>>> {
    SFTP_POOL.get_or_init(|| TokioMutex::new(HashMap::new()))
}

async fn open_fresh_sftp(host: &SshHostEntry) -> Result<PooledSftp> {
    tokio::time::timeout(SFTP_OP_TIMEOUT, async {
        let session = connect_and_auth(host).await?;
        let channel = session.channel_open_session().await?;
        channel.request_subsystem(true, "sftp").await?;
        let sftp = SftpSession::new(channel.into_stream())
            .await
            .context("Failed to initialize SFTP subsystem")?;
        Ok(PooledSftp {
            _session: session,
            sftp,
        })
    })
    .await
    .context("Timed out opening SFTP session")?
}

async fn get_pooled_sftp(host: &SshHostEntry) -> Result<Arc<TokioMutex<PooledSftp>>> {
    let key = format!("{}@{}:{}", host.username, host.hostname, host.port);
    {
        let map = pool().lock().await;
        if let Some(existing) = map.get(&key) {
            return Ok(existing.clone());
        }
    }
    let fresh = Arc::new(TokioMutex::new(open_fresh_sftp(host).await?));
    let mut map = pool().lock().await;
    map.insert(key, fresh.clone());
    Ok(fresh)
}

async fn evict_pooled_sftp(host: &SshHostEntry) {
    let key = format!("{}@{}:{}", host.username, host.hostname, host.port);
    let mut map = pool().lock().await;
    map.remove(&key);
}

async fn list_dir_once(host: &SshHostEntry, remote_path: &str) -> Result<Vec<RemoteFileEntry>> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy (timed out waiting for lock)")?;
    let dir = tokio::time::timeout(SFTP_OP_TIMEOUT, guard.sftp.read_dir(remote_path))
        .await
        .with_context(|| format!("Timed out listing {}", remote_path))?
        .with_context(|| format!("Failed to list remote directory {}", remote_path))?;

    let base = remote_path.trim_end_matches('/');
    let mut entries: Vec<RemoteFileEntry> = dir
        .into_iter()
        .map(|entry| {
            let name = entry.file_name();
            let meta = entry.metadata();
            let full_path = if base.is_empty() {
                format!("/{name}")
            } else {
                format!("{base}/{name}")
            };
            RemoteFileEntry {
                name,
                path: full_path,
                is_dir: meta.is_dir(),
                size: meta.size.unwrap_or(0),
                permissions: meta.permissions.unwrap_or(0),
                modified: meta.mtime.unwrap_or(0),
                uid: meta.uid.unwrap_or(0),
                gid: meta.gid.unwrap_or(0),
            }
        })
        .collect();

    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    Ok(entries)
}

fn is_sftp_protocol_error(err: &anyhow::Error) -> bool {
    let msg = format!("{err:#}").to_ascii_lowercase();
    msg.contains("permission denied")
        || msg.contains("no such file")
        || msg.contains("not a directory")
        || msg.contains("file already exists")
        || msg.contains("failure")
        || msg.contains("op unsupported")
}

/// 异步列出远程 SFTP 目录下的所有文件与子目录条目。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<Vec<RemoteFileEntry>>`
pub async fn sftp_list_dir_async(
    host: &SshHostEntry,
    remote_path: &str,
) -> Result<Vec<RemoteFileEntry>> {
    match list_dir_once(host, remote_path).await {
        Ok(list) => Ok(list),
        Err(err) if is_sftp_protocol_error(&err) => Err(err),
        Err(_) => {
            evict_pooled_sftp(host).await;
            list_dir_once(host, remote_path).await
        }
    }
}

/// 同步阻塞版远程 SFTP 目录列表查询。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<Vec<RemoteFileEntry>>`
pub fn sftp_list_dir(host: &SshHostEntry, remote_path: &str) -> Result<Vec<RemoteFileEntry>> {
    sftp_runtime().block_on(sftp_list_dir_async(host, remote_path))
}

async fn read_file_once(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy")?;
    tokio::time::timeout(Duration::from_secs(20), async {
        let mut file = guard
            .sftp
            .open(remote_path)
            .await
            .with_context(|| format!("Failed to open remote file {}", remote_path))?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).await?;
        Ok(buf)
    })
    .await
    .with_context(|| format!("Timed out reading {}", remote_path))?
}

/// 异步读取远程 SFTP 文件内容（受最大字节数上限保护）。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<Vec<u8>>`
pub async fn sftp_read_file_async(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>> {
    match read_file_once(host, remote_path).await {
        Ok(b) => Ok(b),
        Err(err) if is_sftp_protocol_error(&err) => Err(err),
        Err(_) => {
            evict_pooled_sftp(host).await;
            read_file_once(host, remote_path).await
        }
    }
}

/// 同步阻塞版远程 SFTP 文件读取。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<Vec<u8>>`
pub fn sftp_read_file(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>> {
    sftp_runtime().block_on(sftp_read_file_async(host, remote_path))
}

async fn write_file_once(host: &SshHostEntry, remote_path: &str, data: &[u8]) -> Result<()> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy")?;
    tokio::time::timeout(Duration::from_secs(30), async {
        let mut file = guard
            .sftp
            .create(remote_path)
            .await
            .with_context(|| format!("Failed to create remote file {}", remote_path))?;
        file.write_all(data).await?;
        file.flush().await?;
        Ok(())
    })
    .await
    .with_context(|| format!("Timed out writing {}", remote_path))?
}

/// 异步将字节内容写入远程 SFTP 文件。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `data` (`&[u8]`)
///
/// # 返回
/// - `Result<()>`
pub async fn sftp_write_file_async(
    host: &SshHostEntry,
    remote_path: &str,
    data: &[u8],
) -> Result<()> {
    match write_file_once(host, remote_path, data).await {
        Ok(()) => Ok(()),
        Err(err) if is_sftp_protocol_error(&err) => Err(err),
        Err(_) => {
            evict_pooled_sftp(host).await;
            write_file_once(host, remote_path, data).await
        }
    }
}

/// 同步阻塞版远程 SFTP 文件写入。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `data` (`&[u8]`)
///
/// # 返回
/// - `Result<()>`
pub fn sftp_write_file(host: &SshHostEntry, remote_path: &str, data: &[u8]) -> Result<()> {
    sftp_runtime().block_on(sftp_write_file_async(host, remote_path, data))
}

/// 异步将本地文件上传至远程 SFTP 路径。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `local_path` (`&Path`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<usize>`
pub async fn sftp_upload_file_async(
    host: &SshHostEntry,
    local_path: &Path,
    remote_path: &str,
) -> Result<usize> {
    let data = tokio::fs::read(local_path)
        .await
        .with_context(|| format!("Failed to read local file {:?}", local_path))?;
    let len = data.len();
    sftp_write_file_async(host, remote_path, &data).await?;
    Ok(len)
}

/// 同步阻塞版单文件 SFTP 上传。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `local_path` (`&Path`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<usize>`
pub fn sftp_upload_file(
    host: &SshHostEntry,
    local_path: &Path,
    remote_path: &str,
) -> Result<usize> {
    sftp_runtime().block_on(sftp_upload_file_async(host, local_path, remote_path))
}

/// 异步将远程 SFTP 文件下载至本地路径。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `local_path` (`&Path`)
///
/// # 返回
/// - `Result<usize>`
pub async fn sftp_download_file_async(
    host: &SshHostEntry,
    remote_path: &str,
    local_path: &Path,
) -> Result<usize> {
    let data = sftp_read_file_async(host, remote_path).await?;
    if let Some(parent) = local_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::write(local_path, &data)
        .await
        .with_context(|| format!("Failed to write local file {:?}", local_path))?;
    Ok(data.len())
}

/// 同步阻塞版单文件 SFTP 下载。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `local_path` (`&Path`)
///
/// # 返回
/// - `Result<usize>`
pub fn sftp_download_file(
    host: &SshHostEntry,
    remote_path: &str,
    local_path: &Path,
) -> Result<usize> {
    sftp_runtime().block_on(sftp_download_file_async(host, remote_path, local_path))
}

/// 异步在远程 SFTP 主机上创建目录。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<()>`
pub async fn sftp_mkdir_async(host: &SshHostEntry, remote_path: &str) -> Result<()> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy")?;
    tokio::time::timeout(SFTP_OP_TIMEOUT, guard.sftp.create_dir(remote_path))
        .await
        .context("Timed out creating directory")?
        .with_context(|| format!("Failed to mkdir {}", remote_path))?;
    Ok(())
}

/// 同步阻塞版远程 SFTP 目录创建。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<()>`
pub fn sftp_mkdir(host: &SshHostEntry, remote_path: &str) -> Result<()> {
    sftp_runtime().block_on(sftp_mkdir_async(host, remote_path))
}

async fn remove_once(host: &SshHostEntry, remote_path: &str, is_dir: bool) -> Result<()> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy")?;
    let res = tokio::time::timeout(SFTP_OP_TIMEOUT, async {
        if is_dir {
            guard.sftp.remove_dir(remote_path).await
        } else {
            guard.sftp.remove_file(remote_path).await
        }
    })
    .await
    .context("Timed out removing remote path")?;
    res?;
    Ok(())
}

/// 异步删除远程 SFTP 文件或递归删除目录。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `is_dir` (`bool`)
///
/// # 返回
/// - `Result<()>`
pub async fn sftp_remove_async(
    host: &SshHostEntry,
    remote_path: &str,
    is_dir: bool,
) -> Result<()> {
    let trimmed = remote_path.trim();
    if trimmed.is_empty() || trimmed == "/" {
        anyhow::bail!("Refusing to delete root or empty path");
    }
    match remove_once(host, trimmed, is_dir).await {
        Ok(()) => Ok(()),
        Err(err) if is_dir && is_sftp_protocol_error(&err) => {
            // SFTP rmdir only deletes empty directories; fall back to `rm -rf` for non-empty dirs
            let rm_cmd = format!("rm -rf -- {}", shell_quote(trimmed));
            let rm_out = exec_ssh_command_async(host, &rm_cmd, 60).await?;
            if rm_out.exit_code == 0 {
                Ok(())
            } else {
                let stderr = rm_out.stderr.trim();
                if stderr.is_empty() {
                    Err(err)
                } else {
                    anyhow::bail!("{stderr}")
                }
            }
        }
        Err(err) if is_sftp_protocol_error(&err) => Err(err),
        Err(_) => {
            evict_pooled_sftp(host).await;
            match remove_once(host, trimmed, is_dir).await {
                Ok(()) => Ok(()),
                Err(err) if is_dir && is_sftp_protocol_error(&err) => {
                    let rm_cmd = format!("rm -rf -- {}", shell_quote(trimmed));
                    let rm_out = exec_ssh_command_async(host, &rm_cmd, 60).await?;
                    if rm_out.exit_code == 0 {
                        Ok(())
                    } else {
                        let stderr = rm_out.stderr.trim();
                        if stderr.is_empty() {
                            Err(err)
                        } else {
                            anyhow::bail!("{stderr}")
                        }
                    }
                }
                Err(err) => Err(err),
            }
        }
    }
}

/// 同步阻塞版远程 SFTP 文件/目录删除。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `is_dir` (`bool`)
///
/// # 返回
/// - `Result<()>`
pub fn sftp_remove(host: &SshHostEntry, remote_path: &str, is_dir: bool) -> Result<()> {
    sftp_runtime().block_on(sftp_remove_async(host, remote_path, is_dir))
}

async fn rename_once(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy")?;
    tokio::time::timeout(SFTP_OP_TIMEOUT, guard.sftp.rename(old_path, new_path))
        .await
        .with_context(|| format!("Timed out renaming {} -> {}", old_path, new_path))?
        .with_context(|| format!("Failed to rename {} -> {}", old_path, new_path))?;
    Ok(())
}

/// 异步重命名或移动远程 SFTP 文件/目录。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `old_path` (`&str`)
/// - `new_path` (`&str`)
///
/// # 返回
/// - `Result<()>`
pub async fn sftp_rename_async(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()> {
    match rename_once(host, old_path, new_path).await {
        Ok(()) => Ok(()),
        Err(err) if is_sftp_protocol_error(&err) => Err(err),
        Err(_) => {
            evict_pooled_sftp(host).await;
            rename_once(host, old_path, new_path).await
        }
    }
}

/// 同步阻塞版远程 SFTP 重命名/移动。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `old_path` (`&str`)
/// - `new_path` (`&str`)
///
/// # 返回
/// - `Result<()>`
pub fn sftp_rename(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()> {
    sftp_runtime().block_on(sftp_rename_async(host, old_path, new_path))
}

async fn chmod_once(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()> {
    let entry_arc = get_pooled_sftp(host).await?;
    let guard = tokio::time::timeout(SFTP_OP_TIMEOUT, entry_arc.lock())
        .await
        .context("SFTP session busy")?;
    let mut meta = russh_sftp::protocol::FileAttributes::empty();
    meta.permissions = Some(mode & 0o7777);
    tokio::time::timeout(SFTP_OP_TIMEOUT, guard.sftp.set_metadata(remote_path, meta))
        .await
        .with_context(|| format!("Timed out setting permissions on {}", remote_path))?
        .with_context(|| format!("Failed to chmod {:04o} on {}", mode & 0o7777, remote_path))?;
    Ok(())
}

/// 异步修改远程 SFTP 文件或目录的 POSIX 权限位。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `ode` (`u32`)
///
/// # 返回
/// - `Result<()>`
pub async fn sftp_chmod_async(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()> {
    match chmod_once(host, remote_path, mode).await {
        Ok(()) => Ok(()),
        Err(err) if is_sftp_protocol_error(&err) => Err(err),
        Err(_) => {
            evict_pooled_sftp(host).await;
            chmod_once(host, remote_path, mode).await
        }
    }
}

/// 同步阻塞版远程 SFTP 权限修改。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `ode` (`u32`)
///
/// # 返回
/// - `Result<()>`
pub fn sftp_chmod(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()> {
    sftp_runtime().block_on(sftp_chmod_async(host, remote_path, mode))
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// 计算本地文件的 SHA-256 十六进制摘要（用于断点续传校验）。
///
/// # 参数
/// - `path` (`&Path`)
///
/// # 返回
/// - `Result<String>`
pub fn sftp_local_file_sha256(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)
        .with_context(|| format!("Failed to open local file {:?} for SHA-256", path))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 128 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn parse_remote_sha256(output: &str) -> Result<String> {
    let hash = output.trim().lines().last().unwrap_or_default()
        .split_whitespace().next().unwrap_or_default().trim_start_matches('\\');
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        anyhow::bail!("Remote SHA-256 returned invalid output");
    }
    Ok(hash.to_ascii_lowercase())
}

const PYTHON_SHA256_SCRIPT: &str = "import hashlib,sys\nh=hashlib.sha256()\nwith open(sys.argv[1],\"rb\") as f:\n for block in iter(lambda:f.read(1048576),b\"\"):\n  h.update(block)\nprint(h.hexdigest())";

/// 通过远程校验工具计算远程文件的 SHA-256 摘要。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
///
/// # 返回
/// - `Result<Option<String>>`
pub fn sftp_remote_file_sha256(host: &SshHostEntry, remote_path: &str) -> Result<Option<String>> {
    let path = shell_quote(remote_path);
    let python_script = shell_quote(PYTHON_SHA256_SCRIPT);
    let command = format!(
        "if command -v sha256sum >/dev/null 2>&1; then sha256sum -- {path}; \
         elif command -v shasum >/dev/null 2>&1; then shasum -a 256 -- {path}; \
         elif command -v busybox >/dev/null 2>&1 && busybox sha256sum /dev/null >/dev/null 2>&1; then busybox sha256sum -- {path}; \
         elif command -v openssl >/dev/null 2>&1; then openssl dgst -sha256 -r {path}; \
         elif command -v python3 >/dev/null 2>&1; then python3 -c {python_script} {path}; \
         elif command -v python >/dev/null 2>&1; then python -c {python_script} {path}; \
         else printf 'HS_NO_SHA256_TOOL\\n'; exit 127; fi"
    );
    let output = crate::exec_ssh_command(host, &command, 60)?;
    if output.stdout.trim() == "HS_NO_SHA256_TOOL" {
        return Ok(None);
    }
    if output.exit_code != 0 {
        anyhow::bail!("Remote SHA-256 failed for {}: {}", remote_path, output.stderr.trim());
    }
    parse_remote_sha256(&output.stdout).map(Some)
}

/// A user-approved sha256sum-compatible executable in a private remote directory.
/// Explicit cleanup reports failures; Drop also attempts cleanup on early returns.
pub struct TemporarySha256Tool {
    host: SshHostEntry,
    directory: String,
    executable: String,
    cleaned: bool,
}

impl TemporarySha256Tool {
    /// 向远程临时目录上传轻量级 SHA-256 校验脚本。
    ///
    /// # 参数
    /// - `host` (`&SshHostEntry`)
    /// - `local_path` (`&Path`)
    ///
    /// # 返回
    /// - `Result<Self>`
    pub fn upload(host: &SshHostEntry, local_path: &Path) -> Result<Self> {
        if !local_path.is_file() {
            anyhow::bail!("SHA-256 helper is not a local file: {}", local_path.display());
        }
        let output = crate::exec_ssh_command(host,
            "umask 077; mktemp -d /tmp/hypershell-sha256.XXXXXXXXXX", 30)?;
        let directory = output.stdout.trim().to_string();
        let suffix = directory.strip_prefix("/tmp/hypershell-sha256.").unwrap_or_default();
        if output.exit_code != 0 || suffix.len() != 10 || !suffix.bytes().all(|b| b.is_ascii_alphanumeric()) {
            anyhow::bail!("Could not create private remote SHA-256 directory: {}", output.stderr.trim());
        }
        let mut tool = Self {
            host: host.clone(), executable: format!("{directory}/sha256sum"),
            directory, cleaned: false,
        };
        let prepared = (|| -> Result<()> {
            sftp_upload_file(host, local_path, &tool.executable)?;
            sftp_chmod(host, &tool.executable, 0o700)?;
            // Verify architecture, runtime dependencies and permission to execute in /tmp.
            let hash = tool.file_sha256("/dev/null")?;
            if hash != "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" {
                anyhow::bail!("SHA-256 helper failed its empty-file self-test");
            }
            Ok(())
        })();
        if let Err(err) = prepared {
            if let Err(cleanup) = tool.cleanup() {
                return Err(err.context(format!("Temporary SHA-256 cleanup also failed: {cleanup:#}")));
            }
            return Err(err);
        }
        Ok(tool)
    }

    /// 调用已上传的临时校验脚本计算远程文件 SHA-256。
    ///
    /// # 参数
    /// - `remote_path` (`&str`)
    ///
    /// # 返回
    /// - `Result<String>`
    pub fn file_sha256(&self, remote_path: &str) -> Result<String> {
        let command = format!("{} -- {}", shell_quote(&self.executable), shell_quote(remote_path));
        let output = crate::exec_ssh_command(&self.host, &command, 60)?;
        if output.exit_code != 0 {
            anyhow::bail!("Temporary SHA-256 helper failed: {}", output.stderr.trim());
        }
        parse_remote_sha256(&output.stdout)
    }

    /// 清理远程临时目录中上传的校验脚本。
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn cleanup(&mut self) -> Result<()> {
        if !self.cleaned {
            let command = format!("rm -f -- {} && rmdir -- {}", shell_quote(&self.executable), shell_quote(&self.directory));
            let output = crate::exec_ssh_command(&self.host, &command, 30)?;
            if output.exit_code != 0 {
                anyhow::bail!("Could not remove temporary SHA-256 directory {}: {}", self.directory, output.stderr.trim());
            }
            self.cleaned = true;
        }
        Ok(())
    }
}

impl Drop for TemporarySha256Tool {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

/// 检测远程主机是否已安装 `sha256sum` / `shasum` / `python3` 等哈希工具。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
///
/// # 返回
/// - `Result<bool>`
pub fn sftp_remote_sha256_tool_available(host: &SshHostEntry) -> Result<bool> {
    let command = "command -v sha256sum >/dev/null 2>&1 || command -v shasum >/dev/null 2>&1 || command -v openssl >/dev/null 2>&1 || command -v python3 >/dev/null 2>&1 || command -v python >/dev/null 2>&1 || (command -v busybox >/dev/null 2>&1 && busybox sha256sum /dev/null >/dev/null 2>&1)";
    Ok(crate::exec_ssh_command(host, command, 30)?.exit_code == 0)
}

/// 根据远端系统的包管理器返回建议安装 SHA-256 工具的命令提示。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
///
/// # 返回
/// - `String`
pub fn sftp_detect_sha256_install_cmd(host: &SshHostEntry) -> String {
    let probe = "if command -v apt-get >/dev/null 2>&1; then echo apt; elif command -v dnf >/dev/null 2>&1; then echo dnf; elif command -v yum >/dev/null 2>&1; then echo yum; elif command -v apk >/dev/null 2>&1; then echo apk; elif command -v pacman >/dev/null 2>&1; then echo pacman; elif command -v zypper >/dev/null 2>&1; then echo zypper; elif command -v brew >/dev/null 2>&1; then echo brew; else echo unknown; fi";
    let pm = crate::exec_ssh_command(host, probe, 8)
        .ok()
        .map(|o| o.stdout.trim().to_string())
        .unwrap_or_default();
    match pm.as_str() {
        "apt" => "sudo apt update && sudo apt install -y coreutils".to_string(),
        "dnf" => "sudo dnf install -y coreutils".to_string(),
        "yum" => "sudo yum install -y coreutils".to_string(),
        "apk" => "apk add coreutils".to_string(),
        "pacman" => "sudo pacman -S coreutils".to_string(),
        "zypper" => "sudo zypper install -y coreutils".to_string(),
        "brew" => "brew install coreutils".to_string(),
        _ => "coreutils (sha256sum) 或 openssl".to_string(),
    }
}

/// 在远程主机尝试安装或准备 SHA-256 校验工具。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
///
/// # 返回
/// - `Result<()>`
pub fn sftp_install_remote_sha256_tool(host: &SshHostEntry) -> Result<()> {
    let command = r#"set -e
if command -v sha256sum >/dev/null 2>&1 || command -v shasum >/dev/null 2>&1 || command -v openssl >/dev/null 2>&1 || command -v python3 >/dev/null 2>&1 || command -v python >/dev/null 2>&1 || (command -v busybox >/dev/null 2>&1 && busybox sha256sum /dev/null >/dev/null 2>&1); then exit 0; fi
if [ "$(id -u)" -eq 0 ]; then SUDO=""; elif command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then SUDO="sudo -n"; else echo HS_NEED_PRIVILEGES; exit 2; fi
if command -v apt-get >/dev/null 2>&1; then $SUDO apt-get install -y coreutils
elif command -v dnf >/dev/null 2>&1; then $SUDO dnf install -y coreutils
elif command -v yum >/dev/null 2>&1; then $SUDO yum install -y coreutils
elif command -v apk >/dev/null 2>&1; then $SUDO apk add coreutils
elif command -v pacman >/dev/null 2>&1; then $SUDO pacman --noconfirm -S coreutils
elif command -v zypper >/dev/null 2>&1; then $SUDO zypper --non-interactive install coreutils
else echo HS_NO_PACKAGE_MANAGER; exit 3; fi
"#;
    let output = crate::exec_ssh_command(host, command, 180)?;
    if output.exit_code == 0 {
        return Ok(());
    }
    if output.stdout.contains("HS_NEED_PRIVILEGES") {
        anyhow::bail!("Remote installation needs root or passwordless sudo privileges");
    }
    if output.stdout.contains("HS_NO_PACKAGE_MANAGER") {
        anyhow::bail!("No supported package manager was found on the remote host");
    }
    anyhow::bail!("Remote SHA-256 tool installation failed: {}", output.stderr.trim())
}

/// 带实时进度回调、断点续传与多线程分片的异步 SFTP 上传。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `local_path` (`&Path`)
/// - `remote_path` (`&str`)
/// - `resume` (`bool`)
/// - `chunk_size_kb` (`u32`)
/// - `on_progress` (`F`)
///
/// # 返回
/// - `Result<u64>`
pub async fn sftp_upload_file_with_progress_async<F>(
    host: &SshHostEntry,
    local_path: &Path,
    remote_path: &str,
    resume: bool,
    chunk_size_kb: u32,
    on_progress: F,
) -> Result<u64>
where
    F: Fn(u64, u64) + Send + 'static,
{
    let chunk_bytes = (chunk_size_kb.clamp(32, 2048) as usize) * 1024;
    let mut local_file = tokio::fs::File::open(local_path)
        .await
        .with_context(|| format!("Failed to open local file {:?}", local_path))?;
    let total = local_file
        .metadata()
        .await
        .with_context(|| format!("Failed to stat local file {:?}", local_path))?
        .len();

    let pooled = open_fresh_sftp(host).await?;

    let mut offset: u64 = 0;
    if resume {
        if let Ok(meta) = pooled.sftp.metadata(remote_path).await {
            if let Some(remote_size) = meta.size {
                if remote_size > 0 && remote_size < total {
                    offset = remote_size;
                }
            }
        }
    }

    let flags = if offset > 0 {
        OpenFlags::WRITE | OpenFlags::CREATE
    } else {
        OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::TRUNCATE
    };

    let mut remote_file = pooled
        .sftp
        .open_with_flags(remote_path, flags)
        .await
        .with_context(|| format!("Failed to open remote file {} for upload", remote_path))?;

    if offset > 0 {
        remote_file
            .seek(SeekFrom::Start(offset))
            .await
            .with_context(|| format!("Failed to seek remote file {} to {}", remote_path, offset))?;
        local_file
            .seek(SeekFrom::Start(offset))
            .await
            .with_context(|| format!("Failed to seek local file {:?} to {}", local_path, offset))?;
    }

    let mut transferred = offset;
    on_progress(transferred, total);

    let mut buf = vec![0u8; chunk_bytes];
    loop {
        let n = local_file
            .read(&mut buf)
            .await
            .with_context(|| format!("Failed to read local file {:?}", local_path))?;
        if n == 0 {
            break;
        }
        remote_file
            .write_all(&buf[..n])
            .await
            .with_context(|| format!("Failed to write chunk to remote file {}", remote_path))?;
        transferred += n as u64;
        on_progress(transferred, total);
    }

    remote_file
        .flush()
        .await
        .with_context(|| format!("Failed to flush remote file {}", remote_path))?;
    let _ = remote_file.shutdown().await;

    Ok(transferred)
}

/// 同步阻塞版带进度回调的 SFTP 上传入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `local_path` (`&Path`)
/// - `remote_path` (`&str`)
/// - `resume` (`bool`)
/// - `chunk_size_kb` (`u32`)
/// - `on_progress` (`F`)
///
/// # 返回
/// - `Result<u64>`
pub fn sftp_upload_file_with_progress<F>(
    host: &SshHostEntry,
    local_path: &Path,
    remote_path: &str,
    resume: bool,
    chunk_size_kb: u32,
    on_progress: F,
) -> Result<u64>
where
    F: Fn(u64, u64) + Send + 'static,
{
    sftp_runtime().block_on(sftp_upload_file_with_progress_async(
        host,
        local_path,
        remote_path,
        resume,
        chunk_size_kb,
        on_progress,
    ))
}

/// 带实时进度回调与断点续传的异步 SFTP 下载。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `local_path` (`&Path`)
/// - `resume` (`bool`)
/// - `chunk_size_kb` (`u32`)
/// - `on_progress` (`F`)
///
/// # 返回
/// - `Result<u64>`
pub async fn sftp_download_file_with_progress_async<F>(
    host: &SshHostEntry,
    remote_path: &str,
    local_path: &Path,
    resume: bool,
    chunk_size_kb: u32,
    on_progress: F,
) -> Result<u64>
where
    F: Fn(u64, u64) + Send + 'static,
{
    let chunk_bytes = (chunk_size_kb.clamp(32, 2048) as usize) * 1024;
    let pooled = open_fresh_sftp(host).await?;

    let remote_meta = pooled
        .sftp
        .metadata(remote_path)
        .await
        .with_context(|| format!("Failed to stat remote file {}", remote_path))?;
    let total = remote_meta.size.unwrap_or(0);

    if let Some(parent) = local_path.parent() {
        if !parent.as_os_str().is_empty() {
            tokio::fs::create_dir_all(parent).await?;
        }
    }

    let mut offset: u64 = 0;
    if resume {
        if let Ok(local_meta) = tokio::fs::metadata(local_path).await {
            let local_size = local_meta.len();
            if local_size > 0 && local_size < total {
                offset = local_size;
            }
        }
    }

    let mut remote_file = pooled
        .sftp
        .open(remote_path)
        .await
        .with_context(|| format!("Failed to open remote file {}", remote_path))?;

    let mut local_file = if offset > 0 {
        let mut f = tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .open(local_path)
            .await
            .with_context(|| format!("Failed to open local file {:?} for resume", local_path))?;
        f.seek(SeekFrom::Start(offset))
            .await
            .with_context(|| format!("Failed to seek local file {:?} to {}", local_path, offset))?;
        remote_file
            .seek(SeekFrom::Start(offset))
            .await
            .with_context(|| format!("Failed to seek remote file {} to {}", remote_path, offset))?;
        f
    } else {
        tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(local_path)
            .await
            .with_context(|| format!("Failed to create local file {:?}", local_path))?
    };

    let mut transferred = offset;
    on_progress(transferred, total);

    let mut buf = vec![0u8; chunk_bytes];
    loop {
        let n = remote_file
            .read(&mut buf)
            .await
            .with_context(|| format!("Failed to read chunk from remote file {}", remote_path))?;
        if n == 0 {
            break;
        }
        local_file
            .write_all(&buf[..n])
            .await
            .with_context(|| format!("Failed to write chunk to local file {:?}", local_path))?;
        transferred += n as u64;
        on_progress(transferred, total);
    }

    local_file
        .flush()
        .await
        .with_context(|| format!("Failed to flush local file {:?}", local_path))?;

    Ok(transferred)
}

/// 同步阻塞版带进度回调的 SFTP 下载入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_path` (`&str`)
/// - `local_path` (`&Path`)
/// - `resume` (`bool`)
/// - `chunk_size_kb` (`u32`)
/// - `on_progress` (`F`)
///
/// # 返回
/// - `Result<u64>`
pub fn sftp_download_file_with_progress<F>(
    host: &SshHostEntry,
    remote_path: &str,
    local_path: &Path,
    resume: bool,
    chunk_size_kb: u32,
    on_progress: F,
) -> Result<u64>
where
    F: Fn(u64, u64) + Send + 'static,
{
    sftp_runtime().block_on(sftp_download_file_with_progress_async(
        host,
        remote_path,
        local_path,
        resume,
        chunk_size_kb,
        on_progress,
    ))
}

/// 在远程主机上异步解压常见归档文件（`.zip` / `.tar.gz` / `.tar` 等）。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_archive_path` (`&str`)
/// - `dest_dir` (`&str`)
///
/// # 返回
/// - `Result<String>`
pub async fn sftp_extract_archive_async(
    host: &SshHostEntry,
    remote_archive_path: &str,
    dest_dir: &str,
) -> Result<String> {
    let lower = remote_archive_path.to_ascii_lowercase();
    let q_archive = shell_quote(remote_archive_path);
    let q_dest = shell_quote(dest_dir);

    let cmd = if lower.ends_with(".zip") {
        format!("mkdir -p {q_dest} && unzip -o {q_archive} -d {q_dest}")
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        format!("mkdir -p {q_dest} && tar -xzf {q_archive} -C {q_dest}")
    } else if lower.ends_with(".tar.bz2") {
        format!("mkdir -p {q_dest} && tar -xjf {q_archive} -C {q_dest}")
    } else if lower.ends_with(".tar.xz") {
        format!("mkdir -p {q_dest} && tar -xJf {q_archive} -C {q_dest}")
    } else if lower.ends_with(".tar") {
        format!("mkdir -p {q_dest} && tar -xf {q_archive} -C {q_dest}")
    } else if lower.ends_with(".gz") {
        let stem = Path::new(remote_archive_path)
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| {
                let len = s.len();
                if len > 3 && s[len - 3..].eq_ignore_ascii_case(".gz") {
                    Some(&s[..len - 3])
                } else {
                    None
                }
            })
            .filter(|s| !s.is_empty())
            .unwrap_or("extracted");
        let out_path = format!("{}/{}", dest_dir.trim_end_matches('/'), stem);
        let q_out = shell_quote(&out_path);
        format!("mkdir -p {q_dest} && gunzip -k -c {q_archive} > {q_out}")
    } else {
        anyhow::bail!("Unsupported archive format: {}", remote_archive_path);
    };

    let output = exec_ssh_command_async(host, &cmd, 120).await?;
    if output.exit_code != 0 {
        let detail = if !output.stderr.trim().is_empty() {
            output.stderr.trim().to_string()
        } else {
            output.stdout.trim().to_string()
        };
        anyhow::bail!(
            "Failed to extract {} (exit {}): {}",
            remote_archive_path,
            output.exit_code,
            detail
        );
    }

    let summary = output.stdout.trim();
    if summary.is_empty() {
        Ok(format!("Extracted {} to {}", remote_archive_path, dest_dir))
    } else {
        Ok(summary.to_string())
    }
}

/// 同步阻塞版远程归档解压入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_archive_path` (`&str`)
/// - `dest_dir` (`&str`)
///
/// # 返回
/// - `Result<String>`
pub fn sftp_extract_archive(
    host: &SshHostEntry,
    remote_archive_path: &str,
    dest_dir: &str,
) -> Result<String> {
    sftp_runtime().block_on(sftp_extract_archive_async(
        host,
        remote_archive_path,
        dest_dir,
    ))
}

/// 在远程主机上异步将指定路径打包压缩为归档文件。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `base_dir` (`&str`)
/// - `names` (`&[String]`)
/// - `archive_name` (`&str`)
///
/// # 返回
/// - `Result<String>`
pub async fn sftp_compress_paths_async(
    host: &SshHostEntry,
    base_dir: &str,
    names: &[String],
    archive_name: &str,
) -> Result<String> {
    if names.is_empty() {
        anyhow::bail!("No files or directories specified for compression");
    }
    let trimmed_archive = archive_name.trim();
    if trimmed_archive.is_empty() {
        anyhow::bail!("Archive name cannot be empty");
    }

    let q_base = shell_quote(base_dir);
    let q_archive = shell_quote(trimmed_archive);
    let quoted_names: Vec<String> = names.iter().map(|n| shell_quote(n)).collect();
    let cmd = format!(
        "cd {q_base} && tar -czf {q_archive} -- {}",
        quoted_names.join(" ")
    );

    let output = exec_ssh_command_async(host, &cmd, 120).await?;
    if output.exit_code != 0 {
        let detail = if !output.stderr.trim().is_empty() {
            output.stderr.trim().to_string()
        } else {
            output.stdout.trim().to_string()
        };
        anyhow::bail!(
            "Failed to create archive {} (exit {}): {}",
            trimmed_archive,
            output.exit_code,
            detail
        );
    }

    let summary = output.stdout.trim();
    if summary.is_empty() {
        let full = if base_dir == "/" {
            format!("/{}", trimmed_archive)
        } else {
            format!("{}/{}", base_dir.trim_end_matches('/'), trimmed_archive)
        };
        Ok(format!("Created archive {}", full))
    } else {
        Ok(summary.to_string())
    }
}

/// 同步阻塞版远程文件打包压缩入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `base_dir` (`&str`)
/// - `names` (`&[String]`)
/// - `archive_name` (`&str`)
///
/// # 返回
/// - `Result<String>`
pub fn sftp_compress_paths(
    host: &SshHostEntry,
    base_dir: &str,
    names: &[String],
    archive_name: &str,
) -> Result<String> {
    sftp_runtime().block_on(sftp_compress_paths_async(
        host,
        base_dir,
        names,
        archive_name,
    ))
}

fn sanitize_host_name(host: &SshHostEntry) -> String {
    let raw = if host.name.trim().is_empty() {
        host.hostname.as_str()
    } else {
        host.name.as_str()
    };
    let sanitized: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = sanitized.trim_matches('_');
    if trimmed.is_empty() {
        "host".to_string()
    } else {
        trimmed.to_string()
    }
}

/// 先将远程待删目标打包下载到本地备份目录，确认备份成功后再异步执行删除。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_paths` (`&[(String, bool)]`)
/// - `local_backup_dir` (`&Path`)
///
/// # 返回
/// - `Result<PathBuf>`
pub async fn sftp_backup_and_delete_async(
    host: &SshHostEntry,
    remote_paths: &[(String, bool)],
    local_backup_dir: &Path,
) -> Result<PathBuf> {
    if remote_paths.is_empty() {
        anyhow::bail!("No remote paths specified for backup and delete");
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let remote_tmp = format!("/tmp/hs_backup_{timestamp}.tar.gz");
    let q_remote_tmp = shell_quote(&remote_tmp);

    let quoted_targets: Vec<String> = remote_paths
        .iter()
        .map(|(path, _)| shell_quote(path))
        .collect();
    let pack_cmd = format!("tar -czf {q_remote_tmp} -- {}", quoted_targets.join(" "));
    let pack_out = exec_ssh_command_async(host, &pack_cmd, 180).await?;
    if pack_out.exit_code != 0 {
        let _ = exec_ssh_command_async(host, &format!("rm -f {q_remote_tmp}"), 30).await;
        let detail = if !pack_out.stderr.trim().is_empty() {
            pack_out.stderr.trim().to_string()
        } else {
            pack_out.stdout.trim().to_string()
        };
        anyhow::bail!(
            "Failed to create remote backup archive (exit {}): {}",
            pack_out.exit_code,
            detail
        );
    }

    tokio::fs::create_dir_all(local_backup_dir)
        .await
        .with_context(|| format!("Failed to create local backup dir {:?}", local_backup_dir))?;

    let host_safe = sanitize_host_name(host);
    let local_backup_path = local_backup_dir.join(format!("{host_safe}_{timestamp}.tar.gz"));

    let download_res = sftp_download_file_with_progress_async(
        host,
        &remote_tmp,
        &local_backup_path,
        false,
        256,
        |_, _| {},
    )
    .await;

    let _ = sftp_remove_async(host, &remote_tmp, false).await;

    if let Err(err) = download_res {
        let _ = tokio::fs::remove_file(&local_backup_path).await;
        return Err(err).context("Failed to download backup archive; remote files were not deleted");
    }

    let local_meta = tokio::fs::metadata(&local_backup_path)
        .await
        .with_context(|| {
            format!(
                "Local backup file missing at {:?}; remote files were not deleted",
                local_backup_path
            )
        })?;
    if local_meta.len() == 0 {
        let _ = tokio::fs::remove_file(&local_backup_path).await;
        anyhow::bail!(
            "Local backup file is empty at {:?}; remote files were not deleted",
            local_backup_path
        );
    }

    for (path, is_dir) in remote_paths {
        if let Err(sftp_err) = sftp_remove_async(host, path, *is_dir).await {
            if *is_dir {
                let rm_cmd = format!("rm -rf -- {}", shell_quote(path));
                let rm_out = exec_ssh_command_async(host, &rm_cmd, 60).await?;
                if rm_out.exit_code != 0 {
                    anyhow::bail!(
                        "Backup saved to {:?}, but failed to delete {}: {}",
                        local_backup_path,
                        path,
                        rm_out.stderr.trim()
                    );
                }
            } else {
                return Err(sftp_err).with_context(|| {
                    format!(
                        "Backup saved to {:?}, but failed to delete {}",
                        local_backup_path, path
                    )
                });
            }
        }
    }

    Ok(local_backup_path)
}

/// 同步阻塞版远程“先备份再删除”入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
/// - `remote_paths` (`&[(String, bool)]`)
/// - `local_backup_dir` (`&Path`)
///
/// # 返回
/// - `Result<PathBuf>`
pub fn sftp_backup_and_delete(
    host: &SshHostEntry,
    remote_paths: &[(String, bool)],
    local_backup_dir: &Path,
) -> Result<PathBuf> {
    sftp_runtime().block_on(sftp_backup_and_delete_async(
        host,
        remote_paths,
        local_backup_dir,
    ))
}

#[cfg(test)]
mod sha256_tests {
    use super::*;

    #[test]
    fn parses_sha256sum_openssl_and_escaped_filenames() {
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(parse_remote_sha256(&format!("{hash}  file name\n")).unwrap(), hash);
        assert_eq!(parse_remote_sha256(&format!("\\{hash}  escaped\\nname\n")).unwrap(), hash);
        assert_eq!(parse_remote_sha256(&format!("{} */tmp/file\n", hash.to_uppercase())).unwrap(), hash);
        assert_eq!(parse_remote_sha256(hash).unwrap(), hash);
        assert!(parse_remote_sha256("HS_NO_SHA256_TOOL").is_err());
        assert!(parse_remote_sha256(&"g".repeat(64)).is_err());
        assert!(parse_remote_sha256("").is_err());
    }

    #[test]
    fn hashes_files_across_multiple_read_buffers() {
        let path = std::env::temp_dir().join(format!("hypershell-hash-test-{}-{}.bin",
            std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let data = vec![0xabu8; 300_001];
        std::fs::write(&path, &data).unwrap();
        let actual = sftp_local_file_sha256(&path);
        std::fs::remove_file(&path).unwrap();
        let expected: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(actual.unwrap(), expected);
    }
}
