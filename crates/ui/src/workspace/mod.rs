//! 主工作区核心结构体 `OxTermisWorkspace`、初始化构造（含 `SftpOnly` 隔离）与单元测试。

mod actions;
mod handoff;
pub(crate) use handoff::{
    DragSftpTab, SftpTabHandoff, send_handoff_to_main, send_handoff_to_sftp,
    spawn_desktop_drag_tracker,
};
#[cfg(feature = "full")]
mod ops_actions;
#[cfg(feature = "full")]
mod plugins_ext;
mod render;
mod sessions;
mod tabs_render;
mod types;

pub use types::LaunchMode;
pub(crate) use types::*;

use crate::context_menu::{ContextAction, ContextMenuItem, ContextMenuState};
#[allow(unused_imports)]
use crate::icons::{
    ICON_ACTIVITY, ICON_BROADCAST, ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CLOCK, ICON_CLOSE,
    ICON_CMD, ICON_CPU, ICON_DOCKER, ICON_DOWNLOAD, ICON_EYE, ICON_EYE_OFF, ICON_FOLDER,
    ICON_GITHUB, ICON_GLOBE, ICON_GRID, ICON_LIST, ICON_LOGS, ICON_MAXIMIZE, ICON_MINIMIZE,
    ICON_MOON, ICON_MORE_HORIZONTAL, ICON_NETWORK, ICON_PLUS, ICON_POWERSHELL, ICON_PUZZLE,
    ICON_RECORD, ICON_RESTORE, ICON_SEARCH, ICON_SERVER, ICON_SETTINGS, ICON_SUN, ICON_TERMINAL,
    ICON_TEXT_LOG, ICON_TRIANGLE_LEFT, ICON_TRIANGLE_RIGHT, ICON_WSL, icon, oxtermis_logo_badge,
};
#[cfg(feature = "full")]
use crate::right_sidebar::{
    QuickCommandsTab, RightMonitorTab, RightSidebarMode, SavedWorkspacePreset, oxtermis_data_dir,
    load_workspace_presets,
};
#[cfg(not(feature = "full"))]
use crate::full_stubs::{
    Child, ContainerRuntime, DockerContainer, HostMetrics, LocalShellProfile, McpServerHandle,
    NativeTerminalView, PluginCapability, PluginDescriptor, PluginPermission, PluginSlot,
    QuickCommandsTab, RemotePort, RemoteProcess, RightMonitorTab, RightSidebarMode,
    SavedWorkspacePreset, TunnelHandle, detect_local_shells, oxtermis_data_dir,
    list_active_plugins, load_workspace_presets, spawn_mcp_server_background,
};
use crate::sftp_ops::{
    ConflictTransferItem, GlobalSftpOpRecord, PendingTransferItem, SftpDrawerTab, SftpOpLogEntry,
    SftpTransferBatch, SftpTransferDirection, SftpTransferRecord, SftpUndoEntry,
};
use crate::text_input::TextInput;
use crate::toast::{ToastItem, ToastLevel};
use crate::tooltip::text_tooltip;
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement, PathPromptOptions, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, div, px, rgb,
};
use oxtermis_core::{
    AppSettings, CustomLocalProfile, CustomTerminalTheme, HostExtraConfig, Locale, SavedSessionTab,
    SshHostEntry, SystemLogEntry, ThemeVariant, TunnelProfile, builtin_terminal_themes,
    resolve_terminal_palette, t, theme_by_id,
};
#[cfg(feature = "full")]
use oxtermis_plugins::{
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
    tunnels::{TunnelHandle, start_local_tunnel},
    uninstall_external_plugin,
};
use oxtermis_ssh::{HostSystemProperties, RemoteFileEntry, fetch_host_properties};
#[cfg(feature = "full")]
use oxtermis_ssh::spawn_ssh_session;
use oxtermis_storage::Storage;
#[cfg(feature = "full")]
use oxtermis_terminal::{
    LocalShellProfile, NativeTerminalView, TerminalOptions, detect_local_shells,
};
#[cfg(feature = "full")]
use portable_pty::{Child, PtySize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;



pub struct OxTermisWorkspace {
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
    #[allow(dead_code)]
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
    pub(crate) mcp_denied_commands_input: Entity<TextInput>,
    pub(crate) mcp_token_visible: bool,
    pub(crate) toasts: Vec<ToastItem>,
    pub(crate) next_toast_id: u64,
    pub(crate) open_dropdown_id: Option<&'static str>,
    pub(crate) sidebar_width: f32,
    pub(crate) right_sidebar_width: f32,
    pub(crate) sftp_split_ratio: f32,
    pub(crate) sftp_drawer_height: f32,
    pub(crate) active_resize: Option<ActiveResize>,
    pub(crate) dragging_sftp_tab: Option<(usize, bool)>,
    pub(crate) desktop_drag_active: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub(crate) sftp_missing_sha_hosts: HashMap<String, String>,
    pub(crate) welcome_quick_connect: bool,
    pub(crate) welcome_qc_host: Entity<TextInput>,
    pub(crate) welcome_qc_port: Entity<TextInput>,
    pub(crate) welcome_qc_user: Entity<TextInput>,
    pub(crate) welcome_qc_pass: Entity<TextInput>,
    /// 同步刷新类按钮的短暂视觉脉冲集合（确保快速完成的本地/SQLite 刷新也有清晰旋转反馈）。
    pub(crate) refreshing_tags: HashSet<&'static str>,
}

impl OxTermisWorkspace {
    /// 以默认完整桌面工作台模式创建 `OxTermisWorkspace` 实例。
    ///
    /// # 参数
    /// - `window` (`&mut Window`)
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `Self`
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new_with_mode(LaunchMode::Normal, window, cx)
    }

    /// 为快速同步完成的刷新操作触发约 520ms 的旋转脉冲状态，提供清晰的“正在刷新”视觉反馈。
    ///
    /// # 参数
    /// - `tag` (`&'static str`): 刷新按钮标识
    /// - `cx` (`&mut Context<Self>`)
    pub(crate) fn trigger_refresh_pulse(&mut self, tag: &'static str, cx: &mut Context<Self>) {
        self.refreshing_tags.insert(tag);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(520))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.refreshing_tags.remove(tag);
                cx.notify();
            });
        })
        .detach();
    }

    /// 按指定启动模式（完整模式或独立 SFTP 模式）初始化工作台状态与后台任务。
    ///
    /// # 参数
    /// - `mode` (`LaunchMode`)
    /// - `_window` (`&mut Window`)
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `Self`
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
                "OxTermis SFTP started"
            } else {
                "OxTermis started"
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
            #[cfg(feature = "full")]
            {
                ops_actions::load_monitor_history()
            }
            #[cfg(not(feature = "full"))]
            {
                HashMap::new()
            }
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
            TextInput::new("默认 ~/.oxtermis/backups", cx).with_value(initial_backup_dir)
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
        let mcp_denied_commands_input = cx.new(|cx| {
            TextInput::new(
                "输入要拦截的指令关键字，如 rm -rf /、shutdown（支持逗号分隔）",
                cx,
            )
        });
        let saved_workspaces = load_workspace_presets();
        let sftp_bookmarks = load_sftp_bookmarks();
        let recoverable_sessions = if is_sftp_only {
            Vec::new()
        } else {
            settings.saved_sessions.clone()
        };
        let init_sidebar_w = settings.sidebar_width.clamp(170.0, 440.0);
        let init_right_sidebar_w = settings.right_sidebar_width.clamp(240.0, 560.0);
        let init_sftp_split = settings.sftp_split_ratio.clamp(0.22, 0.78);
        let init_sftp_drawer_h = settings.sftp_drawer_height.clamp(90.0, 420.0);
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
            plugins_builtin_expanded: false,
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
            mcp_denied_commands_input,
            mcp_token_visible: false,
            toasts: Vec::new(),
            next_toast_id: 1,
            open_dropdown_id: None,
            sidebar_width: init_sidebar_w,
            right_sidebar_width: init_right_sidebar_w,
            sftp_split_ratio: init_sftp_split,
            sftp_drawer_height: init_sftp_drawer_h,
            active_resize: None,
            dragging_sftp_tab: None,
            desktop_drag_active: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sftp_missing_sha_hosts: HashMap::new(),
            welcome_quick_connect: false,
            welcome_qc_host: cx.new(|cx| TextInput::new("主机名或 IP 地址", cx)),
            welcome_qc_port: cx.new(|cx| TextInput::new("22", cx).with_value("22")),
            welcome_qc_user: cx.new(|cx| TextInput::new("用户名", cx)),
            welcome_qc_pass: cx.new(|cx| TextInput::new("密码（可选）", cx).password()),
            refreshing_tags: HashSet::new(),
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
                if host.is_some() || !handoff::has_pending_handoffs(true) {
                    let target_id = host.and_then(|key| {
                        workspace
                            .ssh_hosts
                            .iter()
                            .find(|h| h.id == key || h.name.eq_ignore_ascii_case(&key))
                            .map(|h| h.id.clone())
                    });
                    workspace.open_sftp_tab(target_id, cx);
                }
            }
            LaunchMode::Normal => {
                // Start cleanly on the Welcome Screen (matching Electron OxTermis!)
            }
        }

        // Cross-process SFTP tab handoff watcher (supports tear-out to oxtermis-sftp & dock-back to oxtermis)
        cx.spawn(async move |this, cx| {
            loop {
                let pending = handoff::poll_handoffs(is_sftp_only);
                if !pending.is_empty() {
                    let res = this.update(cx, |this, cx| {
                        for item in pending {
                            let local_ov = (!item.local_dir.trim().is_empty()).then_some(item.local_dir);
                            let remote_ov = (!item.remote_dir.trim().is_empty()).then_some(item.remote_dir);
                            this.open_sftp_tab_with_dirs(item.host_id, local_ov, remote_ov, cx);
                        }
                        this.push_toast(
                            ToastLevel::Info,
                            "已接收 SFTP 标签页",
                            if is_sftp_only {
                                "已从主窗口拆出到独立 SFTP 窗口"
                            } else {
                                "已从独立 SFTP 窗口移回主窗口"
                            },
                            cx,
                        );
                        cx.notify();
                    });
                    if res.is_err() {
                        break;
                    }
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(300))
                    .await;
            }
        })
        .detach();

        // Background periodic auto-backup task (keeps at most 5 auto backups; never deletes manual backups)
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(5))
                .await;
            loop {
                let job = this.update(cx, |this, _cx| {
                    if this.settings.auto_backup_enabled {
                        Some((
                            this.storage.clone(),
                            this.settings.auto_backup_interval_hours.max(1),
                        ))
                    } else {
                        None
                    }
                });
                match job {
                    Ok(Some((storage, interval_hours))) => {
                        let _ = cx
                            .background_executor()
                            .spawn(async move {
                                run_auto_backup_if_due(&storage, interval_hours);
                            })
                            .await;
                    }
                    Err(_) => break,
                    _ => {}
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(300))
                    .await;
            }
        })
        .detach();

        workspace
    }
}

