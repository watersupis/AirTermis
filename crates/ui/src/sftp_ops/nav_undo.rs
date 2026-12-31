//! SFTP 地址栏导航、本地/远程撤销回滚与终端联动打开。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn sftp_navigate_local_input(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(raw) = self
            .sftp_state(tab_id)
            .map(|s| s.local_path_input.read(cx).value().trim().to_string())
        else {
            return;
        };
        if raw.is_empty() {
            return;
        }
        let target = PathBuf::from(&raw);
        if target.is_dir() {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                if s.local_dir != target {
                    s.local_history.truncate(s.local_history_idx + 1);
                    s.local_history.push(target.clone());
                    s.local_history_idx = s.local_history.len().saturating_sub(1);
                    s.local_dir = target.clone();
                    s.selected_local = None;
                    s.selected_local_set.clear();
                }
                s.local_entries = list_local_dir(&target);
                let disp = target.display().to_string();
                let inp = s.local_path_input.clone();
                inp.update(cx, |i, cx| i.set_value(disp, cx));
            }
            cx.notify();
        } else {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                let disp = s.local_dir.display().to_string();
                let inp = s.local_path_input.clone();
                inp.update(cx, |i, cx| i.set_value(disp, cx));
            }
            self.push_toast(
                ToastLevel::Error,
                "本地目录不存在",
                format!("已忽略无效路径: {raw}"),
                cx,
            );
        }
    }

    pub(crate) fn sftp_navigate_remote_input(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(raw) = self
            .sftp_state(tab_id)
            .map(|s| s.remote_path_input.read(cx).value().trim().to_string())
        else {
            return;
        };
        if raw.is_empty() {
            return;
        }
        let norm = if raw.starts_with('/') {
            raw
        } else {
            format!("/{raw}")
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            if s.remote_dir != norm {
                s.remote_history.truncate(s.remote_history_idx + 1);
                s.remote_history.push(norm.clone());
                s.remote_history_idx = s.remote_history.len().saturating_sub(1);
                s.remote_dir = norm.clone();
                s.selected_remote = None;
                s.selected_remote_set.clear();
            }
            let inp = s.remote_path_input.clone();
            inp.update(cx, |i, cx| i.set_value(norm, cx));
        }
        self.sftp_refresh_remote(tab_id, cx);
    }

    pub(super) fn run_local_undo_entry(entry: &SftpUndoEntry) -> Result<String, String> {
        match entry {
            SftpUndoEntry::RenameLocal { old_path, new_path } => {
                let cmd = format!("{} -> {}", new_path.display(), old_path.display());
                std::fs::rename(new_path, old_path)
                    .map(|()| cmd)
                    .map_err(|e| format!("{e}"))
            }
            SftpUndoEntry::MkdirLocal { path } => {
                let cmd = format!("rmdir {}", path.display());
                std::fs::remove_dir_all(path)
                    .map(|()| cmd)
                    .map_err(|e| format!("{e}"))
            }
            SftpUndoEntry::Batch(items) => {
                let mut done = 0usize;
                for it in items.iter().rev() {
                    Self::run_local_undo_entry(it)?;
                    done += 1;
                }
                Ok(format!("已撤销 {done} 项本地操作"))
            }
            _ => Err("不支持的本地撤销动作".to_string()),
        }
    }

    pub(super) fn run_remote_undo_entry(
        host: &airtermis_core::SshHostEntry,
        entry: &SftpUndoEntry,
    ) -> Result<String, String> {
        match entry {
            SftpUndoEntry::RenameRemote { old_path, new_path } => {
                let d = format!("{new_path} -> {old_path}");
                sftp_rename(host, new_path, old_path)
                    .map(|()| d)
                    .map_err(|e| format!("{e:#}"))
            }
            SftpUndoEntry::MkdirRemote { path } => {
                let d = format!("rmdir {path}");
                sftp_remove(host, path, true)
                    .map(|()| d)
                    .map_err(|e| format!("{e:#}"))
            }
            SftpUndoEntry::RestoreRemoteBackup { backup_path } => {
                if !backup_path.exists() {
                    return Err(format!("本地备份文件不存在: {}", backup_path.display()));
                }
                let mk_out = exec_ssh_command(
                    host,
                    "umask 077 && mktemp -d /tmp/airtermis_restore.XXXXXXXXXX",
                    30,
                )
                .map_err(|e| format!("创建远程私有恢复目录失败: {e:#}"))?;
                let tmp_dir = mk_out.stdout.trim().to_string();
                if mk_out.exit_code != 0 || !tmp_dir.starts_with("/tmp/airtermis_restore.") {
                    return Err(format!("无法创建安全的远程临时目录: {}", mk_out.stderr.trim()));
                }
                let remote_tmp = format!("{tmp_dir}/restore.tar.gz");
                let upload_res = sftp_upload_file(host, backup_path, &remote_tmp)
                    .map_err(|e| format!("上传备份包失败: {e:#}"));
                if let Err(err) = upload_res {
                    let _ = exec_ssh_command(
                        host,
                        &format!("rm -rf -- {}", shell_quote_single(&tmp_dir)),
                        20,
                    );
                    return Err(err);
                }
                let extract_res = sftp_extract_archive(host, &remote_tmp, "/")
                    .map_err(|e| format!("解压恢复备份失败: {e:#}"));
                let _ = exec_ssh_command(
                    host,
                    &format!("rm -rf -- {}", shell_quote_single(&tmp_dir)),
                    20,
                );
                extract_res?;
                Ok(format!("已从备份恢复: {}", backup_path.display()))
            }
            SftpUndoEntry::Batch(items) => {
                let mut done = 0usize;
                for it in items.iter().rev() {
                    Self::run_remote_undo_entry(host, it)?;
                    done += 1;
                }
                Ok(format!("已撤销 {done} 项远程操作"))
            }
            _ => Err("不支持的远程撤销动作".to_string()),
        }
    }

    pub(super) fn refresh_open_sftp_tabs_for_host(&mut self, host_id: Option<&str>, is_remote: bool, cx: &mut Context<Self>) {
        let matching_tabs: Vec<usize> = self
            .tabs
            .iter()
            .filter_map(|t| {
                if let TabBody::Sftp(ref s) = t.body {
                    if !is_remote || s.host_id.as_deref() == host_id {
                        return Some(t.id);
                    }
                }
                None
            })
            .collect();
        for tid in matching_tabs {
            if is_remote {
                self.sftp_refresh_remote(tid, cx);
            } else if let Some(s) = self.sftp_state_mut(tid) {
                s.local_entries = list_local_dir(&s.local_dir);
            }
        }
    }

    pub(crate) fn undo_global_sftp_log(&mut self, op_id: u64, cx: &mut Context<Self>) {
        let Some((host_id_opt, action)) = self
            .global_sftp_logs
            .iter()
            .find(|r| r.id == op_id && !r.undone)
            .and_then(|r| r.undo_action.clone().map(|a| (r.host_id.clone(), a)))
        else {
            self.push_toast(ToastLevel::Info, "无法撤销", "该记录已撤销或不支持撤销", cx);
            return;
        };

        if !action.is_remote() {
            match Self::run_local_undo_entry(&action) {
                Ok(desc) => {
                    if let Some(rec) = self.global_sftp_logs.iter_mut().find(|r| r.id == op_id) {
                        rec.undone = true;
                    }
                    self.refresh_open_sftp_tabs_for_host(None, false, cx);
                    self.sftp_record_global_only(host_id_opt, "撤销(本地)", desc.clone(), true, None);
                    self.push_toast(ToastLevel::Success, "已撤销本地操作", desc, cx);
                }
                Err(emsg) => {
                    self.sftp_record_global_only(
                        host_id_opt,
                        "撤销(本地)",
                        format!("撤销失败: {emsg}"),
                        false,
                        None,
                    );
                    self.push_toast(ToastLevel::Error, "撤销本地操作失败", emsg, cx);
                }
            }
            cx.notify();
            return;
        }

        let Some(host_id) = host_id_opt else {
            self.push_toast(ToastLevel::Error, "撤销失败", "缺少远程主机信息", cx);
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            self.push_toast(ToastLevel::Error, "撤销失败", "未找到对应的 SSH 主机配置", cx);
            return;
        };
        let host_id_c = host_id.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { Self::run_remote_undo_entry(&host, &action) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(desc) => {
                    if let Some(rec) = this.global_sftp_logs.iter_mut().find(|r| r.id == op_id) {
                        rec.undone = true;
                    }
                    this.refresh_open_sftp_tabs_for_host(Some(&host_id_c), true, cx);
                    this.sftp_record_global_only(
                        Some(host_id_c.clone()),
                        "撤销(远程)",
                        desc.clone(),
                        true,
                        None,
                    );
                    this.push_toast(ToastLevel::Success, "已撤销远程操作", desc, cx);
                    cx.notify();
                }
                Err(emsg) => {
                    this.sftp_record_global_only(
                        Some(host_id_c.clone()),
                        "撤销(远程)",
                        format!("撤销失败: {emsg}"),
                        false,
                        None,
                    );
                    this.push_toast(ToastLevel::Error, "撤销远程操作失败", emsg, cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_undo_last(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some((host_id_opt, action)) = self
            .sftp_state_mut(tab_id)
            .map(|s| (s.host_id.clone(), s.undo_stack.pop()))
        else {
            return;
        };
        let Some(action) = action else {
            self.push_toast(ToastLevel::Info, "无操作可撤销", "当前没有可撤销的 SFTP 操作", cx);
            return;
        };
        if !action.is_remote() {
            match Self::run_local_undo_entry(&action) {
                Ok(cmd) => {
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        s.local_entries = list_local_dir(&s.local_dir);
                        s.status = format!("已撤销本地操作: {cmd}");
                    }
                    self.sftp_record_op(tab_id, "撤销(本地)", cmd.clone(), true);
                    self.push_toast(ToastLevel::Success, "已撤销本地操作", cmd, cx);
                }
                Err(emsg) => {
                    self.sftp_record_op(tab_id, "撤销(本地)", format!("撤销失败 ({emsg})"), false);
                    self.push_toast(ToastLevel::Error, "撤销本地操作失败", emsg, cx);
                }
            }
            cx.notify();
            return;
        }
        let Some(host_id) = host_id_opt else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { Self::run_remote_undo_entry(&host, &action) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(desc) => {
                    this.sftp_record_op(tab_id, "撤销(远程)", desc.clone(), true);
                    this.push_toast(ToastLevel::Success, "已撤销操作", desc, cx);
                    this.sftp_refresh_remote(tab_id, cx);
                }
                Err(emsg) => {
                    this.sftp_record_op(tab_id, "撤销(远程)", format!("撤销失败 ({emsg})"), false);
                    this.push_toast(ToastLevel::Error, "撤销失败", emsg, cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_open_terminal_at(
        &mut self,
        tab_id: usize,
        dir: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Some(host_id)) = self.sftp_state(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        self.open_ssh_tab(host, window, cx);
        let cmd = format!("cd '{}'\n", dir.replace('\'', "'\\''"));
        if let Some(active_id) = self.active_tab_id {
            if let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) {
                if let TabBody::Terminal { view, .. } = &tab.body {
                    let v = view.clone();
                    cx.spawn(async move |_this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(900))
                            .await;
                        let _ = v.update(cx, |term, _cx| {
                            term.send_text(&cmd);
                        });
                    })
                    .detach();
                }
            }
        }
    }
}
