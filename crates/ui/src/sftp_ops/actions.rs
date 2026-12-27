//! 工作区 SFTP 页签打开、新建文件/目录、在线文件编辑器与剪贴板复制粘贴逻辑。

use super::*;
use crate::icons::ICON_FOLDER;
use crate::text_input::TextInput;
use crate::toast::ToastLevel;
use crate::workspace::*;
use gpui::{AppContext, Context};
use oxtermis_core::t;
use oxtermis_ssh::sftp_write_file;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;


impl OxTermisWorkspace {
    pub(crate) fn open_sftp_tab(&mut self, host_id: Option<String>, cx: &mut Context<Self>) {
        self.open_sftp_tab_with_dirs(host_id, None, None, cx);
    }

    pub(crate) fn open_sftp_tab_at(
        &mut self,
        host_id: Option<String>,
        remote_dir_override: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_sftp_tab_with_dirs(host_id, None, remote_dir_override, cx);
    }

    pub(crate) fn open_sftp_tab_with_dirs(
        &mut self,
        host_id: Option<String>,
        local_dir_override: Option<String>,
        remote_dir_override: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if !self.sftp_only && !self.is_plugin_enabled("sftp") {
            self.push_toast(
                ToastLevel::Warning,
                "SFTP 文件管理插件已停用",
                "请在「插件管理」中启用「SFTP 文件管理器」（及前置 SSH 插件）",
                cx,
            );
            cx.notify();
            return;
        }
        let resolved_host = host_id
            .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));

        // Normalize optional remote_dir_override (expand ~ using host username)
        let resolved_override = remote_dir_override.and_then(|raw| {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return None;
            }
            let uname = resolved_host
                .as_deref()
                .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
                .map(|h| h.username.as_str())
                .unwrap_or("root");
            let home = if uname == "root" {
                "/root".to_string()
            } else {
                format!("/home/{uname}")
            };
            let expanded = if trimmed == "~" {
                home
            } else if let Some(rest) = trimmed.strip_prefix("~/") {
                format!("{home}/{rest}")
            } else if trimmed.starts_with('/') {
                trimmed.to_string()
            } else {
                return None;
            };
            Some(expanded)
        });

        // Respect "允许同一主机打开多个 SFTP 浏览器" setting:
        // when disabled, reuse the existing SFTP tab for the same host.
        if !self.settings.sftp_allow_multiple {
            if let Some(existing_id) = self.tabs.iter().find_map(|t| match &t.body {
                TabBody::Sftp(state) if state.host_id == resolved_host => Some(t.id),
                _ => None,
            }) {
                self.active_tab_id = Some(existing_id);
                if let Some(p) = self.panes.iter_mut().find(|p| p.tab_ids.contains(&existing_id)) {
                    p.active_tab_id = Some(existing_id);
                    self.active_pane_id = p.id;
                }
                if let Some(target_dir) = resolved_override {
                    if let Some(state) = self.sftp_state_mut(existing_id) {
                        if state.remote_dir != target_dir {
                            state.remote_history.truncate(state.remote_history_idx + 1);
                            state.remote_history.push(target_dir.clone());
                            state.remote_history_idx = state.remote_history.len() - 1;
                            state.remote_dir = target_dir.clone();
                        }
                        state
                            .remote_bc_scroll
                            .set_offset(gpui::point(gpui::px(-100_000.0), gpui::px(0.0)));
                        let r_input = state.remote_path_input.clone();
                        r_input.update(cx, |inp, cx| inp.set_value(target_dir, cx));
                    }
                    self.sftp_refresh_remote(existing_id, cx);
                } else {
                    cx.notify();
                }
                return;
            }
        }

        let host_label = resolved_host
            .as_deref()
            .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
            .map(|h| format!("SFTP · {}", h.name))
            .unwrap_or_else(|| t(self.settings.locale, "SFTP File Manager").to_string());

        let home_dir = if let Some(ov_local) = local_dir_override
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
        {
            ov_local
        } else {
            let cfg_local = self.settings.sftp.default_local_dir.trim();
            if !cfg_local.is_empty() {
                let candidate = if let Some(rest) = cfg_local
                    .strip_prefix("~/")
                    .or_else(|| cfg_local.strip_prefix("~\\"))
                {
                    dirs::home_dir()
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join(rest)
                } else {
                    PathBuf::from(cfg_local)
                };
                if candidate.is_dir() {
                    candidate
                } else {
                    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
                }
            } else {
                dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
            }
        };
        let initial_remote_dir = if let Some(ov) = resolved_override {
            ov
        } else {
            let cfg_remote = self.settings.sftp.default_remote_dir.trim();
            if cfg_remote.is_empty() {
                "/".to_string()
            } else if cfg_remote.starts_with('/') {
                cfg_remote.to_string()
            } else {
                format!("/{cfg_remote}")
            }
        };
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;

        let filter_input = cx.new(|cx| TextInput::new("筛选 (Ctrl+F)", cx).with_compact_height(22.0));
        let mkdir_input = cx.new(|cx| TextInput::new("新目录名...", cx));
        let new_file_input = cx.new(|cx| TextInput::new("新文件名...", cx));
        let local_mkdir_input = cx.new(|cx| TextInput::new("新本地目录名...", cx));
        let preview_edit_input = cx.new(|cx| TextInput::new("文件内容...", cx));
        let home_str = home_dir.display().to_string();
        let local_path_input = cx.new(|cx| {
            TextInput::new("本地路径...", cx)
                .with_value(home_str)
                .with_select_all_on_focus()
        });
        let init_remote_for_input = initial_remote_dir.clone();
        let remote_path_input = cx.new(|cx| {
            TextInput::new("远程路径...", cx)
                .with_value(init_remote_for_input)
                .with_select_all_on_focus()
        });
        let sync_exclude_input = cx.new(|cx| TextInput::new("排除规则（用逗号分隔）", cx));
        let focus_handle = cx.focus_handle();
        let host_accent = resolved_host
            .as_deref()
            .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
            .map(|h| parse_hex_color(&h.color, 0x0284c7));

        let initial_drives = if cfg!(windows) {
            vec!["C:\\".to_string()]
        } else {
            vec!["/".to_string()]
        };
        let bg_home_dir = home_dir.clone();
        let state = SftpState {
            host_id: resolved_host.clone(),
            local_dir: home_dir.clone(),
            local_entries: Vec::new(),
            local_history: vec![home_dir],
            local_history_idx: 0,
            selected_local: None,
            local_sort: (SftpSortField::Name, true),
            drives: initial_drives,
            remote_dir: initial_remote_dir.clone(),
            remote_entries: Vec::new(),
            remote_history: vec![initial_remote_dir],
            remote_history_idx: 0,
            selected_remote: None,
            remote_sort: (SftpSortField::Name, true),
            search_open: false,
            mkdir_open: false,
            new_file_open: false,
            local_mkdir_open: false,
            sync_panel_open: false,
            show_hidden: true,
            transfer_log_open: false,
            transfer_log: Vec::new(),
            filter_input,
            mkdir_input,
            new_file_input,
            local_mkdir_input,
            preview_file: None,
            preview_is_local: false,
            preview_editing: false,
            preview_edit_input,
            inline_rename_local: None,
            inline_rename_remote: None,
            last_local_click: None,
            pending_rename_local: None,
            pending_rename_remote: None,
            last_remote_click: None,
            clipboard: None,
            focus_handle,
            local_scroll: gpui::ScrollHandle::new(),
            remote_scroll: gpui::ScrollHandle::new(),
            local_bc_scroll: gpui::ScrollHandle::new(),
            remote_bc_scroll: gpui::ScrollHandle::new(),
            local_loading: true,
            remote_loading: false,
            remote_only: false,
            local_path_input,
            remote_path_input,
            local_addr_editing: false,
            remote_addr_editing: false,
            filter_case_sensitive: false,
            filter_regex: false,
            bottom_drawer: None,
            open_drawer_tabs: Vec::new(),
            op_logs: Vec::new(),
            active_pane_is_remote: false,
            sync_direction: 0,
            sync_exclude_input,
            transfer_history: Vec::new(),
            transfer_filter: 0,
            bookmark_filter_local: false,
            bookmark_outlined_local: None,
            bookmark_outlined_remote: None,
            undo_stack: Vec::new(),
            selected_local_set: HashSet::new(),
            selected_remote_set: HashSet::new(),
            remote_col_widths: [0.42, 0.16, 0.12, 0.20, 0.10],
            local_col_widths: [0.60, 0.16, 0.24],
            drag_hover_target: None,
            active_transfer: None,
            status: "就绪".into(),
        };

        let init_l_bc = state.local_bc_scroll.clone();
        let init_r_bc = state.remote_bc_scroll.clone();
        self.tabs.push(WorkspaceTab {
            id: tab_id,
            title: host_label.into(),
            kind: SessionKind::Sftp,
            icon_path: ICON_FOLDER,
            accent_override: host_accent,
            body: TabBody::Sftp(state),
        });
        self.register_tab_in_pane(self.active_pane_id, tab_id);
        self.scroll_tabs_to_end(cx);
        Self::scroll_sftp_bc_to_end(init_l_bc, cx);
        Self::scroll_sftp_bc_to_end(init_r_bc, cx);
        self.snapshot_open_sessions();

        // Load local directory listing & drives (including WSL roots) off the UI thread so opening SFTP is instant.
        cx.spawn(async move |this, cx| {
            let (entries, drives) = cx
                .background_executor()
                .spawn(async move {
                    let entries = list_local_dir(&bg_home_dir);
                    let drives = detect_local_drives();
                    (entries, drives)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.local_entries = entries;
                    s.drives = drives;
                    s.local_loading = false;
                }
                cx.notify();
            });
        })
        .detach();

        if resolved_host.is_some() {
            self.sftp_refresh_remote(tab_id, cx);
        } else {
            cx.notify();
        }
    }

    pub(crate) fn sftp_state(&self, tab_id: usize) -> Option<&SftpState> {
        self.tabs.iter().find_map(|t| {
            if t.id == tab_id {
                if let TabBody::Sftp(ref s) = t.body {
                    return Some(s);
                }
            }
            None
        })
    }

    #[allow(dead_code)]
    pub(crate) fn sftp_create_remote_file(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let Some(host_id) = state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let name = state.new_file_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let remote_dir = state.remote_dir.clone();
        let target_path = if remote_dir == "/" {
            format!("/{name}")
        } else {
            format!("{}/{name}", remote_dir.trim_end_matches('/'))
        };
        let new_file_input = state.new_file_input.clone();
        new_file_input.update(cx, |inp, cx| inp.set_value("", cx));
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.new_file_open = false;
            s.status = format!("正在创建文件 {name}...");
        }
        cx.notify();

        let target_path_log = target_path.clone();
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            let res = bg
                .spawn(async move {
                    sftp_write_file(&host, &target_path, &[]).map_err(|e| format!("{e:#}"))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let toast_res = match res {
                    Ok(()) => {
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("已创建文件: {name}");
                            s.transfer_log.insert(0, format!("[新建] {target_path_log}"));
                        }
                        Ok(format!("已创建远程文件 {name}"))
                    }
                    Err(e) => {
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("创建失败: {e}");
                            s.transfer_log.insert(0, format!("[错误] 新建 {name}: {e}"));
                        }
                        Err(e)
                    }
                };
                match toast_res {
                    Ok(msg) => this.push_toast(ToastLevel::Success, "创建文件成功", msg, cx),
                    Err(e) => this.push_toast(ToastLevel::Error, "创建文件失败", e, cx),
                }
                this.sftp_refresh_remote(tab_id, cx);
            });
        })
        .detach();
    }

    #[allow(dead_code)]
    pub(crate) fn sftp_create_local_dir(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let name = state.local_mkdir_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let target = state.local_dir.join(&name);
        let input = state.local_mkdir_input.clone();
        input.update(cx, |inp, cx| inp.set_value("", cx));
        let mut toast_err: Option<String> = None;
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.local_mkdir_open = false;
            match fs::create_dir_all(&target) {
                Ok(()) => {
                    s.local_entries = list_local_dir(&s.local_dir);
                    s.status = format!("已创建本地目录: {name}");
                    s.undo_stack.push(SftpUndoEntry::MkdirLocal {
                        path: target.clone(),
                    });
                }
                Err(e) => {
                    s.status = format!("创建本地目录失败: {e}");
                    toast_err = Some(format!("{e}"));
                }
            }
        }
        if let Some(err) = toast_err {
            self.sftp_record_op(tab_id, "本地新建目录", format!("{}: {err}", target.display()), false);
            self.push_toast(ToastLevel::Error, "创建本地目录失败", err, cx);
        } else {
            self.sftp_record_op_with_undo(
                tab_id,
                "本地新建目录",
                target.display().to_string(),
                true,
                Some(SftpUndoEntry::MkdirLocal { path: target.clone() }),
            );
            self.push_toast(ToastLevel::Success, "创建目录成功", format!("已创建本地目录 {name}"), cx);
        }
        cx.notify();
    }

    pub(crate) fn is_likely_binary(bytes: &[u8]) -> bool {
        let sample = &bytes[..bytes.len().min(4096)];
        if sample.is_empty() {
            return false;
        }
        if sample.contains(&0) {
            return true;
        }
        let ctrl_count = sample
            .iter()
            .filter(|&&b| b < 0x09 || (b > 0x0d && b < 0x20))
            .count();
        ctrl_count * 5 > sample.len()
    }

    pub(crate) fn sftp_open_local_file_editor(
        &mut self,
        tab_id: usize,
        local_path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let path_str = local_path.display().to_string();
        match fs::read(&local_path) {
            Ok(bytes) => {
                if Self::is_likely_binary(&bytes) {
                    self.push_toast(
                        ToastLevel::Warning,
                        "不支持直接编辑二进制文件",
                        format!("{path_str} ({} B) 为二进制文件，无法以文本方式打开", bytes.len()),
                        cx,
                    );
                    cx.notify();
                    return;
                }
                let raw = if bytes.len() > 512 * 1024 {
                    format!(
                        "{}\n\n... [文件过大，仅加载前 512 KB，共 {} B]",
                        String::from_utf8_lossy(&bytes[..512 * 1024]),
                        bytes.len()
                    )
                } else {
                    String::from_utf8_lossy(&bytes).into_owned()
                };
                let text = raw.replace('\0', "");
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.status = format!("编辑本地文件: {path_str} ({} B)", bytes.len());
                }
                self.open_sftp_file_editor_modal(tab_id, path_str, true, text, cx);
            }
            Err(e) => {
                self.push_toast(
                    ToastLevel::Error,
                    "无法读取本地文件",
                    format!("{path_str}: {e}"),
                    cx,
                );
            }
        }
        cx.notify();
    }

    pub(crate) fn sftp_save_preview_file(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let Some((file_path, _)) = state.preview_file.clone() else {
            return;
        };
        let is_local = state.preview_is_local;
        let new_content = state.preview_edit_input.read(cx).value().to_string();
        if is_local {
            match fs::write(&file_path, new_content.as_bytes()) {
                Ok(()) => {
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        s.preview_file = Some((file_path.clone(), new_content));
                        s.local_entries = list_local_dir(&s.local_dir);
                        s.status = format!("已保存本地文件: {file_path}");
                    }
                    self.sftp_record_op(tab_id, "编辑本地文件", file_path.clone(), true);
                    self.push_toast(ToastLevel::Success, "保存成功", format!("已保存 {file_path}"), cx);
                }
                Err(e) => {
                    self.sftp_record_op(tab_id, "编辑本地文件", format!("{file_path}: {e}"), false);
                    self.push_toast(ToastLevel::Error, "保存本地文件失败", format!("{file_path}: {e}"), cx);
                }
            }
            cx.notify();
            return;
        }
        let remote_path = file_path;
        let Some(host_id) = state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let bytes = new_content.as_bytes().to_vec();
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.status = format!("正在保存 {remote_path}...");
        }
        cx.notify();

        let bg = cx.background_executor().clone();
        let rpath_ret = remote_path.clone();
        let content_ret = new_content.clone();
        cx.spawn(async move |this, cx| {
            let res = bg
                .spawn(async move {
                    sftp_write_file(&host, &remote_path, &bytes).map_err(|e| format!("{e:#}"))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let mut err_msg: Option<String> = None;
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    match res {
                        Ok(()) => {
                            s.preview_file = Some((rpath_ret.clone(), content_ret));
                            s.preview_editing = false;
                            s.status = format!("已保存到远程: {rpath_ret}");
                            s.transfer_log.insert(0, format!("[保存] {rpath_ret}"));
                        }
                        Err(e) => {
                            s.status = format!("保存失败: {e}");
                            s.transfer_log.insert(0, format!("[错误] 保存 {rpath_ret}: {e}"));
                            err_msg = Some(e);
                        }
                    }
                }
                if let Some(e) = err_msg {
                    this.push_toast(ToastLevel::Error, "保存远程文件失败", e, cx);
                } else {
                    this.push_toast(ToastLevel::Success, "保存成功", format!("已保存 {rpath_ret}"), cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn sftp_copy_selected(&mut self, tab_id: usize, is_cut: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.sftp_state_mut(tab_id) {
            let prefer_remote = s.active_pane_is_remote;
            let has_remote = !s.selected_remote_set.is_empty() || s.selected_remote.is_some();
            let has_local = !s.selected_local_set.is_empty() || s.selected_local.is_some();

            let use_remote = if prefer_remote {
                has_remote
            } else if !has_local {
                has_remote
            } else {
                false
            };

            let act_word = if is_cut { "剪切" } else { "复制" };
            if use_remote {
                let mut items: Vec<(String, String)> = Vec::new();
                if !s.selected_remote_set.is_empty() {
                    for e in &s.remote_entries {
                        if s.selected_remote_set.contains(&e.path) {
                            items.push((e.path.clone(), e.name.clone()));
                        }
                    }
                    if items.is_empty() {
                        for p in &s.selected_remote_set {
                            let name = p.rsplit('/').next().unwrap_or(p).to_string();
                            items.push((p.clone(), name));
                        }
                    }
                } else if let Some(rpath) = s.selected_remote.clone() {
                    let name = rpath.rsplit('/').next().unwrap_or(&rpath).to_string();
                    items.push((rpath, name));
                }
                if !items.is_empty() {
                    let label = if items.len() == 1 {
                        items[0].1.clone()
                    } else {
                        format!("{} 个项目", items.len())
                    };
                    s.clipboard = Some(SftpClipboardItem {
                        is_remote: true,
                        items,
                        is_cut,
                    });
                    s.status = format!("已{act_word}: {label} (远程)");
                }
            } else if has_local {
                let mut items: Vec<(String, String)> = Vec::new();
                if !s.selected_local_set.is_empty() {
                    for e in &s.local_entries {
                        if s.selected_local_set.contains(&e.path) {
                            items.push((e.path.to_string_lossy().to_string(), e.name.clone()));
                        }
                    }
                    if items.is_empty() {
                        for p in &s.selected_local_set {
                            let name = p
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            items.push((p.to_string_lossy().to_string(), name));
                        }
                    }
                } else if let Some(lpath) = s.selected_local.clone() {
                    let name = lpath
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    items.push((lpath.to_string_lossy().to_string(), name));
                }
                if !items.is_empty() {
                    let label = if items.len() == 1 {
                        items[0].1.clone()
                    } else {
                        format!("{} 个项目", items.len())
                    };
                    s.clipboard = Some(SftpClipboardItem {
                        is_remote: false,
                        items,
                        is_cut,
                    });
                    s.status = format!("已{act_word}: {label} (本地)");
                }
            } else {
                s.status = "请先选中一个文件".into();
            }
        }
        cx.notify();
    }

    pub(crate) fn sftp_paste_from_toolbar(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let Some(clip) = state.clipboard.as_ref() else {
            return;
        };
        let target_is_remote = state.active_pane_is_remote;
        if clip.is_cut && clip.is_remote != target_is_remote {
            self.push_toast(
                ToastLevel::Warning,
                "不支持跨窗格剪切",
                "跨窗格仅支持复制粘贴（上传或下载），请使用复制后再粘贴",
                cx,
            );
            cx.notify();
            return;
        }
        let has_selection = if target_is_remote {
            !state.selected_remote_set.is_empty() || state.selected_remote.is_some()
        } else {
            !state.selected_local_set.is_empty() || state.selected_local.is_some()
        };
        if !has_selection {
            self.push_toast(
                ToastLevel::Warning,
                "请先选择目标位置",
                "请先选中目标文件夹（粘贴进该文件夹）或目标文件（粘贴到该文件所在目录）",
                cx,
            );
            cx.notify();
            return;
        }
        self.sftp_paste(tab_id, cx);
    }

    /// Auto-save & close any active transient SFTP inputs (inline rename, address bar edit, filter input)
    /// when focus moves away.
    pub(crate) fn close_sftp_transient_inputs(
        &mut self,
        tab_id: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let (mut changed, _) = self.commit_any_sftp_inline_rename(tab_id, cx);
        let (local_ed, remote_ed, search_open) = self
            .sftp_state(tab_id)
            .map(|s| (s.local_addr_editing, s.remote_addr_editing, s.search_open))
            .unwrap_or((false, false, false));
        if local_ed {
            self.sftp_navigate_local_input(tab_id, cx);
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.local_addr_editing = false;
            }
            changed = true;
        }
        if remote_ed {
            self.sftp_navigate_remote_input(tab_id, cx);
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.remote_addr_editing = false;
            }
            changed = true;
        }
        if search_open {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.search_open = false;
            }
            changed = true;
        }
        changed
    }

    pub(crate) fn sftp_paste(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let Some(clip) = state.clipboard.clone() else {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.status = "剪贴板为空".into();
            }
            cx.notify();
            return;
        };
        if clip.items.is_empty() {
            return;
        }
        let target_is_remote = state.active_pane_is_remote;

        // Cross-pane cut is forbidden; only cross-pane copy (upload/download) is allowed
        if clip.is_cut && clip.is_remote != target_is_remote {
            self.push_toast(
                ToastLevel::Warning,
                "不支持跨窗格剪切",
                "跨窗格仅支持复制粘贴（上传或下载），请使用复制后再粘贴",
                cx,
            );
            cx.notify();
            return;
        }

        if target_is_remote {
            // Determine target remote directory:
            // - single selected item is a folder -> paste into that folder
            // - nothing selected, file selected, or multi-selected -> paste into current remote_dir
            let target_remote_dir = if state.selected_remote_set.len() == 1 {
                state
                    .selected_remote_set
                    .iter()
                    .next()
                    .and_then(|sel| {
                        state
                            .remote_entries
                            .iter()
                            .find(|e| e.path == *sel && e.is_dir)
                            .map(|e| e.path.clone())
                    })
                    .unwrap_or_else(|| state.remote_dir.clone())
            } else {
                state.remote_dir.clone()
            };

            if !clip.is_remote {
                // Local -> Remote batch upload into target_remote_dir
                let upload_items: Vec<(PathBuf, String, u64)> = clip
                    .items
                    .iter()
                    .map(|(p, name)| {
                        let pb = PathBuf::from(p);
                        let sz = fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
                        (pb, name.clone(), sz)
                    })
                    .collect();
                self.sftp_queue_local_paths_upload(tab_id, target_remote_dir, upload_items, cx);
                return;
            }

            // Remote -> Remote batch copy or move via unified conflict + transfer modal pipeline
            let base = target_remote_dir.trim_end_matches('/');
            let pending: Vec<PendingTransferItem> = clip
                .items
                .iter()
                .filter_map(|(src, name)| {
                    if src == &target_remote_dir {
                        return None;
                    }
                    let dst = if base.is_empty() {
                        format!("/{name}")
                    } else {
                        format!("{base}/{name}")
                    };
                    let sz = state
                        .remote_entries
                        .iter()
                        .find(|e| e.path == *src)
                        .map(|e| e.size)
                        .unwrap_or(0);
                    Some(PendingTransferItem {
                        name: name.clone(),
                        src_path: src.clone(),
                        dst_path: dst,
                        total_bytes: sz,
                    })
                })
                .collect();
            let dir = if clip.is_cut {
                SftpTransferDirection::RemoteMove
            } else {
                SftpTransferDirection::RemoteCopy
            };
            self.sftp_queue_transfers(tab_id, dir, target_remote_dir, pending, cx);
        } else {
            // Target is Local:
            // - single selected item is a folder -> paste into that folder
            // - nothing selected, file selected, or multi-selected -> paste into current local_dir
            let target_local_dir = if state.selected_local_set.len() == 1 {
                state
                    .selected_local_set
                    .iter()
                    .next()
                    .filter(|p| p.is_dir())
                    .cloned()
                    .unwrap_or_else(|| state.local_dir.clone())
            } else {
                state.local_dir.clone()
            };

            if clip.is_remote {
                // Remote -> Local batch download
                let transfer_items: Vec<PendingTransferItem> = clip
                    .items
                    .iter()
                    .map(|(rpath, name)| {
                        let remote_size = state
                            .remote_entries
                            .iter()
                            .find(|e| e.path == *rpath)
                            .map(|e| e.size)
                            .unwrap_or(0);
                        PendingTransferItem {
                            name: name.clone(),
                            src_path: rpath.clone(),
                            dst_path: target_local_dir.join(name).display().to_string(),
                            total_bytes: remote_size,
                        }
                    })
                    .collect();
                self.sftp_queue_transfers(
                    tab_id,
                    SftpTransferDirection::Download,
                    target_local_dir.display().to_string(),
                    transfer_items,
                    cx,
                );
                return;
            }

            // Local -> Local batch copy or move via unified conflict + transfer modal pipeline
            let pending: Vec<PendingTransferItem> = clip
                .items
                .iter()
                .filter_map(|(src_str, name)| {
                    let src_path = PathBuf::from(src_str);
                    if src_path == target_local_dir {
                        return None;
                    }
                    let dst_path = target_local_dir.join(name);
                    let sz = fs::metadata(&src_path).map(|m| m.len()).unwrap_or(0);
                    Some(PendingTransferItem {
                        name: name.clone(),
                        src_path: src_str.clone(),
                        dst_path: dst_path.display().to_string(),
                        total_bytes: sz,
                    })
                })
                .collect();
            let dir = if clip.is_cut {
                SftpTransferDirection::LocalMove
            } else {
                SftpTransferDirection::LocalCopy
            };
            self.sftp_queue_transfers(
                tab_id,
                dir,
                target_local_dir.display().to_string(),
                pending,
                cx,
            );
        }
    }

    pub(crate) fn sftp_go_up(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        if let Some(s) = self.sftp_state_mut(tab_id) {
            let cur = s.remote_dir.trim_end_matches('/');
            let parent = match cur.rfind('/') {
                Some(0) | None => "/".to_string(),
                Some(i) => cur[..i].to_string(),
            };
            if parent != s.remote_dir {
                s.remote_history.truncate(s.remote_history_idx + 1);
                s.remote_history.push(parent.clone());
                s.remote_history_idx = s.remote_history.len().saturating_sub(1);
                s.remote_dir = parent;
                s.selected_remote = None;
                s.selected_remote_set.clear();
                self.sftp_refresh_remote(tab_id, cx);
                return;
            }
        }
        cx.notify();
    }

    /// 将主窗口中的 SFTP 标签页拆出到独立 `oxtermis-sftp` 窗口并关闭主窗口中的该标签页。
    pub(crate) fn detach_sftp_tab_to_standalone(
        &mut self,
        tab_id: usize,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let payload = crate::workspace::SftpTabHandoff {
            host_id: state.host_id.clone(),
            local_dir: state.local_dir.display().to_string(),
            remote_dir: state.remote_dir.clone(),
        };
        match crate::workspace::send_handoff_to_sftp(&payload) {
            Ok(()) => {
                self.close_tab(tab_id, window, cx);
                self.push_toast(
                    ToastLevel::Success,
                    "已拆出到独立 SFTP 窗口",
                    "标签页已转移至 OxTermis SFTP",
                    cx,
                );
            }
            Err(err) => {
                self.push_toast(ToastLevel::Error, "拆出 SFTP 标签页失败", err, cx);
            }
        }
        cx.notify();
    }

    /// 将独立 `oxtermis-sftp` 中的 SFTP 标签页移回 `OxTermis` 主窗口；若无剩余标签页则自动关闭独立窗口。
    pub(crate) fn dock_sftp_tab_to_main(
        &mut self,
        tab_id: usize,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let payload = crate::workspace::SftpTabHandoff {
            host_id: state.host_id.clone(),
            local_dir: state.local_dir.display().to_string(),
            remote_dir: state.remote_dir.clone(),
        };
        match crate::workspace::send_handoff_to_main(&payload) {
            Ok(()) => {
                self.close_tab(tab_id, window, cx);
                if self.sftp_only && self.tabs.is_empty() {
                    cx.quit();
                    return;
                }
                self.push_toast(
                    ToastLevel::Success,
                    "已移回 OxTermis 主窗口",
                    "标签页已转移至主程序",
                    cx,
                );
            }
            Err(err) => {
                self.push_toast(ToastLevel::Error, "移回主窗口失败", err, cx);
            }
        }
        cx.notify();
    }

}
