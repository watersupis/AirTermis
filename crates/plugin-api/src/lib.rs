//! OxTermis 插件契约定义：插件清单 `PluginManifest`、能力枚举 `PluginCapability`、权限模型 `PluginPermission` 与声明式 UI 插槽 `PluginSlot`。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 插件功能分类枚举。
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
    /// 唯一标识符。
    pub id: String,
    /// 配置/状态字段 `slot`（类型 `PluginSlot`）。
    pub slot: PluginSlot,
    /// 界面显示标签。
    pub label: String,
    /// 配置/状态字段 `icon`（类型 `Option<String>`）。
    #[serde(default)]
    pub icon: Option<String>,
    /// 配置/状态字段 `tooltip`（类型 `Option<String>`）。
    #[serde(default)]
    pub tooltip: Option<String>,
    /// 配置/状态字段 `required_permissions`（类型 `Vec<PluginPermission>`）。
    #[serde(default)]
    pub required_permissions: Vec<PluginPermission>,
    /// Optional command override; falls back to the plugin's top-level `command`/`args`.
    #[serde(default)]
    pub command: Option<String>,
    /// 启动命令行参数列表。
    #[serde(default)]
    pub args: Vec<String>,
}

/// Safe, non-secret runtime context passed to a plugin invocation (never contains credentials).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginInvocationContext {
    /// 配置/状态字段 `host_id`（类型 `Option<String>`）。
    pub host_id: Option<String>,
    /// 配置/状态字段 `host_name`（类型 `Option<String>`）。
    pub host_name: Option<String>,
    /// 配置/状态字段 `active_tab_title`（类型 `Option<String>`）。
    pub active_tab_title: Option<String>,
}

/// Permission-checked gateway through which plugins request host services.
pub trait HostContext: Send + Sync {
    fn check_permission(&self, plugin_id: &str, perm: PluginPermission) -> Result<(), String>;
    fn append_audit_log(&self, plugin_id: &str, level: &str, message: &str, detail: Option<&str>);
}

/// 插件完整元数据清单（含版本、权限、能力、插槽与入口命令）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDescriptor {
    /// 唯一标识符。
    pub id: String,
    /// 展示名称或别名。
    pub name: String,
    /// 语义化版本号。
    pub version: String,
    /// 简要功能说明。
    pub description: String,
    /// 是否为内置插件。
    #[serde(default)]
    pub builtin: bool,
    /// 插件声明的权限列表。
    #[serde(default)]
    pub permissions: Vec<PluginPermission>,
    /// 插件提供的能力集合。
    #[serde(default)]
    pub capabilities: Vec<PluginCapability>,
    /// 配置/状态字段 `contributions`（类型 `Vec<PluginContribution>`）。
    #[serde(default)]
    pub contributions: Vec<PluginContribution>,
    /// 配置/状态字段 `command`（类型 `Option<String>`）。
    #[serde(default)]
    pub command: Option<String>,
    /// 启动命令行参数列表。
    #[serde(default)]
    pub args: Vec<String>,
    /// 配置/状态字段 `root_dir`（类型 `Option<PathBuf>`）。
    #[serde(skip)]
    pub root_dir: Option<PathBuf>,
}

/// Unified Rust trait implemented by every built-in and external OxTermis plugin crate.
pub trait OxTermisPlugin: Send + Sync {
    fn descriptor(&self) -> PluginDescriptor;

    fn category(&self) -> PluginCategory {
        if self.descriptor().builtin {
            PluginCategory::Builtin
        } else {
            PluginCategory::External
        }
    }
}
