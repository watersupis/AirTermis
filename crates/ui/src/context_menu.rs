//! 全局浮动右键菜单状态模型、颜色圆点选择器与动作分发器。

use crate::icons::{
    ICON_ACTIVITY, ICON_ARCHIVE, ICON_BOOKMARK, ICON_CLIPBOARD, ICON_CLOCK, ICON_COPY, ICON_DOCKER,
    ICON_EDIT, ICON_FOLDER, ICON_HISTORY, ICON_LINK, ICON_NETWORK, ICON_PLAY, ICON_SCISSORS,
    ICON_SETTINGS, ICON_SYNC, ICON_TERMINAL, ICON_TRASH, icon,
};
use crate::workspace::{OxTermisWorkspace, parse_hex_color};

fn menu_icon_for(label: &str) -> Option<&'static str> {
    let l = label.trim();
    Some(match l {
        s if s.starts_with("上次连接") => ICON_CLOCK,
        s if s.starts_with("连接历史") => ICON_HISTORY,
        s if s.starts_with("连接") => ICON_PLAY,
        s if s.starts_with("在此处打开终端") => ICON_TERMINAL,
        s if s.starts_with("下载") || s.starts_with("上传") => ICON_SYNC,
        s if s.starts_with("剪切") => ICON_SCISSORS,
        s if s.starts_with("粘贴") => ICON_CLIPBOARD,
        s if s.starts_with("编辑") || s.starts_with("重命名") => ICON_EDIT,
        s if s.starts_with("复制 SSH") => ICON_TERMINAL,
        s if s.starts_with("复制相对路径") || s.starts_with("复制路径") => ICON_LINK,
        s if s.starts_with("复制") => ICON_COPY,
        s if s.starts_with("解压") || s.starts_with("压缩") => ICON_ARCHIVE,
        s if s.starts_with("收藏") => ICON_BOOKMARK,
        s if s.starts_with("SFTP") => ICON_FOLDER,
        s if s.starts_with("Docker") => ICON_DOCKER,
        s if s.starts_with("进程") => ICON_NETWORK,
        s if s.starts_with("删除") => ICON_TRASH,
        s if s.starts_with("属性") => ICON_SETTINGS,
        s if s.starts_with("在资源管理器") => ICON_FOLDER,
        s if s.starts_with("添加到主机监控") => ICON_ACTIVITY,
        _ => return None,
    })
}
use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, Pixels, Point,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use oxtermis_core::AppTheme;
use uuid::Uuid;

const MENU_COLORS: &[&str] = &[
    "#ef4444", "#f97316", "#d97706", "#059669", "#2563eb", "#0891b2", "#7c3aed", "#db2777",
];

#[derive(Clone)]
pub(crate) enum ContextAction {
    Noop,
    // Host actions
    OpenSshHost(String),
    OpenSftpHost(String),
    #[allow(dead_code)]
    AddMonitorHost(String),
    EditHost(String),
    DuplicateHost(String),
    SetHostColor(String, String),
    CopyText(String),
    #[allow(dead_code)]
    OpenLogs,
    ShowHostInfo(String),
    ShowHostHistory(String),
    DeleteHost(String),
    ExportHostsJson,
    ExportHostsCsv,
    ExportHostsSshConfig,
    ImportSshHosts,
    // Local shell actions
    OpenLocalShell(String, bool),
    EditLocalShell(String),
    ToggleHideLocalShell(String),
    // Tab actions
    CloseTab(usize),
    CloseOtherTabs(usize),
    CloseTabsRight(usize),
    CloseOtherPaneTabs(usize),
    SplitTabRight(usize),
    SplitTabDown(usize),
    MoveTabToPane(usize, usize),
    SetTabColor(usize, Option<u32>),
    DetachSftpTabToStandalone(usize),
    DockSftpTabToMain(usize),
    // SFTP actions
    SftpEnterOrPreview(usize, String, bool),
    SftpDownload(usize, String, String),
    #[allow(dead_code)]
    SftpUpload(usize, std::path::PathBuf),
    #[allow(dead_code)]
    SftpDelete(usize, String, bool),
    SftpRenamePrompt {
        tab_id: usize,
        is_remote: bool,
        old_path: String,
        current_name: String,
    },
    SftpRemotePropsPrompt(usize, oxtermis_ssh::RemoteFileEntry),
    SftpRevealLocal(std::path::PathBuf),
    #[allow(dead_code)]
    SftpLocalMkdirOpen(usize),
    #[allow(dead_code)]
    SftpDeleteLocal(usize, std::path::PathBuf, bool),
    SftpOpenTerminalAt(usize, String),
    #[allow(dead_code)]
    SftpOpenLocalTerminalAt(std::path::PathBuf),
    SftpOpenLocalTerminalWithProfile(String, std::path::PathBuf),
    Submenu(Vec<(String, ContextAction)>),
    SftpRefreshPane {
        tab_id: usize,
        is_remote: bool,
    },
    SftpRemoteMkdirOpen(usize),
    SftpRemoteNewFileOpen(usize),
    SftpEditRemote(usize, String),
    SftpCopySelected(usize, bool),
    SftpPasteHere(usize),
    SftpExtractRemote(usize, String, bool),
    SftpCompressRemote(usize, Vec<String>),
    SftpBookmarkDir(usize, String, bool),
    SftpBookmarkLocalDir(std::path::PathBuf, bool),
    SftpOpenLocalItem(usize, std::path::PathBuf, bool),
    SftpUploadBatch(usize, Vec<(std::path::PathBuf, String, u64)>),
    SftpDeleteConfirm(usize, bool, Vec<(String, bool)>),
    // Process & Port actions
    OpsInspectPid(u32),
    OpsInspectPort {
        pid: Option<u32>,
        proto: String,
        local_addr: String,
        port: String,
        program: String,
        pid_str: String,
        state: String,
    },
    OpsJumpToPid(u32),
    OpsKillPid(u32, bool),
    // Dynamic plugin slot contribution action
    RunPluginContribution {
        plugin_id: String,
        contribution_id: String,
        host_id: Option<String>,
    },
}

