//! 应用与主机持久化配置结构（`AppSettings`、`SshHostEntry`、`SftpSettings`、`McpSettings` 等）及 `~/.airtermis` 配置目录解析。

use crate::i18n::Locale;
use crate::theme::ThemeId;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// 已保存的 SSH 主机连接配置条目（含认证方式、分组与扩展元数据）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostEntry {
    /// 唯一标识符。
    #[serde(default = "default_host_id")]
    pub id: String,
    /// 展示名称或别名。
    pub name: String,
    /// 远程主机地址或域名。
    pub hostname: String,
    /// 网络连接端口号。
    #[serde(default = "default_port")]
    pub port: u16,
    /// SSH 登录用户名。
    pub username: String,
    /// 所属分组名称。
    #[serde(default = "default_group")]
    pub group_name: String,
    /// 十六进制颜色标记（如 `#10b981`）。
    #[serde(default = "default_color")]
    pub color: String,
    /// 密码认证凭据（可选）。
    #[serde(default)]
    pub password: Option<String>,
    /// SSH 私钥文件路径（可选）。
    #[serde(default)]
    pub identity_file: Option<String>,
    /// 私钥解密口令（可选）。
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

/// SSH 本地端口转发隧道配置条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelProfile {
    /// 唯一标识符。
    pub id: String,
    /// 配置/状态字段 `host_id`（类型 `String`）。
    pub host_id: String,
    /// 展示名称或别名。
    pub name: String,
    /// 配置/状态字段 `local_host`（类型 `String`）。
    pub local_host: String,
    /// 配置/状态字段 `local_port`（类型 `u16`）。
    pub local_port: u16,
    /// 配置/状态字段 `remote_host`（类型 `String`）。
    pub remote_host: String,
    /// 配置/状态字段 `remote_port`（类型 `u16`）。
    pub remote_port: u16,
}

/// SQLite 系统审计日志条目（记录 SSH / SFTP / MCP / 插件操作）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemLogEntry {
    /// 唯一标识符。
    pub id: i64,
    /// 记录时间戳字符串。
    pub timestamp: String,
    /// 日志级别（INFO / WARN / ERROR）。
    pub level: String,
    /// 日志来源模块标识。
    pub source: String,
    /// 日志摘要消息。
    pub message: String,
    /// 日志完整详情文本（可选）。
    pub detail: Option<String>,
}

/// 内置 MCP HTTP/JSON-RPC 服务配置（端口、令牌、权限与指令拒绝规则）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpSettings {
    /// 是否启用该功能。
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 服务绑定地址（如 `127.0.0.1` 或 `0.0.0.0`）。
    #[serde(default = "default_mcp_host")]
    pub host: String,
    /// 网络连接端口号。
    #[serde(default = "default_mcp_port")]
    pub port: u16,
    /// Bearer 访问认证令牌。
    #[serde(default = "default_mcp_token")]
    pub token: String,
    /// 是否允许执行本地终端命令。
    #[serde(default = "default_true")]
    pub allow_local_exec: bool,
    /// 是否允许执行远程 SSH 命令。
    #[serde(default = "default_true")]
    pub allow_remote_exec: bool,
    /// 是否允许远程浏览、读取与下载文件。
    #[serde(default = "default_true")]
    pub allow_file_read: bool,
    /// 是否允许远程写入与上传文件。
    #[serde(default = "default_true")]
    pub allow_file_write: bool,
    /// 操作超时时间（秒）。
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    /// MCP 指令拒绝规则（每条为不区分大小写的子串匹配；命中则拒绝执行）。
    #[serde(default)]
    pub denied_commands: Vec<String>,
}

/// 返回推荐的 MCP 高危与防敏感信息泄露默认拒绝规则列表。
///
/// # 返回
/// - `Vec<String>`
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

/// SFTP 文件扩展名到中英文展示类型标签的映射项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTypeMapping {
    /// 配置/状态字段 `extension`（类型 `String`）。
    pub extension: String,
    /// 配置/状态字段 `label_zh`（类型 `String`）。
    #[serde(default)]
    pub label_zh: String,
    /// 配置/状态字段 `label_en`（类型 `String`）。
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

