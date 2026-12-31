//! AirTermis 核心基础库：配置模型、国际化词典、应用/终端主题调色板与公共类型导出。

pub mod config;
pub mod duration;
pub use duration::{format_uptime, format_uptime_seconds};
pub mod i18n;
pub mod shells;
pub mod startup;
pub mod theme;

pub use config::{
    AppSettings, CustomLocalProfile, FileTypeMapping, HostExtraConfig, McpSettings,
    QuickCommandSnippet, SavedSessionTab, SftpSettings, SshHostEntry, SystemLogEntry,
    TunnelProfile, config_dir, db_path, default_file_type_mappings, default_mcp_denied_commands,
    hosts_config_path, load_settings, load_ssh_hosts, resolve_file_type_label, save_settings,
};
pub use i18n::{Locale, t};
pub use shells::{LocalShellProfile, detect_local_shells};
pub use startup::{InstanceGuard, activate_existing_instance, install_panic_hook};
pub use theme::{
    AppTheme, BuiltinTerminalTheme, CustomTerminalTheme, TerminalPalette, ThemeId, ThemeVariant,
    all_themes, builtin_terminal_themes, resolve_terminal_palette, theme_by_id,
};
