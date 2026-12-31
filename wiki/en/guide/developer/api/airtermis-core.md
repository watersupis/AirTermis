# `airtermis-core` API Reference

> Path: `crates/core` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/core/src/config.rs` | 894 | 应用与主机持久化配置结构（`AppSettings`、`SshHostEntry`、`SftpSettings`、`McpSettings` 等）及 `~/.airtermis` 配置目录解析。 |
| `crates/core/src/duration.rs` | 80 | 时长解析与格式化辅助工具。 |
| `crates/core/src/i18n.rs` | 92 | 中英文国际化词典与 `Locale` / `t()` 翻译辅助函数。 |
| `crates/core/src/lib.rs` | 23 | AirTermis 核心基础库：配置模型、国际化词典、应用/终端主题调色板与公共类型导出。 |
| `crates/core/src/shells.rs` | 209 | 跨平台本地 Shell 环境发现（无 GUI / PTY 重依赖，供桌面端与无头 MCP 服务端共同复用）。 |
| `crates/core/src/startup.rs` | 106 | 桌面与无头进程共享的启动支撑：崩溃日志钩子与 Windows 单实例互斥锁/精确窗口置前唤醒。 |
| `crates/core/src/theme.rs` | 589 | 15 套内置应用主题（11 深色 + 4 浅色）、7 套内置终端 ANSI 调色板及 20 色自定义终端主题解析。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`SshHostEntry`** | `config.rs:11` | 已保存的 SSH 主机连接配置条目（含认证方式、分组与扩展元数据）。 |
| `struct` | **`TunnelProfile`** | `config.rs:69` | SSH 本地端口转发隧道配置条目。 |
| `struct` | **`SystemLogEntry`** | `config.rs:88` | SQLite 系统审计日志条目（记录 SSH / SFTP / MCP / 插件操作）。 |
| `struct` | **`McpSettings`** | `config.rs:105` | 内置 MCP HTTP/JSON-RPC 服务配置（端口、令牌、权限与指令拒绝规则）。 |
| `struct` | **`FileTypeMapping`** | `config.rs:201` | SFTP 文件扩展名到中英文展示类型标签的映射项。 |
| `struct` | **`SftpSettings`** | `config.rs:249` | SFTP 文件管理器传输、校验、归档与默认目录配置。 |
| `struct` | **`HostExtraConfig`** | `config.rs:354` | 按主机 ID 存储的附加显示配置（颜色标记、标签与备注）。 |
| `struct` | **`QuickCommandSnippet`** | `config.rs:383` | 快捷指令中心中的自定义命令片段（支持分组与多行命令）。 |
| `struct` | **`CustomLocalProfile`** | `config.rs:406` | 用户自定义的本地终端配置文件（程序路径、参数与颜色标记）。 |
| `struct` | **`SavedSessionTab`** | `config.rs:527` | 用于会话恢复的已打开标签页状态快照。 |
| `struct` | **`AppSettings`** | `config.rs:538` | AirTermis 全局应用配置（主题、终端、SFTP、MCP、备份与界面布局比例）。 |
| `enum` | **`Locale`** | `i18n.rs:7` | 应用界面显示语言枚举（简体中文 / 英文）。 |
| `struct` | **`LocalShellProfile`** | `shells.rs:16` | 检测到的或用户自定义的本地 Shell 环境描述（PowerShell / CMD / WSL / Bash 等）。 |
| `struct` | **`InstanceGuard`** | `startup.rs:24` | 进程存活期间持有的单实例系统互斥句柄（Drop 时自动释放）。 |
| `struct` | **`InstanceGuard`** | `startup.rs:36` | — |
| `enum` | **`ThemeId`** | `theme.rs:8` | 内置应用主题标识枚举。 |
| `enum` | **`ThemeVariant`** | `theme.rs:30` | 主题明暗变体枚举（浅色 / 深色）。 |
| `struct` | **`RgbColor`** | `theme.rs:37` | 24 位 sRGB 颜色三元组 `(R, G, B)`。 |
| `struct` | **`TerminalPalette`** | `theme.rs:66` | 终端模拟器完整 16 色 ANSI 调色板与光标/选区配色。 |
| `struct` | **`AppTheme`** | `theme.rs:83` | 桌面工作台 UI 完整语义化主题调色板。 |
| `struct` | **`BuiltinTerminalTheme`** | `theme.rs:316` | 内置预设终端配色方案定义。 |
| `struct` | **`CustomTerminalTheme`** | `theme.rs:327` | 用户自定义终端配色方案定义。 |

## Field & Variant Summary

### `struct SshHostEntry`

已保存的 SSH 主机连接配置条目（含认证方式、分组与扩展元数据）。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `name` | `String` |
| `hostname` | `String` |
| `port` | `u16` |
| `username` | `String` |
| `group_name` | `String` |
| `color` | `String` |
| `password` | `Option<String>` |
| `identity_file` | `Option<String>` |
| `passphrase` | `Option<String>` |

### `struct TunnelProfile`

SSH 本地端口转发隧道配置条目。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `host_id` | `String` |
| `name` | `String` |
| `local_host` | `String` |
| `local_port` | `u16` |
| `remote_host` | `String` |
| `remote_port` | `u16` |

### `struct SystemLogEntry`

SQLite 系统审计日志条目（记录 SSH / SFTP / MCP / 插件操作）。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `i64` |
| `timestamp` | `String` |
| `level` | `String` |
| `source` | `String` |
| `message` | `String` |
| `detail` | `Option<String>` |

### `struct McpSettings`

内置 MCP HTTP/JSON-RPC 服务配置（端口、令牌、权限与指令拒绝规则）。

| Field / Variant | Type |
| :--- | :--- |
| `enabled` | `bool` |
| `host` | `String` |
| `port` | `u16` |
| `token` | `String` |
| `allow_local_exec` | `bool` |
| `allow_remote_exec` | `bool` |
| `allow_file_read` | `bool` |
| `allow_file_write` | `bool` |
| `timeout_secs` | `u64` |
| `denied_commands` | `Vec<String>` |

### `struct FileTypeMapping`

SFTP 文件扩展名到中英文展示类型标签的映射项。

| Field / Variant | Type |
| :--- | :--- |
| `extension` | `String` |
| `label_zh` | `String` |
| `label_en` | `String` |
| `label` | `String` |

### `struct SftpSettings`

SFTP 文件管理器传输、校验、归档与默认目录配置。

| Field / Variant | Type |
| :--- | :--- |
| `default_local_dir` | `String` |
| `default_remote_dir` | `String` |
| `max_concurrent_transfers` | `u32` |
| `enable_resume` | `bool` |
| `verify_upload_sha256` | `bool` |
| `sha256_helper_path` | `String` |
| `chunk_size_kb` | `u32` |
| `backup_dir` | `String` |
| `file_type_mappings` | `Vec<FileTypeMapping>` |

### `struct HostExtraConfig`

按主机 ID 存储的附加显示配置（颜色标记、标签与备注）。

| Field / Variant | Type |
| :--- | :--- |
| `auth_method` | `String` |
| `tags` | `Vec<String>` |
| `env_vars` | `Vec<(String` |
| `proxy_jump` | `String` |
| `keepalive_secs` | `Option<u32>` |
| `auto_reconnect` | `bool` |
| `detect_tmux` | `bool` |
| `show_running_cmd` | `bool` |

### `struct QuickCommandSnippet`

快捷指令中心中的自定义命令片段（支持分组与多行命令）。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `title` | `String` |
| `command` | `String` |
| `group` | `String` |
| `use_count` | `u32` |
| `last_used_at` | `u64` |
| `created_at` | `u64` |

### `struct CustomLocalProfile`

用户自定义的本地终端配置文件（程序路径、参数与颜色标记）。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `name` | `String` |
| `executable` | `String` |
| `args` | `String` |
| `starting_dir` | `String` |
| `claude_code_session` | `bool` |
| `icon` | `String` |
| `color` | `String` |
| `env_vars` | `Vec<(String` |

### `struct SavedSessionTab`

用于会话恢复的已打开标签页状态快照。

| Field / Variant | Type |
| :--- | :--- |
| `kind` | `String` |
| `target_id` | `String` |
| `label` | `String` |

### `struct AppSettings`

AirTermis 全局应用配置（主题、终端、SFTP、MCP、备份与界面布局比例）。

| Field / Variant | Type |
| :--- | :--- |
| `theme` | `ThemeId` |
| `preferred_dark_theme` | `ThemeId` |
| `preferred_light_theme` | `ThemeId` |
| `locale` | `Locale` |
| `font_size` | `f32` |
| `font_family` | `Option<String>` |
| `session_recovery_prompt` | `bool` |
| `crash_recovery_prompt` | `bool` |
| `show_running_program_in_tab` | `bool` |
| `confirm_on_close` | `bool` |
| `enable_telnet` | `bool` |
| `credential_cache_enabled` | `bool` |
| `credential_cache_ttl_minutes` | `u32` |
| `auto_record_sessions` | `bool` |
| `idle_disconnect_minutes` | `u32` |
| `line_height` | `f32` |
| `cursor_blink` | `bool` |
| `terminal_auto_highlight` | `bool` |
| `scrollback_lines` | `usize` |
| `copy_on_select` | `bool` |
| `sync_terminal_theme` | `bool` |
| `terminal_theme` | `String` |
| `custom_terminal_themes` | `Vec<crate::theme::CustomTerminalTheme>` |
| `sftp_show_hidden` | `bool` |
| `sftp_allow_multiple` | `bool` |
| `sftp_keepalive_secs` | `u32` |
| `sftp_auto_hide_transfers` | `bool` |
| `sftp_file_concurrency` | `u8` |

### `enum Locale`

应用界面显示语言枚举（简体中文 / 英文）。

| Field / Variant | Type |
| :--- | :--- |
| `ZhCn` | `variant` |
| `En` | `variant` |

### `struct LocalShellProfile`

检测到的或用户自定义的本地 Shell 环境描述（PowerShell / CMD / WSL / Bash 等）。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `label` | `String` |
| `program` | `String` |
| `args` | `Vec<String>` |
| `starting_dir` | `Option<String>` |
| `env_vars` | `Vec<(String` |

### `enum ThemeId`

内置应用主题标识枚举。

| Field / Variant | Type |
| :--- | :--- |
| `AirTermisDark` | `variant` |
| `Mocha` | `variant` |
| `Macchiato` | `variant` |
| `Frappe` | `variant` |
| `Nord` | `variant` |
| `Dracula` | `variant` |
| `TokyoNight` | `variant` |
| `Cherry` | `variant` |
| `Ocean` | `variant` |
| `Amber` | `variant` |
| `Mint` | `variant` |
| `AirTermisLight` | `variant` |
| `Latte` | `variant` |
| `RosePineDawn` | `variant` |
| `GruvboxLight` | `variant` |

### `enum ThemeVariant`

主题明暗变体枚举（浅色 / 深色）。

| Field / Variant | Type |
| :--- | :--- |
| `Dark` | `variant` |
| `Light` | `variant` |

### `struct TerminalPalette`

终端模拟器完整 16 色 ANSI 调色板与光标/选区配色。

| Field / Variant | Type |
| :--- | :--- |
| `background` | `RgbColor` |
| `foreground` | `RgbColor` |
| `cursor` | `RgbColor` |
| `cursor_accent` | `RgbColor` |
| `selection_bg` | `RgbColor` |
| `ansi` | `[RgbColor; 16]` |

### `struct AppTheme`

桌面工作台 UI 完整语义化主题调色板。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `ThemeId` |
| `label` | `&'static str` |
| `variant` | `ThemeVariant` |
| `bg_canvas` | `u32` |
| `bg_titlebar` | `u32` |
| `bg_sidebar` | `u32` |
| `bg_tab_active` | `u32` |
| `bg_surface` | `u32` |
| `bg_hover` | `u32` |
| `bg_active` | `u32` |
| `border` | `u32` |
| `text_primary` | `u32` |
| `text_secondary` | `u32` |
| `text_muted` | `u32` |
| `accent` | `u32` |
| `success` | `u32` |
| `warning` | `u32` |
| `danger` | `u32` |
| `terminal` | `TerminalPalette` |

### `struct BuiltinTerminalTheme`

内置预设终端配色方案定义。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `&'static str` |
| `label` | `&'static str` |
| `palette` | `TerminalPalette` |

### `struct CustomTerminalTheme`

用户自定义终端配色方案定义。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `name` | `String` |
| `background` | `String` |
| `foreground` | `String` |
| `cursor` | `String` |
| `cursor_accent` | `String` |
| `selection_bg` | `String` |
| `black` | `String` |
| `red` | `String` |
| `green` | `String` |
| `yellow` | `String` |
| `blue` | `String` |
| `magenta` | `String` |
| `cyan` | `String` |
| `white` | `String` |
| `bright_black` | `String` |
| `bright_red` | `String` |
| `bright_green` | `String` |
| `bright_yellow` | `String` |
| `bright_blue` | `String` |
| `bright_magenta` | `String` |
| `bright_cyan` | `String` |
| `bright_white` | `String` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| *free fn* | [`default_mcp_denied_commands`](#default_mcp_denied_commands) | `Vec<String>` | 返回推荐的 MCP 高危与防敏感信息泄露默认拒绝规则列表。 |
| `FileTypeMapping` | [`display_label`](#filetypemapping-display_label) | `&str` | 返回 SSH 主机的展示标签（优先使用自定义名称，否则回退为 `username@hostname`）。 |
| *free fn* | [`default_file_type_mappings`](#default_file_type_mappings) | `Vec<FileTypeMapping>` | 返回内置默认 SFTP 文件扩展名到文件类型名称的映射表。 |
| `SftpSettings` | [`resolved_backup_dir`](#sftpsettings-resolved_backup_dir) | `PathBuf` | 解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.airtermis/backups`）。 |
| *free fn* | [`resolve_file_type_label`](#resolve_file_type_label) | `String` | 根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。 |
| *free fn* | [`config_dir`](#config_dir) | `PathBuf` | 获取 AirTermis 配置与数据根目录（`~/.airtermis`，首次自动从旧目录迁移）。 |
| *free fn* | [`db_path`](#db_path) | `PathBuf` | 返回默认 SQLite 数据库文件路径（`~/.airtermis/airtermis.db`）。 |
| *free fn* | [`hosts_config_path`](#hosts_config_path) | `PathBuf` | 返回旧版 JSON 主机配置文件路径。 |
| *free fn* | [`settings_config_path`](#settings_config_path) | `PathBuf` | 返回旧版 JSON 应用配置文件路径。 |
| *free fn* | [`load_settings`](#load_settings) | `AppSettings` | 从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。 |
| *free fn* | [`save_settings`](#save_settings) | `()` | 将应用设置序列化写入 JSON 文件。 |
| *free fn* | [`load_ssh_hosts`](#load_ssh_hosts) | `Vec<SshHostEntry>` | 从旧版 JSON 文件加载 SSH 主机列表。 |
| *free fn* | [`format_uptime`](#format_uptime) | `String` | Format Linux uptime output compactly, including values from older cached snapshots. |
| *free fn* | [`format_uptime_seconds`](#format_uptime_seconds) | `String` | 将 `/proc/uptime` 浮点秒数格式化为标准英文 `up X days, Y hours, Z minutes` 字符串（可继续交给 [`format_uptime`] 本地化）。 |
| *free fn* | [`t`](#t) | `&'static str` | 按当前语言环境 `locale` 将英文界面键翻译为对应文案。 |
| `LocalShellProfile` | [`from_custom`](#localshellprofile-from_custom) | `Self` | 从持久化的用户自定义本地终端配置构造 `LocalShellProfile`。 |
| *free fn* | [`detect_local_shells`](#detect_local_shells) | `Vec<LocalShellProfile>` | 自动扫描本机可用的本地 Shell（PowerShell 7 / Windows PowerShell / CMD / Git Bash / WSL / Zsh / Bash）。 |
| *free fn* | [`install_panic_hook`](#install_panic_hook) | `()` | 安装全局 Panic 崩溃日志钩子，将回溯信息追加写入 `~/.airtermis/<log_file_name>`。 |
| *free fn* | [`activate_existing_instance`](#activate_existing_instance) | `Option<InstanceGuard>` | 尝试获取命名单实例锁；若同名实例已运行，则按**精确窗口标题**将其恢复并置前，返回 `None`。 |
| *free fn* | [`activate_existing_instance`](#activate_existing_instance-2) | `Option<InstanceGuard>` | — |
| `RgbColor` | [`hex`](#rgbcolor-hex) | `Self` | 从 24 位十六进制 RGB 整数（如 `0x07111f`）构造 `RgbColor`。 |
| `RgbColor` | [`to_u32`](#rgbcolor-to_u32) | `u32` | 将 `RgbColor` 转换为 24 位 `0xRRGGBB` 整数。 |
| *free fn* | [`all_themes`](#all_themes) | `&'static [AppTheme]` | 返回全部 15 套内置应用主题（11 套深色 + 4 套浅色）。 |
| *free fn* | [`theme_by_id`](#theme_by_id) | `&'static AppTheme` | 按 `ThemeId` 查找对应的内置 `AppTheme` 配置。 |
| `CustomTerminalTheme` | [`to_palette`](#customterminaltheme-to_palette) | `TerminalPalette` | 将用户自定义的 20 色终端主题配置解析为运行时 `TerminalPalette`。 |
| *free fn* | [`builtin_terminal_themes`](#builtin_terminal_themes) | `&'static [BuiltinTerminalTheme]` | 返回全部 7 套内置终端 ANSI 主题（Default / Dracula / Monokai 等）。 |
| *free fn* | [`resolve_terminal_palette`](#resolve_terminal_palette) | `TerminalPalette` | 按终端主题 ID 解析最终生效的 `TerminalPalette`（优先匹配内置，其次自定义主题）。 |

## Method Detail

### `default_mcp_denied_commands` {#default_mcp_denied_commands}

```rust
pub fn default_mcp_denied_commands() -> Vec<String>
```

- **Description**: 返回推荐的 MCP 高危与防敏感信息泄露默认拒绝规则列表。
- **Source**: `config.rs:142`

- **Returns**: `Vec<String>`

---

### `FileTypeMapping::display_label` {#filetypemapping-display_label}

```rust
pub fn display_label(&self, locale: Locale) -> &str
```

- **Description**: 返回 SSH 主机的展示标签（优先使用自定义名称，否则回退为 `username@hostname`）。
- **Source**: `config.rs:223`

| Parameter | Type |
| :--- | :--- |
| `locale` | `Locale` |

- **Returns**: `&str`

---

### `default_file_type_mappings` {#default_file_type_mappings}

```rust
pub fn default_file_type_mappings() -> Vec<FileTypeMapping>
```

- **Description**: 返回内置默认 SFTP 文件扩展名到文件类型名称的映射表。
- **Source**: `config.rs:291`

- **Returns**: `Vec<FileTypeMapping>`

---

### `SftpSettings::resolved_backup_dir` {#sftpsettings-resolved_backup_dir}

```rust
pub fn resolved_backup_dir(&self) -> PathBuf
```

- **Description**: 解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.airtermis/backups`）。
- **Source**: `config.rs:438`

- **Returns**: `PathBuf`

---

### `resolve_file_type_label` {#resolve_file_type_label}

```rust
pub fn resolve_file_type_label( name: &str, is_dir: bool, locale: Locale, mappings: &[FileTypeMapping], ) -> String
```

- **Description**: 根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。
- **Source**: `config.rs:468`

| Parameter | Type |
| :--- | :--- |
| `name` | `&str` |
| `is_dir` | `bool` |
| `locale` | `Locale` |
| `appings` | `&[FileTypeMapping]` |

- **Returns**: `String`

---

### `config_dir` {#config_dir}

```rust
pub fn config_dir() -> PathBuf
```

- **Description**: 获取 AirTermis 配置与数据根目录（`~/.airtermis`，首次自动从旧目录迁移）。
- **Source**: `config.rs:770`

- **Returns**: `PathBuf`

---

### `db_path` {#db_path}

```rust
pub fn db_path() -> PathBuf
```

- **Description**: 返回默认 SQLite 数据库文件路径（`~/.airtermis/airtermis.db`）。
- **Source**: `config.rs:810`

- **Returns**: `PathBuf`

---

### `hosts_config_path` {#hosts_config_path}

```rust
pub fn hosts_config_path() -> PathBuf
```

- **Description**: 返回旧版 JSON 主机配置文件路径。
- **Source**: `config.rs:818`

- **Returns**: `PathBuf`

---

### `settings_config_path` {#settings_config_path}

```rust
pub fn settings_config_path() -> PathBuf
```

- **Description**: 返回旧版 JSON 应用配置文件路径。
- **Source**: `config.rs:826`

- **Returns**: `PathBuf`

---

### `load_settings` {#load_settings}

```rust
pub fn load_settings() -> AppSettings
```

- **Description**: 从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。
- **Source**: `config.rs:834`

- **Returns**: `AppSettings`

---

### `save_settings` {#save_settings}

```rust
pub fn save_settings(settings: &AppSettings)
```

- **Description**: 将应用设置序列化写入 JSON 文件。
- **Source**: `config.rs:846`

| Parameter | Type |
| :--- | :--- |
| `settings` | `&AppSettings` |

---

### `load_ssh_hosts` {#load_ssh_hosts}

```rust
pub fn load_ssh_hosts() -> Vec<SshHostEntry>
```

- **Description**: 从旧版 JSON 文件加载 SSH 主机列表。
- **Source**: `config.rs:860`

- **Returns**: `Vec<SshHostEntry>`

---

### `format_uptime` {#format_uptime}

```rust
pub fn format_uptime(raw: &str, locale: Locale) -> String
```

- **Description**: Format Linux uptime output compactly, including values from older cached snapshots.
- **Source**: `duration.rs:13`

| Parameter | Type |
| :--- | :--- |
| `raw` | `&str` |
| `locale` | `Locale` |

- **Returns**: `String`

---

### `format_uptime_seconds` {#format_uptime_seconds}

```rust
pub fn format_uptime_seconds(secs_f: f64) -> String
```

- **Description**: 将 `/proc/uptime` 浮点秒数格式化为标准英文 `up X days, Y hours, Z minutes` 字符串（可继续交给 [`format_uptime`] 本地化）。
- **Source**: `duration.rs:43`

| Parameter | Type |
| :--- | :--- |
| `secs_f` | `f64` |

- **Returns**: `String`

---

### `t` {#t}

```rust
pub fn t(locale: Locale, key: &'static str) -> &'static str
```

- **Description**: 按当前语言环境 `locale` 将英文界面键翻译为对应文案。
- **Source**: `i18n.rs:22`

| Parameter | Type |
| :--- | :--- |
| `locale` | `Locale` |
| `key` | `&'static str` |

- **Returns**: `&'static str`

---

### `LocalShellProfile::from_custom` {#localshellprofile-from_custom}

```rust
pub fn from_custom(cp: &CustomLocalProfile) -> Self
```

- **Description**: 从持久化的用户自定义本地终端配置构造 `LocalShellProfile`。
- **Source**: `shells.rs:36`

| Parameter | Type |
| :--- | :--- |
| `cp` | `&CustomLocalProfile` |

- **Returns**: `Self`

---

### `detect_local_shells` {#detect_local_shells}

```rust
pub fn detect_local_shells() -> Vec<LocalShellProfile>
```

- **Description**: 自动扫描本机可用的本地 Shell（PowerShell 7 / Windows PowerShell / CMD / Git Bash / WSL / Zsh / Bash）。
- **Source**: `shells.rs:117`

- **Returns**: `Vec<LocalShellProfile>`

---

### `install_panic_hook` {#install_panic_hook}

```rust
pub fn install_panic_hook(log_file_name: &'static str)
```

- **Description**: 安装全局 Panic 崩溃日志钩子，将回溯信息追加写入 `~/.airtermis/<log_file_name>`。
- **Source**: `startup.rs:6`

| Parameter | Type |
| :--- | :--- |
| `log_file_name` | `&'static str` |

---

### `activate_existing_instance` {#activate_existing_instance}

```rust
pub fn activate_existing_instance( mutex_name: &str, exact_window_title: &str, ) -> Option<InstanceGuard>
```

- **Description**: 尝试获取命名单实例锁；若同名实例已运行，则按**精确窗口标题**将其恢复并置前，返回 `None`。
- **Source**: `startup.rs:40`

| Parameter | Type |
| :--- | :--- |
| `ex_name` | `&str` |
| `exact_window_title` | `&str` |

- **Returns**: `Option<InstanceGuard>`

---

### `activate_existing_instance` {#activate_existing_instance-2}

```rust
pub fn activate_existing_instance( _mutex_name: &str, _exact_window_title: &str, ) -> Option<InstanceGuard>
```

- **Source**: `startup.rs:101`

| Parameter | Type |
| :--- | :--- |
| `_mutex_name` | `&str` |
| `_exact_window_title` | `&str` |

- **Returns**: `Option<InstanceGuard>`

---

### `RgbColor::hex` {#rgbcolor-hex}

```rust
pub const fn hex(hex: u32) -> Self
```

- **Description**: 从 24 位十六进制 RGB 整数（如 `0x07111f`）构造 `RgbColor`。
- **Source**: `theme.rs:47`

| Parameter | Type |
| :--- | :--- |
| `hex` | `u32` |

- **Returns**: `Self`

---

### `RgbColor::to_u32` {#rgbcolor-to_u32}

```rust
pub const fn to_u32(self) -> u32
```

- **Description**: 将 `RgbColor` 转换为 24 位 `0xRRGGBB` 整数。
- **Source**: `theme.rs:59`

- **Returns**: `u32`

---

### `all_themes` {#all_themes}

```rust
pub fn all_themes() -> &'static [AppTheme]
```

- **Description**: 返回全部 15 套内置应用主题（11 套深色 + 4 套浅色）。
- **Source**: `theme.rs:299`

- **Returns**: `&'static [AppTheme]`

---

### `theme_by_id` {#theme_by_id}

```rust
pub fn theme_by_id(id: ThemeId) -> &'static AppTheme
```

- **Description**: 按 `ThemeId` 查找对应的内置 `AppTheme` 配置。
- **Source**: `theme.rs:310`

| Parameter | Type |
| :--- | :--- |
| `id` | `ThemeId` |

- **Returns**: `&'static AppTheme`

---

### `CustomTerminalTheme::to_palette` {#customterminaltheme-to_palette}

```rust
pub fn to_palette(&self) -> TerminalPalette
```

- **Description**: 将用户自定义的 20 色终端主题配置解析为运行时 `TerminalPalette`。
- **Source**: `theme.rs:401`

- **Returns**: `TerminalPalette`

---

### `builtin_terminal_themes` {#builtin_terminal_themes}

```rust
pub fn builtin_terminal_themes() -> &'static [BuiltinTerminalTheme]
```

- **Description**: 返回全部 7 套内置终端 ANSI 主题（Default / Dracula / Monokai 等）。
- **Source**: `theme.rs:563`

- **Returns**: `&'static [BuiltinTerminalTheme]`

---

### `resolve_terminal_palette` {#resolve_terminal_palette}

```rust
pub fn resolve_terminal_palette( terminal_theme_id: &str, custom_themes: &[CustomTerminalTheme], ) -> TerminalPalette
```

- **Description**: 按终端主题 ID 解析最终生效的 `TerminalPalette`（优先匹配内置，其次自定义主题）。
- **Source**: `theme.rs:575`

| Parameter | Type |
| :--- | :--- |
| `erminal_theme_id` | `&str` |
| `custom_themes` | `&[CustomTerminalTheme]` |

- **Returns**: `TerminalPalette`

---