/// SFTP 文件管理器传输、校验、归档与默认目录配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpSettings {
    /// 配置/状态字段 `default_local_dir`（类型 `String`）。
    #[serde(default)]
    pub default_local_dir: String,
    /// 配置/状态字段 `default_remote_dir`（类型 `String`）。
    #[serde(default)]
    pub default_remote_dir: String,
    /// 配置/状态字段 `max_concurrent_transfers`（类型 `u32`）。
    #[serde(default = "default_max_concurrent_transfers")]
    pub max_concurrent_transfers: u32,
    /// 配置/状态字段 `enable_resume`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub enable_resume: bool,
    /// 配置/状态字段 `verify_upload_sha256`（类型 `bool`）。
    #[serde(default)]
    pub verify_upload_sha256: bool,
    /// 配置/状态字段 `sha256_helper_path`（类型 `String`）。
    #[serde(default)]
    pub sha256_helper_path: String,
    /// 配置/状态字段 `chunk_size_kb`（类型 `u32`）。
    #[serde(default = "default_chunk_size_kb")]
    pub chunk_size_kb: u32,
    /// 配置/状态字段 `backup_dir`（类型 `String`）。
    #[serde(default)]
    pub backup_dir: String,
    /// 配置/状态字段 `file_type_mappings`（类型 `Vec<FileTypeMapping>`）。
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

/// 按主机 ID 存储的附加显示配置（颜色标记、标签与备注）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostExtraConfig {
    /// 配置/状态字段 `auth_method`（类型 `String, // "key" | "password" | "agent"`）。
    #[serde(default)]
    pub auth_method: String, // "key" | "password" | "agent"
    /// 配置/状态字段 `tags`（类型 `Vec<String>`）。
    #[serde(default)]
    pub tags: Vec<String>,
    /// 配置/状态字段 `env_vars`（类型 `Vec<(String, String)>`）。
    #[serde(default)]
    pub env_vars: Vec<(String, String)>,
    /// 配置/状态字段 `proxy_jump`（类型 `String`）。
    #[serde(default)]
    pub proxy_jump: String,
    /// 配置/状态字段 `keepalive_secs`（类型 `Option<u32>`）。
    #[serde(default)]
    pub keepalive_secs: Option<u32>,
    /// 配置/状态字段 `auto_reconnect`（类型 `bool`）。
    #[serde(default)]
    pub auto_reconnect: bool,
    /// 配置/状态字段 `detect_tmux`（类型 `bool`）。
    #[serde(default)]
    pub detect_tmux: bool,
    /// 配置/状态字段 `show_running_cmd`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub show_running_cmd: bool,
}

/// 快捷指令中心中的自定义命令片段（支持分组与多行命令）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickCommandSnippet {
    /// 唯一标识符。
    pub id: String,
    /// 配置/状态字段 `title`（类型 `String`）。
    pub title: String,
    /// 配置/状态字段 `command`（类型 `String`）。
    pub command: String,
    /// 配置/状态字段 `group`（类型 `String`）。
    #[serde(default)]
    pub group: String,
    /// 配置/状态字段 `use_count`（类型 `u32`）。
    #[serde(default)]
    pub use_count: u32,
    /// 配置/状态字段 `last_used_at`（类型 `u64`）。
    #[serde(default)]
    pub last_used_at: u64,
    /// 配置/状态字段 `created_at`（类型 `u64`）。
    #[serde(default)]
    pub created_at: u64,
}

/// 用户自定义的本地终端配置文件（程序路径、参数与颜色标记）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomLocalProfile {
    /// 唯一标识符。
    pub id: String,
    /// 展示名称或别名。
    pub name: String,
    /// 配置/状态字段 `executable`（类型 `String`）。
    pub executable: String,
    /// 启动命令行参数列表。
    #[serde(default)]
    pub args: String,
    /// 配置/状态字段 `starting_dir`（类型 `String`）。
    #[serde(default)]
    pub starting_dir: String,
    /// 配置/状态字段 `claude_code_session`（类型 `bool`）。
    #[serde(default)]
    pub claude_code_session: bool,
    /// 配置/状态字段 `icon`（类型 `String, // "pwsh" | "cmd" | "wsl" | "terminal" | "shell"`）。
    #[serde(default)]
    pub icon: String, // "pwsh" | "cmd" | "wsl" | "terminal" | "shell"
    /// 十六进制颜色标记（如 `#10b981`）。
    #[serde(default)]
    pub color: String,
    /// 配置/状态字段 `env_vars`（类型 `Vec<(String, String)>`）。
    #[serde(default)]
    pub env_vars: Vec<(String, String)>,
}

