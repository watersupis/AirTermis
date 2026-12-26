//! SFTP 操作数据模型：抽屉页签、操作日志、撤销条目、传输批次、冲突解决策略与文件过滤工具。

mod actions;
mod archive_delete;
mod io;
mod nav_undo;
mod transfer;

use crate::toast::ToastLevel;
use crate::workspace::{ActiveModal, HyperShellWorkspace, TabBody, list_local_dir};
use gpui::{Context, Window};
use hypershell_ssh::sftp::{
    sftp_backup_and_delete, sftp_compress_paths, sftp_download_file_with_progress,
    TemporarySha256Tool, sftp_extract_archive, sftp_install_remote_sha256_tool, sftp_list_dir, sftp_local_file_sha256,
    sftp_read_file, sftp_remote_file_sha256, sftp_remote_sha256_tool_available, sftp_remove,
    sftp_rename, sftp_upload_file, sftp_upload_file_with_progress, sftp_write_file,
};
use hypershell_ssh::exec_ssh_command;
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SftpDrawerTab {
    Bookmarks,
    OpLog,
    Sync,
    Transfers,
}

#[derive(Debug, Clone)]
pub(crate) struct SftpOpLogEntry {
    pub timestamp: String,
    pub action: String,
    pub command: String,
    pub success: bool,
    pub undoable: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct SftpTransferRecord {
    pub direction: SftpTransferDirection,
    pub name: String,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub status: TransferItemStatus,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct GlobalSftpOpRecord {
    pub id: u64,
    pub timestamp: String,
    pub action: String,
    pub command: String,
    pub success: bool,
    pub host_id: Option<String>,
    pub undo_action: Option<SftpUndoEntry>,
    pub undone: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) enum SftpUndoEntry {
    RenameRemote { old_path: String, new_path: String },
    MkdirRemote { path: String },
    RenameLocal { old_path: PathBuf, new_path: PathBuf },
    MkdirLocal { path: PathBuf },
    RestoreRemoteBackup { backup_path: PathBuf },
    Batch(Vec<SftpUndoEntry>),
}

impl SftpUndoEntry {
    pub(crate) fn is_remote(&self) -> bool {
        match self {
            SftpUndoEntry::RenameRemote { .. }
            | SftpUndoEntry::MkdirRemote { .. }
            | SftpUndoEntry::RestoreRemoteBackup { .. } => true,
            SftpUndoEntry::RenameLocal { .. } | SftpUndoEntry::MkdirLocal { .. } => false,
            SftpUndoEntry::Batch(items) => items.iter().any(|it| it.is_remote()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SftpTransferDirection {
    Upload,
    Download,
    LocalCopy,
    LocalMove,
    RemoteCopy,
    RemoteMove,
}

impl SftpTransferDirection {
    pub(crate) fn is_remote_dst(self) -> bool {
        matches!(self, Self::Upload | Self::RemoteCopy | Self::RemoteMove)
    }

    pub(crate) fn action_label(self) -> &'static str {
        match self {
            Self::Upload => "上传",
            Self::Download => "下载",
            Self::LocalCopy => "本地复制",
            Self::LocalMove => "本地移动",
            Self::RemoteCopy => "远程复制",
            Self::RemoteMove => "远程移动",
        }
    }

    pub(crate) fn short_tag(self) -> &'static str {
        match self {
            Self::Upload => "UP",
            Self::Download => "DN",
            Self::LocalCopy | Self::RemoteCopy => "CP",
            Self::LocalMove | Self::RemoteMove => "MV",
        }
    }
}

pub(crate) fn shell_quote_single(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

#[derive(Debug, Clone)]
pub(crate) struct PendingTransferItem {
    pub name: String,
    pub src_path: String,
    pub dst_path: String,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConflictResolution {
    Replace,
    Skip,
    RenameCopy,
}

#[derive(Debug, Clone)]
pub(crate) struct ConflictTransferItem {
    pub item: PendingTransferItem,
    pub resolution: Option<ConflictResolution>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum TransferItemStatus {
    Pending,
    Running,
    Done,
    Skipped,
    Failed(String),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct SftpTransferItem {
    pub name: String,
    pub dst_path: String,
    pub total_bytes: u64,
    pub done_bytes: u64,
    pub status: TransferItemStatus,
}

#[derive(Debug, Clone)]
pub(crate) struct SftpTransferBatch {
    pub id: u64,
    pub direction: SftpTransferDirection,
    pub src_summary: String,
    pub dst_summary: String,
    pub paused: Arc<AtomicBool>,
    pub cancelled: Arc<AtomicBool>,
    pub minimized: bool,
    pub details_expanded: bool,
    pub items: Vec<SftpTransferItem>,
}

pub(crate) fn is_archive_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tar.bz2")
        || lower.ends_with(".tar.xz")
        || lower.ends_with(".tar")
        || lower.ends_with(".gz")
}

pub(crate) fn format_mode_rwx(mode: u32) -> String {
    let bit = |mask: u32, ch: char| if mode & mask != 0 { ch } else { '-' };
    let u_x = if mode & 0o4000 != 0 {
        if mode & 0o100 != 0 { 's' } else { 'S' }
    } else {
        bit(0o100, 'x')
    };
    let g_x = if mode & 0o2000 != 0 {
        if mode & 0o010 != 0 { 's' } else { 'S' }
    } else {
        bit(0o010, 'x')
    };
    let o_x = if mode & 0o1000 != 0 {
        if mode & 0o001 != 0 { 't' } else { 'T' }
    } else {
        bit(0o001, 'x')
    };
    format!(
        "{}{}{}{}{}{}{}{}{}",
        bit(0o400, 'r'),
        bit(0o200, 'w'),
        u_x,
        bit(0o040, 'r'),
        bit(0o020, 'w'),
        g_x,
        bit(0o004, 'r'),
        bit(0o002, 'w'),
        o_x,
    )
}

pub(crate) fn make_copy_path(path: &str, is_remote: bool) -> String {
    let sep = if is_remote { '/' } else { std::path::MAIN_SEPARATOR };
    let (dir, file) = match path.rfind(sep) {
        Some(idx) => (&path[..=idx], &path[idx + 1..]),
        None => ("", path),
    };
    let new_file = match file.rfind('.') {
        Some(dot) if dot > 0 => format!("{} (副本){}", &file[..dot], &file[dot..]),
        _ => format!("{file} (副本)"),
    };
    format!("{dir}{new_file}")
}

pub(crate) fn copy_local_recursive(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let child_src = entry.path();
            let child_dst = dst.join(entry.file_name());
            copy_local_recursive(&child_src, &child_dst)?;
        }
    } else {
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(src, dst)?;
    }
    Ok(())
}

pub(crate) fn matches_exclude_rules(name: &str, rules: &[String]) -> bool {
    let lower_name = name.to_ascii_lowercase();
    for rule in rules {
        let r = rule.trim().to_ascii_lowercase();
        if r.is_empty() {
            continue;
        }
        if r.contains('*') {
            let parts: Vec<&str> = r.split('*').collect();
            let mut pos = 0usize;
            let mut ok = true;
            for (i, part) in parts.iter().enumerate() {
                if part.is_empty() {
                    continue;
                }
                if i == 0 && !r.starts_with('*') {
                    if !lower_name[pos..].starts_with(part) {
                        ok = false;
                        break;
                    }
                    pos += part.len();
                } else if let Some(idx) = lower_name[pos..].find(part) {
                    pos += idx + part.len();
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && (r.ends_with('*') || lower_name.ends_with(parts.last().copied().unwrap_or(""))) {
                return true;
            }
        } else if lower_name == r || lower_name.contains(&r) {
            return true;
        }
    }
    false
}

