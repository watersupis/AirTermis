pub mod config;
pub mod duration;
pub use duration::format_uptime;
pub mod i18n;
pub mod theme;

pub use config::{
    AppSettings, CustomLocalProfile, FileTypeMapping, HostExtraConfig, McpSettings,
    QuickCommandSnippet, SavedSessionTab, SftpSettings, SshHostEntry, SystemLogEntry,
    TunnelProfile, config_dir, db_path, default_file_type_mappings, hosts_config_path,
    load_settings, load_ssh_hosts, resolve_file_type_label, save_settings,
};
pub use i18n::{Locale, t};
pub use theme::{
    AppTheme, BuiltinTerminalTheme, CustomTerminalTheme, TerminalPalette, ThemeId, ThemeVariant,
    all_themes, builtin_terminal_themes, resolve_terminal_palette, theme_by_id,
};
