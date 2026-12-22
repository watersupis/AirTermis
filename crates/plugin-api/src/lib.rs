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