const AUTO_BACKUP_PREFIX: &str = "oxtermis-auto-backup-";
const MAX_AUTO_BACKUPS: usize = 5;

/// 按配置间隔执行一次定时自动备份，并仅清理超出 5 份上限的最旧自动备份（不影响手动备份）。
pub(crate) fn run_auto_backup_if_due(storage: &Storage, interval_hours: u32) {
    let bak_dir = oxtermis_core::config_dir().join("backups");
    let _ = std::fs::create_dir_all(&bak_dir);

    let mut auto_files: Vec<(std::path::PathBuf, std::time::SystemTime)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&bak_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(AUTO_BACKUP_PREFIX)
                && p.extension().and_then(|e| e.to_str()) == Some("db")
            {
                let mtime = entry
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .unwrap_or(std::time::UNIX_EPOCH);
                auto_files.push((p, mtime));
            }
        }
    }
    auto_files.sort_by(|a, b| b.1.cmp(&a.1));

    let interval = std::time::Duration::from_secs(u64::from(interval_hours.max(1)) * 3600);
    let due = auto_files
        .first()
        .map(|(_, latest)| {
            std::time::SystemTime::now()
                .duration_since(*latest)
                .map(|el| el >= interval)
                .unwrap_or(true)
        })
        .unwrap_or(true);

    if due {
        let dest = bak_dir.join(format!(
            "{AUTO_BACKUP_PREFIX}{}.db",
            chrono::Local::now().format("%Y-%m-%dT%H-%M-%S")
        ));
        if storage.backup_to(&dest).is_ok() {
            auto_files.insert(0, (dest, std::time::SystemTime::now()));
        }
    }

    if auto_files.len() > MAX_AUTO_BACKUPS {
        for (old_path, _) in auto_files.iter().skip(MAX_AUTO_BACKUPS) {
            let _ = std::fs::remove_file(old_path);
        }
    }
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
