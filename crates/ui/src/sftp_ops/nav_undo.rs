//! SFTP 地址栏导航、本地/远程撤销回滚、哈希工具探测与终端联动打开。

use super::*;

impl OxTermisWorkspace {
    #[allow(dead_code)]
    pub(crate) fn sftp_check_hash_tool_once(&mut self, host_id: &str, cx: &mut Context<Self>) {
        if !self.settings.sftp.verify_upload_sha256 || self.sftp_hash_checked_hosts.contains(host_id) {
            return;
        }
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else { return };
        self.sftp_hash_checked_hosts.insert(host_id.to_string());
        cx.spawn(async move |this, cx| {
            let check_host = host.clone();
            let available = cx.background_executor().spawn(async move {
                sftp_remote_sha256_tool_available(&check_host)
            }).await;
            match available {
                Ok(true) => return,
                Err(err) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_toast(ToastLevel::Warning, "无法检测 SHA-256 工具", format!("{err:#}"), cx);
                    });
                    return;
                }
                Ok(false) => {}
            }
            let mut install_failed = false;
            let mut message = format!("{}：远端没有 SHA-256 工具。可尝试安装 coreutils（需要 root 或免密 sudo），或允许上传设置中选择的临时程序。关闭提示后不再询问；开启校验的上传若无法校验会标记失败，已上传文件会保留。", host.name);
            loop {
                let decision = Arc::new(std::sync::atomic::AtomicU8::new(0));
                // Serialize prompts without replacing another modal. Stop if all host tabs close.
                loop {
                    let state = this.read_with(cx, |this, _| (
                        this.tabs.iter().any(|t| matches!(&t.body, TabBody::Sftp(s) if s.host_id.as_deref() == Some(host.id.as_str()))),
                        matches!(this.modal, ActiveModal::None),
                    ));
                    match state {
                        Ok((true, true)) => break,
                        Ok((false, _)) | Err(_) => return,
                        _ => cx.background_executor().timer(std::time::Duration::from_millis(120)).await,
                    }
                }
                if this.update(cx, |this, cx| {
                    this.modal = ActiveModal::SftpHashToolConfirm {
                        decision: decision.clone(), message: message.clone(), install_failed,
                    };
                    cx.notify();
                }).is_err() { return; }
                while decision.load(Ordering::Acquire) == 0 {
                    cx.background_executor().timer(std::time::Duration::from_millis(120)).await;
                    let still_open = this.read_with(cx, |this, _| {
                        matches!(&this.modal, ActiveModal::SftpHashToolConfirm { decision: d, .. } if Arc::ptr_eq(d, &decision))
                    });
                    if !matches!(still_open, Ok(true)) && decision.load(Ordering::Acquire) == 0 { return; }
                }
                match decision.load(Ordering::Acquire) {
                    1 => {
                        let install_host = host.clone();
                        let result = cx.background_executor().spawn(async move {
                            sftp_install_remote_sha256_tool(&install_host)?;
                            if !sftp_remote_sha256_tool_available(&install_host)? {
                                anyhow::bail!("安装后仍未找到 SHA-256 工具");
                            }
                            Ok::<(), anyhow::Error>(())
                        }).await;
                        match result {
                            Ok(()) => {
                                let _ = this.update(cx, |this, cx| this.push_toast(ToastLevel::Success, "SHA-256 工具已就绪", "后续上传会按设置校验", cx));
                                return;
                            }
                            Err(err) => {
                                install_failed = true;
                                message = format!("{}：安装失败：{err:#}。可以允许上传设置中选择的 sha256sum 兼容程序。请确保其来源可信且适配远端系统和 CPU；程序仅用于本次应用运行中的校验，每批完成后删除。", host.name);
                            }
                        }
                    }
                    3 => {
                        let helper = this.read_with(cx, |this, _| PathBuf::from(&this.settings.sftp.sha256_helper_path));
                        let Ok(helper) = helper else { return; };
                        let test_path = helper.clone();
                        let test_host = host.clone();
                        let result = cx.background_executor().spawn(async move {
                            let mut tool = TemporarySha256Tool::upload(&test_host, &test_path)?;
                            tool.cleanup()
                        }).await;
                        let _ = this.update(cx, |this, cx| match result {
                            Ok(()) => {
                                this.sftp_hash_helpers.insert(host.id.clone(), helper);
                                this.push_toast(ToastLevel::Success, "临时 SHA-256 程序已授权", "试运行完成并已删除，后续每批校验会临时上传并清理", cx);
                            }
                            Err(err) => this.push_toast(ToastLevel::Warning, "临时 SHA-256 程序不可用", format!("{err:#}"), cx),
                        });
                        return;
                    }
                    _ => return,
                }
            }
        }).detach();
    }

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
        host: &oxtermis_core::SshHostEntry,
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
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let remote_tmp = format!("/tmp/hs_restore_{ts}.tar.gz");
                sftp_upload_file(host, backup_path, &remote_tmp)
                    .map_err(|e| format!("上传备份包失败: {e:#}"))?;
                let extract_res = sftp_extract_archive(host, &remote_tmp, "/")
                    .map_err(|e| format!("解压恢复备份失败: {e:#}"));
                let _ = sftp_remove(host, &remote_tmp, false);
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
