//! HyperShell 插件契约定义：插件清单 `PluginManifest`、能力枚举 `PluginCapability`、权限模型 `PluginPermission` 与声明式 UI 插槽 `PluginSlot`。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginCategory {
    Builtin,
    External,
}

/// Fine-grained permissions a plugin must declare to access host resources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginPermission {
    SshExec,
    SftpAccess,
    TerminalWrite,
    LocalExec,
    NetworkListen,
    SystemLogs,
    UiPanel,
}

impl PluginPermission {
    /// 返回插件能力或权限的简体中文显示名称。
    ///
    /// # 返回
    /// - `&'static str`
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::SshExec => "SSH命令",
            Self::SftpAccess => "SFTP文件",
            Self::TerminalWrite => "终端写入",
            Self::LocalExec => "本地终端",
            Self::NetworkListen => "网络监听",
            Self::SystemLogs => "系统日志",
            Self::UiPanel => "界面扩展",
        }
    }
}

/// Decoupled capabilities/slots contributed by plugins.
/// The host UI queries capabilities rather than hardcoding specific plugin IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginCapability {
    LocalTerminal,
    SshClient,
    SftpBrowser,
    SshTunnels,
    McpServer,
    SystemLogs,
    QuickCommands,
    CommandBroadcast,
    HostMonitor,
    ProcessManager,
    DockerManager,
}

/// Generic UI extension slots that any external or built-in plugin can contribute to
/// via `plugin.json` without hardcoding anything in the host UI framework.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginSlot {
    /// Left activity bar icon button.
    ActivityBar,
    /// Floating toolbar button inside an SSH host terminal.
    TerminalToolbar,
    /// Item in the SSH host right-click context menu.
    HostContextMenu,
    /// Action button in the Host Properties modal footer.
    HostPropertiesAction,
    /// Navigation tab in the Settings modal sidebar.
    SettingsTab,
    /// Sub-tab in the Ops management panel.
    OpsTab,
    /// Right-side action button on the main tab bar.
    TabBarAction,
    /// Header strip mounted above the main tab bar (e.g., command broadcast bar).
    WorkspaceHeader,
    /// Action button inside the Plugins management panel.
    PluginAction,
}

/// A declarative UI contribution registered by a plugin in `plugin.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginContribution {
    pub id: String,
    pub slot: PluginSlot,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub tooltip: Option<String>,
    #[serde(default)]
    pub required_permissions: Vec<PluginPermission>,
    /// Optional command override; falls back to the plugin's top-level `command`/`args`.
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
}

/// Safe, non-secret runtime context passed to a plugin invocation (never contains credentials).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginInvocationContext {
    pub host_id: Option<String>,
    pub host_name: Option<String>,
    pub active_tab_title: Option<String>,
}

/// Permission-checked gateway through which plugins request host services.
pub trait HostContext: Send + Sync {
    fn check_permission(&self, plugin_id: &str, perm: PluginPermission) -> Result<(), String>;
    fn append_audit_log(&self, plugin_id: &str, level: &str, message: &str, detail: Option<&str>);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub builtin: bool,
    #[serde(default)]
    pub permissions: Vec<PluginPermission>,
    #[serde(default)]
    pub capabilities: Vec<PluginCapability>,
    #[serde(default)]
    pub contributions: Vec<PluginContribution>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(skip)]
    pub root_dir: Option<PathBuf>,
}

/// Unified Rust trait implemented by every built-in and external HyperShell plugin crate.
pub trait HyperShellPlugin: Send + Sync {
    fn descriptor(&self) -> PluginDescriptor;

    fn category(&self) -> PluginCategory {
        if self.descriptor().builtin {
            PluginCategory::Builtin
        } else {
            PluginCategory::External
        }
    }
}
