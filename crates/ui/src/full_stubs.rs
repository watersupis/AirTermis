//! 独立 SFTP 构建（`--no-default-features`，剔除 `terminal / mcp / plugins` 依赖）所需的零开销类型与方法占位。
//!
//! 仅在 `#[cfg(not(feature = "full"))]` 下编译，所有非 SFTP 路径在 `LaunchMode::SftpOnly` 中均不可达，
//! Release 构建时会被编译器完全内联消除。

#![allow(dead_code, unused_variables)]

use crate::workspace::HyperShellWorkspace;
use gpui::{Context, Div, Window, div};
use hypershell_core::{AppTheme, Locale};
use std::path::PathBuf;

// ── Minimal stub types replacing hypershell-plugins / hypershell-terminal / portable-pty ──

#[derive(Debug, Clone)]
pub(crate) struct LocalShellProfile {
    pub id: String,
    pub label: String,
    pub program: String,
    pub args: Vec<String>,
}

pub(crate) struct NativeTerminalView;

impl gpui::Render for NativeTerminalView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
    }
}

impl NativeTerminalView {
    pub fn focus_handle(&self) -> gpui::FocusHandle {
        unreachable!("NativeTerminalView is unavailable in standalone SFTP build")
    }
    pub fn set_palette(&mut self, _p: hypershell_core::theme::TerminalPalette, _cx: &mut Context<Self>) {}
    pub fn set_cursor_blink(&mut self, _b: bool, _cx: &mut Context<Self>) {}
    pub fn set_auto_highlight(&mut self, _b: bool, _cx: &mut Context<Self>) {}
    pub fn set_font_size(&mut self, _s: f32, _cx: &mut Context<Self>) {}
    pub fn send_text(&self, _text: &str) {}
    pub fn set_transcript_file(&self, _f: Option<std::fs::File>) {}
    pub fn set_recording_file(&self, _f: Option<std::fs::File>) {}
    pub fn is_recording(&self) -> bool { false }
    pub fn is_logging_transcript(&self) -> bool { false }
    pub fn detect_remote_cwd(&self) -> Option<String> { None }
}