#[derive(Clone)]
pub(crate) struct ContextMenuItem {
    pub label: String,
    pub danger: bool,
    pub separator_before: bool,
    pub action: ContextAction,
}

#[derive(Clone)]
pub(crate) struct ContextMenuState {
    pub position: Point<Pixels>,
    pub items: Vec<ContextMenuItem>,
    pub color_picker_host_id: Option<String>,
    pub color_picker_tab_id: Option<usize>,
    pub hovered_submenu_idx: Option<usize>,
}

impl OxTermisWorkspace {
    /// 构建 SFTP 本地窗格右键菜单中的「在此处打开终端」悬停子菜单项。
    /// 仅在非独立 SFTP 模式且内置 `local-terminal` 插件启用时返回 `Some`。
    pub(crate) fn build_local_terminal_submenu_item(
        &self,
        dir: std::path::PathBuf,
        separator_before: bool,
    ) -> Option<ContextMenuItem> {
        if self.sftp_only || !self.is_plugin_enabled("local-terminal") {
            return None;
        }
        let mut sub_items: Vec<(String, ContextAction)> = Vec::new();
        for profile in &self.local_shells {
            if self.settings.hidden_local_shells.contains(&profile.id) {
                continue;
            }
            sub_items.push((
                profile.label.clone(),
                ContextAction::SftpOpenLocalTerminalWithProfile(profile.id.clone(), dir.clone()),
            ));
        }
        if sub_items.is_empty() {
            return None;
        }
        Some(ContextMenuItem {
            label: "在此处打开终端".into(),
            danger: false,
            separator_before,
            action: ContextAction::Submenu(sub_items),
        })
    }

    pub(crate) fn show_context_menu(
        &mut self,
        position: Point<Pixels>,
        items: Vec<ContextMenuItem>,
        cx: &mut Context<Self>,
    ) {
        self.context_menu = Some(ContextMenuState {
            position,
            items,
            color_picker_host_id: None,
            color_picker_tab_id: None,
            hovered_submenu_idx: None,
        });
        cx.notify();
    }

    pub(crate) fn show_host_context_menu(
        &mut self,
        position: Point<Pixels>,
        host_id: String,
        items: Vec<ContextMenuItem>,
        cx: &mut Context<Self>,
    ) {
        self.context_menu = Some(ContextMenuState {
            position,
            items,
            color_picker_host_id: Some(host_id),
            color_picker_tab_id: None,
            hovered_submenu_idx: None,
        });
        cx.notify();
    }

    pub(crate) fn show_tab_context_menu(
        &mut self,
        position: Point<Pixels>,
        tab_id: usize,
        items: Vec<ContextMenuItem>,
        cx: &mut Context<Self>,
    ) {
        self.context_menu = Some(ContextMenuState {
            position,
            items,
            color_picker_host_id: None,
            color_picker_tab_id: Some(tab_id),
            hovered_submenu_idx: None,
        });
        cx.notify();
    }

