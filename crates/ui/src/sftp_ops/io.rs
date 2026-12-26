//! 工作区 SFTP 书签切换、内联重命名、权限提交、删除、上传下载与远程目录刷新。

use super::*;
use crate::text_input::TextInput;
use crate::toast::ToastLevel;
use crate::workspace::*;
use gpui::{AppContext, Context, Window};
use hypershell_core::SystemLogEntry;
use hypershell_ssh::{
    RemoteFileEntry, sftp_chmod, sftp_download_file, sftp_list_dir, sftp_mkdir, sftp_read_file,
    sftp_remove, sftp_rename, sftp_upload_file,
};
use std::fs;
use std::path::PathBuf;


impl HyperShellWorkspace {
    pub(crate) fn sftp_state_mut(&mut self, tab_id: usize) -> Option<&mut SftpState> {
        self.tabs.iter_mut().find(|t| t.id == tab_id).and_then(|t| match &mut t.body {
            TabBody::Sftp(state) => Some(state),
            _ => None,
        })
    }

    pub(crate) fn sftp_record_global_only(
        &mut self,
        host_id: Option<String>,
        action: impl Into<String>,
        command: impl Into<String>,
        success: bool,
        undo_action: Option<SftpUndoEntry>,
    ) {
        let act = action.into();
        let cmd = command.into();
        let full_ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let op_id = self.next_sftp_log_id;
        self.next_sftp_log_id += 1;
        let tag = format!("sftp_op:{op_id}");
        let level = if success { "INFO" } else { "ERROR" };
        let msg = format!("[{act}] {cmd}");

        self.global_sftp_logs.insert(
            0,
            GlobalSftpOpRecord {
                id: op_id,
                timestamp: full_ts.clone(),
                action: act,
                command: cmd,
                success,
                host_id,
                undo_action,
                undone: false,
            },
        );
        if self.global_sftp_logs.len() > 500 {
            self.global_sftp_logs.truncate(500);
        }

        let _ = self.storage.append_log(level, "sftp", &msg, Some(&tag));
        self.logs.insert(
            0,
            SystemLogEntry {
                id: -(op_id as i64),
                timestamp: full_ts,
                level: level.to_string(),
                source: "sftp".to_string(),
                message: msg,
                detail: Some(tag),
            },
        );
        if self.logs.len() > 300 {
            self.logs.truncate(300);
        }
    }

