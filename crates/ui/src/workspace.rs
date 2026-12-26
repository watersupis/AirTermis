use crate::context_menu::{ContextAction, ContextMenuItem, ContextMenuState};
use crate::icons::{
    ICON_ACTIVITY, ICON_BROADCAST, ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CLOCK, ICON_CLOSE,
    ICON_CMD, ICON_CPU, ICON_DOCKER, ICON_DOWNLOAD, ICON_EYE, ICON_EYE_OFF, ICON_FOLDER,
    ICON_GITHUB, ICON_GLOBE, ICON_GRID, ICON_LIST, ICON_LOGS, ICON_MAXIMIZE, ICON_MINIMIZE,
    ICON_MOON, ICON_MORE_HORIZONTAL, ICON_NETWORK, ICON_PLUS, ICON_POWERSHELL, ICON_PUZZLE,
    ICON_RECORD, ICON_RESTORE, ICON_SEARCH, ICON_SERVER, ICON_SETTINGS, ICON_SUN, ICON_TERMINAL,
    ICON_TEXT_LOG, ICON_TRIANGLE_LEFT, ICON_TRIANGLE_RIGHT, ICON_WSL, icon,
};
use crate::right_sidebar::{
    QuickCommandsTab, RightMonitorTab, RightSidebarMode, SavedWorkspacePreset, hypershell_data_dir,
    load_workspace_presets,
};
use crate::sftp_ops::{
    ConflictTransferItem, GlobalSftpOpRecord, PendingTransferItem, SftpDrawerTab, SftpOpLogEntry,
    SftpTransferBatch, SftpTransferDirection, SftpTransferRecord, SftpUndoEntry,
    TransferItemStatus,
};
use crate::text_input::TextInput;
use crate::toast::{ToastItem, ToastLevel};
use crate::tooltip::text_tooltip;
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement, PathPromptOptions, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, div, px, rgb,
};
use hypershell_core::{
    AppSettings, CustomLocalProfile, CustomTerminalTheme, HostExtraConfig, Locale, SavedSessionTab,
    SshHostEntry, SystemLogEntry, ThemeVariant, TunnelProfile, builtin_terminal_themes,
    resolve_terminal_palette, t, theme_by_id,
};
use hypershell_plugins::{
    PluginCapability, PluginContribution, PluginDescriptor, PluginInvocationContext,
    PluginPermission, PluginSlot,
    docker_manager::{
        ContainerRuntime, DockerContainer, container_action, fetch_container_logs, fetch_containers,
    },
    host_monitor::{HostMetrics, fetch_host_metrics},
    install_or_update_external_plugin, list_active_plugins,
    mcp::{McpServerHandle, spawn_mcp_server_background},
    package_external_plugin,
    process_manager::{
        RemotePort, RemoteProcess, fetch_ports, fetch_process_cwd, fetch_processes,
        kill_remote_process,
    },
    run_external_plugin, run_plugin_contribution, scaffold_external_plugin,
    sftp::{
        RemoteFileEntry, sftp_chmod, sftp_download_file, sftp_list_dir, sftp_mkdir,
        sftp_read_file, sftp_remove, sftp_rename, sftp_upload_file, sftp_write_file,
    },
    tunnels::{TunnelHandle, start_local_tunnel},
    uninstall_external_plugin,
};
use hypershell_ssh::{HostSystemProperties, fetch_host_properties, spawn_ssh_session};
use hypershell_storage::Storage;
use hypershell_terminal::{
    LocalShellProfile, NativeTerminalView, TerminalOptions, detect_local_shells, spawn_local_pty,
};
use portable_pty::{Child, PtySize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum LaunchMode {
    Normal,
    SftpOnly { host: Option<String> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKind {
    Local,
    Ssh,
    Sftp,
    Monitor,
    Ops,
    Containers,
    Tunnels,
    Plugins,
    Logs,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalFileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SftpSortField {
    Name,
    Size,
    Modified,
}

#[derive(Debug, Clone)]
pub(crate) struct SftpClipboardItem {
    pub is_remote: bool,
    pub items: Vec<(String, String)>, // (path, name)
    pub is_cut: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct SftpState {
    pub host_id: Option<String>,
    pub local_dir: PathBuf,
    pub local_entries: Vec<LocalFileEntry>,
    pub local_history: Vec<PathBuf>,
    pub local_history_idx: usize,
    pub selected_local: Option<PathBuf>,
    pub local_sort: (SftpSortField, bool), // (field, asc)
    pub drives: Vec<String>,
    pub remote_dir: String,
    pub remote_entries: Vec<RemoteFileEntry>,
    pub remote_history: Vec<String>,
    pub remote_history_idx: usize,
    pub selected_remote: Option<String>,
    pub remote_sort: (SftpSortField, bool),
    pub search_open: bool,
    pub mkdir_open: bool,
    pub new_file_open: bool,
    pub local_mkdir_open: bool,
    pub sync_panel_open: bool,
    pub show_hidden: bool,
    pub transfer_log_open: bool,
    pub transfer_log: Vec<String>,
    pub filter_input: Entity<TextInput>,
    pub mkdir_input: Entity<TextInput>,
    pub new_file_input: Entity<TextInput>,
    pub local_mkdir_input: Entity<TextInput>,
    pub preview_file: Option<(String, String)>,
    pub preview_is_local: bool,
    pub preview_editing: bool,
    pub preview_edit_input: Entity<TextInput>,
    pub inline_rename_local: Option<(PathBuf, Entity<TextInput>)>,
    pub inline_rename_remote: Option<(String, Entity<TextInput>)>,
    pub last_local_click: Option<(PathBuf, std::time::Instant)>,
    pub pending_rename_local: Option<(PathBuf, String)>,
    pub pending_rename_remote: Option<(String, String)>,
    pub last_remote_click: Option<(String, std::time::Instant)>,
    pub clipboard: Option<SftpClipboardItem>,
    pub focus_handle: gpui::FocusHandle,
    pub local_scroll: gpui::ScrollHandle,
    pub remote_scroll: gpui::ScrollHandle,
    pub local_bc_scroll: gpui::ScrollHandle,
    pub remote_bc_scroll: gpui::ScrollHandle,
    pub local_loading: bool,
    pub remote_loading: bool,
    pub remote_only: bool,
    pub local_path_input: Entity<TextInput>,
    pub remote_path_input: Entity<TextInput>,
    pub local_addr_editing: bool,
    pub remote_addr_editing: bool,
    pub filter_case_sensitive: bool,
    pub filter_regex: bool,
    pub bottom_drawer: Option<SftpDrawerTab>,
    pub open_drawer_tabs: Vec<SftpDrawerTab>,
    pub op_logs: Vec<SftpOpLogEntry>,
    pub active_pane_is_remote: bool,
    pub sync_direction: u8,
    pub sync_exclude_input: Entity<TextInput>,
    pub transfer_history: Vec<SftpTransferRecord>,
    pub transfer_filter: u8,
    pub undo_stack: Vec<SftpUndoEntry>,
    pub selected_local_set: HashSet<PathBuf>,
    pub selected_remote_set: HashSet<String>,
    pub remote_col_widths: [f32; 5],
    pub local_col_widths: [f32; 3],
    pub drag_hover_target: Option<String>,
    pub active_transfer: Option<SftpTransferBatch>,
    pub bookmark_filter_local: bool,
    pub bookmark_outlined_local: Option<PathBuf>,
    pub bookmark_outlined_remote: Option<String>,
    pub status: String,
}

fn default_bookmark_is_dir() -> bool {
    true
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct SftpBookmark {
    pub host_id: String,
    pub path: String,
    #[serde(default)]
    pub is_local: bool,
    #[serde(default = "default_bookmark_is_dir")]
    pub is_dir: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum ActiveResize {
    LeftSidebar {
        start_x: f32,
        start_w: f32,
    },
    PaneSplit {
        path: Vec<bool>,
        vertical: bool,
        start_position: f32,
        start_ratio: f32,
        extent: f32,
    },
    RightSidebar {
        start_x: f32,
        start_w: f32,
    },
    SftpSplit {
        start_x: f32,
        start_ratio: f32,
        total_w: f32,
    },
    SftpDrawer {
        start_y: f32,
        start_h: f32,
    },
    SftpCol {
        tab_id: usize,
        is_remote: bool,
        col_idx: usize,
        start_x: f32,
        start_widths: [f32; 5],
        pane_w: f32,
    },
}

pub(crate) fn sftp_bookmarks_path() -> PathBuf {
    hypershell_core::config_dir().join("sftp_bookmarks.json")
}

pub(crate) fn load_sftp_bookmarks() -> Vec<SftpBookmark> {
    fs::read_to_string(sftp_bookmarks_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<SftpBookmark>>(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save_sftp_bookmarks(list: &[SftpBookmark]) {
    let path = sftp_bookmarks_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(list) {
        let _ = fs::write(path, json);
    }
}

pub(crate) fn truncate_ellipsis(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        text.to_string()
    } else {
        let prefix: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{prefix}…")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MonitorTimeRange {
    Live,   // 最近 5 分钟
    Hour1,  // 最近 1 小时
    Today,  // 今天
    Days7,  // 最近 7 天
}

impl MonitorTimeRange {
    pub fn label(&self) -> &'static str {
        match self {
            MonitorTimeRange::Live => "实时",
            MonitorTimeRange::Hour1 => "1小时",
            MonitorTimeRange::Today => "今天",
            MonitorTimeRange::Days7 => "最近七天",
        }
    }

    pub fn window_secs(&self) -> u64 {
        match self {
            MonitorTimeRange::Live => 300,
            MonitorTimeRange::Hour1 => 3600,
            MonitorTimeRange::Today => 86_400,
            MonitorTimeRange::Days7 => 7 * 86_400,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct MonitorSample {
    pub ts: u64,
    pub load1: f32,
    pub load5: f32,
    pub load15: f32,
    pub cpu_pct: f32,
    pub mem_pct: f32,
    pub disk_read_kbs: f32,
    pub disk_write_kbs: f32,
    pub net_tx_kbs: f32,
    pub net_rx_kbs: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct MonitorHostSnapshot {
    pub host_name: String,
    pub metrics: Option<HostMetrics>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct MonitorState {
    pub selected_host_id: Option<String>,
    pub host_dropdown_open: bool,
    pub time_range: MonitorTimeRange,
    pub watched_host_ids: Vec<String>,
    pub snapshots: Vec<MonitorHostSnapshot>,
    pub latest_by_host: HashMap<String, MonitorHostSnapshot>,
    pub history: HashMap<String, Vec<MonitorSample>>,
    pub last_io_counters: HashMap<String, (u64, u64, u64, u64, u64)>,
    pub interval_secs: u64,
    pub paused: bool,
    pub is_refreshing: bool,
    pub refresh_pending: bool,
    pub status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpsSubTab {
    Processes,
    Ports,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcSortField {
    Pid,
    User,
    Cpu,
    Mem,
    Elapsed,
    Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PortSortField {
    Proto,
    LocalAddr,
    Port,
    Program,
    Pid,
    State,
}

#[derive(Debug, Clone)]
pub(crate) struct OpsState {
    pub host_id: Option<String>,
    pub host_dropdown_open: bool,
    pub sub_tab: OpsSubTab,
    pub filter_input: Entity<TextInput>,
    pub processes: Vec<RemoteProcess>,
    pub selected_pid: Option<u32>,
    pub selected_port_key: Option<String>,
    pub selected_pid_detail: Option<String>,
    pub ports: Vec<RemotePort>,
    pub auto_refresh_secs: u64,
    pub proc_sort: (ProcSortField, bool),
    pub port_sort: (PortSortField, bool),
    pub list_scroll: gpui::ScrollHandle,
    pub is_loading: bool,
    pub refresh_generation: u64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ContainerState {
    pub host_id: Option<String>,
    pub host_dropdown_open: bool,
    pub runtime: ContainerRuntime,
    pub filter_input: Entity<TextInput>,
    pub containers: Vec<DockerContainer>,
    pub is_loading: bool,
    pub refresh_generation: u64,
    pub status: String,
}

pub(crate) enum TabBody {
    Terminal {
        view: Entity<NativeTerminalView>,
        child: Option<Box<dyn Child + Send + Sync>>,
        host_id: Option<String>,
    },
    Sftp(SftpState),
    Monitor,
    Ops,
    Containers,
    Tunnels,
    Plugins,
    Logs,
}

pub(crate) struct WorkspaceTab {
    pub id: usize,
    pub title: SharedString,
    pub kind: SessionKind,
    pub icon_path: &'static str,
    pub accent_override: Option<u32>,
    pub body: TabBody,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    General,
    Security,
    Terminal,
    Appearance,
    SshKeys,
    HostImport,
    Sftp,
    Mcp,
    Backup,
    Updates,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LogFilter {
    All,
    Mcp,
    Ssh,
    Error,
}

pub(crate) struct HostFormState {
    pub editing_id: Option<String>,
    pub name: Entity<TextInput>,
    pub hostname: Entity<TextInput>,
    pub port: Entity<TextInput>,
    pub username: Entity<TextInput>,
    pub group: Entity<TextInput>,
    pub auth_method: String, // "key" | "password" | "agent"
    pub password: Entity<TextInput>,
    pub identity_file: Entity<TextInput>,
    pub passphrase: Entity<TextInput>,
    pub color: String,
    pub tags: Vec<String>,
    pub tag_input: Entity<TextInput>,
    pub managing_tags: bool,
    pub env_expanded: bool,
    pub env_vars: Vec<(Entity<TextInput>, Entity<TextInput>)>,
    pub proxy_jump: Entity<TextInput>,
    pub keepalive_secs: Entity<TextInput>,
    pub auto_reconnect: bool,
    pub detect_tmux: bool,
    pub show_running_cmd: bool,
}

pub(crate) struct LocalProfileFormState {
    pub editing_id: Option<String>,
    pub is_custom: bool,
    pub name: Entity<TextInput>,
    pub executable: Entity<TextInput>,
    pub args: Entity<TextInput>,
    pub starting_dir: Entity<TextInput>,
    pub claude_code_session: bool,
    pub icon: String,
    pub color: String,
    pub env_expanded: bool,
    pub env_vars: Vec<(Entity<TextInput>, Entity<TextInput>)>,
}

pub(crate) enum ActiveModal {
    None,
    HostForm(HostFormState),
    LocalProfileForm(LocalProfileFormState),
    HostProperties(String),
    ConnectionHistory(Option<String>),
    SftpRemoteProps {
        tab_id: usize,
        entry: RemoteFileEntry,
        pending_mode: u32,
    },
    SftpDeleteConfirm {
        tab_id: usize,
        is_remote: bool,
        items: Vec<(String, bool)>,
    },
    SftpConflict {
        tab_id: usize,
        direction: SftpTransferDirection,
        target_dir: String,
        non_conflicts: Vec<PendingTransferItem>,
        conflicts: Vec<ConflictTransferItem>,
        decide_each: bool,
    },
    Settings(SettingsSection),
    QuickSearch {
        input: Entity<TextInput>,
        selected_idx: usize,
    },
    Workspaces(Entity<TextInput>),
    Recordings(Option<(String, String)>),
    OpsDetail {
        title: String,
        rows: Vec<(String, String)>,
    },
    PluginRestartRequired {
        force_mandatory: bool,
    },
    QuickCmdConfirm {
        snippet_id: Option<String>,
        title: String,
        command: String,
        execute_enter: bool,
    },
    SftpHashToolConfirm {
        decision: std::sync::Arc<std::sync::atomic::AtomicU8>,
        message: String,
        install_failed: bool,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct SshKeyCacheItem {
    pub name: String,
    pub full_path: String,
    pub has_public: bool,
    pub fingerprint: String,
}

#[derive(Debug, Clone)]
pub(crate) struct CustomThemeDraft {
    pub base_id: String,
    pub name: Entity<TextInput>,
    pub background: Entity<TextInput>,
    pub foreground: Entity<TextInput>,
    pub cursor: Entity<TextInput>,
    pub cursor_accent: Entity<TextInput>,
    pub selection_bg: Entity<TextInput>,
    pub black: Entity<TextInput>,
    pub red: Entity<TextInput>,
    pub green: Entity<TextInput>,
    pub yellow: Entity<TextInput>,
    pub blue: Entity<TextInput>,
    pub magenta: Entity<TextInput>,
    pub cyan: Entity<TextInput>,
    pub white: Entity<TextInput>,
    pub bright_black: Entity<TextInput>,
    pub bright_red: Entity<TextInput>,
    pub bright_green: Entity<TextInput>,
    pub bright_yellow: Entity<TextInput>,
    pub bright_blue: Entity<TextInput>,
    pub bright_magenta: Entity<TextInput>,
    pub bright_cyan: Entity<TextInput>,
    pub bright_white: Entity<TextInput>,
}

#[derive(Default)]
pub(crate) struct BroadcastRouter {
    pub enabled: bool,
    pub target_tabs: HashSet<usize>,
    pub writers: HashMap<usize, std::sync::Arc<dyn Fn(&[u8]) + Send + Sync>>,
}

fn shell_icon(id: &str) -> &'static str {
    if id.starts_with("wsl") {
        return ICON_WSL;
    }
    match id {
        "pwsh" | "powershell" => ICON_POWERSHELL,
        "cmd" => ICON_CMD,
        _ => ICON_TERMINAL,
    }
}

pub(crate) fn parse_hex_color(hex: &str, fallback: u32) -> u32 {
    let clean = hex.trim().trim_start_matches('#');
    u32::from_str_radix(clean, 16).unwrap_or(fallback)
}

pub(crate) fn detect_local_drives() -> Vec<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut drives = Vec::new();
        for letter in b'A'..=b'Z' {
            let root = format!("{}:\\", letter as char);
            if PathBuf::from(&root).exists() {
                drives.push(root);
            }
        }
        if drives.is_empty() {
            drives.push("C:\\".into());
        }
        // Detect WSL distributions and add \\wsl.localhost\<distro>\ roots
        if let Ok(out) = std::process::Command::new("wsl.exe")
            .args(["-l", "-q"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                let raw = &out.stdout;
                let text = if raw.len() >= 2
                    && raw.iter().skip(1).step_by(2).take(8).any(|&b| b == 0)
                {
                    let u16s: Vec<u16> = raw
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect();
                    String::from_utf16_lossy(&u16s)
                } else {
                    String::from_utf8_lossy(raw).into_owned()
                };
                for line in text.lines() {
                    let distro = line
                        .trim_matches(|c: char| c.is_whitespace() || c == '\0' || c == '\u{feff}');
                    if distro.is_empty()
                        || distro.starts_with("docker-desktop")
                        || distro.contains("Windows Subsystem")
                    {
                        continue;
                    }
                    let unc = format!("\\\\wsl.localhost\\{distro}\\");
                    if PathBuf::from(&unc).exists() {
                        drives.push(unc);
                    } else {
                        let legacy = format!("\\\\wsl$\\{distro}\\");
                        if PathBuf::from(&legacy).exists() {
                            drives.push(legacy);
                        }
                    }
                }
            }
        }
        drives
    }
    #[cfg(not(windows))]
    {
        vec!["/".into()]
    }
}

pub(crate) fn list_local_dir(dir: &PathBuf) -> Vec<LocalFileEntry> {
    let mut entries = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for item in rd.flatten() {
            let path = item.path();
            let name = item.file_name().to_string_lossy().into_owned();
            let meta = item.metadata().ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            entries.push(LocalFileEntry {
                name,
                path,
                is_dir,
                size,
                modified,
            });
        }
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    entries
}

#[derive(Debug, Clone)]
pub(crate) struct PaneGroup {
    pub id: usize,
    pub tab_ids: Vec<usize>,
    pub active_tab_id: Option<usize>,
}

type PaneTabLayout = (bool, u32, bool, u32, Option<usize>, Vec<usize>, u32, usize);

#[derive(Debug, Clone, Copy)]
pub(crate) enum TabCloseScope {
    Others,
    Right,
    OtherPanes,
}

pub(crate) fn tab_close_targets(panes: &[PaneGroup], pivot: usize, scope: TabCloseScope) -> Vec<usize> {
    let Some(pane) = panes.iter().find(|pane| pane.tab_ids.contains(&pivot)) else { return Vec::new(); };
    match scope {
        TabCloseScope::Others => pane.tab_ids.iter().copied().filter(|id| *id != pivot).collect(),
        TabCloseScope::Right => pane.tab_ids.iter().copied().skip_while(|id| *id != pivot).skip(1).collect(),
        TabCloseScope::OtherPanes => panes.iter().filter(|other| other.id != pane.id)
            .flat_map(|other| other.tab_ids.iter().copied()).collect(),
    }
}

#[derive(Debug, Clone)]
pub(crate) enum SplitNode {
    Leaf(usize),
    Split {
        vertical: bool,
        ratio: f32,
        first: Box<SplitNode>,
        second: Box<SplitNode>,
    },
}

impl SplitNode {
    fn top_right_pane(&self) -> usize {
        match self {
            Self::Leaf(id) => *id,
            Self::Split {
                vertical,
                first,
                second,
                ..
            } => {
                if *vertical {
                    first.top_right_pane()
                } else {
                    second.top_right_pane()
                }
            }
        }
    }

    fn set_ratio(&mut self, path: &[bool], value: f32) {
        if let Self::Split {
            ratio,
            first,
            second,
            ..
        } = self
        {
            if let Some((&right, rest)) = path.split_first() {
                if right {
                    second.set_ratio(rest, value);
                } else {
                    first.set_ratio(rest, value);
                }
            } else {
                *ratio = value.clamp(0.1, 0.9);
            }
        }
    }

    pub(crate) fn split_leaf(&mut self, target_id: usize, new_id: usize, vertical: bool) -> bool {
        match self {
            SplitNode::Leaf(id) if *id == target_id => {
                *self = SplitNode::Split {
                    vertical,
                    ratio: 0.5,
                    first: Box::new(SplitNode::Leaf(target_id)),
                    second: Box::new(SplitNode::Leaf(new_id)),
                };
                true
            }
            SplitNode::Leaf(_) => false,
            SplitNode::Split { first, second, .. } => {
                first.split_leaf(target_id, new_id, vertical)
                    || second.split_leaf(target_id, new_id, vertical)
            }
        }
    }

    pub(crate) fn remove_leaf(self, target_id: usize) -> Option<SplitNode> {
        match self {
            SplitNode::Leaf(id) => {
                if id == target_id {
                    None
                } else {
                    Some(SplitNode::Leaf(id))
                }
            }
            SplitNode::Split {
                vertical,
                ratio,
                first,
                second,
            } => {
                let f = first.remove_leaf(target_id);
                let s = second.remove_leaf(target_id);
                match (f, s) {
                    (Some(a), Some(b)) => Some(SplitNode::Split {
                        vertical,
                        ratio,
                        first: Box::new(a),
                        second: Box::new(b),
                    }),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                }
            }
        }
    }
}


pub struct HyperShellWorkspace {
    pub(crate) storage: Storage,
    pub(crate) settings: AppSettings,
    pub(crate) mcp_handle: Option<McpServerHandle>,
    pub(crate) sftp_only: bool,
    pub(crate) sidebar_open: bool,
    pub(crate) local_expanded: bool,
    pub(crate) show_hidden_shells: bool,
    pub(crate) ssh_expanded: bool,
    pub(crate) host_search_open: bool,
    pub(crate) host_search_input: Entity<TextInput>,
    pub(crate) host_reachability: HashMap<String, Option<bool>>,
    pub(crate) host_latency_ms: HashMap<String, u64>,
    pub(crate) tab_opened_at: HashMap<usize, std::time::Instant>,
    pub(crate) show_host_addresses: bool,
    pub(crate) recoverable_sessions: Vec<SavedSessionTab>,
    pub(crate) local_shells: Vec<LocalShellProfile>,
    pub(crate) selected_local_shell_id: Option<String>,
    pub(crate) ssh_hosts: Vec<SshHostEntry>,
    pub(crate) selected_host_id: Option<String>,
    pub(crate) sftp_bookmarks: Vec<SftpBookmark>,
    pub(crate) plugins: Vec<PluginDescriptor>,
    pub(crate) plugins_builtin_expanded: bool,
    pub(crate) plugins_external_expanded: bool,
    pub(crate) plugin_status: Option<String>,
    pub(crate) plugins_pending_restart: bool,
    pub(crate) tunnels: Vec<TunnelProfile>,
    pub(crate) active_tunnels: HashMap<String, TunnelHandle>,
    pub(crate) logs: Vec<SystemLogEntry>,
    pub(crate) global_sftp_logs: Vec<GlobalSftpOpRecord>,
    pub(crate) sftp_hash_checked_hosts: HashSet<String>,
    pub(crate) sftp_hash_helpers: HashMap<String, PathBuf>,
    pub(crate) next_sftp_log_id: u64,
    pub(crate) log_filter: LogFilter,
    pub(crate) tabs: Vec<WorkspaceTab>,
    pub(crate) tab_bar_scroll: gpui::ScrollHandle,
    pane_tab_layouts: std::cell::RefCell<HashMap<usize, PaneTabLayout>>,
    tab_bar_viewport_width: u32,
    pane_split_bounds: std::rc::Rc<std::cell::RefCell<HashMap<Vec<bool>, gpui::Bounds<gpui::Pixels>>>>,
    pub(crate) active_tab_id: Option<usize>,
    pub(crate) split_tab_id: Option<usize>,
    pub(crate) split_vertical: bool,
    pub(crate) next_tab_id: usize,
    pub(crate) panes: Vec<PaneGroup>,
    pub(crate) split_root: SplitNode,
    pub(crate) active_pane_id: usize,
    pub(crate) next_pane_id: usize,
    pub(crate) status_message: SharedString,
    pub(crate) monitor_state: MonitorState,
    pub(crate) ops_state: OpsState,
    pub(crate) container_state: ContainerState,
    pub(crate) modal: ActiveModal,
    pub(crate) context_menu: Option<ContextMenuState>,
    pub(crate) broadcast_enabled: bool,
    pub(crate) broadcast_target_tabs: Vec<usize>,
    pub(crate) broadcast_router: std::sync::Arc<std::sync::Mutex<BroadcastRouter>>,
    pub(crate) right_sidebar: RightSidebarMode,
    pub(crate) quick_cmd_tab: QuickCommandsTab,
    pub(crate) quick_cmd_filter: Entity<TextInput>,
    pub(crate) quick_cmd_expanded_cats: HashSet<String>,
    pub(crate) quick_cmd_form_open: bool,
    pub(crate) quick_cmd_editing_id: Option<String>,
    pub(crate) quick_cmd_title_input: Entity<TextInput>,
    pub(crate) quick_cmd_group_input: Entity<TextInput>,
    pub(crate) quick_cmd_lines: Vec<Entity<TextInput>>,
    pub(crate) quick_cmd_collapsed_groups: HashSet<String>,
    pub(crate) quick_cmd_help_open: bool,
    pub(crate) quick_cmd_help_input: Entity<TextInput>,
    pub(crate) quick_cmd_help_loading: bool,
    pub(crate) right_monitor_tab: RightMonitorTab,
    pub(crate) saved_workspaces: Vec<SavedWorkspacePreset>,
    pub(crate) expanded_workspace_ids: HashSet<String>,
    pub(crate) ws_create_form_open: bool,
    pub(crate) ws_selected_shells: HashSet<String>,
    pub(crate) ws_selected_hosts: HashSet<String>,
    pub(crate) host_props_cache: HashMap<String, HostSystemProperties>,
    pub(crate) host_props_scroll: gpui::ScrollHandle,
    pub(crate) scroll_handles: std::cell::RefCell<HashMap<String, gpui::ScrollHandle>>,
    pub(crate) update_available_version: Option<String>,
    pub(crate) update_release_url: Option<String>,
    pub(crate) update_checking: bool,
    pub(crate) ssh_keys_cache: Vec<SshKeyCacheItem>,
    pub(crate) ssh_keys_loading: bool,
    pub(crate) custom_theme_draft: Option<CustomThemeDraft>,
    pub(crate) host_props_loading: HashSet<String>,
    pub(crate) host_props_error: HashMap<String, String>,
    pub(crate) sftp_ext_input: Entity<TextInput>,
    pub(crate) sftp_label_input: Entity<TextInput>,
    pub(crate) sftp_backup_dir_input: Entity<TextInput>,
    pub(crate) sftp_default_local_dir_input: Entity<TextInput>,
    pub(crate) sftp_default_remote_dir_input: Entity<TextInput>,
    pub(crate) mcp_port_input: Entity<TextInput>,
    pub(crate) mcp_token_visible: bool,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) next_toast_id: u64,
    pub(crate) open_dropdown_id: Option<&'static str>,
    pub(crate) sidebar_width: f32,
    pub(crate) right_sidebar_width: f32,
    pub(crate) sftp_split_ratio: f32,
    pub(crate) sftp_drawer_height: f32,
    pub(crate) active_resize: Option<ActiveResize>,
    pub(crate) welcome_quick_connect: bool,
    pub(crate) welcome_qc_host: Entity<TextInput>,
    pub(crate) welcome_qc_port: Entity<TextInput>,
    pub(crate) welcome_qc_user: Entity<TextInput>,
    pub(crate) welcome_qc_pass: Entity<TextInput>,
}

impl HyperShellWorkspace {
    pub(crate) fn load_cached_host_properties(&mut self, host_id: &str) {
        if self.host_props_cache.contains_key(host_id) {
            return;
        }
        if let Ok(Some(json_str)) = self.storage.load_host_properties(host_id) {
            if let Ok(props) = serde_json::from_str::<HostSystemProperties>(&json_str) {
                self.host_props_cache.insert(host_id.to_string(), props);
            }
        }
    }

    pub(crate) fn refresh_host_properties(&mut self, host_id: String, cx: &mut Context<Self>) {
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        if self.host_props_loading.contains(&host_id) {
            return;
        }
        self.host_props_loading.insert(host_id.clone());
        self.host_props_error.remove(&host_id);
        cx.notify();

        let bg = cx.background_executor().clone();
        let hid = host_id.clone();
        cx.spawn(async move |this, cx| {
            let res = bg
                .spawn(async move { fetch_host_properties(&host).map_err(|e| format!("{e:#}")) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.host_props_loading.remove(&hid);
                match res {
                    Ok(props) => {
                        if let Ok(json_str) = serde_json::to_string(&props) {
                            let _ = this.storage.save_host_properties(&hid, &json_str);
                        }
                        this.host_props_cache.insert(hid.clone(), props);
                        this.host_props_error.remove(&hid);
                    }
                    Err(err) => {
                        this.host_props_error.insert(hid.clone(), err.clone());
                        this.push_toast(ToastLevel::Error, "获取主机属性失败", err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn probe_all_hosts_reachability(&mut self, cx: &mut Context<Self>) {
        use std::net::{TcpStream, ToSocketAddrs};
        use std::time::Duration;

        let hosts: Vec<(String, String, u16)> = self
            .ssh_hosts
            .iter()
            .map(|h| (h.id.clone(), h.hostname.clone(), h.port))
            .collect();
        for (id, _, _) in &hosts {
            self.host_reachability.entry(id.clone()).or_insert(None);
        }
        let bg = cx.background_executor().clone();
        for (id, hostname, port) in hosts {
            let bg_c = bg.clone();
            cx.spawn(async move |this, cx| {
                let rtt_ms = bg_c
                    .spawn(async move {
                        let addr_str = format!("{hostname}:{port}");
                        let Ok(addrs) = addr_str.to_socket_addrs() else {
                            return None;
                        };
                        for addr in addrs {
                            let t0 = std::time::Instant::now();
                            if TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok() {
                                return Some(t0.elapsed().as_millis().max(1) as u64);
                            }
                        }
                        None
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    match rtt_ms {
                        Some(ms) => {
                            this.host_reachability.insert(id.clone(), Some(true));
                            this.host_latency_ms.insert(id, ms);
                        }
                        None => {
                            this.host_reachability.insert(id.clone(), Some(false));
                            this.host_latency_ms.remove(&id);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
    }

    fn start_clock_timer(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    if this
                        .tabs
                        .iter()
                        .any(|t| matches!(t.body, TabBody::Terminal { .. }))
                    {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn export_dir() -> PathBuf {
        dirs::download_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub(crate) fn export_hosts_as_json(&mut self, cx: &mut Context<Self>) {
        let out = Self::export_dir().join("hypershell-hosts.json");
        match serde_json::to_string_pretty(&self.ssh_hosts)
            .map_err(|e| format!("{e}"))
            .and_then(|s| fs::write(&out, s).map_err(|e| format!("{e}")))
        {
            Ok(()) => self.push_toast(
                ToastLevel::Success,
                "导出 JSON 成功",
                format!("已导出 {} 台主机到 {}", self.ssh_hosts.len(), out.display()),
                cx,
            ),
            Err(e) => self.push_toast(ToastLevel::Error, "导出 JSON 失败", e, cx),
        }
    }

    pub(crate) fn export_hosts_as_csv(&mut self, cx: &mut Context<Self>) {
        let out = Self::export_dir().join("hypershell-hosts.csv");
        let mut buf = String::from("name,hostname,port,username,group_name,identity_file\n");
        for h in &self.ssh_hosts {
            buf.push_str(&format!(
                "\"{}\",\"{}\",{},\"{}\",\"{}\",\"{}\"\n",
                h.name.replace('"', "\"\""),
                h.hostname.replace('"', "\"\""),
                h.port,
                h.username.replace('"', "\"\""),
                h.group_name.replace('"', "\"\""),
                h.identity_file.as_deref().unwrap_or("").replace('"', "\"\""),
            ));
        }
        match fs::write(&out, buf) {
            Ok(()) => self.push_toast(
                ToastLevel::Success,
                "导出 CSV 成功",
                format!("已导出 {} 台主机到 {}", self.ssh_hosts.len(), out.display()),
                cx,
            ),
            Err(e) => self.push_toast(ToastLevel::Error, "导出 CSV 失败", format!("{e}"), cx),
        }
    }

    pub(crate) fn export_hosts_as_ssh_config(&mut self, cx: &mut Context<Self>) {
        let out = Self::export_dir().join("hypershell-ssh-config");
        let mut buf = String::new();
        for h in &self.ssh_hosts {
            let alias = h.name.replace(' ', "_");
            buf.push_str(&format!("Host {alias}\n"));
            buf.push_str(&format!("    HostName {}\n", h.hostname));
            buf.push_str(&format!("    User {}\n", h.username));
            buf.push_str(&format!("    Port {}\n", h.port));
            if let Some(ref idf) = h.identity_file {
                if !idf.is_empty() {
                    buf.push_str(&format!("    IdentityFile {idf}\n"));
                }
            }
            buf.push('\n');
        }
        match fs::write(&out, buf) {
            Ok(()) => self.push_toast(
                ToastLevel::Success,
                "导出 SSH Config 成功",
                format!("已导出 {} 台主机到 {}", self.ssh_hosts.len(), out.display()),
                cx,
            ),
            Err(e) => self.push_toast(ToastLevel::Error, "导出 SSH Config 失败", format!("{e}"), cx),
        }
    }

    pub(crate) fn import_ssh_hosts_from_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择要导入的 SSH 主机文件 (.json / .csv / ssh config)".into()),
        });
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(mut paths))) => paths.pop(),
                _ => None,
            };
            let Some(path) = picked else {
                return;
            };
            let content = match fs::read_to_string(&path) {
                Ok(c) => c,
                Err(e) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_toast(ToastLevel::Error, "读取导入文件失败", format!("{e}"), cx);
                    });
                    return;
                }
            };
            let mut parsed: Vec<SshHostEntry> = Vec::new();
            let trimmed = content.trim();
            if trimmed.starts_with('[') {
                if let Ok(list) = serde_json::from_str::<Vec<SshHostEntry>>(trimmed) {
                    parsed = list;
                }
            } else if trimmed.lines().next().map(|l| l.contains("hostname")).unwrap_or(false) {
                for line in trimmed.lines().skip(1) {
                    let cols: Vec<String> = line
                        .split(',')
                        .map(|c| c.trim().trim_matches('"').to_string())
                        .collect();
                    if cols.len() >= 2 && !cols[1].is_empty() {
                        parsed.push(SshHostEntry {
                            id: Uuid::new_v4().to_string(),
                            name: if cols[0].is_empty() { cols[1].clone() } else { cols[0].clone() },
                            hostname: cols[1].clone(),
                            port: cols.get(2).and_then(|p| p.parse().ok()).unwrap_or(22),
                            username: cols.get(3).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "root".into()),
                            group_name: cols.get(4).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "UNGROUPED".into()),
                            color: String::new(),
                            password: None,
                            identity_file: cols.get(5).filter(|s| !s.is_empty()).cloned(),
                            passphrase: None,
                        });
                    }
                }
            } else {
                // Parse OpenSSH config format
                let mut cur_name: Option<String> = None;
                let mut cur_host = String::new();
                let mut cur_user = "root".to_string();
                let mut cur_port: u16 = 22;
                let mut cur_id: Option<String> = None;
                let flush = |name: &mut Option<String>,
                             host: &mut String,
                             user: &mut String,
                             port: &mut u16,
                             idf: &mut Option<String>,
                             out: &mut Vec<SshHostEntry>| {
                    if let Some(n) = name.take() {
                        if !host.is_empty() && n != "*" {
                            out.push(SshHostEntry {
                                id: Uuid::new_v4().to_string(),
                                name: n,
                                hostname: std::mem::take(host),
                                port: *port,
                                username: std::mem::replace(user, "root".into()),
                                group_name: "UNGROUPED".into(),
                                color: String::new(),
                                password: None,
                                identity_file: idf.take(),
                                passphrase: None,
                            });
                        } else {
                            host.clear();
                            *user = "root".into();
                            *idf = None;
                        }
                        *port = 22;
                    }
                };
                for line in trimmed.lines() {
                    let l = line.trim();
                    if l.is_empty() || l.starts_with('#') {
                        continue;
                    }
                    let mut parts = l.split_whitespace();
                    let Some(key) = parts.next() else { continue };
                    let val = parts.collect::<Vec<_>>().join(" ");
                    match key.to_ascii_lowercase().as_str() {
                        "host" => {
                            flush(&mut cur_name, &mut cur_host, &mut cur_user, &mut cur_port, &mut cur_id, &mut parsed);
                            cur_name = Some(val);
                        }
                        "hostname" => cur_host = val,
                        "user" => cur_user = val,
                        "port" => cur_port = val.parse().unwrap_or(22),
                        "identityfile" => cur_id = Some(val),
                        _ => {}
                    }
                }
                flush(&mut cur_name, &mut cur_host, &mut cur_user, &mut cur_port, &mut cur_id, &mut parsed);
            }

            let _ = this.update(cx, |this, cx| {
                if parsed.is_empty() {
                    this.push_toast(
                        ToastLevel::Warning,
                        "未解析到主机",
                        "请检查文件格式（支持 JSON / CSV / OpenSSH config）",
                        cx,
                    );
                    return;
                }
                let count = parsed.len();
                for mut h in parsed {
                    if h.id.is_empty() {
                        h.id = Uuid::new_v4().to_string();
                    }
                    let _ = this.storage.upsert_host(&h);
                }
                this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                this.probe_all_hosts_reachability(cx);
                this.push_toast(
                    ToastLevel::Success,
                    "导入 SSH 主机成功",
                    format!("已导入 {count} 台主机"),
                    cx,
                );
                cx.notify();
            });
        })
        .detach();
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new_with_mode(LaunchMode::Normal, window, cx)
    }

    pub fn new_with_mode(mode: LaunchMode, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let is_sftp_only = matches!(mode, LaunchMode::SftpOnly { .. });
        let storage = Storage::open_default().expect("Failed to open SQLite database");
        let settings = storage.load_settings();
        let mut local_shells = if is_sftp_only {
            Vec::new()
        } else {
            detect_local_shells()
        };
        if !is_sftp_only {
            for cp in &settings.custom_local_profiles {
                if !local_shells.iter().any(|s| s.id == cp.id) {
                    local_shells.push(LocalShellProfile {
                        id: cp.id.clone(),
                        label: cp.name.clone(),
                        program: cp.executable.clone(),
                        args: cp
                            .args
                            .split_whitespace()
                            .map(|s| s.to_string())
                            .collect(),
                    });
                }
            }
        }
        let ssh_hosts = storage.list_hosts().unwrap_or_default();
        let plugins = list_active_plugins(&settings.uninstalled_plugins);
        let tunnels = if is_sftp_only {
            Vec::new()
        } else {
            storage.list_tunnels().unwrap_or_default()
        };
        let _ = storage.append_log(
            "INFO",
            "app",
            if is_sftp_only {
                "HyperShell SFTP started"
            } else {
                "HyperShell started"
            },
            None,
        );

        let mcp_plugin_active = !is_sftp_only
            && plugins.iter().any(|p| {
                !settings.disabled_plugins.iter().any(|id| id == &p.id)
                    && p.capabilities.contains(&PluginCapability::McpServer)
                    && p.permissions.contains(&PluginPermission::NetworkListen)
            });
        let mcp_handle = if !is_sftp_only && settings.mcp.enabled && mcp_plugin_active {
            Some(spawn_mcp_server_background(
                storage.clone(),
                settings.mcp.clone(),
            ))
        } else {
            None
        };

        let logs = if is_sftp_only {
            Vec::new()
        } else {
            storage.list_logs(200).unwrap_or_default()
        };
        let first_host_id = ssh_hosts.first().map(|h| h.id.clone());
        let ops_filter_input = cx.new(|cx| TextInput::new("筛选 PID、用户、端口、程序或命令...", cx));
        crate::text_input::set_global_input_theme(theme_by_id(settings.theme));
        let loaded_mon_history = if is_sftp_only {
            HashMap::new()
        } else {
            load_monitor_history()
        };
        let host_search_input = cx.new(|cx| TextInput::new("搜索主机...", cx));
        let quick_cmd_filter = cx.new(|cx| TextInput::new("筛选命令", cx));
        let quick_cmd_title_input = cx.new(|cx| TextInput::new("指令名称（如：重启 Nginx）", cx));
        let quick_cmd_group_input =
            cx.new(|cx| TextInput::new("分组名称（如：部署 / 运维，留空为默认分组）", cx));
        let quick_cmd_lines = vec![
            cx.new(|cx| TextInput::new("第 1 行命令（支持 Ctrl+V 粘贴多行自动拆分）", cx)),
        ];
        let quick_cmd_help_input =
            cx.new(|cx| TextInput::new("输入命令名（如 docker、nginx、ss、git）", cx));
        let sftp_ext_input = cx.new(|cx| TextInput::new(".ext (如 .log)", cx));
        let sftp_label_input = cx.new(|cx| TextInput::new("类型名称 (如 日志文件)", cx));
        let initial_backup_dir = settings.sftp.backup_dir.clone();
        let sftp_backup_dir_input = cx.new(|cx| {
            TextInput::new("默认 ~/.hypershell/backups", cx).with_value(initial_backup_dir)
        });
        let init_sftp_local = settings.sftp.default_local_dir.clone();
        let sftp_default_local_dir_input = cx.new(|cx| {
            TextInput::new("留空默认用户主目录", cx).with_value(init_sftp_local)
        });
        let init_sftp_remote = settings.sftp.default_remote_dir.clone();
        let sftp_default_remote_dir_input = cx.new(|cx| {
            TextInput::new("留空默认 /", cx).with_value(init_sftp_remote)
        });
        let init_mcp_port = settings.mcp.port.to_string();
        let mcp_port_input = cx.new(|cx| {
            TextInput::new("17891", cx).with_value(init_mcp_port)
        });
        let saved_workspaces = load_workspace_presets();
        let sftp_bookmarks = load_sftp_bookmarks();
        let recoverable_sessions = if is_sftp_only {
            Vec::new()
        } else {
            settings.saved_sessions.clone()
        };
        let ready = t(settings.locale, "Ready");

        let mut workspace = Self {
            storage,
            settings,
            mcp_handle,
            sftp_only: is_sftp_only,
            sidebar_open: true,
            local_expanded: true,
            show_hidden_shells: false,
            ssh_expanded: true,
            host_search_open: false,
            host_search_input,
            host_reachability: HashMap::new(),
            host_latency_ms: HashMap::new(),
            tab_opened_at: HashMap::new(),
            show_host_addresses: false,
            recoverable_sessions,
            local_shells,
            selected_local_shell_id: None,
            ssh_hosts,
            selected_host_id: None,
            sftp_bookmarks,
            plugins,
            plugins_builtin_expanded: true,
            plugins_external_expanded: true,
            plugin_status: None,
            plugins_pending_restart: false,
            tunnels,
            active_tunnels: HashMap::new(),
            logs,
            global_sftp_logs: Vec::new(),
            sftp_hash_checked_hosts: HashSet::new(),
            sftp_hash_helpers: HashMap::new(),
            next_sftp_log_id: 1,
            log_filter: LogFilter::All,
            tabs: Vec::new(),
            tab_bar_scroll: gpui::ScrollHandle::new(),
            pane_tab_layouts: std::cell::RefCell::new(HashMap::new()),
            tab_bar_viewport_width: 0,
            pane_split_bounds: std::rc::Rc::new(std::cell::RefCell::new(HashMap::new())),
            active_tab_id: None,
            split_tab_id: None,
            split_vertical: false,
            next_tab_id: 1,
            panes: vec![PaneGroup {
                id: 1,
                tab_ids: Vec::new(),
                active_tab_id: None,
            }],
            split_root: SplitNode::Leaf(1),
            active_pane_id: 1,
            next_pane_id: 2,
            status_message: ready.into(),
            monitor_state: MonitorState {
                selected_host_id: first_host_id.clone(),
                host_dropdown_open: false,
                time_range: MonitorTimeRange::Live,
                watched_host_ids: first_host_id.clone().into_iter().collect(),
                snapshots: Vec::new(),
                latest_by_host: HashMap::new(),
                history: loaded_mon_history,
                last_io_counters: HashMap::new(),
                interval_secs: 5,
                paused: false,
                is_refreshing: false,
                refresh_pending: false,
                status: "持续监控中".into(),
            },
            ops_state: OpsState {
                host_id: first_host_id.clone(),
                host_dropdown_open: false,
                sub_tab: OpsSubTab::Processes,
                filter_input: ops_filter_input,
                processes: Vec::new(),
                selected_pid: None,
                selected_port_key: None,
                selected_pid_detail: None,
                ports: Vec::new(),
                auto_refresh_secs: 0,
                proc_sort: (ProcSortField::Cpu, false),
                port_sort: (PortSortField::Port, true),
                list_scroll: gpui::ScrollHandle::new(),
                is_loading: false,
                refresh_generation: 0,
                status: "选择主机后点击刷新".into(),
            },
            container_state: ContainerState {
                host_id: first_host_id,
                host_dropdown_open: false,
                runtime: ContainerRuntime::Docker,
                filter_input: cx.new(|cx| TextInput::new("按容器名称或镜像筛选...", cx)),
                containers: Vec::new(),
                is_loading: false,
                refresh_generation: 0,
                status: "选择主机与容器引擎后点击刷新".into(),
            },
            modal: ActiveModal::None,
            context_menu: None,
            broadcast_enabled: false,
            broadcast_target_tabs: Vec::new(),
            broadcast_router: std::sync::Arc::new(std::sync::Mutex::new(
                BroadcastRouter::default(),
            )),
            right_sidebar: RightSidebarMode::None,
            quick_cmd_tab: QuickCommandsTab::Snippets,
            quick_cmd_filter,
            quick_cmd_expanded_cats: HashSet::new(),
            quick_cmd_form_open: false,
            quick_cmd_editing_id: None,
            quick_cmd_title_input,
            quick_cmd_group_input,
            quick_cmd_lines,
            quick_cmd_collapsed_groups: HashSet::new(),
            quick_cmd_help_open: false,
            quick_cmd_help_input,
            quick_cmd_help_loading: false,
            right_monitor_tab: RightMonitorTab::Overview,
            saved_workspaces,
            expanded_workspace_ids: HashSet::new(),
            ws_create_form_open: false,
            ws_selected_shells: HashSet::new(),
            ws_selected_hosts: HashSet::new(),
            host_props_cache: HashMap::new(),
            host_props_scroll: gpui::ScrollHandle::new(),
            scroll_handles: std::cell::RefCell::new(HashMap::new()),
            update_available_version: None,
            update_release_url: None,
            update_checking: false,
            ssh_keys_cache: Vec::new(),
            ssh_keys_loading: false,
            custom_theme_draft: None,
            host_props_loading: HashSet::new(),
            host_props_error: HashMap::new(),
            sftp_ext_input,
            sftp_label_input,
            sftp_backup_dir_input,
            sftp_default_local_dir_input,
            sftp_default_remote_dir_input,
            mcp_port_input,
            mcp_token_visible: false,
            toasts: Vec::new(),
            next_toast_id: 1,
            open_dropdown_id: None,
            sidebar_width: 240.0,
            right_sidebar_width: 320.0,
            sftp_split_ratio: 0.5,
            sftp_drawer_height: 150.0,
            active_resize: None,
            welcome_quick_connect: false,
            welcome_qc_host: cx.new(|cx| TextInput::new("主机名或 IP 地址", cx)),
            welcome_qc_port: cx.new(|cx| TextInput::new("22", cx).with_value("22")),
            welcome_qc_user: cx.new(|cx| TextInput::new("用户名", cx)),
            welcome_qc_pass: cx.new(|cx| TextInput::new("密码（可选）", cx).password()),
        };

        if !is_sftp_only {
            workspace.start_monitor_timer(cx);
            workspace.start_ops_timer(cx);
            workspace.start_clock_timer(cx);
        }
        workspace.check_for_updates(true, cx);
        workspace.probe_all_hosts_reachability(cx);

        cx.observe_keystrokes(|this, event, window, cx| {
            let keystroke = &event.keystroke;
            let control = keystroke.modifiers.control || keystroke.modifiers.platform;
            if control
                && !keystroke.modifiers.shift
                && keystroke.key.eq_ignore_ascii_case("k")
            {
                let input = cx.new(|cx| {
                    TextInput::new("Search terminals, hosts, groups...", cx)
                });
                input.read(cx).focus_handle().clone().focus(window, cx);
                this.modal = ActiveModal::QuickSearch {
                    input,
                    selected_idx: 0,
                };
                cx.notify();
            }
        })
        .detach();

        match mode {
            LaunchMode::SftpOnly { host } => {
                let target_id = host.and_then(|key| {
                    workspace
                        .ssh_hosts
                        .iter()
                        .find(|h| h.id == key || h.name.eq_ignore_ascii_case(&key))
                        .map(|h| h.id.clone())
                });
                workspace.open_sftp_tab(target_id, cx);
            }
            LaunchMode::Normal => {
                // Start cleanly on the Welcome Screen (matching Electron HyperShell!)
            }
        }

        workspace
    }

    pub(crate) fn snapshot_open_sessions(&mut self) {
        let mut saved = Vec::new();
        for tab in &self.tabs {
            match &tab.body {
                TabBody::Terminal {
                    host_id: Some(hid), ..
                } => saved.push(SavedSessionTab {
                    kind: "ssh".into(),
                    target_id: hid.clone(),
                    label: tab.title.to_string(),
                }),
                TabBody::Terminal { host_id: None, .. } => {
                    if let Some(shell) = self
                        .local_shells
                        .iter()
                        .find(|s| s.label == tab.title.as_ref())
                    {
                        saved.push(SavedSessionTab {
                            kind: "local".into(),
                            target_id: shell.id.clone(),
                            label: shell.label.clone(),
                        });
                    }
                }
                TabBody::Sftp(state) => {
                    if let Some(ref hid) = state.host_id {
                        saved.push(SavedSessionTab {
                            kind: "sftp".into(),
                            target_id: hid.clone(),
                            label: tab.title.to_string(),
                        });
                    }
                }
                _ => {}
            }
        }
        self.settings.saved_sessions = saved;
        self.persist_settings();
    }

    pub(crate) fn restore_saved_sessions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let to_restore = std::mem::take(&mut self.recoverable_sessions);
        for item in to_restore {
            match item.kind.as_str() {
                "local" => {
                    if let Some(shell) = self
                        .local_shells
                        .iter()
                        .find(|s| s.id == item.target_id)
                        .cloned()
                    {
                        self.open_local_tab(shell, false, window, cx);
                    }
                }
                "ssh" => {
                    if let Some(host) = self
                        .ssh_hosts
                        .iter()
                        .find(|h| h.id == item.target_id)
                        .cloned()
                    {
                        self.open_ssh_tab(host, window, cx);
                    }
                }
                "sftp" => {
                    self.open_sftp_tab(Some(item.target_id), cx);
                }
                _ => {}
            }
        }
        cx.notify();
    }

    pub(crate) fn dismiss_saved_sessions(&mut self, cx: &mut Context<Self>) {
        self.recoverable_sessions.clear();
        self.settings.saved_sessions.clear();
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn active_terminal_palette(&self) -> hypershell_core::theme::TerminalPalette {
        resolve_terminal_palette(
            &self.settings.terminal_theme,
            &self.settings.custom_terminal_themes,
        )
    }

    pub(crate) fn current_terminal_options(&self) -> TerminalOptions {
        let palette = self.active_terminal_palette();
        let mut opts = TerminalOptions::with_palette(palette);
        opts.font_size = self.settings.font_size;
        opts.font_family = self.settings.font_family.clone();
        opts.cursor_blink = self.settings.cursor_blink;
        opts.auto_highlight = self.settings.terminal_auto_highlight;
        opts
    }

    pub(crate) fn persist_settings(&self) {
        let _ = self.storage.save_settings(&self.settings);
    }

    pub(crate) fn local_shell_color(&self, profile_id: &str) -> Option<u32> {
        self.settings
            .custom_local_profiles
            .iter()
            .find(|p| p.id == profile_id && !p.color.trim().is_empty())
            .map(|p| parse_hex_color(&p.color, 0x0284c7))
    }

    pub(crate) fn open_local_tab(
        &mut self,
        profile: LocalShellProfile,
        as_split: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let options = self.current_terminal_options();
        let cols = options.cols as u16;
        let rows = options.rows as u16;

        match spawn_local_pty(&profile, cols, rows) {
            Ok(streams) => {
                let pty_master = streams.master;
                let resize_cb = move |new_cols: usize, new_rows: usize| {
                    let _ = pty_master.lock().resize(PtySize {
                        cols: new_cols.max(2) as u16,
                        rows: new_rows.max(2) as u16,
                        pixel_width: 0,
                        pixel_height: 0,
                    });
                };

                let tab_id = self.next_tab_id;
                self.next_tab_id += 1;

                let bcast_router_cb = self.broadcast_router.clone();
                let view = cx.new(|cx| {
                    NativeTerminalView::new(streams.writer, streams.reader, options, cx)
                        .with_resize_callback(resize_cb)
                        .with_input_callback(move |bytes| {
                            let targets: Vec<std::sync::Arc<dyn Fn(&[u8]) + Send + Sync>> = {
                                let Ok(guard) = bcast_router_cb.lock() else {
                                    return;
                                };
                                if !guard.enabled || !guard.target_tabs.contains(&tab_id) {
                                    return;
                                }
                                guard
                                    .target_tabs
                                    .iter()
                                    .filter(|&&tid| tid != tab_id)
                                    .filter_map(|tid| guard.writers.get(tid).cloned())
                                    .collect()
                            };
                            for w in targets {
                                w(bytes);
                            }
                        })
                });
                let writer_handle = view.read(cx).clone_writer();
                if let Ok(mut guard) = self.broadcast_router.lock() {
                    guard.writers.insert(tab_id, writer_handle);
                }
                view.read(cx).focus_handle().clone().focus(window, cx);

                let local_accent = self.local_shell_color(&profile.id);
                self.tab_opened_at.insert(tab_id, std::time::Instant::now());
                self.tabs.push(WorkspaceTab {
                    id: tab_id,
                    title: profile.label.clone().into(),
                    kind: SessionKind::Local,
                    icon_path: shell_icon(&profile.id),
                    accent_override: local_accent,
                    body: TabBody::Terminal {
                        view,
                        child: Some(streams.child),
                        host_id: None,
                    },
                });
                if self.broadcast_enabled {
                    self.broadcast_target_tabs.push(tab_id);
                    self.sync_broadcast_router();
                }
                if as_split && !self.tabs.is_empty() && self.panes.len() < 4 {
                    let target_pane = self.active_pane_id;
                    let new_pane_id = self.next_pane_id;
                    self.next_pane_id += 1;
                    self.split_root.split_leaf(target_pane, new_pane_id, self.split_vertical);
                    self.panes.push(PaneGroup {
                        id: new_pane_id,
                        tab_ids: vec![tab_id],
                        active_tab_id: Some(tab_id),
                    });
                    self.active_pane_id = new_pane_id;
                    self.active_tab_id = Some(tab_id);
                } else {
                    self.register_tab_in_pane(self.active_pane_id, tab_id);
                }
                let _ = self
                    .storage
                    .record_connection(None, &profile.label, &profile.program, "local");
                self.status_message = profile.label.into();
                self.snapshot_open_sessions();
                self.scroll_tabs_to_end(cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{}: {}", profile.label, err);
                let _ = self.storage.append_log("ERROR", "app", &msg, None);
                self.status_message = msg.clone().into();
                self.push_toast(ToastLevel::Error, "启动本地终端失败", msg, cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn submit_welcome_quick_connect(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let hostname = self.welcome_qc_host.read(cx).value().trim().to_string();
        if hostname.is_empty() {
            self.push_toast(
                ToastLevel::Warning,
                "信息不完整",
                "请输入主机名或 IP 地址",
                cx,
            );
            cx.notify();
            return;
        }
        let port = self
            .welcome_qc_port
            .read(cx)
            .value()
            .trim()
            .parse::<u16>()
            .unwrap_or(22);
        let username = {
            let u = self.welcome_qc_user.read(cx).value().trim().to_string();
            if u.is_empty() {
                "root".to_string()
            } else {
                u
            }
        };
        let password = {
            let p = self.welcome_qc_pass.read(cx).value().to_string();
            if p.is_empty() { None } else { Some(p) }
        };
        let entry = SshHostEntry {
            id: format!("quick-{}", Uuid::new_v4()),
            name: hostname.clone(),
            hostname,
            port,
            username,
            group_name: "QUICK".into(),
            color: String::new(),
            password,
            identity_file: None,
            passphrase: None,
        };
        self.welcome_quick_connect = false;
        self.welcome_qc_pass
            .update(cx, |inp, cx| inp.set_value(String::new(), cx));
        self.open_ssh_tab(entry, window, cx);
    }

    pub(crate) fn open_ssh_tab(
        &mut self,
        host: SshHostEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let options = self.current_terminal_options();
        let cols = options.cols as u16;
        let rows = options.rows as u16;
        let streams = spawn_ssh_session(host.clone(), cols, rows);

        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;

        let resizer = streams.resizer;
        let bcast_router_cb = self.broadcast_router.clone();
        let view = cx.new(|cx| {
            NativeTerminalView::new(streams.writer, streams.reader, options, cx)
                .with_resize_callback(move |c, r| resizer(c, r))
                .with_input_callback(move |bytes| {
                    let targets: Vec<std::sync::Arc<dyn Fn(&[u8]) + Send + Sync>> = {
                        let Ok(guard) = bcast_router_cb.lock() else {
                            return;
                        };
                        if !guard.enabled || !guard.target_tabs.contains(&tab_id) {
                            return;
                        }
                        guard
                            .target_tabs
                            .iter()
                            .filter(|&&tid| tid != tab_id)
                            .filter_map(|tid| guard.writers.get(tid).cloned())
                            .collect()
                    };
                    for w in targets {
                        w(bytes);
                    }
                })
        });
        let writer_handle = view.read(cx).clone_writer();
        if let Ok(mut guard) = self.broadcast_router.lock() {
            guard.writers.insert(tab_id, writer_handle);
        }
        view.read(cx).focus_handle().clone().focus(window, cx);

        let host_accent = parse_hex_color(&host.color, 0x059669);
        self.tab_opened_at.insert(tab_id, std::time::Instant::now());
        self.tabs.push(WorkspaceTab {
            id: tab_id,
            title: format!("{}@{}", host.username, host.name).into(),
            kind: SessionKind::Ssh,
            icon_path: ICON_SERVER,
            accent_override: Some(host_accent),
            body: TabBody::Terminal {
                view,
                child: None,
                host_id: Some(host.id.clone()),
            },
        });
        if self.broadcast_enabled {
            self.broadcast_target_tabs.push(tab_id);
            self.sync_broadcast_router();
        }
        self.register_tab_in_pane(self.active_pane_id, tab_id);
        self.scroll_tabs_to_end(cx);
        let safe_label = format!("{}@{}", host.username, host.name);
        let _ = self
            .storage
            .record_connection(Some(&host.id), &host.name, &safe_label, "ssh");
        let _ = self
            .storage
            .append_log("INFO", "ssh", &format!("Opened SSH session: {safe_label}"), None);
        self.status_message = safe_label.into();
        self.snapshot_open_sessions();
        self.refresh_host_properties(host.id.clone(), cx);
        cx.notify();
    }

    pub(crate) fn open_sftp_tab(&mut self, host_id: Option<String>, cx: &mut Context<Self>) {
        self.open_sftp_tab_at(host_id, None, cx);
    }

    pub(crate) fn open_sftp_tab_at(
        &mut self,
        host_id: Option<String>,
        remote_dir_override: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let resolved_host = host_id
            .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));

        if let Some(id) = resolved_host.as_deref() {
            self.sftp_check_hash_tool_once(id, cx);
        }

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

        let home_dir = {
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

    fn is_likely_binary(bytes: &[u8]) -> bool {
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
                let raw = if bytes.len() > 65_536 {
                    format!(
                        "{}\n\n... [已截断，共 {} B]",
                        String::from_utf8_lossy(&bytes[..65_536]),
                        bytes.len()
                    )
                } else {
                    String::from_utf8_lossy(&bytes).into_owned()
                };
                let text = raw.replace('\0', "");
                let can_inline_edit = !text.contains('\n') && text.chars().count() <= 4096;
                if let Some(s) = self.sftp_state_mut(tab_id) {
                    if can_inline_edit {
                        let inp = s.preview_edit_input.clone();
                        let t_c = text.clone();
                        inp.update(cx, |i, cx| i.set_value(t_c, cx));
                    }
                    s.preview_file = Some((path_str.clone(), text));
                    s.preview_is_local = true;
                    s.preview_editing = can_inline_edit;
                    s.status = format!("预览本地文件: {path_str} ({} B)", bytes.len());
                }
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

    pub(crate) fn is_plugin_enabled(&self, plugin_id: &str) -> bool {
        !self.settings.disabled_plugins.iter().any(|id| id == plugin_id)
    }

    /// Decoupled capability query: host UI checks declared capabilities, never hardcoded plugin IDs.
    pub(crate) fn has_capability(&self, cap: PluginCapability) -> bool {
        self.plugins
            .iter()
            .any(|p| self.is_plugin_enabled(&p.id) && p.capabilities.contains(&cap))
    }

    /// Permission check for plugin runtime operations.
    pub(crate) fn plugin_has_permission(&self, plugin_id: &str, perm: PluginPermission) -> bool {
        self.plugins
            .iter()
            .find(|p| p.id == plugin_id && self.is_plugin_enabled(&p.id))
            .is_some_and(|p| p.permissions.contains(&perm))
    }

    /// Map a plugin's declarative icon key to a bundled SVG asset.
    pub(crate) fn plugin_icon_asset(key: Option<&str>) -> &'static str {
        match key {
            Some("folder") => ICON_FOLDER,
            Some("server") => ICON_SERVER,
            Some("cpu") => ICON_CPU,
            Some("docker") => ICON_DOCKER,
            Some("network") => ICON_NETWORK,
            Some("activity") => ICON_ACTIVITY,
            Some("logs") => ICON_LOGS,
            Some("terminal") => ICON_TERMINAL,
            Some("broadcast") => ICON_BROADCAST,
            Some("list") => ICON_LIST,
            _ => ICON_PUZZLE,
        }
    }

    /// Unified router for host-scoped plugin slot actions (host context menu & terminal toolbar).
    pub(crate) fn dispatch_host_plugin_contribution(
        &mut self,
        plugin_id: &str,
        contrib_id: &str,
        host_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        match contrib_id {
            "host.process_manager" | "term.process_manager" => {
                if let Some(hid) = host_id {
                    self.ops_state.host_id = Some(hid);
                } else if self.ops_state.host_id.is_none() {
                    self.ops_state.host_id = self
                        .selected_host_id
                        .clone()
                        .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));
                }
                self.ops_state.sub_tab = OpsSubTab::Processes;
                self.open_singleton_tab(SessionKind::Ops, "进程与端口", ICON_CPU, cx);
                self.ops_refresh(cx);
            }
            "host.containers" | "term.containers" => {
                if let Some(hid) = host_id {
                    self.container_state.host_id = Some(hid);
                } else if self.container_state.host_id.is_none() {
                    self.container_state.host_id = self
                        .selected_host_id
                        .clone()
                        .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));
                }
                self.open_singleton_tab(SessionKind::Containers, "容器管理", ICON_DOCKER, cx);
                self.containers_refresh(cx);
            }
            "host.tunnels" | "term.tunnels" => {
                self.tunnels = self.storage.list_tunnels().unwrap_or_default();
                self.open_singleton_tab(SessionKind::Tunnels, "SSH 隧道", ICON_NETWORK, cx);
            }
            _ => {
                self.invoke_plugin_contribution(plugin_id, contrib_id, host_id, cx);
            }
        }
    }

    /// Unified router for host-properties slot actions registered by plugins.
    pub(crate) fn dispatch_host_properties_contribution(
        &mut self,
        plugin_id: &str,
        contrib_id: &str,
        host_id: String,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::None;
        match contrib_id {
            "host.open_sftp" => {
                self.open_sftp_tab(Some(host_id), cx);
            }
            _ => {
                self.invoke_plugin_contribution(plugin_id, contrib_id, Some(host_id), cx);
            }
        }
    }

    /// Collect all dynamic UI contributions registered by enabled plugins for a given slot.
    pub(crate) fn slot_contributions(
        &self,
        slot: PluginSlot,
    ) -> Vec<(PluginDescriptor, PluginContribution)> {
        let mut out = Vec::new();
        for p in &self.plugins {
            if !self.is_plugin_enabled(&p.id) || !p.permissions.contains(&PluginPermission::UiPanel)
            {
                continue;
            }
            for c in &p.contributions {
                if c.slot == slot {
                    out.push((p.clone(), c.clone()));
                }
            }
        }
        out
    }

    /// Permission-checked invocation gateway for any plugin slot contribution.
    pub(crate) fn invoke_plugin_contribution(
        &mut self,
        plugin_id: &str,
        contribution_id: &str,
        host_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(plugin) = self
            .plugins
            .iter()
            .find(|p| p.id == plugin_id && self.is_plugin_enabled(&p.id))
            .cloned()
        else {
            self.push_toast(
                ToastLevel::Warning,
                "插件不可用",
                format!("插件 {plugin_id} 当前未启用或已卸载"),
                cx,
            );
            cx.notify();
            return;
        };
        let Some(contrib) = plugin
            .contributions
            .iter()
            .find(|c| c.id == contribution_id)
            .cloned()
        else {
            return;
        };

        let host_name = host_id.as_deref().and_then(|hid| {
            self.ssh_hosts
                .iter()
                .find(|h| h.id == hid)
                .map(|h| h.name.clone())
        });
        let active_tab_title = self.active_tab_id.and_then(|tid| {
            self.tabs
                .iter()
                .find(|t| t.id == tid)
                .map(|t| t.title.to_string())
        });
        let inv_ctx = PluginInvocationContext {
            host_id,
            host_name,
            active_tab_title,
        };

        let storage = self.storage.clone();
        let label = contrib.label.clone();
        self.status_message = format!("正在执行插件扩展: {label}...").into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { run_plugin_contribution(&plugin, Some(&contrib), &inv_ctx) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(out) => {
                        let summary = out.lines().next().unwrap_or("执行完成").to_string();
                        let _ = storage.append_log(
                            "INFO",
                            "plugin",
                            &format!("[{label}] {summary}"),
                            Some(&out),
                        );
                        this.status_message = summary.clone().into();
                        this.push_toast(ToastLevel::Success, label, summary, cx);
                    }
                    Err(e) => {
                        let msg = format!("{e:#}");
                        let _ = storage.append_log(
                            "ERROR",
                            "plugin",
                            &format!("[{label}] {msg}"),
                            None,
                        );
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Error, format!("{label} 失败"), msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Whether the currently focused tab is a terminal tab (SSH or Local).
    pub(crate) fn is_active_tab_host_terminal(&self) -> bool {
        let Some(active_id) = self.active_tab_id else {
            return false;
        };
        self.tabs
            .iter()
            .find(|t| t.id == active_id)
            .is_some_and(|t| matches!(t.body, TabBody::Terminal { .. }))
    }

    pub(crate) fn scroll_handle(&self, key: &str) -> gpui::ScrollHandle {
        let mut map = self.scroll_handles.borrow_mut();
        map.entry(key.to_string()).or_default().clone()
    }

    pub(crate) fn sync_broadcast_router(&self) {
        if let Ok(mut guard) = self.broadcast_router.lock() {
            guard.enabled = self.broadcast_enabled;
            guard.target_tabs = self.broadcast_target_tabs.iter().copied().collect();
        }
    }

    pub(crate) fn request_send_quick_command(
        &mut self,
        snippet_id: Option<String>,
        title: String,
        command: String,
        execute_enter: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.broadcast_enabled && !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法发送指令",
                "请先聚焦在终端页签下，或开启「命令广播」后再发送",
                cx,
            );
            cx.notify();
            return;
        }
        self.modal = ActiveModal::QuickCmdConfirm {
            snippet_id,
            title,
            command,
            execute_enter,
        };
        cx.notify();
    }

    pub(crate) fn toggle_broadcast(&mut self, cx: &mut Context<Self>) {
        if !self.has_capability(PluginCapability::CommandBroadcast) {
            self.broadcast_enabled = false;
            self.sync_broadcast_router();
            self.push_toast(
                ToastLevel::Warning,
                "命令广播不可用",
                "提供命令广播能力的插件当前未启用",
                cx,
            );
            cx.notify();
            return;
        }
        if self.broadcast_enabled {
            self.broadcast_enabled = false;
            self.sync_broadcast_router();
            cx.notify();
            return;
        }
        if !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法开启命令广播",
                "请先聚焦在终端页签下，再开启命令广播",
                cx,
            );
            cx.notify();
            return;
        }
        self.broadcast_enabled = true;
        self.broadcast_target_tabs = self
            .tabs
            .iter()
            .filter(|t| matches!(t.body, TabBody::Terminal { .. }))
            .map(|t| t.id)
            .collect();
        self.sync_broadcast_router();
        cx.notify();
    }

    pub(crate) fn toggle_quick_commands(&mut self, cx: &mut Context<Self>) {
        if matches!(self.right_sidebar, RightSidebarMode::QuickCommands) {
            self.right_sidebar = RightSidebarMode::None;
            cx.notify();
            return;
        }
        if !self.broadcast_enabled && !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法打开快捷指令中心",
                "请先聚焦在终端页签下，再打开快捷指令中心",
                cx,
            );
            cx.notify();
            return;
        }
        self.right_sidebar = RightSidebarMode::QuickCommands;
        cx.notify();
    }

    fn reconcile_plugin_ui_state(&mut self) {
        if !self.has_capability(PluginCapability::QuickCommands)
            && matches!(self.right_sidebar, RightSidebarMode::QuickCommands)
        {
            self.right_sidebar = RightSidebarMode::None;
        }
        if !self.has_capability(PluginCapability::CommandBroadcast) {
            self.broadcast_enabled = false;
            self.sync_broadcast_router();
        }
        if !self.has_capability(PluginCapability::HostMonitor)
            && matches!(self.right_sidebar, RightSidebarMode::HostMonitor(_))
        {
            self.right_sidebar = RightSidebarMode::None;
        }
    }

    pub(crate) fn restart_application(&self) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            let args: Vec<String> = std::env::args().skip(1).collect();
            cmd.args(args);
            let _ = cmd.spawn();
        }
        std::process::exit(0);
    }

    pub(crate) fn toggle_plugin(&mut self, plugin_id: &str, cx: &mut Context<Self>) {
        if let Some(pos) = self
            .settings
            .disabled_plugins
            .iter()
            .position(|id| id == plugin_id)
        {
            self.settings.disabled_plugins.remove(pos);
        } else {
            self.settings.disabled_plugins.push(plugin_id.to_string());
        }
        self.persist_settings();
        self.reconcile_plugin_ui_state();
        self.plugins_pending_restart = true;
        self.modal = ActiveModal::PluginRestartRequired {
            force_mandatory: false,
        };
        cx.notify();
    }

    pub(crate) fn reload_plugins(&mut self, cx: &mut Context<Self>) {
        self.plugins = list_active_plugins(&self.settings.uninstalled_plugins);
        self.reconcile_plugin_ui_state();
        let msg = format!("已刷新，当前共加载 {} 个插件", self.plugins.len());
        self.plugin_status = Some(msg.clone());
        self.status_message = msg.into();
        cx.notify();
    }

    pub(crate) fn create_plugin_template(&mut self, cx: &mut Context<Self>) {
        let count = self.plugins.iter().filter(|p| !p.builtin).count() + 1;
        let slug = format!("custom-plugin-{count}");
        match scaffold_external_plugin(&slug) {
            Ok(dir) => {
                self.plugins = list_active_plugins(&self.settings.uninstalled_plugins);
                let msg = format!("已新建外置插件模板: {}", dir.display());
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.into();
                let _ = self.storage.append_log(
                    "INFO",
                    "plugin",
                    &format!("Scaffolded external plugin org.hypershell.{slug}"),
                    Some(&dir.display().to_string()),
                );
            }
            Err(e) => {
                let msg = format!("新建插件失败: {e:#}");
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.into();
            }
        }
        cx.notify();
    }

    pub(crate) fn run_plugin_async(&mut self, plugin: PluginDescriptor, cx: &mut Context<Self>) {
        if !self.plugin_has_permission(&plugin.id, PluginPermission::LocalExec) {
            self.push_toast(
                ToastLevel::Warning,
                "权限不足",
                format!("插件 {} 未声明「本地命令执行」权限，已拒绝运行", plugin.name),
                cx,
            );
            cx.notify();
            return;
        }
        let storage = self.storage.clone();
        let start_msg = format!("正在运行插件 {}...", plugin.name);
        self.plugin_status = Some(start_msg.clone());
        self.status_message = start_msg.into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { run_external_plugin(&plugin) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(out) => {
                        let summary = out.lines().next().unwrap_or("插件运行完成").to_string();
                        let _ = storage.append_log("INFO", "plugin", &summary, Some(&out));
                        this.plugin_status = Some(format!("运行输出: {summary}"));
                        this.status_message = summary.clone().into();
                        this.push_toast(ToastLevel::Success, "插件运行完成", summary, cx);
                    }
                    Err(e) => {
                        let msg = format!("插件运行失败: {e:#}");
                        let _ = storage.append_log("ERROR", "plugin", &msg, None);
                        this.plugin_status = Some(msg.clone());
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Error, "插件运行失败", msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn install_plugin_from_dialog(&mut self, cx: &mut Context<Self>) {
        let storage = self.storage.clone();
        let existing_ids: Vec<String> = self.plugins.iter().map(|p| p.id.clone()).collect();
        self.plugin_status = Some("正在打开文件选择器，可多选 .hsplugin / .zip 插件包...".into());
        self.status_message = "请选择一个或多个 .hsplugin 插件包...".into();
        cx.notify();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("选择 HyperShell 外置插件包 (.hsplugin / .zip，支持多选安装或更新)".into()),
        });
        cx.spawn(async move |this, cx| {
            let paths = match rx.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => paths,
                _ => {
                    let _ = this.update(cx, |this, cx| {
                        this.plugin_status = Some("已取消安装/更新插件".into());
                        this.status_message = "已取消安装/更新插件".into();
                        cx.notify();
                    });
                    return;
                }
            };
            let results = cx
                .background_executor()
                .spawn(async move {
                    let mut out = Vec::new();
                    for path in paths {
                        let r = install_or_update_external_plugin(&path, &existing_ids);
                        out.push((path, r));
                    }
                    out
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let mut installed = Vec::new();
                let mut updated = Vec::new();
                let mut failed = Vec::new();
                for (path, res) in results {
                    match res {
                        Ok((desc, was_update)) => {
                            this.settings.uninstalled_plugins.retain(|id| id != &desc.id);
                            let label = format!("{} v{}", desc.name, desc.version);
                            if was_update {
                                updated.push(label);
                            } else {
                                installed.push(label);
                            }
                        }
                        Err(e) => {
                            let fname = path
                                .file_name()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.display().to_string());
                            failed.push(format!("{fname}: {e:#}"));
                        }
                    }
                }
                if !installed.is_empty() || !updated.is_empty() {
                    this.persist_settings();
                    this.plugins = list_active_plugins(&this.settings.uninstalled_plugins);
                    this.reconcile_plugin_ui_state();
                    let mut parts = Vec::new();
                    if !installed.is_empty() {
                        parts.push(format!("新安装 {}: {}", installed.len(), installed.join("、")));
                    }
                    if !updated.is_empty() {
                        parts.push(format!("已更新 {}: {}", updated.len(), updated.join("、")));
                    }
                    if !failed.is_empty() {
                        parts.push(format!("失败 {}", failed.len()));
                    }
                    let summary = parts.join("；");
                    let _ = storage.append_log("INFO", "plugin", &summary, None);
                    this.plugin_status = Some(summary.clone());
                    this.status_message = summary.clone().into();
                    this.push_toast(ToastLevel::Success, "插件安装/更新完成", summary, cx);
                    this.plugins_pending_restart = true;
                    this.modal = ActiveModal::PluginRestartRequired {
                        force_mandatory: false,
                    };
                } else if !failed.is_empty() {
                    let msg = failed.join("；");
                    let _ = storage.append_log("ERROR", "plugin", &msg, None);
                    this.plugin_status = Some(msg.clone());
                    this.status_message = msg.clone().into();
                    this.push_toast(ToastLevel::Error, "插件安装失败", msg, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn pack_plugin_async(&mut self, plugin: PluginDescriptor, cx: &mut Context<Self>) {
        let Some(root_dir) = plugin.root_dir.clone() else {
            let msg = "仅支持打包外置目录插件".to_string();
            self.plugin_status = Some(msg.clone());
            self.status_message = msg.into();
            cx.notify();
            return;
        };
        let storage = self.storage.clone();
        let pname = plugin.name.clone();
        let msg = format!("正在打包插件 {pname}...");
        self.plugin_status = Some(msg.clone());
        self.status_message = msg.into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { package_external_plugin(&root_dir, None) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(out) => {
                        let msg = format!("打包成功: {}", out.display());
                        let _ = storage.append_log("INFO", "plugin", &msg, None);
                        this.plugin_status = Some(msg.clone());
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Success, "插件打包成功", msg, cx);
                    }
                    Err(e) => {
                        let msg = format!("打包失败: {e:#}");
                        let _ = storage.append_log("ERROR", "plugin", &msg, None);
                        this.plugin_status = Some(msg.clone());
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Error, "插件打包失败", msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn uninstall_plugin_by_id(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        match uninstall_external_plugin(&plugin_id) {
            Ok(_removed_dir) => {
                if !self
                    .settings
                    .uninstalled_plugins
                    .iter()
                    .any(|id| id == &plugin_id)
                {
                    self.settings.uninstalled_plugins.push(plugin_id.clone());
                }
                self.settings.disabled_plugins.retain(|id| id != &plugin_id);
                self.persist_settings();
                self.plugins = list_active_plugins(&self.settings.uninstalled_plugins);
                self.reconcile_plugin_ui_state();
                let msg = format!("已卸载外置插件: {plugin_id}");
                let _ = self.storage.append_log("INFO", "plugin", &msg, None);
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.clone().into();
                self.push_toast(ToastLevel::Info, "插件已卸载", msg, cx);
                self.plugins_pending_restart = true;
                self.modal = ActiveModal::PluginRestartRequired {
                    force_mandatory: false,
                };
            }
            Err(e) => {
                let msg = format!("卸载插件失败: {e:#}");
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.clone().into();
                self.push_toast(ToastLevel::Error, "卸载插件失败", msg, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn open_plugins_folder(&mut self, cx: &mut Context<Self>) {
        let dir = hypershell_plugins::external_plugins_dir();
        let _ = fs::create_dir_all(&dir);
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
        #[cfg(not(windows))]
        let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
        self.plugin_status = Some(format!("已打开外置插件目录: {}", dir.display()));
        cx.notify();
    }

    pub(crate) fn open_singleton_tab(
        &mut self,
        kind: SessionKind,
        title: &'static str,
        icon_path: &'static str,
        cx: &mut Context<Self>,
    ) {
        if kind == SessionKind::Sftp {
            self.open_sftp_tab(None, cx);
            return;
        }
        if let Some(existing) = self.tabs.iter().find(|t| t.kind == kind) {
            self.active_tab_id = Some(existing.id);
            if kind == SessionKind::Logs {
                self.refresh_logs(cx);
            }
            cx.notify();
            return;
        }
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;
        let body = match kind {
            SessionKind::Monitor => TabBody::Monitor,
            SessionKind::Ops => TabBody::Ops,
            SessionKind::Containers => TabBody::Containers,
            SessionKind::Tunnels => TabBody::Tunnels,
            SessionKind::Plugins => TabBody::Plugins,
            SessionKind::Logs => TabBody::Logs,
            _ => return,
        };
        self.tabs.push(WorkspaceTab {
            id: tab_id,
            title: t(self.settings.locale, title).into(),
            kind,
            icon_path,
            accent_override: None,
            body,
        });
        self.register_tab_in_pane(self.active_pane_id, tab_id);
        self.scroll_tabs_to_end(cx);
        if kind == SessionKind::Logs {
            self.refresh_logs(cx);
        }
        cx.notify();
    }

    pub(crate) fn scroll_tabs_to_end(&self, cx: &mut Context<Self>) {
        let pane_id = self.active_pane_id;
        let handle = self.tab_scroll_for_pane(pane_id);
        handle.set_offset(gpui::point(px(-1_000_000.0), px(0.0)));
        cx.spawn(async move |this, cx| {
            // Pass 0 always notifies after layout so `<` / `>` chevrons appear/disappear;
            // subsequent passes snap to the updated final max_offset().x after chevron width settles.
            for (pass, delay_ms) in [16u64, 48, 96, 180].into_iter().enumerate() {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(delay_ms))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    let max_x: f32 = this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                    let cur_x: f32 = (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x)).max(0.0);
                    if max_x > 0.0 && (pass == 0 || (max_x - cur_x).abs() > 0.5) {
                        this.tab_scroll_for_pane(pane_id)
                            .set_offset(gpui::point(px(-max_x), px(0.0)));
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn scroll_sftp_bc_to_end(handle: gpui::ScrollHandle, cx: &mut Context<Self>) {
        handle.set_offset(gpui::point(px(-1_000_000.0), px(0.0)));
        cx.spawn(async move |this, cx| {
            // Pass 0 always notifies after layout so `<` / `>` chevrons update;
            // subsequent passes snap to the exact final max_offset().x once chevron width settles.
            for (pass, delay_ms) in [16u64, 48, 96, 180].into_iter().enumerate() {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(delay_ms))
                    .await;
                let _ = this.update(cx, |_this, cx| {
                    let max_x: f32 = handle.max_offset().x.into();
                    let cur_x: f32 = (-f32::from(handle.offset().x)).max(0.0);
                    if max_x > 0.0 && (pass == 0 || (max_x - cur_x).abs() > 0.5) {
                        handle.set_offset(gpui::point(px(-max_x), px(0.0)));
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn register_tab_in_pane(&mut self, pane_id: usize, tab_id: usize) {
        if let Some(pane) = self.panes.iter_mut().find(|p| p.id == pane_id) {
            if !pane.tab_ids.contains(&tab_id) {
                pane.tab_ids.push(tab_id);
            }
            pane.active_tab_id = Some(tab_id);
            self.active_pane_id = pane_id;
        } else if let Some(pane) = self.panes.first_mut() {
            if !pane.tab_ids.contains(&tab_id) {
                pane.tab_ids.push(tab_id);
            }
            pane.active_tab_id = Some(tab_id);
            self.active_pane_id = pane.id;
        }
        self.active_tab_id = Some(tab_id);
    }

    pub(crate) fn pane_for_tab(&self, tab_id: usize) -> Option<usize> {
        self.panes
            .iter()
            .find(|p| p.tab_ids.contains(&tab_id))
            .map(|p| p.id)
    }

    pub(crate) fn focus_pane(&mut self, pane_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.panes.iter().find(|p| p.id == pane_id) {
            self.active_pane_id = pane_id;
            self.active_tab_id = pane.active_tab_id;
            if let Some(tid) = pane.active_tab_id {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == tid) {
                    if let TabBody::Terminal { ref view, .. } = tab.body {
                        view.read(cx).focus_handle().clone().focus(window, cx);
                    }
                }
            }
            cx.notify();
        }
    }

    pub(crate) fn prune_empty_panes(&mut self) {
        while self.panes.len() > 1 {
            let empty_id = self
                .panes
                .iter()
                .find(|p| p.tab_ids.is_empty())
                .map(|p| p.id);
            let Some(eid) = empty_id else {
                break;
            };
            self.panes.retain(|p| p.id != eid);
            let root = self.split_root.clone();
            if let Some(next_root) = root.remove_leaf(eid) {
                self.split_root = next_root;
            }
            if self.active_pane_id == eid {
                if let Some(first) = self.panes.first() {
                    self.active_pane_id = first.id;
                    self.active_tab_id = first.active_tab_id;
                }
            }
        }
        if self.panes.len() == 1 {
            let only_id = self.panes[0].id;
            self.split_root = SplitNode::Leaf(only_id);
            self.active_pane_id = only_id;
            self.active_tab_id = self.panes[0].active_tab_id;
        }
    }

    pub(crate) fn split_pane_with_tab(
        &mut self,
        source_tab_id: usize,
        vertical: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.panes.len() >= 4 {
            self.status_message = "最多支持同时拆分 4 个窗格".into();
            cx.notify();
            return;
        }
        let source_pane_id = self
            .pane_for_tab(source_tab_id)
            .unwrap_or(self.active_pane_id);
        let source_has_multiple = self
            .panes
            .iter()
            .find(|p| p.id == source_pane_id)
            .is_some_and(|p| p.tab_ids.len() > 1);

        let new_pane_id = self.next_pane_id;
        self.next_pane_id += 1;
        self.split_root
            .split_leaf(source_pane_id, new_pane_id, vertical);

        if source_has_multiple {
            if let Some(src) = self.panes.iter_mut().find(|p| p.id == source_pane_id) {
                src.tab_ids.retain(|&id| id != source_tab_id);
                if src.active_tab_id == Some(source_tab_id) {
                    src.active_tab_id = src.tab_ids.last().copied();
                }
            }
            self.panes.push(PaneGroup {
                id: new_pane_id,
                tab_ids: vec![source_tab_id],
                active_tab_id: Some(source_tab_id),
            });
            self.active_pane_id = new_pane_id;
            self.active_tab_id = Some(source_tab_id);
            if let Some(tab) = self.tabs.iter().find(|t| t.id == source_tab_id) {
                if let TabBody::Terminal { ref view, .. } = tab.body {
                    view.read(cx).focus_handle().clone().focus(window, cx);
                }
            }
            cx.notify();
        } else {
            self.panes.push(PaneGroup {
                id: new_pane_id,
                tab_ids: Vec::new(),
                active_tab_id: None,
            });
            self.active_pane_id = new_pane_id;
            if let Some(default_shell) = self.local_shells.first().cloned() {
                self.open_local_tab(default_shell, false, window, cx);
            } else {
                cx.notify();
            }
        }
    }

    pub(crate) fn move_tab_to_pane(
        &mut self,
        tab_id: usize,
        target_pane_id: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(src_pane_id) = self.pane_for_tab(tab_id) else {
            return;
        };
        if src_pane_id == target_pane_id {
            return;
        }
        if let Some(src) = self.panes.iter_mut().find(|p| p.id == src_pane_id) {
            src.tab_ids.retain(|&id| id != tab_id);
            if src.active_tab_id == Some(tab_id) {
                src.active_tab_id = src.tab_ids.last().copied();
            }
        }
        self.register_tab_in_pane(target_pane_id, tab_id);
        self.prune_empty_panes();
        self.focus_pane(target_pane_id, window, cx);
    }

    pub(crate) fn launch_workspace_preset(
        &mut self,
        preset: &SavedWorkspacePreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before_ids: HashSet<usize> = self.tabs.iter().map(|t| t.id).collect();
        for sid in &preset.local_shell_ids {
            if let Some(sh) = self.local_shells.iter().find(|s| &s.id == sid).cloned() {
                self.open_local_tab(sh, false, window, cx);
            }
        }
        for hid in &preset.host_ids {
            if let Some(h) = self.ssh_hosts.iter().find(|x| &x.id == hid).cloned() {
                self.open_ssh_tab(h, window, cx);
            }
        }
        let opened: Vec<usize> = self
            .tabs
            .iter()
            .map(|t| t.id)
            .filter(|id| !before_ids.contains(id))
            .collect();

        if opened.len() >= 2 && preset.layout != "1col" && preset.layout != "tabs" {
            // Reset layout to distribute opened tabs across panes according to preset.layout
            let p1 = self.next_pane_id;
            self.next_pane_id += 1;
            let p2 = self.next_pane_id;
            self.next_pane_id += 1;

            // Keep pre-existing tabs in p1 along with opened[0]
            let mut p1_tabs: Vec<usize> = self
                .tabs
                .iter()
                .map(|t| t.id)
                .filter(|id| before_ids.contains(id))
                .collect();
            p1_tabs.push(opened[0]);

            match preset.layout.as_str() {
                "3col" if opened.len() >= 3 => {
                    let p3 = self.next_pane_id;
                    self.next_pane_id += 1;
                    let p3_tabs: Vec<usize> = opened[2..].to_vec();
                    self.panes = vec![
                        PaneGroup {
                            id: p1,
                            active_tab_id: Some(opened[0]),
                            tab_ids: p1_tabs,
                        },
                        PaneGroup {
                            id: p2,
                            active_tab_id: Some(opened[1]),
                            tab_ids: vec![opened[1]],
                        },
                        PaneGroup {
                            id: p3,
                            active_tab_id: p3_tabs.first().copied(),
                            tab_ids: p3_tabs,
                        },
                    ];
                    self.split_root = SplitNode::Split {
                        vertical: false,
                        ratio: 1.0 / 3.0,
                        first: Box::new(SplitNode::Leaf(p1)),
                        second: Box::new(SplitNode::Split {
                            vertical: false,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p2)),
                            second: Box::new(SplitNode::Leaf(p3)),
                        }),
                    };
                }
                "main_right" if opened.len() >= 3 => {
                    let p3 = self.next_pane_id;
                    self.next_pane_id += 1;
                    let p3_tabs: Vec<usize> = opened[2..].to_vec();
                    self.panes = vec![
                        PaneGroup {
                            id: p1,
                            active_tab_id: Some(opened[0]),
                            tab_ids: p1_tabs,
                        },
                        PaneGroup {
                            id: p2,
                            active_tab_id: Some(opened[1]),
                            tab_ids: vec![opened[1]],
                        },
                        PaneGroup {
                            id: p3,
                            active_tab_id: p3_tabs.first().copied(),
                            tab_ids: p3_tabs,
                        },
                    ];
                    self.split_root = SplitNode::Split {
                        vertical: false,
                        ratio: 0.5,
                        first: Box::new(SplitNode::Leaf(p1)),
                        second: Box::new(SplitNode::Split {
                            vertical: true,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p2)),
                            second: Box::new(SplitNode::Leaf(p3)),
                        }),
                    };
                }
                "main_bottom" => {
                    let vertical_top_bottom = true;
                    if opened.len() >= 3 {
                        let p3 = self.next_pane_id;
                        self.next_pane_id += 1;
                        let p3_tabs: Vec<usize> = opened[2..].to_vec();
                        self.panes = vec![
                            PaneGroup {
                                id: p1,
                                active_tab_id: Some(opened[0]),
                                tab_ids: p1_tabs,
                            },
                            PaneGroup {
                                id: p2,
                                active_tab_id: Some(opened[1]),
                                tab_ids: vec![opened[1]],
                            },
                            PaneGroup {
                                id: p3,
                                active_tab_id: p3_tabs.first().copied(),
                                tab_ids: p3_tabs,
                            },
                        ];
                        self.split_root = SplitNode::Split {
                            vertical: vertical_top_bottom,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p1)),
                            second: Box::new(SplitNode::Split {
                                vertical: false,
                                ratio: 0.5,
                                first: Box::new(SplitNode::Leaf(p2)),
                                second: Box::new(SplitNode::Leaf(p3)),
                            }),
                        };
                    } else {
                        self.panes = vec![
                            PaneGroup {
                                id: p1,
                                active_tab_id: Some(opened[0]),
                                tab_ids: p1_tabs,
                            },
                            PaneGroup {
                                id: p2,
                                active_tab_id: Some(opened[1]),
                                tab_ids: vec![opened[1]],
                            },
                        ];
                        self.split_root = SplitNode::Split {
                            vertical: vertical_top_bottom,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p1)),
                            second: Box::new(SplitNode::Leaf(p2)),
                        };
                    }
                }
                _ => {
                    // "2col" or fallback
                    let p2_tabs: Vec<usize> = opened[1..].to_vec();
                    self.panes = vec![
                        PaneGroup {
                            id: p1,
                            active_tab_id: Some(opened[0]),
                            tab_ids: p1_tabs,
                        },
                        PaneGroup {
                            id: p2,
                            active_tab_id: p2_tabs.first().copied(),
                            tab_ids: p2_tabs,
                        },
                    ];
                    self.split_root = SplitNode::Split {
                        vertical: false,
                        ratio: 0.5,
                        first: Box::new(SplitNode::Leaf(p1)),
                        second: Box::new(SplitNode::Leaf(p2)),
                    };
                }
            }
            self.active_pane_id = p1;
            self.active_tab_id = Some(opened[0]);
        }

        self.modal = ActiveModal::None;
        self.status_message = format!("已进入工作区: {}", preset.name).into();
        cx.notify();
    }

    pub(crate) fn select_tab(&mut self, tab_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) {
            if let Some(pid) = self.pane_for_tab(tab_id) {
                self.active_pane_id = pid;
                if let Some(pane) = self.panes.iter_mut().find(|p| p.id == pid) {
                    pane.active_tab_id = Some(tab_id);
                }
            }
            self.active_tab_id = Some(tab_id);
            if let TabBody::Terminal { ref view, .. } = tab.body {
                view.read(cx).focus_handle().clone().focus(window, cx);
            }
            if tab.kind == SessionKind::Logs {
                self.logs = self.storage.list_logs(200).unwrap_or_default();
            }
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn close_tab(&mut self, tab_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.id == tab_id) {
            if self.tabs[idx].kind == SessionKind::Plugins && self.plugins_pending_restart {
                self.modal = ActiveModal::PluginRestartRequired {
                    force_mandatory: true,
                };
                cx.notify();
                return;
            }
            let mut removed = self.tabs.remove(idx);
            self.broadcast_target_tabs.retain(|&id| id != tab_id);
            if let Ok(mut guard) = self.broadcast_router.lock() {
                guard.writers.remove(&tab_id);
            }
            self.sync_broadcast_router();
            if let TabBody::Terminal { ref mut child, .. } = removed.body {
                if let Some(mut proc_handle) = child.take() {
                    std::thread::spawn(move || {
                        let _ = proc_handle.kill();
                    });
                }
            }
            for pane in &mut self.panes {
                if let Some(pos) = pane.tab_ids.iter().position(|&id| id == tab_id) {
                    pane.tab_ids.remove(pos);
                    if pane.active_tab_id == Some(tab_id) {
                        pane.active_tab_id = pane
                            .tab_ids
                            .get(pos)
                            .copied()
                            .or_else(|| pos.checked_sub(1).and_then(|i| pane.tab_ids.get(i).copied()));
                    }
                }
            }
            self.prune_empty_panes();
            if self.split_tab_id == Some(tab_id) {
                self.split_tab_id = None;
            }
            if let Some(active_pane) = self.panes.iter().find(|p| p.id == self.active_pane_id) {
                self.active_tab_id = active_pane.active_tab_id;
            } else {
                self.active_tab_id = self.tabs.last().map(|t| t.id);
            }
            if let Some(tid) = self.active_tab_id {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == tid) {
                    if let TabBody::Terminal { ref view, .. } = tab.body {
                        view.read(cx).focus_handle().clone().focus(window, cx);
                    }
                }
            }
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn build_tab_context_items(&self, tab_id: usize) -> Vec<ContextMenuItem> {
        let mut items = vec![
            ContextMenuItem {
                label: "关闭标签页   Ctrl+W".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseTab(tab_id),
            },
            ContextMenuItem {
                label: "关闭其他标签页".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseOtherTabs(tab_id),
            },
            ContextMenuItem {
                label: "关闭右侧标签页".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseTabsRight(tab_id),
            },
            ContextMenuItem {
                label: "向右拆分".into(),
                danger: false,
                separator_before: true,
                action: ContextAction::SplitTabRight(tab_id),
            },
            ContextMenuItem {
                label: "向下拆分".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::SplitTabDown(tab_id),
            },
        ];
        if self.panes.len() > 1 {
            items.insert(3, ContextMenuItem {
                label: "关闭其他窗格标签页".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseOtherPaneTabs(tab_id),
            });
            let cur_pane = self.pane_for_tab(tab_id);
            let mut first_move = true;
            for (idx, p) in self.panes.iter().enumerate() {
                if Some(p.id) != cur_pane {
                    items.push(ContextMenuItem {
                        label: format!("移动到窗格 {}", idx + 1),
                        danger: false,
                        separator_before: first_move,
                        action: ContextAction::MoveTabToPane(tab_id, p.id),
                    });
                    first_move = false;
                }
            }
        }
        items
    }

    fn tab_scroll_for_pane(&self, pane_id: usize) -> gpui::ScrollHandle {
        if self.panes.len() == 1 {
            self.tab_bar_scroll.clone()
        } else {
            self.scroll_handle(&format!("pane-tabs:{pane_id}"))
        }
    }

    fn render_tab_bar(
        &self,
        pane_id: usize,
        theme: &hypershell_core::AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(pane) = self.panes.iter().find(|pane| pane.id == pane_id) else {
            return div();
        };
        let tab_ids = &pane.tab_ids;
        let active_tab_id = pane.active_tab_id;
        let scroll = self.tab_scroll_for_pane(pane_id);
        let layout = (
            self.sidebar_open,
            self.sidebar_width.to_bits(),
            !matches!(self.right_sidebar, RightSidebarMode::None),
            self.right_sidebar_width.to_bits(),
            active_tab_id,
            tab_ids.clone(),
            self.tab_bar_viewport_width,
            self.panes.len(),
        );
        let changed = self.pane_tab_layouts.borrow().get(&pane_id) != Some(&layout);
        if changed {
            self.pane_tab_layouts.borrow_mut().insert(pane_id, layout);
            if let Some(index) = tab_ids.iter().position(|id| Some(*id) == active_tab_id) {
                scroll.scroll_to_item(index);
                cx.spawn(async move |this, cx| {
                    for delay in [16, 48, 96] {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(delay))
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            if let Some(pane) = this.panes.iter().find(|pane| pane.id == pane_id) {
                                if pane.active_tab_id == active_tab_id {
                                    if let Some(index) = pane
                                        .tab_ids
                                        .iter()
                                        .position(|id| Some(*id) == active_tab_id)
                                    {
                                        this.tab_scroll_for_pane(pane_id).scroll_to_item(index);
                                    }
                                }
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
        }
        // ── 3. Sleek Tab Bar (38px, VS Code-style horizontal pan with < >) ──
        let tab_max_x: f32 = scroll.max_offset().x.into();
        let tab_cur_x: f32 = (-f32::from(scroll.offset().x)).clamp(0.0, tab_max_x.max(0.0));
        let can_scroll_tabs_left = tab_max_x > 8.0 && tab_cur_x > 2.0;
        let can_scroll_tabs_right = tab_max_x > 8.0 && (tab_max_x - tab_cur_x) > 2.0;
        let is_light_theme = theme.variant == ThemeVariant::Light;
        let tabbar_track_bg = if is_light_theme {
            theme.bg_hover
        } else {
            theme.bg_sidebar
        };

        let mut tabs_strip = div()
            .id(("main-tabs-strip", pane_id))
            .size_full()
            .flex()
            .items_end()
            .gap(px(5.0))
            .pl(px(6.0))
            .pr(px(6.0))
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .on_scroll(cx.listener(move |this, ev: &gpui::ScrollEvent, _w, cx| {
                let d = ev.delta.pixel_delta(px(40.0));
                let dx: f32 = d.x.into();
                let dy: f32 = d.y.into();
                let delta = if dx.abs() > 0.1 { dx } else { dy };
                if delta.abs() > 0.1 {
                    let max_x: f32 = this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                    if max_x > 0.5 {
                        let cur_x: f32 = (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x))
                            .clamp(0.0, max_x);
                        let next_x = (cur_x - delta).clamp(0.0, max_x);
                        this.tab_scroll_for_pane(pane_id)
                            .set_offset(gpui::point(px(-next_x), px(0.0)));
                        cx.notify();
                    }
                }
            }));

        for tab in tab_ids
            .iter()
            .filter_map(|id| self.tabs.iter().find(|tab| tab.id == *id))
        {
            let tab_id = tab.id;
            let is_active = active_tab_id == Some(tab_id);
            let is_split = self.split_tab_id == Some(tab_id);
            let tab_accent = tab.accent_override.unwrap_or(theme.accent);
            let is_terminal_tab = matches!(tab.body, TabBody::Terminal { .. });
            let active_term_palette = self.active_terminal_palette();
            let active_page_bg = if is_terminal_tab {
                active_term_palette.background.to_u32()
            } else {
                theme.bg_canvas
            };
            let active_text_color = if is_terminal_tab {
                tab.accent_override
                    .unwrap_or_else(|| active_term_palette.foreground.to_u32())
            } else {
                tab.accent_override.unwrap_or(theme.text_primary)
            };
            let active_close_color = if is_terminal_tab {
                active_term_palette.foreground.to_u32()
            } else {
                theme.text_muted
            };
            let icon_color = if is_active {
                tab_accent
            } else {
                theme.text_muted
            };
            let inactive_tab_bg = if is_split {
                theme.bg_active
            } else if is_light_theme {
                theme.bg_sidebar
            } else {
                theme.bg_surface
            };
            let tab_el = div()
                .id(("tab", tab_id))
                .relative()
                .overflow_hidden()
                .flex_shrink_0()
                .h(if is_active { px(34.0) } else { px(33.0) })
                .mb(if is_active { px(0.0) } else { px(1.0) })
                .px(px(12.0))
                .rounded_t(px(6.0))
                .flex()
                .items_center()
                .gap(px(7.0))
                .cursor_pointer()
                .bg(if is_active {
                    rgb(active_page_bg)
                } else {
                    rgb(inactive_tab_bg)
                })
                .border_t_1()
                .border_l_1()
                .border_r_1()
                .border_color(if is_active {
                    rgb(theme.border)
                } else {
                    rgb(theme.border)
                })
                .hover(move |s| {
                    if is_active {
                        s
                    } else {
                        s.bg(rgb(theme.bg_active))
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, window, cx| {
                        this.select_tab(tab_id, window, cx);
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                        cx.stop_propagation();
                        let items = this.build_tab_context_items(tab_id);
                        this.show_tab_context_menu(ev.position, tab_id, items, cx);
                    }),
                )
                .children(is_active.then(|| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(rgb(tab_accent))
                }))
                .child(icon(tab.icon_path, 13.0, icon_color))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_xs()
                        .font_weight(if is_active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_active {
                            rgb(active_text_color)
                        } else {
                            rgb(theme.text_secondary)
                        })
                        .child(tab.title.clone()),
                )
                .child(
                    div()
                        .id(("close-tab", tab_id))
                        .flex_shrink_0()
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.close_tab(tab_id, window, cx);
                            }),
                        )
                        .child(icon(
                            ICON_CLOSE,
                            11.0,
                            if is_active {
                                active_close_color
                            } else {
                                theme.text_muted
                            },
                        )),
                );
            tabs_strip = tabs_strip.child(tab_el);
        }

        tabs_strip = tabs_strip.child(
            div()
                .flex_shrink_0()
                .h(px(34.0))
                .flex()
                .items_center()
                .child(
                    div()
                        .id(("new-tab-btn", pane_id))
                        .w(px(24.0))
                        .h(px(24.0))
                        .rounded(px(5.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            if self.sftp_only {
                                "新建 SFTP 标签页 (选择主机)"
                            } else {
                                "新建标签页 (本地终端 / SSH 主机)"
                            },
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .hover(move |s| s.bg(rgb(theme.bg_active)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                cx.stop_propagation();
                                this.active_pane_id = pane_id;
                                this.active_tab_id = this
                                    .panes
                                    .iter()
                                    .find(|pane| pane.id == pane_id)
                                    .and_then(|pane| pane.active_tab_id);
                                let mut items = Vec::new();
                                if !this.sftp_only {
                                    for sh in &this.local_shells {
                                        if !this.settings.hidden_local_shells.contains(&sh.id) {
                                            items.push(ContextMenuItem {
                                                label: format!(">_  {}", sh.label),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenLocalShell(
                                                    sh.id.clone(),
                                                    false,
                                                ),
                                            });
                                        }
                                    }
                                }
                                for (i, host) in this.ssh_hosts.iter().enumerate() {
                                    items.push(ContextMenuItem {
                                        label: format!("●  {}", host.name),
                                        danger: false,
                                        separator_before: i == 0 && !items.is_empty(),
                                        action: if this.sftp_only {
                                            ContextAction::OpenSftpHost(host.id.clone())
                                        } else {
                                            ContextAction::OpenSshHost(host.id.clone())
                                        },
                                    });
                                }
                                this.show_context_menu(ev.position, items, cx);
                            }),
                        )
                        .child(icon(ICON_PLUS, 13.0, theme.text_secondary)),
                ),
        );

        let is_qcmd_open = matches!(self.right_sidebar, RightSidebarMode::QuickCommands);
        let mut tab_bar = div()
            .relative()
            .h(px(38.0))
            .w_full()
            .flex_shrink_0()
            .overflow_hidden()
            .flex()
            .items_end()
            .bg(rgb(tabbar_track_bg))
            .child(
                // Continuous 1px bottom line behind tabs; the active tab sits at bottom=0 and seamlessly covers it.
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(1.0))
                    .bg(rgb(theme.border)),
            )
            .children(can_scroll_tabs_left.then(|| {
                div()
                    .id(("tabbar-scroll-left", pane_id))
                    .flex_shrink_0()
                    .w(px(20.0))
                    .h(px(34.0))
                    .mb(px(1.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "向左平移页签",
                        theme.bg_surface,
                        theme.border,
                        theme.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme.bg_active)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            let max_x: f32 =
                                this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                            let cur_x: f32 =
                                (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x))
                                    .clamp(0.0, max_x.max(0.0));
                            let next_x = (cur_x - 200.0).max(0.0);
                            this.tab_scroll_for_pane(pane_id)
                                .set_offset(gpui::point(px(-next_x), px(0.0)));
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_TRIANGLE_LEFT, 9.5, theme.text_muted))
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(34.0))
                    .overflow_hidden()
                    .child(tabs_strip),
            )
            .children(can_scroll_tabs_right.then(|| {
                div()
                    .id(("tabbar-scroll-right", pane_id))
                    .flex_shrink_0()
                    .w(px(20.0))
                    .h(px(34.0))
                    .mb(px(1.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "向右平移页签",
                        theme.bg_surface,
                        theme.border,
                        theme.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme.bg_active)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            let max_x: f32 =
                                this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                            let cur_x: f32 =
                                (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x))
                                    .clamp(0.0, max_x.max(0.0));
                            let next_x = (cur_x + 200.0).min(max_x.max(0.0));
                            this.tab_scroll_for_pane(pane_id)
                                .set_offset(gpui::point(px(-next_x), px(0.0)));
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_TRIANGLE_RIGHT, 9.5, theme.text_muted))
            }));

        if !self.sftp_only && self.split_root.top_right_pane() == pane_id {
            tab_bar = tab_bar.child(
                div()
                    .flex_shrink_0()
                    .h(px(34.0))
                    .mb(px(1.0))
                    .bg(rgb(tabbar_track_bg))
                    .border_l_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .pl(px(8.0))
                    .pr(px(10.0))
                    .child(
                        div()
                            .id(("tabbar-recordings", pane_id))
                            .w(px(26.0))
                            .h(px(26.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "浏览录制",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.modal = ActiveModal::Recordings(None);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_FOLDER, 14.0, theme.text_muted)),
                    )
                    .children(
                        self.slot_contributions(PluginSlot::TabBarAction)
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (plg, contrib))| {
                                let icon_path = Self::plugin_icon_asset(contrib.icon.as_deref());
                                let tip = contrib
                                    .tooltip
                                    .clone()
                                    .unwrap_or_else(|| contrib.label.clone());
                                let is_active_btn = match contrib.id.as_str() {
                                    "tabbar.broadcast" => self.broadcast_enabled,
                                    "tabbar.quick_commands" => is_qcmd_open,
                                    _ => false,
                                };
                                let pid = plg.id.clone();
                                let cid = contrib.id.clone();
                                div()
                                    .id((
                                        gpui::ElementId::from(("tabbar-plg-act", pane_id)),
                                        idx.to_string(),
                                    ))
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        tip,
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .bg(if is_active_btn {
                                        rgb(theme.bg_active)
                                    } else {
                                        rgb(tabbar_track_bg)
                                    })
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            match cid.as_str() {
                                                "tabbar.broadcast" => this.toggle_broadcast(cx),
                                                "tabbar.quick_commands" => {
                                                    this.toggle_quick_commands(cx);
                                                }
                                                _ => {
                                                    this.invoke_plugin_contribution(
                                                        &pid,
                                                        &cid,
                                                        this.selected_host_id.clone(),
                                                        cx,
                                                    );
                                                }
                                            }
                                        }),
                                    )
                                    .child(icon(
                                        icon_path,
                                        14.0,
                                        if is_active_btn {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    ))
                            }),
                    ),
            );
        }

        tab_bar
    }

    fn render_terminal_toolbar(
        &self,
        tab_id: usize,
        theme: &hypershell_core::AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(tab) = self.tabs.iter().find(|tab| tab.id == tab_id) else {
            return div();
        };
        let TabBody::Terminal { view, host_id, .. } = &tab.body else {
            return div();
        };
        let is_logging = view.read(cx).is_logging_transcript();
        let is_recording = view.read(cx).is_recording();
        let ssh_host_id = host_id.clone();
        // Electron-style floating 6-button toolbar in top-right of terminal
        let mut float_bar = div()
            .absolute()
            .top(px(8.0))
            .right(px(12.0))
            .px(px(6.0))
            .py(px(4.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_sm()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .id(("term-float-transcript", tab_id))
                    .w(px(26.0))
                    .h(px(24.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        if is_logging {
                            "停止文本记录"
                        } else {
                            "开始文本记录"
                        },
                        theme.bg_surface,
                        theme.border,
                        theme.text_primary,
                    ))
                    .bg(if is_logging {
                        rgb(theme.bg_active)
                    } else {
                        rgb(theme.bg_surface)
                    })
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            this.select_tab(tab_id, window, cx);
                            this.toggle_active_transcript(cx);
                        }),
                    )
                    .child(icon(
                        ICON_TEXT_LOG,
                        13.0,
                        if is_logging {
                            theme.accent
                        } else {
                            theme.text_secondary
                        },
                    )),
            );

        if let Some(ref hid) = ssh_host_id {
            if self.has_capability(PluginCapability::SftpBrowser) {
                let hid_sftp = hid.clone();
                let view_for_sftp = view.clone();
                float_bar = float_bar.child(
                    div()
                        .id(("term-float-sftp", tab_id))
                        .w(px(26.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            "在当前目录打开 SFTP",
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.select_tab(tab_id, window, cx);
                                let detected_cwd = view_for_sftp.read(cx).detect_remote_cwd();
                                this.open_sftp_tab_at(Some(hid_sftp.clone()), detected_cwd, cx);
                            }),
                        )
                        .child(icon(ICON_FOLDER, 13.0, theme.text_secondary)),
                );
            }
        }

        float_bar = float_bar.child(
            div()
                .id(("term-float-record", tab_id))
                .w(px(26.0))
                .h(px(24.0))
                .rounded(px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tooltip(text_tooltip(
                    if is_recording {
                        "停止录制"
                    } else {
                        "录制"
                    },
                    theme.bg_surface,
                    theme.border,
                    theme.text_primary,
                ))
                .bg(if is_recording {
                    rgb(theme.bg_active)
                } else {
                    rgb(theme.bg_surface)
                })
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, window, cx| {
                        cx.stop_propagation();
                        this.select_tab(tab_id, window, cx);
                        this.toggle_active_recording(cx);
                    }),
                )
                .child(icon(
                    ICON_RECORD,
                    12.0,
                    if is_recording {
                        theme.danger
                    } else {
                        theme.text_secondary
                    },
                )),
        );

        if let Some(hid) = ssh_host_id {
            let hid_mon = hid.clone();
            let hid_proc = hid;
            let is_mon_open = matches!(
                &self.right_sidebar,
                RightSidebarMode::HostMonitor(id) if id == &hid_mon
            );
            if self.has_capability(PluginCapability::HostMonitor) {
                float_bar = float_bar.child(
                    div()
                        .id(("term-float-mon", tab_id))
                        .w(px(26.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            "主机性能监控 (打开右侧边栏)",
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .bg(if is_mon_open {
                            rgb(theme.bg_active)
                        } else {
                            rgb(theme.bg_surface)
                        })
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.select_tab(tab_id, window, cx);
                                if matches!(
                                    &this.right_sidebar,
                                    RightSidebarMode::HostMonitor(id) if id == &hid_mon
                                ) {
                                    this.right_sidebar = RightSidebarMode::None;
                                } else {
                                    if !this.monitor_state.watched_host_ids.contains(&hid_mon) {
                                        this.monitor_state.watched_host_ids.push(hid_mon.clone());
                                    }
                                    this.right_sidebar =
                                        RightSidebarMode::HostMonitor(hid_mon.clone());
                                    this.monitor_refresh_all(cx);
                                }
                                cx.notify();
                            }),
                        )
                        .child(icon(
                            ICON_ACTIVITY,
                            13.0,
                            if is_mon_open {
                                theme.accent
                            } else {
                                theme.text_secondary
                            },
                        )),
                );
            }
            for (c_idx, (plg, contrib)) in self
                .slot_contributions(PluginSlot::TerminalToolbar)
                .into_iter()
                .enumerate()
            {
                let pid = plg.id.clone();
                let cid = contrib.id.clone();
                let hid_slot = hid_proc.clone();
                let icon_path = HyperShellWorkspace::plugin_icon_asset(contrib.icon.as_deref());
                let tip = contrib
                    .tooltip
                    .clone()
                    .unwrap_or_else(|| contrib.label.clone());
                float_bar = float_bar.child(
                    div()
                        .id((
                            gpui::ElementId::from(("term-float-plg", tab_id)),
                            c_idx.to_string(),
                        ))
                        .w(px(26.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            tip,
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.select_tab(tab_id, window, cx);
                                this.dispatch_host_plugin_contribution(
                                    &pid,
                                    &cid,
                                    Some(hid_slot.clone()),
                                    cx,
                                );
                            }),
                        )
                        .child(icon(icon_path, 13.0, theme.text_secondary)),
                );
            }
        }

        float_bar
    }

    fn render_single_tab_body(
        &self,
        tab_idx: usize,
        theme: &hypershell_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        match &self.tabs[tab_idx].body {
            TabBody::Terminal { view, .. } => {
                div().relative().flex_1().min_h_0().w_full()
                    .child(view.clone())
                    .child(self.render_terminal_toolbar(self.tabs[tab_idx].id, theme, cx))
            }
            TabBody::Sftp(state) => {
                let tab_id = self.tabs[tab_idx].id;
                self.render_sftp_panel(tab_id, state, theme, locale, cx)
            }
            TabBody::Monitor => self.render_monitor_panel(theme, locale, cx),
            TabBody::Ops => self.render_ops_panel(theme, locale, cx),
            TabBody::Containers => self.render_containers_panel(theme, locale, cx),
            TabBody::Tunnels => self.render_tunnels_panel(theme, locale, cx),
            TabBody::Plugins => self.render_plugins_panel(theme, locale, cx),
            TabBody::Logs => self.render_logs_panel(theme, locale, cx),
        }
    }

    fn render_pane_group(
        &self,
        pane_id: usize,
        theme: &hypershell_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(pane) = self.panes.iter().find(|p| p.id == pane_id) else {
            return div().flex_1().min_w_0().min_h_0();
        };
        let pane_header = self.render_tab_bar(pane_id, theme, cx);

        let body = pane
            .active_tab_id
            .and_then(|tid| self.tabs.iter().position(|t| t.id == tid))
            .map(|idx| self.render_single_tab_body(idx, theme, locale, cx))
            .unwrap_or_else(|| {
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("点击 + 打开新终端")
            });

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_canvas))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, window, cx| {
                    if this.active_pane_id != pane_id {
                        this.focus_pane(pane_id, window, cx);
                    }
                }),
            )
            .child(pane_header)
            .child(body)
    }

    fn render_split_tree(
        &self,
        node: &SplitNode,
        theme: &hypershell_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        self.render_split_node(node, Vec::new(), theme, locale, cx)
    }

    fn render_split_node(
        &self,
        node: &SplitNode,
        path: Vec<bool>,
        theme: &hypershell_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        match node {
            SplitNode::Leaf(id) => self.render_pane_group(*id, theme, locale, cx),
            SplitNode::Split {
                vertical,
                ratio,
                first,
                second,
            } => {
                let mut first_path = path.clone();
                first_path.push(false);
                let mut second_path = path.clone();
                second_path.push(true);
                let first_el = self
                    .render_split_node(first, first_path, theme, locale, cx)
                    .flex_grow(*ratio);
                let second_el = self
                    .render_split_node(second, second_path, theme, locale, cx)
                    .flex_grow(1.0 - *ratio);
                let vertical = *vertical;
                let start_ratio = *ratio;
                let bounds_store = self.pane_split_bounds.clone();
                let bounds_path = path.clone();
                let mut divider = div()
                    .id(gpui::SharedString::from(format!("pane-divider:{path:?}")))
                    .flex_shrink_0()
                    .bg(rgb(theme.border))
                    .hover(move |style| style.bg(rgb(theme.accent)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                            cx.stop_propagation();
                            let Some(bounds) = this.pane_split_bounds.borrow().get(&path).copied()
                            else {
                                return;
                            };
                            this.active_resize = Some(ActiveResize::PaneSplit {
                                path: path.clone(),
                                vertical,
                                start_ratio,
                                start_position: if vertical {
                                    ev.position.y.into()
                                } else {
                                    ev.position.x.into()
                                },
                                extent: if vertical {
                                    bounds.size.height.into()
                                } else {
                                    bounds.size.width.into()
                                },
                            });
                            cx.notify();
                        }),
                    );
                let mut container = div().relative().flex_1().min_w_0().min_h_0().flex();
                if vertical {
                    divider = divider.h(px(4.0)).w_full().cursor_row_resize();
                    container = container.flex_col();
                } else {
                    divider = divider.w(px(4.0)).h_full().cursor_col_resize();
                    container = container.flex_row();
                }
                container
                    .child(
                        gpui::canvas(
                            move |bounds, _w, _cx| {
                                bounds_store
                                    .borrow_mut()
                                    .insert(bounds_path.clone(), bounds);
                            },
                            |_bounds, _, _w, _cx| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(first_el)
                    .child(divider)
                    .child(second_el)
            }
        }
    }

    pub(crate) fn rescan_local_shells(&mut self, cx: &mut Context<Self>) {
        let mut shells = detect_local_shells();
        for cp in &self.settings.custom_local_profiles {
            if !shells.iter().any(|s| s.id == cp.id) {
                shells.push(LocalShellProfile {
                    id: cp.id.clone(),
                    label: cp.name.clone(),
                    program: cp.executable.clone(),
                    args: cp
                        .args
                        .split_whitespace()
                        .map(|s| s.to_string())
                        .collect(),
                });
            }
        }
        self.local_shells = shells;
        self.status_message = format!(
            "{} ({})",
            t(self.settings.locale, "Local"),
            self.local_shells.len()
        )
        .into();
        cx.notify();
    }

    pub(crate) fn apply_theme_to_terminals(&mut self, cx: &mut Context<Self>) {
        let active_theme = theme_by_id(self.settings.theme);
        crate::text_input::set_global_input_theme(active_theme);
        let palette = self.active_terminal_palette();
        for tab in &self.tabs {
            if let TabBody::Terminal { ref view, .. } = tab.body {
                view.update(cx, |v, cx| v.set_palette(palette, cx));
            }
        }
    }

    pub(crate) fn set_terminal_theme(&mut self, id: String, cx: &mut Context<Self>) {
        self.settings.terminal_theme = id.clone();
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        let label = builtin_terminal_themes()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.label.to_string())
            .or_else(|| {
                self.settings
                    .custom_terminal_themes
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| t.name.clone())
            })
            .unwrap_or(id);
        self.status_message = format!("终端主题: {label}").into();
        cx.notify();
    }

    pub(crate) fn open_custom_theme_draft(&mut self, base_id: &str, cx: &mut Context<Self>) {
        let p = resolve_terminal_palette(base_id, &self.settings.custom_terminal_themes);
        let hex = |c: hypershell_core::theme::RgbColor| format!("#{:06x}", c.to_u32());
        let mk = |val: String, cx: &mut Context<Self>| {
            cx.new(|cx| TextInput::new("#000000", cx).with_value(val).with_compact_height(26.0))
        };
        let existing_name = self
            .custom_theme_draft
            .as_ref()
            .map(|d| d.name.read(cx).value().to_string())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "My Theme".to_string());
        self.custom_theme_draft = Some(CustomThemeDraft {
            base_id: base_id.to_string(),
            name: cx.new(|cx| {
                TextInput::new("My Theme", cx)
                    .with_value(existing_name)
                    .with_compact_height(28.0)
            }),
            background: mk(hex(p.background), cx),
            foreground: mk(hex(p.foreground), cx),
            cursor: mk(hex(p.cursor), cx),
            cursor_accent: mk(hex(p.cursor_accent), cx),
            selection_bg: mk(hex(p.selection_bg), cx),
            black: mk(hex(p.ansi[0]), cx),
            red: mk(hex(p.ansi[1]), cx),
            green: mk(hex(p.ansi[2]), cx),
            yellow: mk(hex(p.ansi[3]), cx),
            blue: mk(hex(p.ansi[4]), cx),
            magenta: mk(hex(p.ansi[5]), cx),
            cyan: mk(hex(p.ansi[6]), cx),
            white: mk(hex(p.ansi[7]), cx),
            bright_black: mk(hex(p.ansi[8]), cx),
            bright_red: mk(hex(p.ansi[9]), cx),
            bright_green: mk(hex(p.ansi[10]), cx),
            bright_yellow: mk(hex(p.ansi[11]), cx),
            bright_blue: mk(hex(p.ansi[12]), cx),
            bright_magenta: mk(hex(p.ansi[13]), cx),
            bright_cyan: mk(hex(p.ansi[14]), cx),
            bright_white: mk(hex(p.ansi[15]), cx),
        });
        cx.notify();
    }

    pub(crate) fn save_custom_theme_draft(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.custom_theme_draft.take() else {
            return;
        };
        let name = draft.name.read(cx).value().trim().to_string();
        let name = if name.is_empty() {
            "Custom Theme".to_string()
        } else {
            name
        };
        let id = format!("custom-{}", Uuid::new_v4().simple());
        let ct = CustomTerminalTheme {
            id: id.clone(),
            name: name.clone(),
            background: draft.background.read(cx).value().trim().to_string(),
            foreground: draft.foreground.read(cx).value().trim().to_string(),
            cursor: draft.cursor.read(cx).value().trim().to_string(),
            cursor_accent: draft.cursor_accent.read(cx).value().trim().to_string(),
            selection_bg: draft.selection_bg.read(cx).value().trim().to_string(),
            black: draft.black.read(cx).value().trim().to_string(),
            red: draft.red.read(cx).value().trim().to_string(),
            green: draft.green.read(cx).value().trim().to_string(),
            yellow: draft.yellow.read(cx).value().trim().to_string(),
            blue: draft.blue.read(cx).value().trim().to_string(),
            magenta: draft.magenta.read(cx).value().trim().to_string(),
            cyan: draft.cyan.read(cx).value().trim().to_string(),
            white: draft.white.read(cx).value().trim().to_string(),
            bright_black: draft.bright_black.read(cx).value().trim().to_string(),
            bright_red: draft.bright_red.read(cx).value().trim().to_string(),
            bright_green: draft.bright_green.read(cx).value().trim().to_string(),
            bright_yellow: draft.bright_yellow.read(cx).value().trim().to_string(),
            bright_blue: draft.bright_blue.read(cx).value().trim().to_string(),
            bright_magenta: draft.bright_magenta.read(cx).value().trim().to_string(),
            bright_cyan: draft.bright_cyan.read(cx).value().trim().to_string(),
            bright_white: draft.bright_white.read(cx).value().trim().to_string(),
        };
        self.settings.custom_terminal_themes.push(ct);
        self.set_terminal_theme(id, cx);
        self.push_toast(ToastLevel::Success, "自定义主题已保存", format!("已应用终端主题: {name}"), cx);
    }

    pub(crate) fn delete_custom_terminal_theme(&mut self, id: &str, cx: &mut Context<Self>) {
        self.settings.custom_terminal_themes.retain(|t| t.id != id);
        if self.settings.terminal_theme == id {
            self.settings.terminal_theme = "default".to_string();
        }
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        cx.notify();
    }

    pub(crate) fn refresh_ssh_keys_cache(&mut self, cx: &mut Context<Self>) {
        if self.ssh_keys_loading {
            return;
        }
        self.ssh_keys_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let items = cx
                .background_executor()
                .spawn(async move { scan_ssh_keys_with_fingerprints() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.ssh_keys_loading = false;
                this.ssh_keys_cache = items;
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_dark_light(&mut self, cx: &mut Context<Self>) {
        let current = theme_by_id(self.settings.theme);
        self.settings.theme = match current.variant {
            ThemeVariant::Dark => self.settings.preferred_light_theme,
            ThemeVariant::Light => self.settings.preferred_dark_theme,
        };
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        cx.notify();
    }

    pub(crate) fn set_theme(&mut self, id: hypershell_core::ThemeId, cx: &mut Context<Self>) {
        let next = theme_by_id(id);
        self.settings.theme = next.id;
        match next.variant {
            ThemeVariant::Dark => self.settings.preferred_dark_theme = next.id,
            ThemeVariant::Light => self.settings.preferred_light_theme = next.id,
        }
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        self.status_message =
            format!("{}: {}", t(self.settings.locale, "Theme"), next.label).into();
        cx.notify();
    }

    pub(crate) fn toggle_locale(&mut self, cx: &mut Context<Self>) {
        self.settings.locale = match self.settings.locale {
            Locale::ZhCn => Locale::En,
            Locale::En => Locale::ZhCn,
        };
        self.persist_settings();
        let label = match self.settings.locale {
            Locale::ZhCn => "已切换语言：简体中文",
            Locale::En => "Language switched: English",
        };
        self.push_toast(ToastLevel::Info, "语言设置", label, cx);
        cx.notify();
    }

    pub(crate) fn open_external_url(&self, url: &str) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", url])
                .creation_flags(0x0800_0000)
                .spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        }
    }

    pub(crate) fn check_for_updates(&mut self, silent: bool, cx: &mut Context<Self>) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        if !silent {
            self.status_message = "正在检查 GitHub 最新版本...".into();
        }
        cx.notify();

        let current_ver = env!("CARGO_PKG_VERSION").to_string();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_latest_github_release() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.update_checking = false;
                match res {
                    Ok((tag, html_url)) => {
                        if is_newer_semver(&tag, &current_ver) {
                            this.update_available_version = Some(tag.clone());
                            this.update_release_url = Some(html_url);
                            this.status_message = format!("发现新版本 {tag}").into();
                            if !silent {
                                this.push_toast(
                                    ToastLevel::Info,
                                    "发现新版本",
                                    format!("最新版本 {tag} 已发布（当前 v{current_ver}）"),
                                    cx,
                                );
                            }
                        } else {
                            this.update_available_version = None;
                            this.update_release_url = None;
                            if !silent {
                                this.status_message =
                                    format!("当前已是最新版本 v{current_ver}").into();
                                this.push_toast(
                                    ToastLevel::Success,
                                    "已是最新版本",
                                    format!("当前版本 v{current_ver} 无需更新"),
                                    cx,
                                );
                            }
                        }
                    }
                    Err(e) => {
                        if !silent {
                            let msg = format!("检查更新失败: {e}");
                            this.status_message = msg.clone().into();
                            this.push_toast(ToastLevel::Warning, "检查更新失败", msg, cx);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(dead_code)]
    pub(crate) fn reload_ssh_hosts(&mut self, cx: &mut Context<Self>) {
        self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
        self.status_message = format!(
            "{} ({})",
            t(self.settings.locale, "Hosts"),
            self.ssh_hosts.len()
        )
        .into();
        cx.notify();
    }

    pub(crate) fn refresh_logs(&mut self, cx: &mut Context<Self>) {
        self.logs = self.storage.list_logs(200).unwrap_or_default();
        cx.notify();
    }

    pub(crate) fn clear_logs(&mut self, cx: &mut Context<Self>) {
        let _ = self.storage.clear_logs();
        self.logs.clear();
        self.global_sftp_logs.clear();
        cx.notify();
    }

    pub(crate) fn open_host_form(
        &mut self,
        existing: Option<&SshHostEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let extra = existing
            .and_then(|h| self.settings.host_extras.get(&h.id).cloned())
            .unwrap_or_default();
        let default_method = if !extra.auth_method.is_empty() {
            extra.auth_method.clone()
        } else if existing
            .and_then(|h| h.identity_file.as_ref())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
        {
            "key".to_string()
        } else {
            "password".to_string()
        };
        let name = cx.new(|cx| {
            TextInput::new("Production Server", cx)
                .with_value(existing.map(|h| h.name.clone()).unwrap_or_default())
        });
        let hostname = cx.new(|cx| {
            TextInput::new("192.168.1.10", cx)
                .with_value(existing.map(|h| h.hostname.clone()).unwrap_or_default())
        });
        let port = cx.new(|cx| {
            TextInput::new("22", cx)
                .with_value(existing.map(|h| h.port.to_string()).unwrap_or_else(|| "22".into()))
        });
        let username = cx.new(|cx| {
            TextInput::new("root", cx)
                .with_value(existing.map(|h| h.username.clone()).unwrap_or_else(|| "root".into()))
        });
        let group = cx.new(|cx| {
            TextInput::new("UNGROUPED", cx).with_value(
                existing
                    .map(|h| {
                        if h.group_name == "UNGROUPED" {
                            String::new()
                        } else {
                            h.group_name.clone()
                        }
                    })
                    .unwrap_or_default(),
            )
        });
        let password = cx.new(|cx| {
            TextInput::new("密码", cx)
                .password()
                .with_value(
                    existing
                        .and_then(|h| h.password.clone())
                        .unwrap_or_default(),
                )
        });
        let identity_file = cx.new(|cx| {
            TextInput::new("~/.ssh/id_ed25519", cx).with_value(
                existing
                    .and_then(|h| h.identity_file.clone())
                    .unwrap_or_default(),
            )
        });
        let passphrase = cx.new(|cx| {
            TextInput::new("可选私钥口令", cx)
                .password()
                .with_value(
                    existing
                        .and_then(|h| h.passphrase.clone())
                        .unwrap_or_default(),
                )
        });
        let tag_input = cx.new(|cx| TextInput::new("输入新标签名...", cx));
        let env_vars: Vec<(Entity<TextInput>, Entity<TextInput>)> = extra
            .env_vars
            .iter()
            .map(|(k, v)| {
                let k_val = k.clone();
                let v_val = v.clone();
                (
                    cx.new(|cx| TextInput::new("KEY", cx).with_value(k_val)),
                    cx.new(|cx| TextInput::new("VALUE", cx).with_value(v_val)),
                )
            })
            .collect();
        let proxy_val = extra.proxy_jump.clone();
        let proxy_jump = cx.new(|cx| TextInput::new("user@bastion:22", cx).with_value(proxy_val));
        let ka_val = extra
            .keepalive_secs
            .map(|v| v.to_string())
            .unwrap_or_default();
        let keepalive_secs = cx.new(|cx| TextInput::new("30", cx).with_value(ka_val));
        name.read(cx).focus_handle().clone().focus(window, cx);
        self.modal = ActiveModal::HostForm(HostFormState {
            editing_id: existing.map(|h| h.id.clone()),
            name,
            hostname,
            port,
            username,
            group,
            auth_method: default_method,
            password,
            identity_file,
            passphrase,
            color: existing.map(|h| h.color.clone()).unwrap_or_default(),
            tags: extra.tags,
            tag_input,
            managing_tags: false,
            env_expanded: !env_vars.is_empty(),
            env_vars,
            proxy_jump,
            keepalive_secs,
            auto_reconnect: extra.auto_reconnect,
            detect_tmux: extra.detect_tmux,
            show_running_cmd: extra.show_running_cmd,
        });
        cx.notify();
    }

    pub(crate) fn save_host_form(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::HostForm(ref form) = self.modal {
            let name = form.name.read(cx).value().trim().to_string();
            let hostname = form.hostname.read(cx).value().trim().to_string();
            if name.is_empty() || hostname.is_empty() {
                self.push_toast(ToastLevel::Warning, "信息不完整", "名称和主机名不能为空", cx);
                cx.notify();
                return;
            }
            let port = form.port.read(cx).value().trim().parse::<u16>().unwrap_or(22);
            let username = {
                let u = form.username.read(cx).value().trim().to_string();
                if u.is_empty() { "root".into() } else { u }
            };
            let group_name = {
                let g = form.group.read(cx).value().trim().to_string();
                if g.is_empty() { "UNGROUPED".into() } else { g }
            };
            let (password, identity_file, passphrase) = match form.auth_method.as_str() {
                "password" => {
                    let p = form.password.read(cx).value().to_string();
                    (if p.is_empty() { None } else { Some(p) }, None, None)
                }
                "key" => {
                    let f = form.identity_file.read(cx).value().trim().to_string();
                    let pp = form.passphrase.read(cx).value().to_string();
                    (
                        None,
                        if f.is_empty() { None } else { Some(f) },
                        if pp.is_empty() { None } else { Some(pp) },
                    )
                }
                _ => (None, None, None),
            };
            let host_id = form
                .editing_id
                .clone()
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let env_vars: Vec<(String, String)> = form
                .env_vars
                .iter()
                .filter_map(|(k, v)| {
                    let ks = k.read(cx).value().trim().to_string();
                    if ks.is_empty() {
                        None
                    } else {
                        Some((ks, v.read(cx).value().to_string()))
                    }
                })
                .collect();
            let proxy_jump = form.proxy_jump.read(cx).value().trim().to_string();
            let keepalive_secs = form
                .keepalive_secs
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .ok();
            let extra = HostExtraConfig {
                auth_method: form.auth_method.clone(),
                tags: form.tags.clone(),
                env_vars,
                proxy_jump,
                keepalive_secs,
                auto_reconnect: form.auto_reconnect,
                detect_tmux: form.detect_tmux,
                show_running_cmd: form.show_running_cmd,
            };
            let entry = SshHostEntry {
                id: host_id.clone(),
                name: name.clone(),
                hostname,
                port,
                username,
                group_name,
                color: form.color.clone(),
                password,
                identity_file,
                passphrase,
            };
            let _ = self.storage.upsert_host(&entry);
            let _ = self
                .storage
                .append_log("INFO", "ssh", &format!("Saved host: {name}"), None);
            self.settings.host_extras.insert(host_id.clone(), extra);
            self.persist_settings();
            self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
            if self.ops_state.host_id.is_none() {
                self.ops_state.host_id = Some(entry.id);
            }
            self.modal = ActiveModal::None;
            self.push_toast(ToastLevel::Success, "已保存主机", name.clone(), cx);
            self.status_message = format!("Saved host: {name}").into();
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn open_local_profile_form(
        &mut self,
        existing_id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let custom = existing_id.and_then(|id| {
            self.settings
                .custom_local_profiles
                .iter()
                .find(|p| p.id == id)
                .cloned()
        });
        let builtin = if custom.is_none() {
            existing_id.and_then(|id| self.local_shells.iter().find(|s| s.id == id).cloned())
        } else {
            None
        };
        let is_custom = custom.is_some() || existing_id.is_none();
        let init_name = custom
            .as_ref()
            .map(|p| p.name.clone())
            .or_else(|| builtin.as_ref().map(|b| b.label.clone()))
            .unwrap_or_default();
        let init_exe = custom
            .as_ref()
            .map(|p| p.executable.clone())
            .or_else(|| builtin.as_ref().map(|b| b.program.clone()))
            .unwrap_or_default();
        let init_args = custom
            .as_ref()
            .map(|p| p.args.clone())
            .or_else(|| builtin.as_ref().map(|b| b.args.join(" ")))
            .unwrap_or_default();
        let init_dir = custom
            .as_ref()
            .map(|p| p.starting_dir.clone())
            .unwrap_or_default();
        let init_icon = custom
            .as_ref()
            .map(|p| p.icon.clone())
            .unwrap_or_else(|| "terminal".to_string());
        let init_color = custom
            .as_ref()
            .map(|p| p.color.clone())
            .unwrap_or_default();
        let init_claude = custom
            .as_ref()
            .map(|p| p.claude_code_session)
            .unwrap_or(false);
        let env_vars: Vec<(Entity<TextInput>, Entity<TextInput>)> = custom
            .as_ref()
            .map(|p| {
                p.env_vars
                    .iter()
                    .map(|(k, v)| {
                        let kv = k.clone();
                        let vv = v.clone();
                        (
                            cx.new(|cx| TextInput::new("KEY", cx).with_value(kv)),
                            cx.new(|cx| TextInput::new("VALUE", cx).with_value(vv)),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let name = cx.new(|cx| TextInput::new("如 PowerShell 7", cx).with_value(init_name));
        let executable = cx.new(|cx| TextInput::new("pwsh.exe", cx).with_value(init_exe));
        let args = cx.new(|cx| TextInput::new("-NoLogo", cx).with_value(init_args));
        let starting_dir =
            cx.new(|cx| TextInput::new("留空则继承默认目录", cx).with_value(init_dir));
        name.read(cx).focus_handle().clone().focus(window, cx);
        self.modal = ActiveModal::LocalProfileForm(LocalProfileFormState {
            editing_id: existing_id.map(|s| s.to_string()),
            is_custom,
            name,
            executable,
            args,
            starting_dir,
            claude_code_session: init_claude,
            icon: init_icon,
            color: init_color,
            env_expanded: !env_vars.is_empty(),
            env_vars,
        });
        cx.notify();
    }

    pub(crate) fn save_local_profile_form(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::LocalProfileForm(ref form) = self.modal {
            let name = form.name.read(cx).value().trim().to_string();
            let executable = form.executable.read(cx).value().trim().to_string();
            if name.is_empty() || executable.is_empty() {
                self.push_toast(
                    ToastLevel::Warning,
                    "信息不完整",
                    "名称和可执行文件不能为空",
                    cx,
                );
                cx.notify();
                return;
            }
            let args = form.args.read(cx).value().trim().to_string();
            let starting_dir = form.starting_dir.read(cx).value().trim().to_string();
            let env_vars: Vec<(String, String)> = form
                .env_vars
                .iter()
                .filter_map(|(k, v)| {
                    let ks = k.read(cx).value().trim().to_string();
                    if ks.is_empty() {
                        None
                    } else {
                        Some((ks, v.read(cx).value().to_string()))
                    }
                })
                .collect();
            let id = form
                .editing_id
                .clone()
                .unwrap_or_else(|| format!("custom-{}", Uuid::new_v4()));
            let profile = CustomLocalProfile {
                id: id.clone(),
                name: name.clone(),
                executable: executable.clone(),
                args: args.clone(),
                starting_dir,
                claude_code_session: form.claude_code_session,
                icon: form.icon.clone(),
                color: form.color.clone(),
                env_vars,
            };
            if let Some(pos) = self
                .settings
                .custom_local_profiles
                .iter()
                .position(|p| p.id == id)
            {
                self.settings.custom_local_profiles[pos] = profile;
            } else {
                self.settings.custom_local_profiles.push(profile);
            }
            self.persist_settings();
            let shell_entry = LocalShellProfile {
                id: id.clone(),
                label: name.clone(),
                program: executable,
                args: args.split_whitespace().map(|s| s.to_string()).collect(),
            };
            if let Some(pos) = self.local_shells.iter().position(|s| s.id == id) {
                self.local_shells[pos] = shell_entry;
            } else {
                self.local_shells.push(shell_entry);
            }
            self.modal = ActiveModal::None;
            self.push_toast(ToastLevel::Success, "已保存本地配置", name, cx);
            cx.notify();
        }
    }

    pub(crate) fn delete_local_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        self.settings
            .custom_local_profiles
            .retain(|p| p.id != id);
        self.local_shells.retain(|s| s.id != id);
        self.persist_settings();
        self.modal = ActiveModal::None;
        self.push_toast(ToastLevel::Info, "已删除本地配置", id.to_string(), cx);
        cx.notify();
    }

    pub(crate) fn restart_mcp_server(&mut self, cx: &mut Context<Self>) {
        if let Some(mut handle) = self.mcp_handle.take() {
            handle.stop();
        }
        if self.settings.mcp.enabled {
            self.mcp_handle = Some(spawn_mcp_server_background(
                self.storage.clone(),
                self.settings.mcp.clone(),
            ));
        }
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn reset_mcp_token(&mut self, cx: &mut Context<Self>) {
        let new_tok = format!("hs_{}", Uuid::new_v4().simple());
        self.settings.mcp.token = new_tok;
        self.restart_mcp_server(cx);
        self.push_toast(
            ToastLevel::Success,
            "已重置访问令牌",
            "新令牌已生效并重启 MCP 服务",
            cx,
        );
    }

    pub(crate) fn delete_editing_host(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::HostForm(ref form) = self.modal {
            if let Some(ref id) = form.editing_id {
                let _ = self.storage.delete_host(id);
                let _ = self
                    .storage
                    .append_log("WARN", "ssh", &format!("Deleted host id={id}"), None);
                self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
            }
            self.modal = ActiveModal::None;
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn toggle_mcp_server(&mut self, cx: &mut Context<Self>) {
        if let Some(mut handle) = self.mcp_handle.take() {
            handle.stop();
            self.settings.mcp.enabled = false;
            let _ = self.storage.append_log("INFO", "mcp", "MCP server stopped", None);
        } else {
            self.settings.mcp.enabled = true;
            self.mcp_handle = Some(spawn_mcp_server_background(
                self.storage.clone(),
                self.settings.mcp.clone(),
            ));
        }
        self.persist_settings();
        cx.notify();
    }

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

    fn execute_sftp_rename(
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

    pub(crate) fn start_monitor_timer(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let (interval, should_poll) = this
                    .read_with(cx, |this, _cx| {
                        let has_target = this.monitor_state.selected_host_id.is_some()
                            || !this.monitor_state.watched_host_ids.is_empty();
                        (
                            this.monitor_state.interval_secs.max(2),
                            has_target && !this.monitor_state.paused,
                        )
                    })
                    .unwrap_or((5, false));

                cx.background_executor()
                    .timer(std::time::Duration::from_secs(interval))
                    .await;

                if should_poll {
                    let ok = this.update(cx, |this, cx| {
                        let has_target = this.monitor_state.selected_host_id.is_some()
                            || !this.monitor_state.watched_host_ids.is_empty();
                        if !this.monitor_state.paused && has_target {
                            this.monitor_refresh_all(cx);
                        }
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn start_ops_timer(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let (interval, should_poll) = this
                    .read_with(cx, |this, _cx| {
                        let secs = this.ops_state.auto_refresh_secs;
                        let has_ops = this.tabs.iter().any(|t| t.kind == SessionKind::Ops);
                        (
                            if secs == 0 { 2 } else { secs },
                            secs > 0 && has_ops && this.ops_state.host_id.is_some() && !this.ops_state.is_loading,
                        )
                    })
                    .unwrap_or((2, false));

                cx.background_executor()
                    .timer(std::time::Duration::from_secs(interval))
                    .await;

                if should_poll {
                    let ok = this.update(cx, |this, cx| {
                        if this.ops_state.auto_refresh_secs > 0 {
                            this.ops_refresh(cx);
                        }
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn on_global_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        if ks.key == "escape" {
            if self.context_menu.is_some() {
                self.context_menu = None;
                cx.notify();
                return;
            }
            if !matches!(self.modal, ActiveModal::None) {
                self.modal = ActiveModal::None;
                cx.notify();
                return;
            }
        }
        if let ActiveModal::QuickSearch { ref input, ref mut selected_idx } = self.modal {
            let query = input.read(cx).value().trim().to_ascii_lowercase();
            let matching_tabs: Vec<usize> = self
                .tabs
                .iter()
                .filter(|tab| {
                    matches!(tab.kind, SessionKind::Local | SessionKind::Ssh)
                        && (query.is_empty() || tab.title.to_ascii_lowercase().contains(&query))
                })
                .map(|tab| tab.id)
                .collect();
            let matching_hosts: Vec<SshHostEntry> = self
                .ssh_hosts
                .iter()
                .filter(|host| {
                    query.is_empty()
                        || host.name.to_ascii_lowercase().contains(&query)
                        || host.hostname.to_ascii_lowercase().contains(&query)
                        || host.group_name.to_ascii_lowercase().contains(&query)
                        || host.username.to_ascii_lowercase().contains(&query)
                })
                .cloned()
                .collect();
            let matching_shells: Vec<LocalShellProfile> = self
                .local_shells
                .iter()
                .filter(|s| query.is_empty() || s.label.to_ascii_lowercase().contains(&query))
                .cloned()
                .collect();
            let total = matching_tabs.len() + matching_hosts.len() + matching_shells.len();
            if ks.key == "down" {
                if total > 0 {
                    *selected_idx = (*selected_idx + 1) % total;
                }
                cx.notify();
                return;
            } else if ks.key == "up" {
                if total > 0 {
                    *selected_idx = if *selected_idx == 0 { total - 1 } else { *selected_idx - 1 };
                }
                cx.notify();
                return;
            } else if ks.key == "enter" {
                let idx = (*selected_idx).min(total.saturating_sub(1));
                if idx < matching_tabs.len() {
                    let tab_id = matching_tabs[idx];
                    self.select_tab(tab_id, window, cx);
                    self.modal = ActiveModal::None;
                    cx.notify();
                } else if idx < matching_tabs.len() + matching_hosts.len() {
                    let host = matching_hosts[idx - matching_tabs.len()].clone();
                    self.modal = ActiveModal::None;
                    self.open_ssh_tab(host, window, cx);
                } else if idx < total {
                    let shell = matching_shells[idx - matching_tabs.len() - matching_hosts.len()].clone();
                    self.modal = ActiveModal::None;
                    self.open_local_tab(shell, false, window, cx);
                }
                return;
            }
        }

        let control = ks.modifiers.control || ks.modifiers.platform;
        if control && ks.modifiers.shift && ks.key.eq_ignore_ascii_case("p") {
            let input = cx.new(|cx| TextInput::new("Search terminals, hosts, groups...", cx));
            input.read(cx).focus_handle().clone().focus(window, cx);
            self.modal = ActiveModal::QuickSearch {
                input,
                selected_idx: 0,
            };
            cx.notify();
            return;
        }
        if control && !ks.modifiers.shift && ks.key.eq_ignore_ascii_case("t") {
            if let Some(shell) = self.local_shells.first().cloned() {
                self.open_local_tab(shell, false, window, cx);
            }
            return;
        }
        if control && !ks.modifiers.shift && ks.key.eq_ignore_ascii_case("w") {
            if let Some(tab_id) = self.active_tab_id {
                self.close_tab(tab_id, window, cx);
            }
        }
    }

    pub(crate) fn monitor_refresh_all(&mut self, cx: &mut Context<Self>) {
        if self.monitor_state.is_refreshing {
            self.monitor_state.refresh_pending = true;
            self.monitor_state.status = "正在采集，请稍候...".into();
            cx.notify();
            return;
        }
        if self.monitor_state.selected_host_id.is_none() {
            self.monitor_state.selected_host_id = self.ssh_hosts.first().map(|host| host.id.clone());
        }
        let mut target_ids: Vec<String> = Vec::new();
        if let Some(ref sel) = self.monitor_state.selected_host_id {
            target_ids.push(sel.clone());
        }
        for id in &self.monitor_state.watched_host_ids {
            if !target_ids.contains(id) {
                target_ids.push(id.clone());
            }
        }
        let targets: Vec<SshHostEntry> = target_ids
            .iter()
            .filter_map(|id| self.ssh_hosts.iter().find(|h| &h.id == id).cloned())
            .collect();
        if targets.is_empty() {
            self.monitor_state.status = "请先添加或选择 SSH 主机".into();
            self.push_toast(ToastLevel::Info, "无法刷新", "请先添加或选择 SSH 主机", cx);
            return;
        }
        self.monitor_state.is_refreshing = true;
        self.monitor_state.status = format!("正在采集 {} 台主机...", targets.len());
        cx.notify();

        cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move {
                    let mut out = Vec::new();
                    for host in targets {
                        let snap = match fetch_host_metrics(&host) {
                            Ok(m) => MonitorHostSnapshot {
                                host_name: host.name.clone(),
                                metrics: Some(m),
                                error: None,
                            },
                            Err(e) => MonitorHostSnapshot {
                                host_name: host.name.clone(),
                                metrics: None,
                                error: Some(format!("{e:#}")),
                            },
                        };
                        out.push((host.id.clone(), snap));
                    }
                    out
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let now_ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                this.monitor_state.is_refreshing = false;
                let mut snaps = Vec::new();
                for (hid, snap) in results {
                    if let Some(ref m) = snap.metrics {
                        let mem_pct = if m.mem_total_mb > 0 {
                            (m.mem_used_mb as f32 / m.mem_total_mb as f32 * 100.0).clamp(0.0, 100.0)
                        } else {
                            0.0
                        };
                        let (dr, dw, ntx, nrx) = if let Some(&(prev_ts, pr, pw, pnrx, pntx)) =
                            this.monitor_state.last_io_counters.get(&hid)
                        {
                            let dt = now_ts.saturating_sub(prev_ts).max(1) as f32;
                            (
                                m.disk_read_kb.saturating_sub(pr) as f32 / dt,
                                m.disk_write_kb.saturating_sub(pw) as f32 / dt,
                                m.net_tx_kb.saturating_sub(pntx) as f32 / dt,
                                m.net_rx_kb.saturating_sub(pnrx) as f32 / dt,
                            )
                        } else {
                            (0.0, 0.0, 0.0, 0.0)
                        };
                        this.monitor_state.last_io_counters.insert(
                            hid.clone(),
                            (now_ts, m.disk_read_kb, m.disk_write_kb, m.net_rx_kb, m.net_tx_kb),
                        );
                        let series = this.monitor_state.history.entry(hid.clone()).or_default();
                        series.push(MonitorSample {
                            ts: now_ts,
                            load1: m.load1,
                            load5: m.load5,
                            load15: m.load15,
                            cpu_pct: m.cpu_percent.clamp(0.0, 100.0),
                            mem_pct,
                            disk_read_kbs: dr,
                            disk_write_kbs: dw,
                            net_tx_kbs: ntx,
                            net_rx_kbs: nrx,
                        });
                        let cutoff = now_ts.saturating_sub(7 * 86_400);
                        series.retain(|s| s.ts >= cutoff);
                        if series.len() > 2400 {
                            let excess = series.len() - 2400;
                            series.drain(0..excess);
                        }
                    }
                    this.monitor_state.latest_by_host.insert(hid, snap.clone());
                    snaps.push(snap);
                }
                save_monitor_history(&this.monitor_state.history);
                this.monitor_state.status = format!(
                    "已更新 {} 台主机 · {}",
                    snaps.len(),
                    chrono::Local::now().format("%H:%M:%S")
                );
                this.monitor_state.snapshots = snaps;
                if std::mem::take(&mut this.monitor_state.refresh_pending) {
                    this.monitor_refresh_all(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn ops_refresh(&mut self, cx: &mut Context<Self>) {
        if self.ops_state.host_id.is_none() {
            self.ops_state.host_id = self.ssh_hosts.first().map(|host| host.id.clone());
        }
        let Some(host_id) = self.ops_state.host_id.clone() else {
            self.ops_state.status = "请先添加或选择 SSH 主机".into();
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let sub_tab = self.ops_state.sub_tab;
        self.ops_state.is_loading = true;
        self.ops_state.status = "正在加载...".into();
        cx.notify();

        self.ops_state.refresh_generation += 1;
        let generation = self.ops_state.refresh_generation;
        cx.spawn(async move |this, cx| match sub_tab {
            OpsSubTab::Processes => {
                let res = cx
                    .background_executor()
                    .spawn(async move { fetch_processes(&host) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.ops_state.refresh_generation != generation { return; }
                    this.ops_state.is_loading = false;
                    match res {
                        Ok(list) => {
                            this.ops_state.status = format!("{} 个进程 · {}", list.len(), chrono::Local::now().format("%H:%M:%S"));
                            this.ops_state.processes = list;
                        }
                        Err(e) => {
                            let emsg = format!("{e:#}");
                            this.ops_state.status = format!("Error: {emsg}");
                            this.push_toast(ToastLevel::Error, "获取进程列表失败", emsg, cx);
                        }
                    }
                    cx.notify();
                });
            }
            OpsSubTab::Ports => {
                let res = cx
                    .background_executor()
                    .spawn(async move { fetch_ports(&host) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.ops_state.refresh_generation != generation { return; }
                    this.ops_state.is_loading = false;
                    match res {
                        Ok(list) => {
                            this.ops_state.status = format!("{} 个监听端口 · {}", list.len(), chrono::Local::now().format("%H:%M:%S"));
                            this.ops_state.ports = list;
                        }
                        Err(e) => {
                            let emsg = format!("{e:#}");
                            this.ops_state.status = format!("Error: {emsg}");
                            this.push_toast(ToastLevel::Error, "获取端口列表失败", emsg, cx);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn containers_refresh(&mut self, cx: &mut Context<Self>) {
        if self.container_state.host_id.is_none() {
            self.container_state.host_id = self.ssh_hosts.first().map(|host| host.id.clone());
        }
        let Some(host_id) = self.container_state.host_id.clone() else {
            self.container_state.status = "请先选择 SSH 主机".into();
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let runtime = self.container_state.runtime;
        self.container_state.is_loading = true;
        self.container_state.status = format!("正在通过 {} 获取容器列表...", runtime.label());
        cx.notify();

        self.container_state.refresh_generation += 1;
        let generation = self.container_state.refresh_generation;
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_containers(&host, runtime) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.container_state.refresh_generation != generation { return; }
                this.container_state.is_loading = false;
                match res {
                    Ok(list) => {
                        this.container_state.status =
                            format!("{} 个 {} 容器 · {}", list.len(), runtime.label(), chrono::Local::now().format("%H:%M:%S"));
                        this.container_state.containers = list;
                    }
                    Err(e) => {
                        let emsg = format!("{e:#}");
                        this.container_state.status =
                            format!("{} 错误: {emsg}", runtime.label());
                        this.push_toast(
                            ToastLevel::Error,
                            format!("获取 {} 容器失败", runtime.label()),
                            emsg,
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn container_open_logs(
        &mut self,
        container_id: String,
        container_name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(host_id) = self.container_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let runtime = self.container_state.runtime;
        self.modal = ActiveModal::OpsDetail {
            title: format!("容器日志 · {} ({})", container_name, runtime.label()),
            rows: vec![("状态".into(), "正在拉取最近 100 行日志...".into())],
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_container_logs(&host, runtime, &container_id, 100) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let rows = match res {
                    Ok(logs) => {
                        let lines: Vec<(String, String)> = logs
                            .lines()
                            .enumerate()
                            .map(|(i, l)| (format!("{:>3}", i + 1), l.to_string()))
                            .collect();
                        if lines.is_empty() {
                            vec![("提示".into(), "该容器暂无日志输出".into())]
                        } else {
                            lines
                        }
                    }
                    Err(e) => vec![("错误".into(), format!("{e:#}"))],
                };
                if let ActiveModal::OpsDetail {
                    rows: ref mut modal_rows,
                    ..
                } = this.modal
                {
                    *modal_rows = rows;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn ops_open_pid_detail_modal(&mut self, pid: u32, cx: &mut Context<Self>) {
        let proc_opt = self
            .ops_state
            .processes
            .iter()
            .find(|p| p.pid == pid)
            .cloned();
        let mut rows = Vec::new();
        rows.push(("PID".to_string(), pid.to_string()));
        if let Some(p) = proc_opt {
            rows.push(("用户".to_string(), p.user));
            rows.push(("CPU %".to_string(), format!("{}%", p.cpu)));
            rows.push(("内存 %".to_string(), format!("{}%", p.mem)));
            rows.push(("运行时长".to_string(), p.elapsed));
            rows.push(("工作目录".to_string(), "正在获取...".to_string()));
            rows.push(("完整命令行".to_string(), p.command));
        } else {
            rows.push(("工作目录".to_string(), "正在获取...".to_string()));
        }

        self.modal = ActiveModal::OpsDetail {
            title: format!("进程详情 · PID {pid}"),
            rows,
        };
        cx.notify();

        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_process_cwd(&host, pid) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let cwd_str = match res {
                    Ok(info) => info,
                    Err(e) => format!("获取失败: {e:#}"),
                };
                this.ops_state.selected_pid_detail = Some(format!("PID {pid}: {cwd_str}"));
                if let ActiveModal::OpsDetail { ref mut rows, .. } = this.modal {
                    if let Some(row) = rows.iter_mut().find(|(k, _)| k == "工作目录") {
                        row.1 = cwd_str;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ops_open_port_detail_modal(
        &mut self,
        pid: Option<u32>,
        proto: String,
        local_addr: String,
        port: String,
        program: String,
        pid_str: String,
        state: String,
        cx: &mut Context<Self>,
    ) {
        let rows = vec![
            ("协议".to_string(), proto),
            ("监听地址".to_string(), local_addr),
            ("端口".to_string(), port.clone()),
            ("占用程序".to_string(), program),
            ("PID".to_string(), pid_str),
            ("状态".to_string(), state),
            (
                "程序目录".to_string(),
                if pid.is_some() {
                    "正在获取...".to_string()
                } else {
                    "—".to_string()
                },
            ),
        ];

        self.modal = ActiveModal::OpsDetail {
            title: format!("端口详情 · :{port}"),
            rows,
        };
        cx.notify();

        let Some(pid_num) = pid else {
            return;
        };
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_process_cwd(&host, pid_num) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let cwd_str = match res {
                    Ok(info) => info,
                    Err(e) => format!("获取失败: {e:#}"),
                };
                this.ops_state.selected_pid_detail = Some(format!("PID {pid_num}: {cwd_str}"));
                if let ActiveModal::OpsDetail { ref mut rows, .. } = this.modal {
                    if let Some(row) = rows.iter_mut().find(|(k, _)| k == "程序目录") {
                        row.1 = cwd_str;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn ops_inspect_pid(&mut self, pid: u32, cx: &mut Context<Self>) {
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        self.ops_state.selected_pid_detail = Some(format!("Inspecting PID {pid}..."));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_process_cwd(&host, pid) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.ops_state.selected_pid_detail = Some(match res {
                    Ok(info) => format!("PID {pid}: {info}"),
                    Err(e) => format!("PID {pid}: {e:#}"),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn ops_kill_pid(&mut self, pid: u32, force: bool, cx: &mut Context<Self>) {
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        self.ops_state.status = format!("Sending signal to PID {pid}...");
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { kill_remote_process(&host, pid, force) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(msg) => {
                    this.ops_state.status = msg;
                    this.ops_refresh(cx);
                }
                Err(e) => {
                    let emsg = format!("{e:#}");
                    this.ops_state.status = format!("Kill failed: {emsg}");
                    this.push_toast(ToastLevel::Error, "结束进程失败", format!("PID {pid}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn ops_docker_action(
        &mut self,
        container_id: String,
        action: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(host_id) = self.container_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let runtime = self.container_state.runtime;
        self.container_state.status = format!("正在执行 {} {action}...", runtime.cli());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { container_action(&host, runtime, &container_id, action) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(msg) => {
                    this.container_state.status = msg;
                    this.containers_refresh(cx);
                }
                Err(e) => {
                    let emsg = format!("{e:#}");
                    this.container_state.status = format!("{} {action} 失败: {emsg}", runtime.label());
                    this.push_toast(ToastLevel::Error, "容器操作失败", format!("{action}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn toggle_tunnel(&mut self, profile: TunnelProfile, cx: &mut Context<Self>) {
        if let Some(mut handle) = self.active_tunnels.remove(&profile.id) {
            handle.stop();
            self.ops_state.status = format!("Stopped tunnel {}", profile.name);
            let _ = self
                .storage
                .append_log("INFO", "tunnel", &self.ops_state.status, None);
            cx.notify();
            return;
        }
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == profile.host_id).cloned() else {
            self.ops_state.status = "Tunnel host not found".into();
            cx.notify();
            return;
        };
        match start_local_tunnel(host, profile.clone()) {
            Ok(handle) => {
                self.ops_state.status = format!(
                    "Tunnel {} active: {}:{} -> {}:{}",
                    profile.name,
                    profile.local_host,
                    profile.local_port,
                    profile.remote_host,
                    profile.remote_port
                );
                let _ = self
                    .storage
                    .append_log("INFO", "tunnel", &self.ops_state.status, None);
                self.active_tunnels.insert(profile.id, handle);
            }
            Err(e) => {
                self.ops_state.status = format!("Tunnel start failed: {e:#}");
            }
        }
        cx.notify();
    }

    pub(crate) fn create_sample_tunnel(&mut self, cx: &mut Context<Self>) {
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let next_port = 18080 + (self.tunnels.len() as u16);
        let profile = TunnelProfile {
            id: Uuid::new_v4().to_string(),
            host_id,
            name: format!("Local Forward :{next_port}"),
            local_host: "127.0.0.1".into(),
            local_port: next_port,
            remote_host: "127.0.0.1".into(),
            remote_port: 80,
        };
        let _ = self.storage.upsert_tunnel(&profile);
        self.tunnels = self.storage.list_tunnels().unwrap_or_default();
        self.ops_state.status = format!("Added tunnel {}", profile.name);
        cx.notify();
    }

    pub(crate) fn toggle_active_transcript(&mut self, cx: &mut Context<Self>) {
        let Some(active_id) = self.active_tab_id else {
            return;
        };
        let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) else {
            return;
        };
        if let TabBody::Terminal { view, .. } = &tab.body {
            let term = view.read(cx);
            if term.is_logging_transcript() {
                term.set_transcript_file(None);
                self.status_message = "已停止文本记录".into();
            } else {
                let dir = hypershell_data_dir().join("transcripts");
                let _ = fs::create_dir_all(&dir);
                let safe_title: String = tab
                    .title
                    .chars()
                    .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                    .collect();
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let path = dir.join(format!("{safe_title}-{ts}.log"));
                if let Ok(file) = fs::File::create(&path) {
                    term.set_transcript_file(Some(file));
                    self.status_message = format!("开始文本记录: {}", path.display()).into();
                }
            }
            cx.notify();
        }
    }

    pub(crate) fn toggle_active_recording(&mut self, cx: &mut Context<Self>) {
        let Some(active_id) = self.active_tab_id else {
            return;
        };
        let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) else {
            return;
        };
        if let TabBody::Terminal { view, .. } = &tab.body {
            let term = view.read(cx);
            if term.is_recording() {
                term.set_recording_file(None);
                self.status_message = "已停止会话录制，可在右上角「浏览录制」中查看".into();
            } else {
                let dir = hypershell_data_dir().join("recordings");
                let _ = fs::create_dir_all(&dir);
                let safe_title: String = tab
                    .title
                    .chars()
                    .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                    .collect();
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let path = dir.join(format!("{safe_title}-{ts}.rec"));
                if let Ok(file) = fs::File::create(&path) {
                    term.set_recording_file(Some(file));
                    self.status_message = format!("正在录制会话: {}", path.display()).into();
                }
            }
            cx.notify();
        }
    }
}

impl Render for HyperShellWorkspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tab_bar_viewport_width = f32::from(window.viewport_size().width).to_bits();
        let theme = theme_by_id(self.settings.theme);
        let locale = self.settings.locale;
        let is_maximized = window.is_maximized();

        let active_tab_idx = self
            .active_tab_id
            .and_then(|id| self.tabs.iter().position(|t| t.id == id));
        let split_tab_idx = self
            .split_tab_id
            .and_then(|id| self.tabs.iter().position(|t| t.id == id));

        let active_kind_badge = match active_tab_idx.map(|i| self.tabs[i].kind) {
            Some(SessionKind::Local) => "LOCAL",
            Some(SessionKind::Ssh) => "SSH",
            Some(SessionKind::Sftp) => "SFTP",
            Some(SessionKind::Monitor) => "MONITOR",
            Some(SessionKind::Ops) => "PROC",
            Some(SessionKind::Containers) => "CTR",
            Some(SessionKind::Tunnels) => "TUN",
            Some(SessionKind::Plugins) => "PLUGINS",
            Some(SessionKind::Logs) => "LOGS",
            None => "IDLE",
        };
        let active_title_label = active_tab_idx
            .map(|i| self.tabs[i].title.clone())
            .unwrap_or_else(|| self.status_message.clone());

        // ── 0. Custom Seamless Frameless Title Bar (34px) ──
        let title_bar = div()
            .h(px(34.0))
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(theme.bg_titlebar))
            .border_b_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .w(px(196.0))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .window_control_area(WindowControlArea::Drag)
                    .text_xs()
                    .text_color(rgb(theme.text_secondary))
                    .child("HyperShell"),
            )
            .child(
                div()
                    .h_full()
                    .flex()
                    .items_center()
                    .children(self.update_available_version.clone().map(|ver| {
                        let tip = format!("发现新版本 {ver}，点击查看更新");
                        div()
                            .id("tb-update-btn")
                            .h(px(22.0))
                            .px(px(7.0))
                            .mr(px(2.0))
                            .rounded(px(99.0))
                            .bg(rgb(theme.bg_active))
                            .border_1()
                            .border_color(rgb(theme.accent))
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                tip,
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::Settings(SettingsSection::Updates);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_DOWNLOAD, 11.5, theme.accent))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.accent))
                                    .child(ver),
                            )
                    }))
                    .child(
                        div()
                            .id("tb-github")
                            .w(px(32.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "GitHub 仓库 (watersupis/HyperShell)",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, _cx| {
                                    this.open_external_url("https://github.com/watersupis/HyperShell");
                                }),
                            )
                            .child(icon(ICON_GITHUB, 14.0, theme.text_secondary)),
                    )
                    .child(
                        div()
                            .id("tb-locale")
                            .px(px(7.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(3.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                match locale {
                                    Locale::ZhCn => "切换语言 (当前: 简体中文)",
                                    Locale::En => "Switch Language (Current: English)",
                                },
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.toggle_locale(cx);
                                }),
                            )
                            .child(icon(ICON_GLOBE, 13.5, theme.text_secondary))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_secondary))
                                    .child(match locale {
                                        Locale::ZhCn => "中",
                                        Locale::En => "EN",
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("tb-dark-light")
                            .w(px(34.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "切换深色/浅色主题",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.toggle_dark_light(cx);
                                }),
                            )
                            .child(icon(
                                match theme.variant {
                                    ThemeVariant::Dark => ICON_SUN,
                                    ThemeVariant::Light => ICON_MOON,
                                },
                                14.0,
                                theme.text_secondary,
                            )),
                    )
                    .child(
                        div()
                            .id("win-min")
                            .w(px(38.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "最小化",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .window_control_area(WindowControlArea::Min)
                            .child(icon(ICON_MINIMIZE, 13.0, theme.text_secondary)),
                    )
                    .child(
                        div()
                            .id("win-max")
                            .w(px(38.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "最大化 / 还原",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .window_control_area(WindowControlArea::Max)
                            .child(icon(
                                if is_maximized { ICON_RESTORE } else { ICON_MAXIMIZE },
                                12.0,
                                theme.text_secondary,
                            )),
                    )
                    .child(
                        div()
                            .id("win-close")
                            .w(px(40.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "关闭窗口",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(|s| s.bg(rgb(0xe81123)))
                            .window_control_area(WindowControlArea::Close)
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            );

        // ── 1. Left Activity Bar (42px, exact Electron order + tooltips) ──
        let activity_bar = div()
            .w(px(42.0))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .py(px(8.0))
            .bg(rgb(theme.bg_sidebar))
            .border_r_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .id("act-sidebar")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "展开/收起主侧边栏",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .bg(if self.sidebar_open {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.sidebar_open = !this.sidebar_open;
                                    cx.notify();
                                }),
                            )
                            .child(icon(
                                ICON_SERVER,
                                16.0,
                                if self.sidebar_open {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                },
                            )),
                    )
                    .child(
                        div()
                            .id("act-search")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "快捷连接 (Ctrl+K)",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, window, cx| {
                                    let input = cx.new(|cx| TextInput::new("Search terminals, hosts, groups...", cx));
                                    input.read(cx).focus_handle().clone().focus(window, cx);
                                    this.modal = ActiveModal::QuickSearch {
                                        input,
                                        selected_idx: 0,
                                    };
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_SEARCH, 15.0, theme.text_secondary)),
                    )
                    .child(
                        div()
                            .id("act-workspaces")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "工作区",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, window, cx| {
                                    let input = cx.new(|cx| TextInput::new("输入工作区名称...", cx));
                                    input.read(cx).focus_handle().clone().focus(window, cx);
                                    this.modal = ActiveModal::Workspaces(input);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_GRID, 15.0, theme.text_secondary)),
                    )
                    .child(if self.has_capability(PluginCapability::HostMonitor) {
                        div()
                            .id("act-monitor")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "主机性能监控",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.open_singleton_tab(
                                        SessionKind::Monitor,
                                        "主机性能监控",
                                        ICON_ACTIVITY,
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(ICON_ACTIVITY, 15.0, theme.text_secondary))
                    } else {
                        div().id("act-monitor-hidden")
                    })
                    .children(
                        self.slot_contributions(PluginSlot::ActivityBar)
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (plg, contrib))| {
                                let pid = plg.id.clone();
                                let cid = contrib.id.clone();
                                let tip = contrib
                                    .tooltip
                                    .clone()
                                    .unwrap_or_else(|| contrib.label.clone());
                                let icon_path =
                                    HyperShellWorkspace::plugin_icon_asset(contrib.icon.as_deref());
                                let active_kind = self
                                    .active_tab_id
                                    .and_then(|aid| self.tabs.iter().find(|t| t.id == aid))
                                    .map(|t| t.kind);
                                let is_active = match cid.as_str() {
                                    "activity.process_manager" => active_kind == Some(SessionKind::Ops),
                                    "activity.containers" => active_kind == Some(SessionKind::Containers),
                                    "activity.tunnels" => active_kind == Some(SessionKind::Tunnels),
                                    _ => false,
                                };
                                div()
                                    .id(("act-plg-slot", idx))
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded(px(6.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        tip,
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .bg(if is_active {
                                        rgb(theme.bg_active)
                                    } else {
                                        rgb(theme.bg_surface)
                                    })
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            match cid.as_str() {
                                                "activity.process_manager" => {
                                                    if this.ops_state.host_id.is_none() {
                                                        this.ops_state.host_id = this
                                                            .selected_host_id
                                                            .clone()
                                                            .or_else(|| {
                                                                this.ssh_hosts.first().map(|h| h.id.clone())
                                                            });
                                                    }
                                                    this.open_singleton_tab(
                                                        SessionKind::Ops,
                                                        "进程与端口",
                                                        ICON_CPU,
                                                        cx,
                                                    );
                                                    this.ops_refresh(cx);
                                                }
                                                "activity.containers" => {
                                                    if this.container_state.host_id.is_none() {
                                                        this.container_state.host_id = this
                                                            .selected_host_id
                                                            .clone()
                                                            .or_else(|| {
                                                                this.ssh_hosts.first().map(|h| h.id.clone())
                                                            });
                                                    }
                                                    this.open_singleton_tab(
                                                        SessionKind::Containers,
                                                        "容器管理",
                                                        ICON_DOCKER,
                                                        cx,
                                                    );
                                                    this.containers_refresh(cx);
                                                }
                                                "activity.tunnels" => {
                                                    this.tunnels = this
                                                        .storage
                                                        .list_tunnels()
                                                        .unwrap_or_default();
                                                    this.open_singleton_tab(
                                                        SessionKind::Tunnels,
                                                        "SSH 隧道",
                                                        ICON_NETWORK,
                                                        cx,
                                                    );
                                                }
                                                _ => {
                                                    this.invoke_plugin_contribution(
                                                        &pid,
                                                        &cid,
                                                        this.selected_host_id.clone(),
                                                        cx,
                                                    );
                                                }
                                            }
                                        }),
                                    )
                                    .child(icon(
                                        icon_path,
                                        15.0,
                                        if is_active {
                                            theme.accent
                                        } else {
                                            theme.text_secondary
                                        },
                                    ))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .id("act-plugins")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "插件管理",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.open_singleton_tab(
                                        SessionKind::Plugins,
                                        "插件管理",
                                        ICON_PUZZLE,
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(ICON_PUZZLE, 15.0, theme.text_secondary)),
                    )
                    .children(self.has_capability(PluginCapability::SystemLogs).then(|| {
                        div()
                            .id("act-logs")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "系统日志",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.open_singleton_tab(
                                        SessionKind::Logs,
                                        "系统日志",
                                        ICON_LOGS,
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(ICON_LOGS, 15.0, theme.text_secondary))
                    }))
                    .child(
                        div()
                            .id("act-settings")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "设置",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::Settings(SettingsSection::General);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_SETTINGS, 15.0, theme.text_secondary)),
                    ),
            );

        // ── 2. Collapsible Primary Sidebar (resizable) ──
        let default_shell_for_new = self.local_shells.first().cloned();
        let sidebar_el = if self.sidebar_open {
            let mut sidebar = div()
                .w(px(self.sidebar_width))
                .flex_shrink_0()
                .h_full()
                .flex()
                .flex_col()
                .bg(rgb(theme.bg_sidebar));

            sidebar = sidebar.child(
                div()
                    .h(px(38.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(div().text_color(rgb(theme.text_primary)).child("HyperShell"))
                            .child(div().text_color(rgb(theme.accent)).child(if self.sftp_only {
                                " SFTP"
                            } else {
                                ">_"
                            })),
                    ),
            );

            let mut body = div()
                .id("sidebar-body-scroll")
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .p(px(10.0))
                .gap(px(12.0))
                .overflow_y_scroll();

            // Section 1: Local Shells
            let mut local_section = div().flex().flex_col().gap(px(4.0)).child(
                div()
                    .id("toggle-local-section")
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.local_expanded = !this.local_expanded;
                            cx.notify();
                        }),
                    )
                    .child(icon(
                        if self.local_expanded {
                            ICON_CHEVRON_DOWN
                        } else {
                            ICON_CHEVRON_RIGHT
                        },
                        12.0,
                        theme.text_muted,
                    ))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_secondary))
                            .child(t(locale, "Local")),
                    ),
            );

            if self.local_expanded {
                local_section = local_section.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px(px(4.0))
                        .pb(px(4.0))
                        .child(
                            div()
                                .id("btn-new-local")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(rgb(theme.bg_surface))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, window, cx| {
                                        let _ = &default_shell_for_new;
                                        this.open_local_profile_form(None, window, cx);
                                    }),
                                )
                                .child(t(locale, "New")),
                        )
                        .child(
                            div()
                                .id("btn-rescan-local")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(rgb(theme.bg_surface))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.rescan_local_shells(cx);
                                    }),
                                )
                                .child(t(locale, "Rescan")),
                        )
                        .child(
                            div()
                                .id("btn-show-hidden-local")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(rgb(if self.show_hidden_shells {
                                    theme.bg_active
                                } else {
                                    theme.bg_surface
                                }))
                                .border_1()
                                .border_color(rgb(if self.show_hidden_shells {
                                    theme.accent
                                } else {
                                    theme.border
                                }))
                                .text_xs()
                                .text_color(rgb(if self.show_hidden_shells {
                                    theme.accent
                                } else {
                                    theme.text_secondary
                                }))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.show_hidden_shells = !this.show_hidden_shells;
                                        cx.notify();
                                    }),
                                )
                                .child("显示隐藏项"),
                        ),
                );

                for (idx, profile) in self.local_shells.iter().enumerate() {
                    let is_hidden = self.settings.hidden_local_shells.contains(&profile.id);
                    if is_hidden && !self.show_hidden_shells {
                        continue;
                    }
                    let profile_clone = profile.clone();
                    let shell_id_sel = profile.id.clone();
                    let shell_id_ctx = profile.id.clone();
                    let is_selected = self.selected_local_shell_id.as_deref() == Some(profile.id.as_str());
                    let display_label = truncate_ellipsis(&profile.label, 24);
                    local_section = local_section.child(
                        div()
                            .id(("local-shell", idx))
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(if is_selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                profile.label.clone(),
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| {
                                if is_selected {
                                    s
                                } else {
                                    s.bg(rgb(theme.bg_hover))
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                    this.selected_local_shell_id = Some(shell_id_sel.clone());
                                    if ev.click_count >= 2 {
                                        this.open_local_tab(profile_clone.clone(), false, window, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    this.show_context_menu(
                                        ev.position,
                                        vec![
                                            ContextMenuItem {
                                                label: "连接".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenLocalShell(
                                                    shell_id_ctx.clone(),
                                                    false,
                                                ),
                                            },
                                            ContextMenuItem {
                                                label: "编辑配置".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::EditLocalShell(
                                                    shell_id_ctx.clone(),
                                                ),
                                            },
                                            ContextMenuItem {
                                                label: if is_hidden {
                                                    "取消隐藏本地终端配置".into()
                                                } else {
                                                    "隐藏本地终端配置".into()
                                                },
                                                danger: false,
                                                separator_before: true,
                                                action: ContextAction::ToggleHideLocalShell(
                                                    shell_id_ctx.clone(),
                                                ),
                                            },
                                        ],
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(
                                shell_icon(&profile.id),
                                14.0,
                                self.local_shell_color(&profile.id).unwrap_or(theme.text_muted),
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .text_xs()
                                    .text_color(rgb(if is_hidden {
                                        theme.text_muted
                                    } else {
                                        self.local_shell_color(&profile.id)
                                            .unwrap_or(theme.text_primary)
                                    }))
                                    .child(display_label),
                            ),
                    );
                }
            }
            if !self.sftp_only && self.has_capability(PluginCapability::LocalTerminal) {
                body = body.child(local_section);
            }

            // Section 2: SSH Hosts
            let mut ssh_section = div().flex().flex_col().gap(px(4.0)).child(
                div()
                    .px(px(4.0))
                    .py(px(2.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("toggle-ssh-section")
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.ssh_expanded = !this.ssh_expanded;
                                    cx.notify();
                                }),
                            )
                            .child(icon(
                                if self.ssh_expanded {
                                    ICON_CHEVRON_DOWN
                                } else {
                                    ICON_CHEVRON_RIGHT
                                },
                                12.0,
                                theme.text_muted,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_secondary))
                                    .child(t(locale, "Hosts")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .id("search-ssh-hosts")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.host_search_open = !this.host_search_open;
                                            if this.host_search_open {
                                                this.host_search_input
                                                    .read(cx)
                                                    .focus_handle()
                                                    .clone()
                                                    .focus(window, cx);
                                            } else {
                                                this.host_search_input
                                                    .update(cx, |i, cx| i.set_value("", cx));
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        ICON_SEARCH,
                                        12.0,
                                        if self.host_search_open {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    )),
                            )
                            .children(self.has_capability(PluginCapability::SftpBrowser).then(|| {
                                div()
                                    .id("open-selected-host-sftp-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "打开选中主机的 SFTP",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            if let Some(target_id) = this.selected_host_id.clone() {
                                                this.open_sftp_tab(Some(target_id), cx);
                                            } else {
                                                this.push_toast(
                                                    ToastLevel::Warning,
                                                    "请先选择主机",
                                                    "请先在左侧主机列表中单击选中一台主机，再打开 SFTP",
                                                    cx,
                                                );
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child(icon(ICON_FOLDER, 12.5, theme.text_muted))
                            }))
                            .child(
                                div()
                                    .id("toggle-host-addr-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        if self.show_host_addresses {
                                            "隐藏主机地址"
                                        } else {
                                            "显示主机地址"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.show_host_addresses = !this.show_host_addresses;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        if self.show_host_addresses {
                                            ICON_EYE
                                        } else {
                                            ICON_EYE_OFF
                                        },
                                        12.5,
                                        if self.show_host_addresses {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .id("add-ssh-host-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "新增主机",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.open_host_form(None, window, cx);
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 13.0, theme.text_muted)),
                            )
                            .child(
                                div()
                                    .id("more-ssh-hosts-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "更多操作 (导出/导入)",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, ev: &MouseDownEvent, _window, cx| {
                                            cx.stop_propagation();
                                            this.show_context_menu(
                                                ev.position,
                                                vec![
                                                    ContextMenuItem {
                                                        label: "Export as JSON".into(),
                                                        danger: false,
                                                        separator_before: false,
                                                        action: ContextAction::ExportHostsJson,
                                                    },
                                                    ContextMenuItem {
                                                        label: "Export as CSV".into(),
                                                        danger: false,
                                                        separator_before: false,
                                                        action: ContextAction::ExportHostsCsv,
                                                    },
                                                    ContextMenuItem {
                                                        label: "Export as SSH Config".into(),
                                                        danger: false,
                                                        separator_before: false,
                                                        action: ContextAction::ExportHostsSshConfig,
                                                    },
                                                    ContextMenuItem {
                                                        label: "Import SSH hosts...".into(),
                                                        danger: false,
                                                        separator_before: true,
                                                        action: ContextAction::ImportSshHosts,
                                                    },
                                                ],
                                                cx,
                                            );
                                        }),
                                    )
                                    .child(icon(ICON_MORE_HORIZONTAL, 13.0, theme.text_muted)),
                            ),
                    ),
            );

            if self.ssh_expanded {
                if self.host_search_open {
                    ssh_section = ssh_section.child(
                        div()
                            .px(px(4.0))
                            .pb(px(4.0))
                            .child(self.host_search_input.clone()),
                    );
                }

                let host_query = self.host_search_input.read(cx).value().to_ascii_lowercase();
                let filtered_hosts: Vec<&SshHostEntry> = self
                    .ssh_hosts
                    .iter()
                    .filter(|h| {
                        host_query.is_empty()
                            || h.name.to_ascii_lowercase().contains(&host_query)
                            || h.hostname.to_ascii_lowercase().contains(&host_query)
                    })
                    .collect();

                ssh_section = ssh_section.child(
                    div()
                        .px(px(6.0))
                        .pt(px(2.0))
                        .pb(px(2.0))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_muted))
                        .child(format!(
                            "{} · {}",
                            t(locale, "UNGROUPED"),
                            filtered_hosts.len()
                        )),
                );

                for (idx, host) in filtered_hosts.into_iter().enumerate() {
                    let host_for_open = host.clone();
                    let host_id_sel = host.id.clone();
                    let host_id_ctx = host.id.clone();
                    let host_name_ctx = host.name.clone();
                    let host_for_edit_port = host.port;
                    let host_for_edit_user = host.username.clone();
                    let host_for_edit_hostname = host.hostname.clone();
                    let ssh_addr_ctx = format!("{}@{}:{}", host.username, host.hostname, host.port);
                    let ssh_addr_display = ssh_addr_ctx.clone();
                    let is_host_selected = self.selected_host_id.as_deref() == Some(host.id.as_str());
                    let display_host_name = truncate_ellipsis(&host.name, 22);
                    let host_tip = host.name.clone();
                    let custom_bar_color = {
                        let raw = host.color.trim();
                        if raw.is_empty() {
                            None
                        } else {
                            Some(parse_hex_color(raw, theme.accent))
                        }
                    };
                    let reach_color = match self.host_reachability.get(&host.id).copied().flatten() {
                        Some(true) => theme.success,
                        Some(false) => theme.danger,
                        None => theme.text_muted,
                    };
                    ssh_section = ssh_section.child(
                        div()
                            .id(("ssh-host", idx))
                            .px(px(6.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(if is_host_selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                host_tip,
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| {
                                if is_host_selected {
                                    s
                                } else {
                                    s.bg(rgb(theme.bg_hover))
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                    this.selected_host_id = Some(host_id_sel.clone());
                                    if ev.click_count >= 2 {
                                        if this.sftp_only {
                                            this.open_sftp_tab(Some(host_for_open.id.clone()), cx);
                                        } else {
                                            this.open_ssh_tab(host_for_open.clone(), window, cx);
                                        }
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    let hid = host_id_ctx.clone();
                                    let hid_menu = hid.clone();
                                    this.selected_host_id = Some(hid.clone());
                                    let ssh_cmd = format!("ssh -p {} {}@{}", host_for_edit_port, host_for_edit_user, host_for_edit_hostname);
                                    let last_conn_label = this
                                        .storage
                                        .list_connection_history(Some(&hid), 1)
                                        .ok()
                                        .and_then(|v| v.into_iter().next())
                                        .map(|e| format!("上次连接: {}", e.connected_at.replace('-', "/")))
                                        .unwrap_or_else(|| "上次连接: 无".into());
                                    let mut menu_items = if this.sftp_only {
                                        vec![
                                            ContextMenuItem {
                                                label: "打开 SFTP".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenSftpHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "编辑主机".into(),
                                                danger: false,
                                                separator_before: true,
                                                action: ContextAction::EditHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机名".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(host_name_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制地址".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(ssh_addr_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::DuplicateHost(hid.clone()),
                                            },
                                        ]
                                    } else {
                                        let mut items = vec![
                                            ContextMenuItem {
                                                label: "连接".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenSshHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "编辑主机".into(),
                                                danger: false,
                                                separator_before: true,
                                                action: ContextAction::EditHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机名".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(host_name_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制地址".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(ssh_addr_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制 SSH 命令".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(ssh_cmd),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::DuplicateHost(hid.clone()),
                                            },
                                        ];
                                        let mut plugin_sep = true;
                                        if this.has_capability(PluginCapability::SftpBrowser) {
                                            items.push(ContextMenuItem {
                                                label: "SFTP 文件管理".into(),
                                                danger: false,
                                                separator_before: plugin_sep,
                                                action: ContextAction::OpenSftpHost(hid.clone()),
                                            });
                                            plugin_sep = false;
                                        }
                                        for (plg, contrib) in
                                            this.slot_contributions(PluginSlot::HostContextMenu)
                                        {
                                            items.push(ContextMenuItem {
                                                label: contrib.label,
                                                danger: false,
                                                separator_before: plugin_sep,
                                                action: ContextAction::RunPluginContribution {
                                                    plugin_id: plg.id,
                                                    contribution_id: contrib.id,
                                                    host_id: Some(hid.clone()),
                                                },
                                            });
                                            plugin_sep = false;
                                        }
                                        items
                                    };
                                    menu_items.extend([
                                        ContextMenuItem {
                                            label: last_conn_label,
                                            danger: false,
                                            separator_before: true,
                                            action: ContextAction::Noop,
                                        },
                                        ContextMenuItem {
                                            label: "连接历史".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::ShowHostHistory(hid.clone()),
                                        },
                                        ContextMenuItem {
                                            label: "删除".into(),
                                            danger: true,
                                            separator_before: true,
                                            action: ContextAction::DeleteHost(hid.clone()),
                                        },
                                        ContextMenuItem {
                                            label: "重命名".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::EditHost(hid.clone()),
                                        },
                                        ContextMenuItem {
                                            label: "属性".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::ShowHostInfo(hid),
                                        },
                                    ]);
                                    this.show_host_context_menu(
                                        ev.position,
                                        hid_menu,
                                        menu_items,
                                        cx,
                                    );
                                }),
                            )
                            .children(custom_bar_color.map(|bar_col| {
                                div()
                                    .w(px(3.0))
                                    .h(px(16.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(rgb(bar_col))
                            }))
                            .child(
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(rgb(reach_color)),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .w_full()
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme.text_primary))
                                            .child(display_host_name),
                                    )
                                    .children(self.show_host_addresses.then(|| {
                                        div()
                                            .w_full()
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.text_muted))
                                            .child(ssh_addr_display)
                                    })),
                            ),
                    );
                }
            }
            if self.sftp_only || self.has_capability(PluginCapability::SshClient) {
                body = body.child(ssh_section);
            }

            let left_scroll = self.scroll_handle("sidebar:left");
            sidebar = sidebar.child(crate::scrollbar::wrap_v_scroll(body, &left_scroll, true, theme));

            // Electron-style Session Recovery banner right above footer
            if !self.sftp_only && !self.recoverable_sessions.is_empty() && self.tabs.is_empty() {
                let count = self.recoverable_sessions.len();
                sidebar = sidebar.child(
                    div()
                        .px(px(12.0))
                        .py(px(10.0))
                        .border_t_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .child(format!("恢复上次会话中的 {count} 个会话？")),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .id("btn-recover-sessions")
                                        .px(px(12.0))
                                        .py(px(4.0))
                                        .rounded(px(5.0))
                                        .bg(rgb(theme.bg_active))
                                        .border_1()
                                        .border_color(rgb(theme.accent))
                                        .text_xs()
                                        .text_color(rgb(theme.accent))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, window, cx| {
                                                this.restore_saved_sessions(window, cx);
                                            }),
                                        )
                                        .child("恢复"),
                                )
                                .child(
                                    div()
                                        .id("btn-dismiss-sessions")
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .rounded(px(5.0))
                                        .text_xs()
                                        .text_color(rgb(theme.text_muted))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _window, cx| {
                                                this.dismiss_saved_sessions(cx);
                                            }),
                                        )
                                        .child("忽略"),
                                ),
                        ),
                );
            }

            sidebar = sidebar.child(
                div()
                    .h(px(28.0))
                    .px(px(12.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_end()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("HyperShell>_ v0.4.0"),
            );

            Some(sidebar)
        } else {
            None
        };

        let tab_bar = self.render_tab_bar(self.active_pane_id, &theme, cx);

        // ── 4. Main Content Area (Terminal / SFTP / Monitor / Ops / Logs) ──
        let main_area = match active_tab_idx {
            Some(idx) => match &self.tabs[idx].body {
                TabBody::Terminal { view, .. } => {
                    let primary = view.clone();
                    let mut pane = if let Some(s_idx) = split_tab_idx {
                        if let TabBody::Terminal { view: ref sec, .. } = self.tabs[s_idx].body {
                            if self.split_vertical {
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .child(div().flex_1().min_h_0().w_full().child(primary))
                                    .child(div().h(px(1.0)).w_full().bg(rgb(theme.border)))
                                    .child(div().flex_1().min_h_0().w_full().child(sec.clone()))
                            } else {
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .child(div().flex_1().h_full().child(primary))
                                    .child(div().w(px(1.0)).h_full().bg(rgb(theme.border)))
                                    .child(div().flex_1().h_full().child(sec.clone()))
                            }
                        } else {
                            div().relative().flex_1().min_h_0().w_full().child(primary)
                        }
                    } else {
                        div().relative().flex_1().min_h_0().w_full().child(primary)
                    };

                    pane = pane.child(self.render_terminal_toolbar(self.tabs[idx].id, &theme, cx));
                    pane
                }
                TabBody::Sftp(state) => {
                    let tab_id = self.tabs[idx].id;
                    self.render_sftp_panel(tab_id, state, theme, locale, cx)
                }
                TabBody::Monitor => self.render_monitor_panel(theme, locale, cx),
                TabBody::Ops => self.render_ops_panel(theme, locale, cx),
            TabBody::Containers => self.render_containers_panel(theme, locale, cx),
            TabBody::Tunnels => self.render_tunnels_panel(theme, locale, cx),
                TabBody::Plugins => self.render_plugins_panel(theme, locale, cx),
                TabBody::Logs => self.render_logs_panel(theme, locale, cx),
            },
            None => {
                // 1:1 Electron HyperShell Welcome Screen
                let mut shell_chips = div()
                    .max_w(px(540.0))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0));
                for (idx, shell) in self.local_shells.iter().enumerate() {
                    let s_clone = shell.clone();
                    shell_chips = shell_chips.child(
                        div()
                            .id(("welcome-shell-chip", idx))
                            .px(px(14.0))
                            .py(px(7.0))
                            .rounded(px(99.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)).border_color(rgb(theme.accent)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, window, cx| {
                                    this.open_local_tab(s_clone.clone(), false, window, cx);
                                }),
                            )
                            .child(icon(shell_icon(&shell.id), 14.0, theme.text_secondary))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(shell.label.clone()),
                            ),
                    );
                }

                for (idx, host) in self.ssh_hosts.iter().enumerate() {
                    let h_clone = host.clone();
                    let dot_col = match self.host_reachability.get(&host.id).copied().flatten() {
                        Some(true) => theme.success,
                        Some(false) => theme.danger,
                        None => theme.text_muted,
                    };
                    shell_chips = shell_chips.child(
                        div()
                            .id(("welcome-host-chip", idx))
                            .px(px(14.0))
                            .py(px(7.0))
                            .rounded(px(99.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)).border_color(rgb(theme.accent)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, window, cx| {
                                    this.open_ssh_tab(h_clone.clone(), window, cx);
                                }),
                            )
                            .child(
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .rounded_full()
                                    .bg(rgb(dot_col)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(host.name.clone()),
                            ),
                    );
                }

                if self.welcome_quick_connect {
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(18.0))
                        .bg(rgb(theme.bg_surface))
                        .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                            if ev.keystroke.key == "enter" {
                                this.submit_welcome_quick_connect(window, cx);
                            } else if ev.keystroke.key == "escape" {
                                this.welcome_quick_connect = false;
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .text_size(px(36.0))
                                .font_weight(FontWeight::BOLD)
                                .child(div().text_color(rgb(theme.text_primary)).child("HyperShell"))
                                .child(div().text_color(rgb(theme.accent)).child(">_")),
                        )
                        .child(
                            div()
                                .w(px(360.0))
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(self.welcome_qc_host.clone())
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(div().w(px(92.0)).child(self.welcome_qc_port.clone()))
                                        .child(div().flex_1().child(self.welcome_qc_user.clone())),
                                )
                                .child(self.welcome_qc_pass.clone())
                                .child(
                                    div()
                                        .pt(px(4.0))
                                        .flex()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .id("welcome-qc-cancel")
                                                .flex_1()
                                                .h(px(36.0))
                                                .rounded(px(8.0))
                                                .bg(rgb(theme.bg_canvas))
                                                .border_1()
                                                .border_color(rgb(theme.border))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_sm()
                                                .text_color(rgb(theme.text_primary))
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, _w, cx| {
                                                        this.welcome_quick_connect = false;
                                                        cx.notify();
                                                    }),
                                                )
                                                .child(if locale == Locale::ZhCn {
                                                    "取消"
                                                } else {
                                                    "Cancel"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .id("welcome-qc-submit")
                                                .flex_1()
                                                .h(px(36.0))
                                                .rounded(px(8.0))
                                                .bg(rgb(theme.bg_active))
                                                .border_1()
                                                .border_color(rgb(theme.accent))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(theme.accent))
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, window, cx| {
                                                        this.submit_welcome_quick_connect(window, cx);
                                                    }),
                                                )
                                                .child(if locale == Locale::ZhCn {
                                                    "连接"
                                                } else {
                                                    "Connect"
                                                }),
                                        ),
                                ),
                        )
                } else {
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(18.0))
                        .bg(rgb(theme.bg_surface))
                        .child(
                            div()
                                .id("welcome-logo-trigger")
                                .px(px(20.0))
                                .py(px(10.0))
                                .rounded(px(12.0))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.0))
                                .cursor_pointer()
                                .hover(move |s| {
                                    s.mt(px(-3.0))
                                        .mb(px(3.0))
                                        .bg(gpui::rgba((theme.bg_hover << 8) | 0x88))
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, window, cx| {
                                        this.welcome_quick_connect = true;
                                        this.welcome_qc_host
                                            .read(cx)
                                            .focus_handle()
                                            .clone()
                                            .focus(window, cx);
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .text_size(px(40.0))
                                        .font_weight(FontWeight::BOLD)
                                        .child(
                                            div()
                                                .text_color(rgb(theme.text_primary))
                                                .child("HyperShell"),
                                        )
                                        .child(div().text_color(rgb(theme.accent)).child(">_|")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.text_muted))
                                        .child(if locale == Locale::ZhCn {
                                            "点击快速连接"
                                        } else {
                                            "Click to connect"
                                        }),
                                ),
                        )
                        .child(shell_chips)
                        .child(
                            div()
                                .id("welcome-ctrl-k-hint")
                                .pt(px(8.0))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, window, cx| {
                                        let input = cx.new(|cx| {
                                            TextInput::new("搜索终端、主机或分组...", cx)
                                        });
                                        input.read(cx).focus_handle().clone().focus(window, cx);
                                        this.modal = ActiveModal::QuickSearch {
                                            input,
                                            selected_idx: 0,
                                        };
                                        cx.notify();
                                    }),
                                )
                                .child(if locale == Locale::ZhCn {
                                    "或按"
                                } else {
                                    "or press"
                                })
                                .child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(2.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_secondary))
                                        .child("Ctrl+K"),
                                )
                                .child(if locale == Locale::ZhCn {
                                    "搜索终端与主机"
                                } else {
                                    "to search terminals and hosts"
                                }),
                        )
                }
            }
        };

        // ── 5. Bottom Status Bar (24px) ──
        let active_latency_ms = active_tab_idx.and_then(|idx| {
            if let TabBody::Terminal {
                host_id: Some(ref hid),
                ..
            } = self.tabs[idx].body
            {
                self.host_latency_ms.get(hid).copied()
            } else {
                None
            }
        });
        let active_uptime_str = active_tab_idx.and_then(|idx| {
            if matches!(self.tabs[idx].body, TabBody::Terminal { .. }) {
                self.tab_opened_at.get(&self.tabs[idx].id).map(|started| {
                    let secs = started.elapsed().as_secs();
                    let h = secs / 3600;
                    let m = (secs % 3600) / 60;
                    let s = secs % 60;
                    format!("{h:02}:{m:02}:{s:02}")
                })
            } else {
                None
            }
        });

        let status_left = if active_tab_idx.is_none() {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().text_color(rgb(theme.text_muted)).child("无活动会话"))
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgb(theme.success)),
                )
                .child(
                    div()
                        .text_color(rgb(theme.text_secondary))
                        .child(active_title_label),
                )
                .child(
                    div()
                        .px(px(5.0))
                        .py(px(0.5))
                        .rounded(px(3.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_secondary))
                        .child(active_kind_badge),
                )
                .children(active_latency_ms.map(|ms| {
                    let lat_col = if ms < 100 {
                        theme.success
                    } else if ms < 250 {
                        theme.warning
                    } else {
                        theme.danger
                    };
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .text_color(rgb(lat_col))
                        .child(icon(ICON_ACTIVITY, 11.0, lat_col))
                        .child(format!("{ms}ms"))
                }))
                .children(active_uptime_str.map(|up| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .text_color(rgb(theme.text_muted))
                        .child(icon(ICON_CLOCK, 11.0, theme.text_muted))
                        .child(up)
                }))
        };

        let status_bar = div()
            .h(px(24.0))
            .w_full()
            .flex_shrink_0()
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(theme.bg_sidebar))
            .border_t_1()
            .border_color(rgb(theme.border))
            .text_size(px(11.0))
            .text_color(rgb(theme.text_muted))
            .child(status_left)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_color(if self.mcp_handle.is_some() {
                                rgb(theme.success)
                            } else {
                                rgb(theme.text_muted)
                            })
                            .child(if self.mcp_handle.is_some() {
                                format!("● MCP :{}", self.settings.mcp.port)
                            } else {
                                "○ MCP".into()
                            }),
                    )
                    .child(format!(
                        "{} {}",
                        self.tabs.len(),
                        t(locale, "sessions")
                    )),
            );

        let mut middle_row = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row();

        if !self.sftp_only {
            middle_row = middle_row.child(activity_bar);
        }

        if let Some(sb) = sidebar_el {
            let cur_sw = self.sidebar_width;
            middle_row = middle_row.child(sb).child(
                div()
                    .id("resize-left-sidebar")
                    .w(px(4.0))
                    .h_full()
                    .flex_shrink_0()
                    .bg(rgb(theme.border))
                    .cursor_col_resize()
                    .hover(move |s| s.bg(rgb(theme.accent)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                            cx.stop_propagation();
                            let x: f32 = ev.position.x.into();
                            this.active_resize = Some(ActiveResize::LeftSidebar {
                                start_x: x,
                                start_w: cur_sw,
                            });
                            cx.notify();
                        }),
                    ),
            );
        }

        let mut center_col = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col();

        for (_plg, contrib) in self.slot_contributions(PluginSlot::WorkspaceHeader) {
            if contrib.id == "header.broadcast_bar" {
                if let Some(bcast) = self.render_broadcast_bar(theme, cx) {
                    center_col = center_col.child(bcast);
                }
            }
        }

        if self.panes.len() > 1 {
            center_col = center_col.child(self.render_split_tree(&self.split_root, &theme, locale, cx));
        } else {
            center_col = center_col.child(tab_bar).child(main_area);
        }
        middle_row = middle_row.child(center_col);

        if let Some(right_sb) = self.render_right_sidebar(theme, locale, cx) {
            let cur_rw = self.right_sidebar_width;
            middle_row = middle_row
                .child(
                    div()
                        .id("resize-right-sidebar")
                        .w(px(4.0))
                        .h_full()
                        .flex_shrink_0()
                        .bg(rgb(theme.border))
                        .cursor_col_resize()
                        .hover(move |s| s.bg(rgb(theme.accent)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                                cx.stop_propagation();
                                let x: f32 = ev.position.x.into();
                                this.active_resize = Some(ActiveResize::RightSidebar {
                                    start_x: x,
                                    start_w: cur_rw,
                                });
                                cx.notify();
                            }),
                        ),
                )
                .child(right_sb);
        }

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_canvas))
            .text_color(rgb(theme.text_primary))
            .on_key_down(cx.listener(Self::on_global_key_down))
            .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _w, cx| {
                let Some(resize) = this.active_resize.clone() else {
                    return;
                };
                let cur_x: f32 = ev.position.x.into();
                let cur_y: f32 = ev.position.y.into();
                match resize {
                    ActiveResize::PaneSplit { path, vertical, start_position, start_ratio, extent } => {
                        let current = if vertical { cur_y } else { cur_x };
                        let usable = (extent - 4.0).max(1.0);
                        this.split_root.set_ratio(&path, start_ratio + (current - start_position) / usable);
                        this.pane_tab_layouts.borrow_mut().clear();
                    }
                    ActiveResize::LeftSidebar { start_x, start_w } => {
                        this.sidebar_width = (start_w + (cur_x - start_x)).clamp(170.0, 440.0);
                    }
                    ActiveResize::RightSidebar { start_x, start_w } => {
                        this.right_sidebar_width = (start_w - (cur_x - start_x)).clamp(240.0, 560.0);
                    }
                    ActiveResize::SftpSplit {
                        start_x,
                        start_ratio,
                        total_w,
                    } => {
                        let denom = total_w.max(300.0);
                        let delta = (cur_x - start_x) / denom;
                        this.sftp_split_ratio = (start_ratio + delta).clamp(0.22, 0.78);
                    }
                    ActiveResize::SftpDrawer { start_y, start_h } => {
                        this.sftp_drawer_height = (start_h - (cur_y - start_y)).clamp(90.0, 420.0);
                    }
                    ActiveResize::SftpCol {
                        tab_id,
                        is_remote,
                        col_idx,
                        start_x,
                        start_widths,
                        pane_w,
                    } => {
                        let delta = (cur_x - start_x) / pane_w.max(240.0);
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            if is_remote {
                                let next = (col_idx + 1).min(4);
                                let a = (start_widths[col_idx] + delta).clamp(0.08, 0.75);
                                let actual_delta = a - start_widths[col_idx];
                                let b = (start_widths[next] - actual_delta).clamp(0.08, 0.75);
                                let applied = start_widths[next] - b;
                                s.remote_col_widths = start_widths;
                                s.remote_col_widths[col_idx] = start_widths[col_idx] + applied;
                                s.remote_col_widths[next] = b;
                            } else if col_idx < 2 {
                                let next = col_idx + 1;
                                let a = (start_widths[col_idx] + delta).clamp(0.10, 0.75);
                                let actual_delta = a - start_widths[col_idx];
                                let b = (start_widths[next] - actual_delta).clamp(0.10, 0.75);
                                let applied = start_widths[next] - b;
                                s.local_col_widths[col_idx] = start_widths[col_idx] + applied;
                                s.local_col_widths[next] = b;
                            }
                        }
                    }
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if this.active_resize.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(title_bar)
            .child(middle_row)
            .child(status_bar);

        if let Some(modal_overlay) = self.render_active_modal(theme, locale, cx) {
            root = root.child(modal_overlay);
        }

        if let Some(ctx_menu) = self.render_context_menu(theme, window, cx) {
            root = root.child(ctx_menu);
        }

        if let Some(toasts_layer) = self.render_toasts(&theme, cx) {
            root = root.child(toasts_layer);
        }

        root
    }
}

fn monitor_history_path() -> PathBuf {
    hypershell_data_dir().join("monitor_history.json")
}

fn load_monitor_history() -> HashMap<String, Vec<MonitorSample>> {
    let p = monitor_history_path();
    let Ok(raw) = fs::read_to_string(&p) else {
        return HashMap::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_monitor_history(history: &HashMap<String, Vec<MonitorSample>>) {
    let p = monitor_history_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(history) {
        let _ = fs::write(&p, json);
    }
}

fn parse_semver_tuple(s: &str) -> (u32, u32, u32) {
    let clean = s.trim().trim_start_matches('v').trim_start_matches('V');
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn is_newer_semver(remote: &str, current: &str) -> bool {
    parse_semver_tuple(remote) > parse_semver_tuple(current)
}

fn scan_ssh_keys_with_fingerprints() -> Vec<SshKeyCacheItem> {
    let ssh_dir = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ssh");
    let mut keys = Vec::new();
    if let Ok(rd) = fs::read_dir(&ssh_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.ends_with(".pub")
                    && name != "known_hosts"
                    && name != "known_hosts.old"
                    && name != "config"
                    && name != "authorized_keys"
                {
                    let public_path = path.with_file_name(format!("{name}.pub"));
                    let inspect_path = if public_path.exists() {
                        &public_path
                    } else {
                        &path
                    };
                    let mut cmd = std::process::Command::new("ssh-keygen");
                    cmd.arg("-lf").arg(inspect_path);
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        cmd.creation_flags(0x0800_0000);
                    }
                    let fingerprint = cmd
                        .output()
                        .ok()
                        .filter(|output| output.status.success())
                        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
                        .unwrap_or_else(|| "无法读取指纹".to_string());
                    keys.push(SshKeyCacheItem {
                        name,
                        full_path: path.display().to_string(),
                        has_public: public_path.exists(),
                        fingerprint,
                    });
                }
            }
        }
    }
    keys.sort_by(|a, b| a.name.cmp(&b.name));
    keys
}

fn fetch_latest_github_release() -> Result<(String, String), String> {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args([
        "-fsSL",
        "-m",
        "8",
        "-H",
        "User-Agent: HyperShell",
        "-H",
        "Accept: application/vnd.github+json",
        "https://api.github.com/repos/watersupis/HyperShell/releases/latest",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("HTTP exit {}", out.status)
        } else {
            err
        });
    }
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "missing tag_name".to_string())?
        .to_string();
    let html_url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .unwrap_or("https://github.com/watersupis/HyperShell/releases")
        .to_string();
    Ok((tag, html_url))
}

#[cfg(test)]
mod pane_close_scope_tests {
    use super::{PaneGroup, TabCloseScope, tab_close_targets};

    fn panes() -> Vec<PaneGroup> {
        vec![
            PaneGroup { id: 1, tab_ids: vec![7, 2, 9], active_tab_id: Some(2) },
            PaneGroup { id: 2, tab_ids: vec![1, 5], active_tab_id: Some(5) },
            PaneGroup { id: 3, tab_ids: vec![4], active_tab_id: Some(4) },
        ]
    }

    #[test]
    fn closing_others_preserves_other_panes() {
        assert_eq!(tab_close_targets(&panes(), 2, TabCloseScope::Others), vec![7, 9]);
        assert!(tab_close_targets(&panes(), 4, TabCloseScope::Others).is_empty());
    }

    #[test]
    fn closing_right_uses_pane_order_instead_of_global_tab_order() {
        assert_eq!(tab_close_targets(&panes(), 7, TabCloseScope::Right), vec![2, 9]);
        assert_eq!(tab_close_targets(&panes(), 2, TabCloseScope::Right), vec![9]);
        assert!(tab_close_targets(&panes(), 9, TabCloseScope::Right).is_empty());
    }

    #[test]
    fn closing_other_panes_preserves_every_tab_in_current_pane() {
        assert_eq!(tab_close_targets(&panes(), 2, TabCloseScope::OtherPanes), vec![1, 5, 4]);
        assert_eq!(tab_close_targets(&panes(), 5, TabCloseScope::OtherPanes), vec![7, 2, 9, 4]);
        for scope in [TabCloseScope::Others, TabCloseScope::Right, TabCloseScope::OtherPanes] {
            assert!(tab_close_targets(&panes(), 99, scope).is_empty());
        }
    }
}

#[cfg(test)]
mod split_layout_tests {
    use super::SplitNode;

    fn split(vertical: bool, ratio: f32, first: SplitNode, second: SplitNode) -> SplitNode {
        SplitNode::Split { vertical, ratio, first: Box::new(first), second: Box::new(second) }
    }

    #[test]
    fn toolbar_uses_geometric_upper_right_pane() {
        let tree = split(false, 0.5, SplitNode::Leaf(1),
            split(true, 0.5, SplitNode::Leaf(2), SplitNode::Leaf(3)));
        assert_eq!(tree.top_right_pane(), 2);
        let tree = split(true, 0.5,
            split(false, 0.5, SplitNode::Leaf(4), SplitNode::Leaf(5)), SplitNode::Leaf(6));
        assert_eq!(tree.top_right_pane(), 5);
    }

    #[test]
    fn resizing_only_changes_target_split_and_preserves_limits() {
        let mut tree = split(false, 0.5, SplitNode::Leaf(1),
            split(true, 0.5, SplitNode::Leaf(2), SplitNode::Leaf(3)));
        tree.set_ratio(&[true], 0.7);
        let SplitNode::Split { ratio, second, .. } = &tree else { panic!() };
        assert_eq!(*ratio, 0.5);
        let SplitNode::Split { ratio, .. } = second.as_ref() else { panic!() };
        assert_eq!(*ratio, 0.7);
        tree.set_ratio(&[], 3.0);
        let SplitNode::Split { ratio, .. } = &tree else { panic!() };
        assert_eq!(*ratio, 0.9);
        tree.set_ratio(&[], -2.0);
        let SplitNode::Split { ratio, .. } = &tree else { panic!() };
        assert_eq!(*ratio, 0.1);
    }

    #[test]
    fn closing_a_pane_preserves_surviving_split_ratio() {
        let tree = split(false, 0.4, SplitNode::Leaf(1),
            split(true, 0.7, SplitNode::Leaf(2), SplitNode::Leaf(3)));
        let remaining = tree.remove_leaf(1).unwrap();
        let SplitNode::Split { ratio, vertical, .. } = remaining else { panic!() };
        assert_eq!(ratio, 0.7);
        assert!(vertical);
    }

    #[test]
    fn splitting_a_single_pane_starts_evenly() {
        let mut tree = SplitNode::Leaf(1);
        assert!(tree.split_leaf(1, 2, false));
        let SplitNode::Split { ratio, .. } = tree else { panic!() };
        assert_eq!(ratio, 0.5);
    }
}
