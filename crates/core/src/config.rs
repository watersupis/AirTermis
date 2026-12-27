//! 应用与主机持久化配置结构（`AppSettings`、`SshHostEntry`、`SftpSettings`、`McpSettings` 等）及 `~/.oxtermis` 配置目录解析。

use crate::i18n::Locale;
use crate::theme::ThemeId;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostEntry {
    #[serde(default = "default_host_id")]
    pub id: String,
    pub name: String,
    pub hostname: String,
    #[serde(default = "default_port")]
    pub port: u16,
    pub username: String,
    #[serde(default = "default_group")]
    pub group_name: String,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub identity_file: Option<String>,
    #[serde(default)]
    pub passphrase: Option<String>,
}

fn default_host_id() -> String {
    format!(
        "host-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    )
}

fn default_terminal_theme() -> String {
    "default".to_string()
}

fn default_port() -> u16 {
    22
}

fn default_group() -> String {
    "UNGROUPED".to_string()
}

fn default_color() -> String {
    "#059669".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelProfile {
    pub id: String,
    pub host_id: String,
    pub name: String,
    pub local_host: String,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemLogEntry {
    pub id: i64,
    pub timestamp: String,
    pub level: String,
    pub source: String,
    pub message: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpSettings {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_mcp_host")]
    pub host: String,
    #[serde(default = "default_mcp_port")]
    pub port: u16,
    #[serde(default = "default_mcp_token")]
    pub token: String,
    #[serde(default = "default_true")]
    pub allow_local_exec: bool,
    #[serde(default = "default_true")]
    pub allow_remote_exec: bool,
    #[serde(default = "default_true")]
    pub allow_file_read: bool,
    #[serde(default = "default_true")]
    pub allow_file_write: bool,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    /// MCP 指令拒绝规则（每条为不区分大小写的子串匹配；命中则拒绝执行）。
    #[serde(default)]
    pub denied_commands: Vec<String>,
}

/// 返回推荐的 MCP 高危与防敏感信息泄露默认拒绝规则列表。
pub fn default_mcp_denied_commands() -> Vec<String> {
    vec![
        "rm -rf /".to_string(),
        "mkfs".to_string(),
        "dd if=".to_string(),
        "shutdown".to_string(),
        "reboot".to_string(),
        "poweroff".to_string(),
        "cat /etc/shadow".to_string(),
        "~/.ssh/id_".to_string(),
        "lastlog".to_string(),
        "ifconfig.me".to_string(),
        "ip.sb".to_string(),
    ]
}

fn default_true() -> bool {
    true
}

fn default_mcp_host() -> String {
    "127.0.0.1".to_string()
}

fn default_mcp_port() -> u16 {
    17891
}

fn default_mcp_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("hs_{nanos:032x}")
}

fn default_timeout_secs() -> u64 {
    60
}

impl Default for McpSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            host: default_mcp_host(),
            port: default_mcp_port(),
            token: default_mcp_token(),
            allow_local_exec: true,
            allow_remote_exec: true,
            allow_file_read: true,
            allow_file_write: true,
            timeout_secs: default_timeout_secs(),
            denied_commands: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTypeMapping {
    pub extension: String,
    #[serde(default)]
    pub label_zh: String,
    #[serde(default)]
    pub label_en: String,
    /// Legacy single-language field kept for backward compatibility.
    #[serde(default)]
    pub label: String,
}

impl FileTypeMapping {
    /// 返回 SSH 主机的展示标签（优先使用自定义名称，否则回退为 `username@hostname`）。
    ///
    /// # 参数
    /// - `locale` (`Locale`)
    ///
    /// # 返回
    /// - `&str`
    pub fn display_label(&self, locale: Locale) -> &str {
        match locale {
            Locale::ZhCn => {
                if !self.label_zh.trim().is_empty() {
                    self.label_zh.trim()
                } else if !self.label.trim().is_empty() {
                    self.label.trim()
                } else {
                    self.label_en.trim()
                }
            }
            Locale::En => {
                if !self.label_en.trim().is_empty() {
                    self.label_en.trim()
                } else if !self.label.trim().is_empty() {
                    self.label.trim()
                } else {
                    self.label_zh.trim()
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpSettings {
    #[serde(default)]
    pub default_local_dir: String,
    #[serde(default)]
    pub default_remote_dir: String,
    #[serde(default = "default_max_concurrent_transfers")]
    pub max_concurrent_transfers: u32,
    #[serde(default = "default_true")]
    pub enable_resume: bool,
    #[serde(default)]
    pub verify_upload_sha256: bool,
    #[serde(default)]
    pub sha256_helper_path: String,
    #[serde(default = "default_chunk_size_kb")]
    pub chunk_size_kb: u32,
    #[serde(default)]
    pub backup_dir: String,
    #[serde(default = "default_file_type_mappings")]
    pub file_type_mappings: Vec<FileTypeMapping>,
}

fn default_max_concurrent_transfers() -> u32 {
    3
}

fn default_chunk_size_kb() -> u32 {
    256
}

/// 返回内置默认 SFTP 文件扩展名到文件类型名称的映射表。
///
/// # 返回
/// - `Vec<FileTypeMapping>`
pub fn default_file_type_mappings() -> Vec<FileTypeMapping> {
    const DEFAULTS: &[(&str, &str, &str)] = &[
        (".rs", "Rust 源码", "Rust Source"),
        (".ts", "TypeScript", "TypeScript"),
        (".tsx", "TypeScript", "TypeScript JSX"),
        (".js", "JavaScript", "JavaScript"),
        (".jsx", "JavaScript", "JavaScript JSX"),
        (".py", "Python 脚本", "Python Script"),
        (".json", "JSON 配置", "JSON File"),
        (".toml", "TOML 配置", "TOML Config"),
        (".yaml", "YAML 配置", "YAML Config"),
        (".yml", "YAML 配置", "YAML Config"),
        (".md", "Markdown 文档", "Markdown"),
        (".sh", "Shell 脚本", "Shell Script"),
        (".log", "日志文件", "Log File"),
        (".zip", "压缩归档", "ZIP Archive"),
        (".tar", "压缩归档", "TAR Archive"),
        (".gz", "压缩归档", "GZIP Archive"),
        (".tgz", "压缩归档", "TGZ Archive"),
        (".bz2", "压缩归档", "BZ2 Archive"),
        (".xz", "压缩归档", "XZ Archive"),
        (".7z", "压缩归档", "7Z Archive"),
        (".png", "图片", "PNG Image"),
        (".jpg", "图片", "JPEG Image"),
        (".jpeg", "图片", "JPEG Image"),
        (".gif", "图片", "GIF Image"),
        (".svg", "矢量图", "SVG Image"),
        (".webp", "图片", "WebP Image"),
        (".pdf", "PDF 文档", "PDF Document"),
        (".sql", "SQL 脚本", "SQL Script"),
        (".conf", "配置文件", "Config File"),
        (".ini", "配置文件", "INI Config"),
        (".env", "环境变量", "Env File"),
    ];
    DEFAULTS
        .iter()
        .map(|(ext, zh, en)| FileTypeMapping {
            extension: (*ext).to_string(),
            label_zh: (*zh).to_string(),
            label_en: (*en).to_string(),
            label: (*zh).to_string(),
        })
        .collect()
}

impl Default for SftpSettings {
    fn default() -> Self {
        Self {
            default_local_dir: String::new(),
            default_remote_dir: String::new(),
            max_concurrent_transfers: default_max_concurrent_transfers(),
            enable_resume: true,
            verify_upload_sha256: false,
            sha256_helper_path: String::new(),
            chunk_size_kb: default_chunk_size_kb(),
            backup_dir: String::new(),
            file_type_mappings: default_file_type_mappings(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostExtraConfig {
    #[serde(default)]
    pub auth_method: String, // "key" | "password" | "agent"
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub env_vars: Vec<(String, String)>,
    #[serde(default)]
    pub proxy_jump: String,
    #[serde(default)]
    pub keepalive_secs: Option<u32>,
    #[serde(default)]
    pub auto_reconnect: bool,
    #[serde(default)]
    pub detect_tmux: bool,
    #[serde(default = "default_true")]
    pub show_running_cmd: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickCommandSnippet {
    pub id: String,
    pub title: String,
    pub command: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub use_count: u32,
    #[serde(default)]
    pub last_used_at: u64,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomLocalProfile {
    pub id: String,
    pub name: String,
    pub executable: String,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub starting_dir: String,
    #[serde(default)]
    pub claude_code_session: bool,
    #[serde(default)]
    pub icon: String, // "pwsh" | "cmd" | "wsl" | "terminal" | "shell"
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub env_vars: Vec<(String, String)>,
}

impl SftpSettings {
    /// 解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.oxtermis/backups`）。
    ///
    /// # 返回
    /// - `PathBuf`
    pub fn resolved_backup_dir(&self) -> PathBuf {
        let trimmed = self.backup_dir.trim();
        if trimmed.is_empty() {
            return dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".oxtermis")
                .join("backups");
        }
        if let Some(rest) = trimmed
            .strip_prefix("~/")
            .or_else(|| trimmed.strip_prefix("~\\"))
        {
            if let Some(home) = dirs::home_dir() {
                return home.join(rest);
            }
        }
        PathBuf::from(trimmed)
    }
}

/// 根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。
///
/// # 参数
/// - `name` (`&str`)
/// - `is_dir` (`bool`)
/// - `locale` (`Locale`)
/// - `appings` (`&[FileTypeMapping]`)
///
/// # 返回
/// - `String`
pub fn resolve_file_type_label(
    name: &str,
    is_dir: bool,
    locale: Locale,
    mappings: &[FileTypeMapping],
) -> String {
    if is_dir {
        return match locale {
            Locale::ZhCn => "文件夹".to_string(),
            Locale::En => "Folder".to_string(),
        };
    }

    let generic_file = || match locale {
        Locale::ZhCn => "文件".to_string(),
        Locale::En => "File".to_string(),
    };

    let (ext_lower, is_dotfile_only) = match Path::new(name).extension().and_then(|e| e.to_str()) {
        Some(ext) if !ext.is_empty() => (ext.to_ascii_lowercase(), false),
        _ => {
            if let Some(rest) = name.strip_prefix('.') {
                if !rest.is_empty() && !rest.contains('.') {
                    (rest.to_ascii_lowercase(), true)
                } else {
                    return generic_file();
                }
            } else {
                return generic_file();
            }
        }
    };

    for mapping in mappings {
        let candidate = mapping
            .extension
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase();
        if !candidate.is_empty() && candidate == ext_lower {
            let lbl = mapping.display_label(locale);
            if !lbl.is_empty() {
                return lbl.to_string();
            }
        }
    }

    if is_dotfile_only {
        generic_file()
    } else {
        match locale {
            Locale::ZhCn => format!("{} 文件", ext_lower.to_ascii_uppercase()),
            Locale::En => format!("{} File", ext_lower.to_ascii_uppercase()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSessionTab {
    pub kind: String, // "local" | "ssh" | "sftp"
    pub target_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemeId,
    pub preferred_dark_theme: ThemeId,
    pub preferred_light_theme: ThemeId,
    pub locale: Locale,
    pub font_size: f32,
    pub font_family: Option<String>,
    #[serde(default = "default_true")]
    pub session_recovery_prompt: bool,
    #[serde(default = "default_true")]
    pub crash_recovery_prompt: bool,
    #[serde(default = "default_true")]
    pub show_running_program_in_tab: bool,
    #[serde(default = "default_true")]
    pub confirm_on_close: bool,
    #[serde(default)]
    pub enable_telnet: bool,
    #[serde(default = "default_true")]
    pub credential_cache_enabled: bool,
    #[serde(default = "default_cache_ttl")]
    pub credential_cache_ttl_minutes: u32,
    #[serde(default)]
    pub auto_record_sessions: bool,
    #[serde(default)]
    pub idle_disconnect_minutes: u32,
    #[serde(default = "default_line_height")]
    pub line_height: f32,
    #[serde(default = "default_true")]
    pub cursor_blink: bool,
    #[serde(default = "default_true")]
    pub terminal_auto_highlight: bool,
    #[serde(default = "default_scrollback")]
    pub scrollback_lines: usize,
    #[serde(default = "default_true")]
    pub copy_on_select: bool,
    #[serde(default)]
    pub sync_terminal_theme: bool,
    #[serde(default = "default_terminal_theme")]
    pub terminal_theme: String,
    #[serde(default)]
    pub custom_terminal_themes: Vec<crate::theme::CustomTerminalTheme>,
    #[serde(default = "default_true")]
    pub sftp_show_hidden: bool,
    #[serde(default = "default_true")]
    pub sftp_allow_multiple: bool,
    #[serde(default = "default_keepalive")]
    pub sftp_keepalive_secs: u32,
    #[serde(default = "default_true")]
    pub sftp_auto_hide_transfers: bool,
    #[serde(default = "default_file_concurrency")]
    pub sftp_file_concurrency: u8,
    #[serde(default = "default_chunk_threads")]
    pub sftp_chunk_threads: u8,
    #[serde(default)]
    pub sftp: SftpSettings,
    #[serde(default)]
    pub mcp: McpSettings,
    #[serde(default)]
    pub disabled_plugins: Vec<String>,
    #[serde(default)]
    pub uninstalled_plugins: Vec<String>,
    #[serde(default)]
    pub hidden_local_shells: Vec<String>,
    #[serde(default)]
    pub saved_sessions: Vec<SavedSessionTab>,
    #[serde(default)]
    pub host_extras: std::collections::HashMap<String, HostExtraConfig>,
    #[serde(default)]
    pub host_tags_catalog: Vec<String>,
    #[serde(default)]
    pub custom_local_profiles: Vec<CustomLocalProfile>,
    #[serde(default)]
    pub quick_snippets: Option<Vec<QuickCommandSnippet>>,
    #[serde(default)]
    pub auto_backup_enabled: bool,
    #[serde(default = "default_auto_backup_interval_hours")]
    pub auto_backup_interval_hours: u32,
}

fn default_auto_backup_interval_hours() -> u32 {
    24
}

fn default_cache_ttl() -> u32 {
    30
}

fn default_line_height() -> f32 {
    1.25
}

fn default_scrollback() -> usize {
    10_000
}

fn default_keepalive() -> u32 {
    30
}

fn default_file_concurrency() -> u8 {
    3
}

fn default_chunk_threads() -> u8 {
    2
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeId::OxTermisLight,
            preferred_dark_theme: ThemeId::OxTermisDark,
            preferred_light_theme: ThemeId::OxTermisLight,
            locale: Locale::ZhCn,
            font_size: 14.0,
            font_family: None,
            session_recovery_prompt: true,
            crash_recovery_prompt: true,
            show_running_program_in_tab: true,
            confirm_on_close: true,
            enable_telnet: false,
            credential_cache_enabled: true,
            credential_cache_ttl_minutes: default_cache_ttl(),
            auto_record_sessions: false,
            idle_disconnect_minutes: 0,
            line_height: default_line_height(),
            cursor_blink: true,
            terminal_auto_highlight: true,
            scrollback_lines: default_scrollback(),
            copy_on_select: true,
            sync_terminal_theme: false,
            terminal_theme: default_terminal_theme(),
            custom_terminal_themes: Vec::new(),
            sftp_show_hidden: true,
            sftp_allow_multiple: true,
            sftp_keepalive_secs: default_keepalive(),
            sftp_auto_hide_transfers: true,
            sftp_file_concurrency: default_file_concurrency(),
            sftp_chunk_threads: default_chunk_threads(),
            sftp: SftpSettings::default(),
            mcp: McpSettings::default(),
            disabled_plugins: Vec::new(),
            uninstalled_plugins: Vec::new(),
            hidden_local_shells: Vec::new(),
            saved_sessions: Vec::new(),
            host_extras: std::collections::HashMap::new(),
            host_tags_catalog: Vec::new(),
            custom_local_profiles: Vec::new(),
            quick_snippets: None,
            auto_backup_enabled: false,
            auto_backup_interval_hours: default_auto_backup_interval_hours(),
        }
    }
}

/// 获取 OxTermis 配置与数据根目录（`~/.oxtermis`，首次自动从旧目录迁移）。
///
/// # 返回
/// - `PathBuf`
pub fn config_dir() -> PathBuf {
    let base = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let new_dir = base.join(".oxtermis");
    static MIGRATED: std::sync::Once = std::sync::Once::new();
    MIGRATED.call_once(|| {
        if !new_dir.exists() {
            for legacy_name in [".hypershell", ".hypershell-gpui"] {
                let legacy_dir = base.join(legacy_name);
                if legacy_dir.exists() {
                    let _ = std::fs::rename(&legacy_dir, &new_dir);
                    break;
                }
            }
        }
        // Migrate legacy SQLite filename hypershell.db -> oxtermis.db (with WAL/SHM sidecars)
        let new_db = new_dir.join("oxtermis.db");
        let old_db = new_dir.join("hypershell.db");
        if !new_db.exists() && old_db.exists() {
            let _ = std::fs::rename(&old_db, &new_db);
            for suffix in ["-wal", "-shm"] {
                let old_sc = new_dir.join(format!("hypershell.db{suffix}"));
                let new_sc = new_dir.join(format!("oxtermis.db{suffix}"));
                if old_sc.exists() && !new_sc.exists() {
                    let _ = std::fs::rename(&old_sc, &new_sc);
                }
            }
        }
    });
    new_dir
}

/// 返回默认 SQLite 数据库文件路径（`~/.oxtermis/oxtermis.db`）。
///
/// # 返回
/// - `PathBuf`
pub fn db_path() -> PathBuf {
    config_dir().join("oxtermis.db")
}

/// 返回旧版 JSON 主机配置文件路径。
///
/// # 返回
/// - `PathBuf`
pub fn hosts_config_path() -> PathBuf {
    config_dir().join("hosts.json")
}

/// 返回旧版 JSON 应用配置文件路径。
///
/// # 返回
/// - `PathBuf`
pub fn settings_config_path() -> PathBuf {
    config_dir().join("settings.json")
}

/// 从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。
///
/// # 返回
/// - `AppSettings`
pub fn load_settings() -> AppSettings {
    let path = settings_config_path();
    match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str::<AppSettings>(&raw).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

/// 将应用设置序列化写入 JSON 文件。
///
/// # 参数
/// - `settings` (`&AppSettings`)
pub fn save_settings(settings: &AppSettings) {
    let path = settings_config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}

/// 从旧版 JSON 文件加载 SSH 主机列表。
///
/// # 返回
/// - `Vec<SshHostEntry>`
pub fn load_ssh_hosts() -> Vec<SshHostEntry> {
    let path = hosts_config_path();
    if !path.exists() {
        return Vec::new();
    }
    match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str::<Vec<SshHostEntry>>(&raw).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod sftp_sha256_settings_tests {
    use super::*;

    #[test]
    fn old_settings_default_to_disabled_verification() {
        let settings: SftpSettings = serde_json::from_str("{}").unwrap();
        assert!(!settings.verify_upload_sha256);
        assert!(settings.sha256_helper_path.is_empty());
        assert_eq!(settings.verify_upload_sha256, SftpSettings::default().verify_upload_sha256);
    }

    #[test]
    fn sha256_preferences_round_trip() {
        let settings = SftpSettings {
            verify_upload_sha256: true,
            sha256_helper_path: "C:\\tools\\sha256sum-aarch64".into(),
            ..SftpSettings::default()
        };
        let loaded: SftpSettings = serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert!(loaded.verify_upload_sha256);
        assert_eq!(loaded.sha256_helper_path, settings.sha256_helper_path);
    }
}