impl SftpSettings {
    /// 解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.airtermis/backups`）。
    ///
    /// # 返回
    /// - `PathBuf`
    pub fn resolved_backup_dir(&self) -> PathBuf {
        let trimmed = self.backup_dir.trim();
        if trimmed.is_empty() {
            return dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".airtermis")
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

/// 用于会话恢复的已打开标签页状态快照。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSessionTab {
    /// 配置/状态字段 `kind`（类型 `String, // "local" | "ssh" | "sftp"`）。
    pub kind: String, // "local" | "ssh" | "sftp"
    /// 配置/状态字段 `target_id`（类型 `String`）。
    pub target_id: String,
    /// 界面显示标签。
    pub label: String,
}

/// AirTermis 全局应用配置（主题、终端、SFTP、MCP、备份与界面布局比例）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// 配置/状态字段 `theme`（类型 `ThemeId`）。
    pub theme: ThemeId,
    /// 配置/状态字段 `preferred_dark_theme`（类型 `ThemeId`）。
    pub preferred_dark_theme: ThemeId,
    /// 配置/状态字段 `preferred_light_theme`（类型 `ThemeId`）。
    pub preferred_light_theme: ThemeId,
    /// 配置/状态字段 `locale`（类型 `Locale`）。
    pub locale: Locale,
    /// 字体大小（像素）。
    pub font_size: f32,
    /// 首选等宽字体名称（留空自动检测）。
    pub font_family: Option<String>,
    /// 配置/状态字段 `session_recovery_prompt`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub session_recovery_prompt: bool,
    /// 配置/状态字段 `crash_recovery_prompt`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub crash_recovery_prompt: bool,
    /// 配置/状态字段 `show_running_program_in_tab`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub show_running_program_in_tab: bool,
    /// 配置/状态字段 `confirm_on_close`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub confirm_on_close: bool,
    /// 配置/状态字段 `enable_telnet`（类型 `bool`）。
    #[serde(default)]
    pub enable_telnet: bool,
    /// 配置/状态字段 `credential_cache_enabled`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub credential_cache_enabled: bool,
    /// 配置/状态字段 `credential_cache_ttl_minutes`（类型 `u32`）。
    #[serde(default = "default_cache_ttl")]
    pub credential_cache_ttl_minutes: u32,
    /// 配置/状态字段 `auto_record_sessions`（类型 `bool`）。
    #[serde(default)]
    pub auto_record_sessions: bool,
    /// 配置/状态字段 `idle_disconnect_minutes`（类型 `u32`）。
    #[serde(default)]
    pub idle_disconnect_minutes: u32,
    /// 配置/状态字段 `line_height`（类型 `f32`）。
    #[serde(default = "default_line_height")]
    pub line_height: f32,
    /// 是否启用光标闪烁。
    #[serde(default = "default_true")]
    pub cursor_blink: bool,
    /// 配置/状态字段 `terminal_auto_highlight`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub terminal_auto_highlight: bool,
    /// 配置/状态字段 `scrollback_lines`（类型 `usize`）。
    #[serde(default = "default_scrollback")]
    pub scrollback_lines: usize,
    /// 配置/状态字段 `copy_on_select`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub copy_on_select: bool,
    /// 配置/状态字段 `sync_terminal_theme`（类型 `bool`）。
    #[serde(default)]
    pub sync_terminal_theme: bool,
    /// 配置/状态字段 `terminal_theme`（类型 `String`）。
    #[serde(default = "default_terminal_theme")]
    pub terminal_theme: String,
    /// 配置/状态字段 `custom_terminal_themes`（类型 `Vec<crate::theme::CustomTerminalTheme>`）。
    #[serde(default)]
    pub custom_terminal_themes: Vec<crate::theme::CustomTerminalTheme>,
    /// 配置/状态字段 `sftp_show_hidden`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub sftp_show_hidden: bool,
    /// 配置/状态字段 `sftp_allow_multiple`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub sftp_allow_multiple: bool,
    /// 配置/状态字段 `sftp_keepalive_secs`（类型 `u32`）。
    #[serde(default = "default_keepalive")]
    pub sftp_keepalive_secs: u32,
    /// 配置/状态字段 `sftp_auto_hide_transfers`（类型 `bool`）。
    #[serde(default = "default_true")]
    pub sftp_auto_hide_transfers: bool,
    /// 配置/状态字段 `sftp_file_concurrency`（类型 `u8`）。
    #[serde(default = "default_file_concurrency")]
    pub sftp_file_concurrency: u8,
    /// 配置/状态字段 `sftp_chunk_threads`（类型 `u8`）。
    #[serde(default = "default_chunk_threads")]
    pub sftp_chunk_threads: u8,
    /// 配置/状态字段 `sftp`（类型 `SftpSettings`）。
    #[serde(default)]
    pub sftp: SftpSettings,
    /// 配置/状态字段 `mcp`（类型 `McpSettings`）。
    #[serde(default)]
    pub mcp: McpSettings,
    /// 配置/状态字段 `disabled_plugins`（类型 `Vec<String>`）。
    #[serde(default)]
    pub disabled_plugins: Vec<String>,
    /// 配置/状态字段 `uninstalled_plugins`（类型 `Vec<String>`）。
    #[serde(default)]
    pub uninstalled_plugins: Vec<String>,
    /// 配置/状态字段 `hidden_local_shells`（类型 `Vec<String>`）。
    #[serde(default)]
    pub hidden_local_shells: Vec<String>,
    /// 配置/状态字段 `saved_sessions`（类型 `Vec<SavedSessionTab>`）。
    #[serde(default)]
    pub saved_sessions: Vec<SavedSessionTab>,
    /// 配置/状态字段 `host_extras`（类型 `std::collections::HashMap<String, HostExtraConfig>`）。
    #[serde(default)]
    pub host_extras: std::collections::HashMap<String, HostExtraConfig>,
    /// 配置/状态字段 `host_tags_catalog`（类型 `Vec<String>`）。
    #[serde(default)]
    pub host_tags_catalog: Vec<String>,
    /// 配置/状态字段 `custom_local_profiles`（类型 `Vec<CustomLocalProfile>`）。
    #[serde(default)]
    pub custom_local_profiles: Vec<CustomLocalProfile>,
    /// 配置/状态字段 `quick_snippets`（类型 `Option<Vec<QuickCommandSnippet>>`）。
    #[serde(default)]
    pub quick_snippets: Option<Vec<QuickCommandSnippet>>,
    /// 是否启用数据库定时自动备份。
    #[serde(default)]
    pub auto_backup_enabled: bool,
    /// 自动备份时间间隔（小时）。
    #[serde(default = "default_auto_backup_interval_hours")]
    pub auto_backup_interval_hours: u32,
    /// 左侧边栏持久化宽度（像素）。
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    /// 右侧边栏持久化宽度（像素）。
    #[serde(default = "default_right_sidebar_width")]
    pub right_sidebar_width: f32,
    /// SFTP 左右双窗格持久化分隔比例（`0.22..=0.78`）。
    #[serde(default = "default_sftp_split_ratio")]
    pub sftp_split_ratio: f32,
    /// SFTP 底部抽屉持久化高度（像素）。
    #[serde(default = "default_sftp_drawer_height")]
    pub sftp_drawer_height: f32,
}

