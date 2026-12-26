//! HyperShell 主桌面 UI 库：装配工作区、页签分屏、弹窗、右键菜单、右侧边栏、运维面板与 SFTP 面板。

#![cfg_attr(not(feature = "full"), allow(dead_code, unused_mut))]

pub mod context_menu;
#[cfg(not(feature = "full"))]
pub(crate) mod full_stubs;
pub mod modals;
#[cfg(feature = "full")]
pub mod panels;
#[cfg(feature = "full")]
pub mod right_sidebar;
pub mod sftp_ops;
pub mod sftp_panel;
pub mod sftp_standalone;
pub mod toast;
pub mod workspace;

pub use hypershell_ui_kit::{icons, scrollbar, text_input, tooltip};
pub use icons::EmbeddedAssets;
pub use sftp_standalone::{StandaloneSftpConfig, run_standalone_sftp_app};
pub use workspace::{HyperShellWorkspace, LaunchMode};
