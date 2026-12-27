//! 工作区共享状态类型：`LaunchMode`、`SessionKind`、`SftpState`、`SplitNode` 分屏树与本地目录枚举。

use super::*;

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

pub(crate) fn default_bookmark_is_dir() -> bool {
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
    oxtermis_core::config_dir().join("sftp_bookmarks.json")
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
    /// 返回监控时间窗口的中文显示标签。
    ///
    /// # 返回
    /// - `&'static str`
    pub fn label(&self) -> &'static str {
        match self {
            MonitorTimeRange::Live => "实时",
            MonitorTimeRange::Hour1 => "1小时",
            MonitorTimeRange::Today => "今天",
            MonitorTimeRange::Days7 => "最近七天",
        }
    }

    /// 返回该时间范围对应的历史采样窗口时长（秒）。
    ///
    /// # 返回
    /// - `u64`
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
    #[allow(dead_code)]
    SftpHashToolConfirm {
        decision: std::sync::Arc<std::sync::atomic::AtomicU8>,
        message: String,
        install_failed: bool,
    },
    SftpFileEditor {
        tab_id: usize,
        file_path: String,
        is_local: bool,
        crlf: bool,
        editor: Entity<oxtermis_ui_kit::CodeEditor>,
        saving: bool,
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

pub(crate) fn shell_icon(id: &str) -> &'static str {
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

pub(crate) type PaneTabLayout = (bool, u32, bool, u32, Option<usize>, Vec<usize>, u32, usize);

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
    pub(crate) fn top_right_pane(&self) -> usize {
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

    pub(crate) fn set_ratio(&mut self, path: &[bool], value: f32) {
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