fn default_auto_backup_interval_hours() -> u32 {
    24
}

fn default_sidebar_width() -> f32 {
    240.0
}

fn default_right_sidebar_width() -> f32 {
    320.0
}

fn default_sftp_split_ratio() -> f32 {
    0.5
}

fn default_sftp_drawer_height() -> f32 {
    150.0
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
            theme: ThemeId::AirTermisLight,
            preferred_dark_theme: ThemeId::AirTermisDark,
            preferred_light_theme: ThemeId::AirTermisLight,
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
            sidebar_width: default_sidebar_width(),
            right_sidebar_width: default_right_sidebar_width(),
            sftp_split_ratio: default_sftp_split_ratio(),
            sftp_drawer_height: default_sftp_drawer_height(),
        }
    }
}

/// 获取 AirTermis 配置与数据根目录（`~/.airtermis`，首次自动从旧目录迁移）。
///
/// # 返回
/// - `PathBuf`
pub fn config_dir() -> PathBuf {
    let base = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let new_dir = base.join(".airtermis");
    static MIGRATED: std::sync::Once = std::sync::Once::new();
    MIGRATED.call_once(|| {
        if !new_dir.exists() {
            for legacy_name in [".oxtermis", ".hypershell", ".hypershell-gpui"] {
                let legacy_dir = base.join(legacy_name);
                if legacy_dir.exists() {
                    let _ = std::fs::rename(&legacy_dir, &new_dir);
                    break;
                }
            }
        }
        // Migrate legacy SQLite filenames oxtermis.db / hypershell.db -> airtermis.db (with WAL/SHM sidecars)
        let new_db = new_dir.join("airtermis.db");
        if !new_db.exists() {
            for old_name in ["oxtermis.db", "hypershell.db"] {
                let old_db = new_dir.join(old_name);
                if old_db.exists() {
                    let _ = std::fs::rename(&old_db, &new_db);
                    for suffix in ["-wal", "-shm"] {
                        let old_sc = new_dir.join(format!("{old_name}{suffix}"));
                        let new_sc = new_dir.join(format!("airtermis.db{suffix}"));
                        if old_sc.exists() && !new_sc.exists() {
                            let _ = std::fs::rename(&old_sc, &new_sc);
                        }
                    }
                    break;
                }
            }
        }
    });
    new_dir
}

/// 返回默认 SQLite 数据库文件路径（`~/.airtermis/airtermis.db`）。
///
/// # 返回
/// - `PathBuf`
pub fn db_path() -> PathBuf {
    config_dir().join("airtermis.db")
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