    pub(crate) fn execute_context_action(
        &mut self,
        action: ContextAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.context_menu = None;
        match action {
            ContextAction::Noop => {
                return;
            }
            ContextAction::ExportHostsJson => {
                self.export_hosts_as_json(cx);
            }
            ContextAction::ExportHostsCsv => {
                self.export_hosts_as_csv(cx);
            }
            ContextAction::ExportHostsSshConfig => {
                self.export_hosts_as_ssh_config(cx);
            }
            ContextAction::ImportSshHosts => {
                self.import_ssh_hosts_from_dialog(cx);
            }
            ContextAction::OpenSshHost(host_id) => {
                if let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() {
                    self.open_ssh_tab(host, window, cx);
                }
            }
            ContextAction::OpenSftpHost(host_id) => {
                self.open_sftp_tab(Some(host_id), cx);
            }
            ContextAction::AddMonitorHost(host_id) => {
                if !self.monitor_state.watched_host_ids.contains(&host_id) {
                    self.monitor_state.watched_host_ids.push(host_id);
                }
                self.open_singleton_tab(
                    crate::workspace::SessionKind::Monitor,
                    "Host Monitor",
                    crate::icons::ICON_ACTIVITY,
                    cx,
                );
                self.monitor_refresh_all(cx);
            }
            ContextAction::EditHost(host_id) => {
                if let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() {
                    self.open_host_form(Some(&host), window, cx);
                }
            }
            ContextAction::DuplicateHost(host_id) => {
                if let Some(mut host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() {
                    host.id = Uuid::new_v4().to_string();
                    host.name = format!("{} (副本)", host.name);
                    let _ = self.storage.upsert_host(&host);
                    self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
                    self.status_message = format!("已复制主机: {}", host.name).into();
                }
            }
            ContextAction::SetHostColor(host_id, hex) => {
                if let Some(mut host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() {
                    host.color = hex;
                    let _ = self.storage.upsert_host(&host);
                    self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
                    self.status_message = format!("已更新 {} 颜色标记", host.name).into();
                }
            }
            ContextAction::OpenLogs => {
                self.open_singleton_tab(
                    crate::workspace::SessionKind::Logs,
                    "系统日志",
                    crate::icons::ICON_LOGS,
                    cx,
                );
            }
            ContextAction::ShowHostInfo(host_id) => {
                self.load_cached_host_properties(&host_id);
                self.modal = crate::workspace::ActiveModal::HostProperties(host_id);
            }
            ContextAction::ShowHostHistory(host_id) => {
                self.modal = crate::workspace::ActiveModal::ConnectionHistory(Some(host_id));
            }
            ContextAction::CopyText(text) => {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(text.clone());
                    self.status_message = format!("已复制: {text}").into();
                }
            }
            ContextAction::DeleteHost(host_id) => {
                let _ = self.storage.delete_host(&host_id);
                self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
                self.status_message = "已删除主机".into();
            }
            ContextAction::OpenLocalShell(shell_id, as_split) => {
                if let Some(shell) = self
                    .local_shells
                    .iter()
                    .find(|s| s.id == shell_id)
                    .cloned()
                {
                    self.open_local_tab(shell, as_split, window, cx);
                }
            }
            ContextAction::EditLocalShell(shell_id) => {
                self.open_local_profile_form(Some(&shell_id), window, cx);
            }
            ContextAction::ToggleHideLocalShell(shell_id) => {
                if let Some(pos) = self
                    .settings
                    .hidden_local_shells
                    .iter()
                    .position(|id| id == &shell_id)
                {
                    self.settings.hidden_local_shells.remove(pos);
                } else {
                    self.settings.hidden_local_shells.push(shell_id);
                }
                self.persist_settings();
            }
            ContextAction::CloseTab(tab_id) => {
                self.close_tab(tab_id, window, cx);
            }
            ContextAction::CloseOtherTabs(pivot)
            | ContextAction::CloseTabsRight(pivot)
            | ContextAction::CloseOtherPaneTabs(pivot) => {
                use crate::workspace::{TabCloseScope, tab_close_targets};
                let scope = match action {
                    ContextAction::CloseOtherTabs(_) => TabCloseScope::Others,
                    ContextAction::CloseTabsRight(_) => TabCloseScope::Right,
                    _ => TabCloseScope::OtherPanes,
                };
                let ids = tab_close_targets(&self.panes, pivot, scope);
                for id in ids {
                    self.close_tab(id, window, cx);
                }
            }
            ContextAction::SplitTabRight(tab_id) => {
                self.split_pane_with_tab(tab_id, false, window, cx);
            }
            ContextAction::SplitTabDown(tab_id) => {
                self.split_pane_with_tab(tab_id, true, window, cx);
            }
            ContextAction::MoveTabToPane(tab_id, target_pane_id) => {
                self.move_tab_to_pane(tab_id, target_pane_id, window, cx);
            }
            ContextAction::SetTabColor(tab_id, color) => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    tab.accent_override = color;
                    self.status_message = "已更新标签颜色".into();
                }
            }
            ContextAction::DetachSftpTabToStandalone(tab_id) => {
                self.detach_sftp_tab_to_standalone(tab_id, window, cx);
            }
            ContextAction::DockSftpTabToMain(tab_id) => {
                self.dock_sftp_tab_to_main(tab_id, window, cx);
            }
            ContextAction::SftpEnterOrPreview(tab_id, rpath, is_dir) => {
                if is_dir {
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        if s.remote_dir != rpath {
                            s.remote_history.truncate(s.remote_history_idx + 1);
                            s.remote_history.push(rpath.clone());
                            s.remote_history_idx = s.remote_history.len().saturating_sub(1);
                            s.remote_dir = rpath.clone();
                            s.selected_remote = None;
                            s.selected_remote_set.clear();
                        }
                        let inp = s.remote_path_input.clone();
                        inp.update(cx, |i, cx| i.set_value(rpath, cx));
                    }
                    self.sftp_refresh_remote(tab_id, cx);
                } else {
                    self.sftp_preview_remote_file(tab_id, rpath, cx);
                }
            }
            ContextAction::SftpDownload(tab_id, rpath, name) => {
                self.sftp_download_remote_file(tab_id, rpath, name, cx);
            }
            ContextAction::SftpUpload(tab_id, local_path) => {
                self.sftp_upload_local_file(tab_id, local_path, cx);
            }
            ContextAction::SftpDelete(tab_id, rpath, is_dir) => {
                self.sftp_delete_remote(tab_id, rpath, is_dir, cx);
            }
            ContextAction::SftpRenamePrompt {
                tab_id,
                is_remote,
                old_path,
                current_name,
            } => {
                self.open_sftp_rename_modal(tab_id, is_remote, old_path, current_name, window, cx);
            }
            ContextAction::SftpRemotePropsPrompt(tab_id, entry) => {
                self.open_sftp_remote_props_modal(tab_id, entry, window, cx);
            }
            ContextAction::SftpRevealLocal(path) => {
                self.reveal_in_explorer(&path, cx);
            }
            ContextAction::SftpLocalMkdirOpen(tab_id) => {
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.local_mkdir_open = true;
                }
            }
            ContextAction::SftpDeleteLocal(tab_id, path, is_dir) => {
                self.sftp_delete_local(tab_id, path, is_dir, cx);
            }
            ContextAction::SftpOpenTerminalAt(tab_id, dir) => {
                self.sftp_open_terminal_at(tab_id, dir, window, cx);
            }
            ContextAction::SftpOpenLocalTerminalAt(dir) => {
                #[cfg(feature = "full")]
                {
                    if self.is_plugin_enabled("local-terminal") {
                        if let Some(profile) = self
                            .local_shells
                            .iter()
                            .find(|s| !s.id.starts_with("wsl"))
                            .or_else(|| self.local_shells.first())
                            .cloned()
                        {
                            self.open_local_tab_in_dir(profile, Some(dir), false, window, cx);
                        }
                    }
                }
                #[cfg(not(feature = "full"))]
                {
                    let _ = dir;
                }
            }
            ContextAction::SftpOpenLocalTerminalWithProfile(profile_id, dir) => {
                #[cfg(feature = "full")]
                {
                    if self.is_plugin_enabled("local-terminal") {
                        if let Some(profile) = self
                            .local_shells
                            .iter()
                            .find(|s| s.id == profile_id)
                            .cloned()
                        {
                            self.open_local_tab_in_dir(profile, Some(dir), false, window, cx);
                        }
                    }
                }
                #[cfg(not(feature = "full"))]
                {
                    let _ = (profile_id, dir);
                }
            }
            ContextAction::Submenu(_) => {}
            ContextAction::SftpRefreshPane { tab_id, is_remote } => {
                if is_remote {
                    self.sftp_refresh_remote(tab_id, cx);
                } else if let Some(s) = self.sftp_state_mut(tab_id) {
                    let dir = s.local_dir.clone();
                    s.local_entries = crate::workspace::list_local_dir(&dir);
                    s.status = format!("已刷新本地目录: {}", dir.display());
                }
            }
            ContextAction::SftpRemoteMkdirOpen(tab_id) => {
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.mkdir_open = true;
                    s.new_file_open = false;
                }
            }
            ContextAction::SftpRemoteNewFileOpen(tab_id) => {
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.new_file_open = true;
                    s.mkdir_open = false;
                }
            }
            ContextAction::SftpEditRemote(tab_id, remote_path) => {
                self.sftp_preview_remote_file(tab_id, remote_path, cx);
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    s.preview_editing = true;
                }
            }
            ContextAction::SftpCopySelected(tab_id, is_cut) => {
                self.sftp_copy_selected(tab_id, is_cut, cx);
            }
            ContextAction::SftpPasteHere(tab_id) => {
                self.sftp_paste(tab_id, cx);
            }
            ContextAction::SftpExtractRemote(tab_id, archive_path, into_subdir) => {
                self.sftp_extract_remote(tab_id, archive_path, into_subdir, cx);
            }
            ContextAction::SftpCompressRemote(tab_id, names) => {
                self.sftp_compress_remote(tab_id, names, cx);
            }
            ContextAction::SftpBookmarkDir(tab_id, dir_path, is_dir) => {
                if let Some(Some(hid)) = self.sftp_state(tab_id).map(|s| s.host_id.clone()) {
                    if !self
                        .sftp_bookmarks
                        .iter()
                        .any(|b| !b.is_local && b.host_id == hid && b.path == dir_path)
                    {
                        self.sftp_bookmarks.push(crate::workspace::SftpBookmark {
                            host_id: hid,
                            path: dir_path.clone(),
                            is_local: false,
                            is_dir,
                        });
                        crate::workspace::save_sftp_bookmarks(&self.sftp_bookmarks);
                        self.push_toast(
                            crate::toast::ToastLevel::Success,
                            if is_dir { "已收藏远程文件夹" } else { "已收藏远程文件" },
                            dir_path,
                            cx,
                        );
                    } else {
                        self.push_toast(
                            crate::toast::ToastLevel::Info,
                            "已在书签中",
                            dir_path,
                            cx,
                        );
                    }
                }
            }
            ContextAction::SftpBookmarkLocalDir(dir_path, is_dir) => {
                let path_str = dir_path.display().to_string();
                if !self
                    .sftp_bookmarks
                    .iter()
                    .any(|b| b.is_local && b.path == path_str)
                {
                    self.sftp_bookmarks.push(crate::workspace::SftpBookmark {
                        host_id: "local".into(),
                        path: path_str.clone(),
                        is_local: true,
                        is_dir,
                    });
                    crate::workspace::save_sftp_bookmarks(&self.sftp_bookmarks);
                    self.push_toast(
                        crate::toast::ToastLevel::Success,
                        if is_dir { "已收藏本地文件夹" } else { "已收藏本地文件" },
                        path_str,
                        cx,
                    );
                } else {
                    self.push_toast(
                        crate::toast::ToastLevel::Info,
                        "已在本地书签中",
                        path_str,
                        cx,
                    );
                }
            }
            ContextAction::SftpOpenLocalItem(tab_id, path, is_dir) => {
                if is_dir {
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        if s.local_dir != path {
                            s.local_history.truncate(s.local_history_idx + 1);
                            s.local_history.push(path.clone());
                            s.local_history_idx = s.local_history.len().saturating_sub(1);
                            s.local_dir = path.clone();
                            s.selected_local = None;
                            s.selected_local_set.clear();
                        }
                        s.local_entries = crate::workspace::list_local_dir(&path);
                        let disp = path.display().to_string();
                        let inp = s.local_path_input.clone();
                        inp.update(cx, |i, cx| i.set_value(disp, cx));
                    }
                } else {
                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        let _ = std::process::Command::new("cmd")
                            .args(["/C", "start", "", &path.display().to_string()])
                            .creation_flags(0x0800_0000)
                            .spawn();
                    }
                    #[cfg(not(target_os = "windows"))]
                    {
                        let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
                    }
                }
            }
            ContextAction::SftpUploadBatch(tab_id, items) => {
                let target_dir = self
                    .sftp_state(tab_id)
                    .map(|s| s.remote_dir.clone())
                    .unwrap_or_else(|| "/".into());
                self.sftp_queue_local_paths_upload(tab_id, target_dir, items, cx);
            }
            ContextAction::SftpDeleteConfirm(tab_id, is_remote, items) => {
                self.sftp_open_delete_confirm(tab_id, is_remote, items, cx);
            }
            ContextAction::OpsInspectPid(pid) => {
                self.ops_state.selected_pid = Some(pid);
                self.ops_open_pid_detail_modal(pid, cx);
            }
            ContextAction::OpsInspectPort {
                pid,
                proto,
                local_addr,
                port,
                program,
                pid_str,
                state,
            } => {
                if let Some(p) = pid {
                    self.ops_state.selected_pid = Some(p);
                }
                self.ops_open_port_detail_modal(
                    pid,
                    proto,
                    local_addr,
                    port,
                    program,
                    pid_str,
                    state,
                    cx,
                );
            }
            ContextAction::OpsJumpToPid(pid) => {
                self.ops_state.sub_tab = crate::workspace::OpsSubTab::Processes;
                self.ops_state.selected_pid = Some(pid);
                self.ops_state
                    .filter_input
                    .update(cx, |inp, cx| inp.set_value(pid.to_string(), cx));
                self.ops_refresh(cx);
                self.ops_inspect_pid(pid, cx);
            }
            ContextAction::OpsKillPid(pid, force) => {
                self.ops_kill_pid(pid, force, cx);
            }
            ContextAction::RunPluginContribution {
                plugin_id,
                contribution_id,
                host_id,
            } => {
                self.dispatch_host_plugin_contribution(&plugin_id, &contribution_id, host_id, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn render_context_menu(
        &self,
        theme: &AppTheme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let menu = self.context_menu.as_ref()?;
        let viewport = window.viewport_size();
        let menu_w = 216.0f32;
        let sep_count = menu.items.iter().filter(|i| i.separator_before).count() as f32;
        let extra_h = if menu.color_picker_host_id.is_some() || menu.color_picker_tab_id.is_some() {
            64.0
        } else {
            0.0
        };
        let est_h = (menu.items.len() as f32) * 32.0 + sep_count * 8.0 + 20.0 + extra_h;
        let vw: f32 = viewport.width.into();
        let vh: f32 = viewport.height.into();
        let max_menu_h = (vh - 48.0).max(160.0);
        let actual_h = est_h.min(max_menu_h);
        let raw_x: f32 = menu.position.x.into();
        let raw_y: f32 = menu.position.y.into();
        let left = raw_x.min((vw - menu_w - 10.0).max(8.0)).max(6.0);
        let top = if raw_y + actual_h + 32.0 > vh {
            (vh - actual_h - 32.0).max(8.0)
        } else {
            raw_y.max(8.0)
        };

        let mut list = div()
            .id("ctx-menu-scroll")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(menu_w))
            .max_h(px(max_menu_h))
            .py(px(5.0))
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_md()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let mut host_color_rendered = false;
        let mut active_submenu: Option<(usize, f32, Vec<(String, ContextAction)>)> = None;
        let mut cur_y_offset: f32 = 5.0;
        for (idx, item) in menu.items.iter().enumerate() {
            // Render host color picker right before "上次连接" / "连接历史" to match Electron host menu order
            if !host_color_rendered
                && (item.label.starts_with("上次连接") || item.label == "连接历史")
            {
                if let Some(ref hid) = menu.color_picker_host_id {
                    host_color_rendered = true;
                    let cur_hex = self
                        .ssh_hosts
                        .iter()
                        .find(|h| &h.id == hid)
                        .map(|h| h.color.as_str())
                        .unwrap_or("");
                    let mut dots = div().flex().items_center().gap(px(5.0)).px(px(10.0)).pb(px(4.0));
                    for (c_idx, hex) in MENU_COLORS.iter().enumerate() {
                        let c = parse_hex_color(hex, theme.success);
                        let is_sel = cur_hex.eq_ignore_ascii_case(hex);
                        let host_id_c = hid.clone();
                        let hex_owned = (*hex).to_string();
                        dots = dots.child(
                            div()
                                .id(("ctx-color", c_idx))
                                .w(px(20.0))
                                .h(px(20.0))
                                .rounded_full()
                                .border_1()
                                .border_color(gpui::rgba(if is_sel {
                                    (theme.accent << 8) | 0xff
                                } else {
                                    (c << 8) | 0x44
                                }))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, window, cx| {
                                        cx.stop_propagation();
                                        this.execute_context_action(
                                            ContextAction::SetHostColor(
                                                host_id_c.clone(),
                                                hex_owned.clone(),
                                            ),
                                            window,
                                            cx,
                                        );
                                    }),
                                )
                                .child(div().w(px(13.0)).h(px(13.0)).rounded_full().bg(rgb(c))),
                        );
                    }
                    let host_id_clear = hid.clone();
                    let is_none = cur_hex.trim().is_empty();
                    dots = dots.child(
                        div()
                            .id("ctx-color-clear")
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(if is_none {
                                theme.accent
                            } else {
                                theme.border
                            }))
                            .bg(rgb(theme.bg_canvas))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, window, cx| {
                                    cx.stop_propagation();
                                    this.execute_context_action(
                                        ContextAction::SetHostColor(
                                            host_id_clear.clone(),
                                            String::new(),
                                        ),
                                        window,
                                        cx,
                                    );
                                }),
                            )
                            .child("⊘"),
                    );
                    list = list
                        .child(div().my(px(3.0)).h(px(1.0)).w_full().bg(rgb(theme.border)))
                        .child(
                            div()
                                .px(px(12.0))
                                .pb(px(4.0))
                                .text_size(px(10.0))
                                .text_color(rgb(theme.text_muted))
                                .child("颜色标记"),
                        )
                        .child(dots);
                }
            }
            if item.separator_before {
                cur_y_offset += 7.0;
                list = list.child(div().my(px(3.0)).h(px(1.0)).w_full().bg(rgb(theme.border)));
            }
            let row_y = cur_y_offset;
            cur_y_offset += 28.0;
            let action = item.action.clone();
            let is_noop = matches!(action, ContextAction::Noop);
            let sub_items_opt = match &action {
                ContextAction::Submenu(sub) => Some(sub.clone()),
                _ => None,
            };
            let is_submenu_open = sub_items_opt.is_some() && menu.hovered_submenu_idx == Some(idx);
            let text_col = if is_noop {
                theme.text_muted
            } else if item.danger {
                theme.danger
            } else {
                theme.text_primary
            };
            let mut row = div()
                .id(("ctx-item", idx))
                .relative()
                .mx(px(4.0))
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .text_xs()
                .text_color(rgb(text_col))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .w(px(14.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .children(
                                    menu_icon_for(&item.label)
                                        .map(|p| icon(p, 13.0, text_col)),
                                ),
                        )
                        .child(item.label.clone()),
                );

            if let Some(sub_items) = sub_items_opt {
                if is_submenu_open {
                    active_submenu = Some((idx, row_y, sub_items));
                }
                row = row
                    .cursor_pointer()
                    .bg(rgb(if is_submenu_open {
                        theme.bg_hover
                    } else {
                        theme.bg_surface
                    }))
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .child(icon(crate::icons::ICON_CHEVRON_RIGHT, 11.0, theme.text_muted))
                    .on_hover(cx.listener(move |this, hovered: &bool, _w, cx| {
                        if *hovered {
                            if let Some(ref mut cm) = this.context_menu {
                                if cm.hovered_submenu_idx != Some(idx) {
                                    cm.hovered_submenu_idx = Some(idx);
                                    cx.notify();
                                }
                            }
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            cx.stop_propagation();
                            if let Some(ref mut cm) = this.context_menu {
                                cm.hovered_submenu_idx = Some(idx);
                                cx.notify();
                            }
                        }),
                    );
            } else if !is_noop {
                row = row
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_hover(cx.listener(move |this, hovered: &bool, _w, cx| {
                        if *hovered {
                            if let Some(ref mut cm) = this.context_menu {
                                if cm.hovered_submenu_idx.is_some() {
                                    cm.hovered_submenu_idx = None;
                                    cx.notify();
                                }
                            }
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            this.execute_context_action(action.clone(), window, cx);
                        }),
                    );
            }
            list = list.child(row);
        }

        // Inline 8-color dot picker fallback if not already rendered inline
        if !host_color_rendered {
        if let Some(ref hid) = menu.color_picker_host_id {
            let mut dots = div().flex().items_center().gap(px(6.0)).px(px(12.0)).pb(px(4.0));
            for (c_idx, hex) in MENU_COLORS.iter().enumerate() {
                let c = parse_hex_color(hex, theme.success);
                let host_id_c = hid.clone();
                let hex_owned = (*hex).to_string();
                dots = dots.child(
                    div()
                        .id(("ctx-color", c_idx))
                        .w(px(15.0))
                        .h(px(15.0))
                        .rounded_full()
                        .bg(rgb(c))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.execute_context_action(
                                    ContextAction::SetHostColor(
                                        host_id_c.clone(),
                                        hex_owned.clone(),
                                    ),
                                    window,
                                    cx,
                                );
                            }),
                        ),
                );
            }
            let host_id_clear = hid.clone();
            dots = dots.child(
                div()
                    .id("ctx-color-clear")
                    .w(px(16.0))
                    .h(px(16.0))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(theme.text_muted))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.0))
                    .text_color(rgb(theme.text_muted))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            this.execute_context_action(
                                ContextAction::SetHostColor(
                                    host_id_clear.clone(),
                                    String::new(),
                                ),
                                window,
                                cx,
                            );
                        }),
                    )
                    .child("×"),
            );

            list = list
                .child(div().my(px(3.0)).h(px(1.0)).w_full().bg(rgb(theme.border)))
                .child(
                    div()
                        .px(px(12.0))
                        .pb(px(4.0))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_muted))
                        .child("颜色标记"),
                )
                .child(dots);
        }
        }

        if let Some(tid) = menu.color_picker_tab_id {
            let mut dots = div().flex().items_center().gap(px(6.0)).px(px(12.0)).pb(px(4.0));
            for (c_idx, hex) in MENU_COLORS.iter().enumerate() {
                let c = parse_hex_color(hex, theme.accent);
                dots = dots.child(
                    div()
                        .id(("ctx-tab-color", c_idx))
                        .w(px(15.0))
                        .h(px(15.0))
                        .rounded_full()
                        .bg(rgb(c))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.execute_context_action(
                                    ContextAction::SetTabColor(tid, Some(c)),
                                    window,
                                    cx,
                                );
                            }),
                        ),
                );
            }
            dots = dots.child(
                div()
                    .id("ctx-tab-color-clear")
                    .w(px(16.0))
                    .h(px(16.0))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(theme.text_muted))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.0))
                    .text_color(rgb(theme.text_muted))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            this.execute_context_action(
                                ContextAction::SetTabColor(tid, None),
                                window,
                                cx,
                            );
                        }),
                    )
                    .child("×"),
            );

            list = list
                .child(div().my(px(3.0)).h(px(1.0)).w_full().bg(rgb(theme.border)))
                .child(
                    div()
                        .px(px(12.0))
                        .pb(px(4.0))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_muted))
                        .child("更改标签颜色"),
                )
                .child(dots);
        }

        let sub_panel = active_submenu.map(|(p_idx, row_y, sub_items)| {
            let sub_w = 188.0f32;
            let sub_h = (sub_items.len() as f32) * 28.0 + 12.0;
            let sub_left = if left + menu_w + sub_w + 8.0 <= vw {
                left + menu_w - 2.0
            } else {
                (left - sub_w + 2.0).max(6.0)
            };
            let sub_top = (top + row_y - 4.0).min((vh - sub_h - 16.0).max(8.0)).max(8.0);
            let mut sub_list = div()
                .id("ctx-submenu-panel")
                .absolute()
                .left(px(sub_left))
                .top(px(sub_top))
                .w(px(sub_w))
                .py(px(4.0))
                .rounded(px(8.0))
                .bg(rgb(theme.bg_surface))
                .border_1()
                .border_color(rgb(theme.border))
                .shadow_lg()
                .flex()
                .flex_col()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
            for (s_idx, (sub_label, sub_act)) in sub_items.into_iter().enumerate() {
                sub_list = sub_list.child(
                    div()
                        .id(("ctx-sub-item", p_idx * 100 + s_idx))
                        .mx(px(4.0))
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(4.0))
                        .text_xs()
                        .text_color(rgb(theme.text_primary))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.execute_context_action(sub_act.clone(), window, cx);
                            }),
                        )
                        .child(icon(crate::icons::ICON_TERMINAL, 12.0, theme.text_secondary))
                        .child(sub_label),
                );
            }
            sub_list
        });

        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| {
                    cx.stop_propagation();
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.context_menu = None;
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|this, _ev, _window, cx| {
                        this.context_menu = None;
                        cx.notify();
                    }),
                )
                .child(list)
                .children(sub_panel),
        )
    }
}