    pub(crate) fn sftp_record_op_with_undo(
        &mut self,
        tab_id: usize,
        action: impl Into<String>,
        command: impl Into<String>,
        success: bool,
        undo_action: Option<SftpUndoEntry>,
    ) {
        let ts = chrono::Local::now().format("%H:%M:%S").to_string();
        let act = action.into();
        let cmd = command.into();
        let undoable = success && undo_action.is_some();
        let line = format!("[{ts}] [{act}] {cmd}");
        let host_id = self.sftp_state(tab_id).and_then(|s| s.host_id.clone());
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.op_logs.insert(
                0,
                SftpOpLogEntry {
                    timestamp: ts,
                    action: act.clone(),
                    command: cmd.clone(),
                    success,
                    undoable,
                },
            );
            if s.op_logs.len() > 200 {
                s.op_logs.truncate(200);
            }
            s.transfer_log.insert(0, line);
            if s.transfer_log.len() > 200 {
                s.transfer_log.truncate(200);
            }
        }
        self.sftp_record_global_only(host_id, act, cmd, success, undo_action);
    }

    pub(crate) fn sftp_record_op(
        &mut self,
        tab_id: usize,
        action: impl Into<String>,
        command: impl Into<String>,
        success: bool,
    ) {
        self.sftp_record_op_with_undo(tab_id, action, command, success, None);
    }

    pub(crate) fn sftp_push_log(&mut self, tab_id: usize, entry: String) {
        let (action, command, success) = if let Some(rest) = entry.strip_prefix('[') {
            if let Some(end) = rest.find(']') {
                let act = rest[..end].trim().to_string();
                let cmd = rest[end + 1..].trim().to_string();
                let ok = !act.contains("失败") && !act.contains("错误");
                (act, cmd, ok)
            } else {
                ("操作".to_string(), entry, true)
            }
        } else {
            ("操作".to_string(), entry, true)
        };
        self.sftp_record_op(tab_id, action, command, success);
    }

    #[allow(dead_code)]
    pub(crate) fn toggle_sftp_bookmark(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some((Some(host_id), remote_dir)) = self
            .sftp_state_mut(tab_id)
            .map(|s| (s.host_id.clone(), s.remote_dir.clone()))
        else {
            return;
        };
        if let Some(pos) = self
            .sftp_bookmarks
            .iter()
            .position(|b| b.host_id == host_id && b.path == remote_dir)
        {
            self.sftp_bookmarks.remove(pos);
            self.status_message = format!("已取消收藏目录: {remote_dir}").into();
        } else {
            self.sftp_bookmarks.push(SftpBookmark {
                host_id,
                path: remote_dir.clone(),
                is_local: false,
                is_dir: true,
            });
            self.status_message = format!("已收藏远程目录: {remote_dir}").into();
        }
        save_sftp_bookmarks(&self.sftp_bookmarks);
        cx.notify();
    }

    pub(crate) fn open_sftp_rename_modal(
        &mut self,
        tab_id: usize,
        is_remote: bool,
        old_path: String,
        current_name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = cx.new(|cx| {
            TextInput::new("", cx)
                .with_value(current_name)
                .with_select_all_on_focus()
                .with_compact_height(22.0)
                .with_soft_wrap()
        });
        input.read(cx).focus_handle().clone().focus(window, cx);
        if let Some(s) = self.sftp_state_mut(tab_id) {
            if is_remote {
                s.inline_rename_local = None;
                s.inline_rename_remote = Some((old_path, input));
            } else {
                s.inline_rename_remote = None;
                s.inline_rename_local = Some((PathBuf::from(old_path), input));
            }
        }
        cx.notify();
    }

    pub(crate) fn cancel_sftp_inline_rename(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.inline_rename_local = None;
            s.inline_rename_remote = None;
        }
        cx.notify();
    }

    pub(crate) fn commit_sftp_inline_rename(
        &mut self,
        tab_id: usize,
        is_remote: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let extracted = if let Some(s) = self.sftp_state_mut(tab_id) {
            if is_remote {
                s.inline_rename_remote.take().map(|(p, inp)| (p, inp))
            } else {
                s.inline_rename_local
                    .take()
                    .map(|(p, inp)| (p.display().to_string(), inp))
            }
        } else {
            None
        };
        let Some((old_path, input)) = extracted else {
            return false;
        };
        let new_name = input.read(cx).value().trim().to_string();
        let old_name = old_path
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&old_path)
            .to_string();
        if new_name.is_empty() || new_name == old_name {
            cx.notify();
            return false;
        }
        self.execute_sftp_rename(tab_id, is_remote, old_path, new_name, cx);
        true
    }

    /// Commit any active local or remote inline rename for the given SFTP tab.
    /// Returns `(had_active_rename, dispatched_remote_rename)`.
    pub(crate) fn commit_any_sftp_inline_rename(
        &mut self,
        tab_id: usize,
        cx: &mut Context<Self>,
    ) -> (bool, bool) {
        let (has_local, has_remote) = self
            .sftp_state(tab_id)
            .map(|s| (s.inline_rename_local.is_some(), s.inline_rename_remote.is_some()))
            .unwrap_or((false, false));
        if has_local {
            let _ = self.commit_sftp_inline_rename(tab_id, false, cx);
        }
        let remote_dispatched = if has_remote {
            self.commit_sftp_inline_rename(tab_id, true, cx)
        } else {
            false
        };
        (has_local || has_remote, remote_dispatched)
    }

    pub(crate) fn execute_sftp_rename(
        &mut self,
        tab_id: usize,
        is_remote: bool,
        old_path: String,
        new_name: String,
        cx: &mut Context<Self>,
    ) {
        if new_name.is_empty() || new_name.contains('/') || new_name.contains('\\') {
            cx.notify();
            return;
        }
        if !is_remote {
            let old_pb = PathBuf::from(&old_path);
            let Some(parent) = old_pb.parent() else {
                cx.notify();
                return;
            };
            let new_pb = parent.join(&new_name);
            match fs::rename(&old_pb, &new_pb) {
                Ok(()) => {
                    let msg = format!("{} -> {}", old_pb.display(), new_pb.display());
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        s.local_entries = list_local_dir(&s.local_dir);
                        s.status = format!("本地重命名: {msg}");
                        s.undo_stack.push(SftpUndoEntry::RenameLocal {
                            old_path: old_pb.clone(),
                            new_path: new_pb.clone(),
                        });
                    }
                    self.sftp_record_op_with_undo(
                        tab_id,
                        "本地重命名",
                        msg,
                        true,
                        Some(SftpUndoEntry::RenameLocal {
                            old_path: old_pb.clone(),
                            new_path: new_pb.clone(),
                        }),
                    );
                }
                Err(e) => {
                    let emsg = format!("{e}");
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        s.status = format!("本地重命名失败: {emsg}");
                    }
                    self.sftp_record_op(
                        tab_id,
                        "本地重命名",
                        format!("{} -> {} ({emsg})", old_pb.display(), new_name),
                        false,
                    );
                }
            }
            cx.notify();
            return;
        }

        let Some(Some(host_id)) = self.sftp_state_mut(tab_id).map(|s| s.host_id.clone()) else {
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            cx.notify();
            return;
        };
        let parent = match old_path.rfind('/') {
            Some(0) | None => "".to_string(),
            Some(pos) => old_path[..pos].to_string(),
        };
        let new_path = if parent.is_empty() {
            format!("/{new_name}")
        } else {
            format!("{parent}/{new_name}")
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("正在重命名 {old_path} -> {new_name}...");
        }
        cx.notify();

        let old_c = old_path.clone();
        let new_c = new_path.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_rename(&host, &old_c, &new_c) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    let msg = format!("远程重命名: {old_path} -> {new_path}");
                    let undo = SftpUndoEntry::RenameRemote {
                        old_path: old_path.clone(),
                        new_path: new_path.clone(),
                    };
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = msg.clone();
                        s.undo_stack.push(undo.clone());
                    }
                    this.sftp_record_op_with_undo(
                        tab_id,
                        "远程重命名",
                        format!("{old_path} -> {new_path}"),
                        true,
                        Some(undo),
                    );
                    this.sftp_refresh_remote(tab_id, cx);
                }
                Err(e) => {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("重命名失败: {e:#}");
                    }
                    this.push_toast(ToastLevel::Error, "重命名失败", format!("{e:#}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_sftp_remote_props_modal(
        &mut self,
        tab_id: usize,
        entry: RemoteFileEntry,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let initial_mode = if entry.permissions == 0 {
            if entry.is_dir { 0o755 } else { 0o644 }
        } else {
            entry.permissions & 0o7777
        };
        self.modal = ActiveModal::SftpRemoteProps {
            tab_id,
            entry,
            pending_mode: initial_mode,
        };
        cx.notify();
    }

    pub(crate) fn submit_sftp_chmod(&mut self, override_mode: Option<u32>, cx: &mut Context<Self>) {
        let ActiveModal::SftpRemoteProps {
            tab_id,
            ref entry,
            pending_mode,
        } = self.modal
        else {
            return;
        };
        let mode = override_mode.unwrap_or(pending_mode) & 0o7777;
        let remote_path = entry.path.clone();
        self.modal = ActiveModal::None;
        let Some(Some(host_id)) = self.sftp_state_mut(tab_id).map(|s| s.host_id.clone()) else {
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            cx.notify();
            return;
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("正在修改权限 {:04o}: {remote_path}...", mode);
        }
        cx.notify();

        let path_c = remote_path.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_chmod(&host, &path_c, mode) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    let msg = format!("权限修改 {:04o}: {remote_path}", mode);
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = msg.clone();
                    }
                    this.sftp_push_log(tab_id, msg);
                    this.sftp_refresh_remote(tab_id, cx);
                }
                Err(e) => {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("权限修改失败: {e:#}");
                    }
                    this.push_toast(ToastLevel::Error, "修改权限失败", format!("{e:#}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_delete_local(
        &mut self,
        tab_id: usize,
        local_path: PathBuf,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        let res = if is_dir {
            fs::remove_dir_all(&local_path)
        } else {
            fs::remove_file(&local_path)
        };
        match res {
            Ok(()) => {
                let pstr = local_path.display().to_string();
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.local_entries = list_local_dir(&s.local_dir);
                    s.status = format!("已删除本地项目: {pstr}");
                }
                self.sftp_record_op(tab_id, "本地删除", pstr, true);
            }
            Err(e) => {
                let emsg = format!("{e}");
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.status = format!("删除本地失败: {emsg}");
                }
                self.sftp_record_op(
                    tab_id,
                    "本地删除",
                    format!("{} ({emsg})", local_path.display()),
                    false,
                );
            }
        }
        cx.notify();
    }

    pub(crate) fn reveal_in_explorer(&mut self, local_path: &PathBuf, cx: &mut Context<Self>) {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("explorer.exe")
                .arg(format!("/select,{}", local_path.display()))
                .spawn();
        }
        #[cfg(not(windows))]
        {
            if let Some(parent) = local_path.parent() {
                let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
            }
        }
        self.status_message = format!("已在资源管理器中显示: {}", local_path.display()).into();
        cx.notify();
    }

    pub(crate) fn sftp_refresh_remote(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some((host_id, remote_dir)) = self
            .sftp_state_mut(tab_id)
            .map(|s| (s.host_id.clone(), s.remote_dir.clone()))
        else {
            return;
        };
        let Some(host_id) = host_id else {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.status = "No SSH host selected".into();
            }
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.title = format!("SFTP · {}", host.name).into();
        }
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.remote_loading = true;
            s.status = format!("正在加载 {}...", remote_dir);
        }
        cx.notify();

        let storage = self.storage.clone();
        let dir_clone = remote_dir.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_list_dir(&host, &dir_clone) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.remote_loading = false;
                }
                match res {
                    Ok(entries) => {
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("{} items in {}", entries.len(), remote_dir);
                            s.remote_entries = entries;
                        }
                    }
                    Err(err) => {
                        let raw_err = format!("{err:#}");
                        let msg = format!("SFTP error: {raw_err}");
                        let _ = storage.append_log("ERROR", "sftp", &msg, None);
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = msg;
                            // Revert to previous valid directory in history if this navigation failed
                            if s.remote_history_idx > 0
                                && s.remote_history.get(s.remote_history_idx).map(|p| p.as_str())
                                    == Some(remote_dir.as_str())
                            {
                                s.remote_history.pop();
                                s.remote_history_idx = s.remote_history.len().saturating_sub(1);
                                if let Some(prev) = s.remote_history.get(s.remote_history_idx).cloned() {
                                    s.remote_dir = prev;
                                }
                            }
                        }
                        this.push_toast(
                            ToastLevel::Error,
                            "无法打开远程目录",
                            format!("{remote_dir}: {raw_err}"),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn sftp_upload_local_file(
        &mut self,
        tab_id: usize,
        local_path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let Some((Some(host_id), remote_dir)) = self
            .sftp_state_mut(tab_id)
            .map(|s| (s.host_id.clone(), s.remote_dir.clone()))
        else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let file_name = local_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "upload.bin".into());
        let base = remote_dir.trim_end_matches('/');
        let remote_path = if base.is_empty() {
            format!("/{file_name}")
        } else {
            format!("{base}/{file_name}")
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("Uploading {file_name}...");
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_upload_file(&host, &local_path, &remote_path) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(bytes) => {
                    let msg = format!("Uploaded {file_name} ({bytes} B)");
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.active_pane_is_remote = true;
                        s.status = msg.clone();
                        s.transfer_history.insert(
                            0,
                            SftpTransferRecord {
                                direction: SftpTransferDirection::Upload,
                                name: file_name.clone(),
                                done_bytes: bytes as u64,
                                total_bytes: bytes as u64,
                                status: TransferItemStatus::Done,
                            },
                        );
                    }
                    this.sftp_record_op(tab_id, "上传", format!("{file_name} ({bytes} B)"), true);
                    this.push_toast(ToastLevel::Success, "上传成功", format!("{file_name} ({bytes} B)"), cx);
                    this.sftp_refresh_remote(tab_id, cx);
                }
                Err(err) => {
                    let emsg = format!("{err:#}");
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("Upload failed: {emsg}");
                        s.transfer_history.insert(
                            0,
                            SftpTransferRecord {
                                direction: SftpTransferDirection::Upload,
                                name: file_name.clone(),
                                done_bytes: 0,
                                total_bytes: 0,
                                status: TransferItemStatus::Failed(emsg.clone()),
                            },
                        );
                    }
                    this.sftp_record_op(tab_id, "上传", format!("{file_name}: {emsg}"), false);
                    this.push_toast(ToastLevel::Error, "上传失败", format!("{file_name}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_download_remote_file(
        &mut self,
        tab_id: usize,
        remote_path: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let Some((Some(host_id), local_dir)) = self
            .sftp_state_mut(tab_id)
            .map(|s| (s.host_id.clone(), s.local_dir.clone()))
        else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let local_dest = local_dir.join(&name);
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("Downloading {name}...");
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_download_file(&host, &remote_path, &local_dest) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(bytes) => {
                        let msg = format!("Downloaded {name} ({bytes} B)");
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.active_pane_is_remote = false;
                            s.status = msg;
                            s.local_entries = list_local_dir(&s.local_dir);
                            s.transfer_history.insert(
                                0,
                                SftpTransferRecord {
                                    direction: SftpTransferDirection::Download,
                                    name: name.clone(),
                                    done_bytes: bytes as u64,
                                    total_bytes: bytes as u64,
                                    status: TransferItemStatus::Done,
                                },
                            );
                        }
                        this.sftp_record_op(tab_id, "下载", format!("{name} ({bytes} B)"), true);
                        this.push_toast(ToastLevel::Success, "下载成功", format!("{name} ({bytes} B)"), cx);
                    }
                    Err(err) => {
                        let emsg = format!("{err:#}");
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("Download failed: {emsg}");
                            s.transfer_history.insert(
                                0,
                                SftpTransferRecord {
                                    direction: SftpTransferDirection::Download,
                                    name: name.clone(),
                                    done_bytes: 0,
                                    total_bytes: 0,
                                    status: TransferItemStatus::Failed(emsg.clone()),
                                },
                            );
                        }
                        this.sftp_record_op(tab_id, "下载", format!("{name}: {emsg}"), false);
                        this.push_toast(ToastLevel::Error, "下载失败", format!("{name}: {emsg}"), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn sftp_delete_remote(
        &mut self,
        tab_id: usize,
        remote_path: String,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(Some(host_id)) = self.sftp_state_mut(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("Deleting {remote_path}...");
        }
        cx.notify();

        let path_for_msg = remote_path.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_remove(&host, &remote_path, is_dir) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("Deleted {path_for_msg}");
                    }
                    this.sftp_refresh_remote(tab_id, cx);
                }
                Err(err) => {
                    let emsg = format!("{err:#}");
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("Delete failed: {emsg}");
                    }
                    this.push_toast(ToastLevel::Error, "删除失败", format!("{path_for_msg}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    #[allow(dead_code)]
    pub(crate) fn sftp_mkdir_remote(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some((Some(host_id), remote_dir, new_name)) =
            self.tabs.iter().find(|t| t.id == tab_id).and_then(|t| match &t.body {
                TabBody::Sftp(s) => Some((
                    s.host_id.clone(),
                    s.remote_dir.clone(),
                    s.mkdir_input.read(cx).value().trim().to_string(),
                )),
                _ => None,
            })
        else {
            return;
        };
        if new_name.is_empty() {
            return;
        }
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let base = remote_dir.trim_end_matches('/');
        let target = if base.is_empty() {
            format!("/{new_name}")
        } else {
            format!("{base}/{new_name}")
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.mkdir_input.update(cx, |inp, cx| inp.set_value("", cx));
            s.status = format!("Creating folder {target}...");
        }
        cx.notify();

        let target_msg = target.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_mkdir(&host, &target) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    let undo = SftpUndoEntry::MkdirRemote {
                        path: target_msg.clone(),
                    };
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("Created folder {target_msg}");
                        s.undo_stack.push(undo.clone());
                    }
                    this.sftp_record_op_with_undo(tab_id, "新建目录", target_msg.clone(), true, Some(undo));
                    this.sftp_refresh_remote(tab_id, cx);
                }
                Err(e) => {
                    let emsg = format!("{e:#}");
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.status = format!("mkdir failed: {emsg}");
                    }
                    this.push_toast(ToastLevel::Error, "新建文件夹失败", format!("{target_msg}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_preview_remote_file(
        &mut self,
        tab_id: usize,
        remote_path: String,
        cx: &mut Context<Self>,
    ) {
        let Some(Some(host_id)) = self.sftp_state_mut(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("Reading {remote_path}...");
        }
        cx.notify();

        let path_label = remote_path.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { sftp_read_file(&host, &remote_path) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(bytes) => {
                        if Self::is_likely_binary(&bytes) {
                            this.push_toast(
                                ToastLevel::Warning,
                                "不支持直接编辑二进制文件",
                                format!(
                                    "{path_label} ({} B) 为二进制文件，无法以文本方式打开",
                                    bytes.len()
                                ),
                                cx,
                            );
                            cx.notify();
                            return;
                        }
                        let truncated = if bytes.len() > 65536 {
                            format!(
                                "{}\n\n... [truncated, {} bytes total]",
                                String::from_utf8_lossy(&bytes[..65536]),
                                bytes.len()
                            )
                        } else {
                            String::from_utf8_lossy(&bytes).into_owned()
                        }
                        .replace('\0', "");
                        let can_inline_edit =
                            !truncated.contains('\n') && truncated.chars().count() <= 4096;
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            if can_inline_edit {
                                let inp = s.preview_edit_input.clone();
                                let t_c = truncated.clone();
                                inp.update(cx, |i, cx| i.set_value(t_c, cx));
                            }
                            s.status = format!("预览远程文件: {path_label} ({} B)", bytes.len());
                            s.preview_file = Some((path_label, truncated));
                            s.preview_is_local = false;
                            s.preview_editing = can_inline_edit;
                        }
                    }
                    Err(e) => {
                        let emsg = format!("{e:#}");
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("Read failed: {emsg}");
                        }
                        this.push_toast(ToastLevel::Error, "无法读取文件", format!("{path_label}: {emsg}"), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