pub(crate) trait Child {
    fn kill(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(crate) struct McpServerHandle;

impl McpServerHandle {
    pub fn stop(&self) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginCapability {
    LocalTerminal,
    SshClient,
    SftpBrowser,
    McpServer,
    HostMonitor,
    ProcessManager,
    ContainerManager,
    SshTunnels,
    QuickCommands,
    CommandBroadcast,
    SystemLogs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginPermission {
    NetworkListen,
    SshExec,
    LocalFs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginSlot {
    ActivityBar,
    HostContextMenu,
    HostPropertiesAction,
    TerminalToolbar,
    RightSidebar,
    TabBarTop,
    TabBarAction,
    WorkspaceHeader,
    SettingsSection,
    SettingsTab,
}

#[derive(Debug, Clone)]
pub(crate) struct PluginContribution {
    pub id: String,
    pub label: String,
    pub slot: PluginSlot,
    pub icon: Option<String>,
    pub tooltip: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub builtin: bool,
    pub capabilities: Vec<PluginCapability>,
    pub permissions: Vec<PluginPermission>,
    pub contributions: Vec<PluginContribution>,
    pub root_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct HostMetrics {
    pub cpu_percent: f32,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
    pub net_rx_bytes: u64,
    pub net_tx_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub load_1m: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct RemoteProcess {
    pub pid: u32,
    pub user: String,
    pub cpu: f32,
    pub mem: f32,
    pub command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RemotePort {
    pub proto: String,
    pub local_addr: String,
    pub port: u16,
    pub pid: Option<u32>,
    pub process: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContainerRuntime {
    Docker,
    Podman,
}

#[derive(Debug, Clone)]
pub(crate) struct DockerContainer {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub ports: String,
}

pub(crate) struct TunnelHandle;
impl TunnelHandle {
    pub fn stop(&self) {}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RightSidebarMode {
    None,
    QuickCommands,
    Monitor,
    HostMonitor(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuickCommandsTab {
    Snippets,
    PublicLibrary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RightMonitorTab {
    Overview,
    Processes,
}

#[derive(Debug, Clone)]
pub(crate) struct SavedWorkspacePreset {
    pub id: String,
    pub name: String,
    pub layout: String,
    pub local_shell_ids: Vec<String>,
    pub host_ids: Vec<String>,
}

pub(crate) fn detect_local_shells() -> Vec<LocalShellProfile> {
    Vec::new()
}

pub(crate) fn list_active_plugins(_uninstalled: &[String]) -> Vec<PluginDescriptor> {
    Vec::new()
}

pub(crate) fn spawn_mcp_server_background(
    _storage: hypershell_storage::Storage,
    _cfg: hypershell_core::McpSettings,
) -> McpServerHandle {
    McpServerHandle
}

pub(crate) fn hypershell_data_dir() -> PathBuf {
    hypershell_core::config_dir()
}

pub(crate) fn load_workspace_presets() -> Vec<SavedWorkspacePreset> {
    Vec::new()
}

// ── No-op stub methods on HyperShellWorkspace for full-only features ──

impl HyperShellWorkspace {
    pub(crate) fn is_plugin_enabled(&self, _id: &str) -> bool { false }
    pub(crate) fn has_capability(&self, cap: PluginCapability) -> bool {
        matches!(cap, PluginCapability::SftpBrowser)
    }
    pub(crate) fn plugin_has_permission(&self, _id: &str, _perm: PluginPermission) -> bool { false }
    pub(crate) fn plugin_icon_asset(_icon: Option<&str>) -> &'static str { crate::icons::ICON_SERVER }
    pub(crate) fn slot_contributions(&self, _slot: PluginSlot) -> Vec<(PluginDescriptor, PluginContribution)> { Vec::new() }
    pub(crate) fn invoke_plugin_contribution(&mut self, _pid: &str, _cid: &str, _hid: Option<String>, _cx: &mut Context<Self>) {}
    pub(crate) fn dispatch_host_plugin_contribution(&mut self, _pid: &str, _cid: &str, _hid: Option<String>, _cx: &mut Context<Self>) {}
    pub(crate) fn dispatch_host_properties_contribution(&mut self, _pid: &str, _cid: &str, _hid: String, _cx: &mut Context<Self>) {}
    pub(crate) fn is_active_tab_host_terminal(&self) -> bool { false }
    pub(crate) fn scroll_handle(&self, key: &str) -> gpui::ScrollHandle {
        self.scroll_handles
            .borrow_mut()
            .entry(key.to_string())
            .or_insert_with(gpui::ScrollHandle::new)
            .clone()
    }
    pub(crate) fn sync_broadcast_router(&self) {}
    pub(crate) fn request_send_quick_command(&mut self, _sid: Option<String>, _title: String, _cmd: String, _cx: &mut Context<Self>) {}
    pub(crate) fn toggle_broadcast(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn toggle_quick_commands(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn restart_application(&self) {}
    pub(crate) fn toggle_plugin(&mut self, _id: &str, _cx: &mut Context<Self>) {}
    pub(crate) fn reload_plugins(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn create_plugin_template(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn run_plugin_async(&mut self, _id: String, _cx: &mut Context<Self>) {}
    pub(crate) fn install_plugin_from_dialog(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn pack_plugin_async(&mut self, _id: String, _cx: &mut Context<Self>) {}
    pub(crate) fn uninstall_plugin_by_id(&mut self, _id: String, _cx: &mut Context<Self>) {}
    pub(crate) fn open_plugins_folder(&self) {}

    pub(crate) fn start_monitor_timer(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn start_ops_timer(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn monitor_refresh_all(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn ops_refresh(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn containers_refresh(&mut self, _cx: &mut Context<Self>) {}
    pub(crate) fn container_open_logs(&mut self, _id: String, _name: String, _cx: &mut Context<Self>) {}
    pub(crate) fn ops_open_pid_detail_modal(&mut self, _pid: u32, _cx: &mut Context<Self>) {}
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ops_open_port_detail_modal(
        &mut self,
        _pid: Option<u32>,
        _proto: String,
        _local: String,
        _port: String,
        _prog: String,
        _pid_str: String,
        _state: String,
        _cx: &mut Context<Self>,
    ) {}
    pub(crate) fn ops_inspect_pid(&mut self, _pid: u32, _cx: &mut Context<Self>) {}
    pub(crate) fn ops_kill_pid(&mut self, _pid: u32, _force: bool, _cx: &mut Context<Self>) {}
    pub(crate) fn ops_docker_action(&mut self, _id: String, _action: &str, _cx: &mut Context<Self>) {}
    pub(crate) fn toggle_tunnel(&mut self, _id: String, _cx: &mut Context<Self>) {}
    pub(crate) fn create_sample_tunnel(&mut self, _cx: &mut Context<Self>) {}

    pub(crate) fn render_monitor_panel(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_ops_panel(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_containers_panel(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_tunnels_panel(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_logs_panel(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_plugins_panel(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_broadcast_bar(&self, _t: &AppTheme, _cx: &mut Context<Self>) -> Option<Div> { None }
    pub(crate) fn render_right_sidebar(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Option<Div> { None }
    pub(crate) fn send_command_to_active_or_broadcast(&mut self, _cmd: &str, _enter: bool, _cx: &mut Context<Self>) {}
    pub(crate) fn record_quick_snippet_use(&mut self, _id: &str) {}
    pub(crate) fn render_local_profile_modal(&self, _f: &crate::workspace::LocalProfileFormState, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_settings_mcp(&self, _t: &AppTheme, _l: Locale, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_workspaces_modal(&self, _n: &gpui::Entity<crate::text_input::TextInput>, _t: &AppTheme, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn render_recordings_modal(&self, _p: &Option<(String, String)>, _t: &AppTheme, _cx: &mut Context<Self>) -> Div { div() }
    pub(crate) fn open_local_tab(&mut self, _p: LocalShellProfile, _s: bool, _w: &mut Window, _cx: &mut Context<Self>) {}
    pub(crate) fn open_ssh_tab(&mut self, _h: hypershell_core::SshHostEntry, _w: &mut Window, _cx: &mut Context<Self>) {}
}
