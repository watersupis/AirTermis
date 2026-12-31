# `airtermis-core` API 参考

> 路径：`crates/core` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/core/src/config.rs` | 894 | 应用与主机持久化配置结构（`AppSettings`、`SshHostEntry`、`SftpSettings`、`McpSettings` 等）及 `~/.airtermis` 配置目录解析。 |
| `crates/core/src/duration.rs` | 80 | 时长解析与格式化辅助工具。 |
| `crates/core/src/i18n.rs` | 92 | 中英文国际化词典与 `Locale` / `t()` 翻译辅助函数。 |
| `crates/core/src/lib.rs` | 23 | AirTermis 核心基础库：配置模型、国际化词典、应用/终端主题调色板与公共类型导出。 |
| `crates/core/src/shells.rs` | 209 | 跨平台本地 Shell 环境发现（无 GUI / PTY 重依赖，供桌面端与无头 MCP 服务端共同复用）。 |
| `crates/core/src/startup.rs` | 106 | 桌面与无头进程共享的启动支撑：崩溃日志钩子与 Windows 单实例互斥锁/精确窗口置前唤醒。 |
| `crates/core/src/theme.rs` | 589 | 15 套内置应用主题（11 深色 + 4 浅色）、7 套内置终端 ANSI 调色板及 20 色自定义终端主题解析。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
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

## 字段与枚举变体（Field / Variant Summary）

### `struct SshHostEntry`

已保存的 SSH 主机连接配置条目（含认证方式、分组与扩展元数据）。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `i64` |
| `timestamp` | `String` |
| `level` | `String` |
| `source` | `String` |
| `message` | `String` |
| `detail` | `Option<String>` |

### `struct McpSettings`

内置 MCP HTTP/JSON-RPC 服务配置（端口、令牌、权限与指令拒绝规则）。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `extension` | `String` |
| `label_zh` | `String` |
| `label_en` | `String` |
| `label` | `String` |

### `struct SftpSettings`

SFTP 文件管理器传输、校验、归档与默认目录配置。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `kind` | `String` |
| `target_id` | `String` |
| `label` | `String` |

### `struct AppSettings`

AirTermis 全局应用配置（主题、终端、SFTP、MCP、备份与界面布局比例）。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `ZhCn` | `variant` |
| `En` | `variant` |

### `struct LocalShellProfile`

检测到的或用户自定义的本地 Shell 环境描述（PowerShell / CMD / WSL / Bash 等）。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `String` |
| `label` | `String` |
| `program` | `String` |
| `args` | `Vec<String>` |
| `starting_dir` | `Option<String>` |
| `env_vars` | `Vec<(String` |

### `enum ThemeId`

内置应用主题标识枚举。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `Dark` | `variant` |
| `Light` | `variant` |

### `struct TerminalPalette`

终端模拟器完整 16 色 ANSI 调色板与光标/选区配色。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `background` | `RgbColor` |
| `foreground` | `RgbColor` |
| `cursor` | `RgbColor` |
| `cursor_accent` | `RgbColor` |
| `selection_bg` | `RgbColor` |
| `ansi` | `[RgbColor; 16]` |

### `struct AppTheme`

桌面工作台 UI 完整语义化主题调色板。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `&'static str` |
| `label` | `&'static str` |
| `palette` | `TerminalPalette` |

### `struct CustomTerminalTheme`

用户自定义终端配色方案定义。

| 字段 / 变体 | 类型 |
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

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| *模块函数* | [`default_mcp_denied_commands`](#default_mcp_denied_commands) | `Vec<String>` | 返回推荐的 MCP 高危与防敏感信息泄露默认拒绝规则列表。 |
| `FileTypeMapping` | [`display_label`](#filetypemapping-display_label) | `&str` | 返回 SSH 主机的展示标签（优先使用自定义名称，否则回退为 `username@hostname`）。 |
| *模块函数* | [`default_file_type_mappings`](#default_file_type_mappings) | `Vec<FileTypeMapping>` | 返回内置默认 SFTP 文件扩展名到文件类型名称的映射表。 |
| `SftpSettings` | [`resolved_backup_dir`](#sftpsettings-resolved_backup_dir) | `PathBuf` | 解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.airtermis/backups`）。 |
| *模块函数* | [`resolve_file_type_label`](#resolve_file_type_label) | `String` | 根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。 |
| *模块函数* | [`config_dir`](#config_dir) | `PathBuf` | 获取 AirTermis 配置与数据根目录（`~/.airtermis`，首次自动从旧目录迁移）。 |
| *模块函数* | [`db_path`](#db_path) | `PathBuf` | 返回默认 SQLite 数据库文件路径（`~/.airtermis/airtermis.db`）。 |
| *模块函数* | [`hosts_config_path`](#hosts_config_path) | `PathBuf` | 返回旧版 JSON 主机配置文件路径。 |
| *模块函数* | [`settings_config_path`](#settings_config_path) | `PathBuf` | 返回旧版 JSON 应用配置文件路径。 |
| *模块函数* | [`load_settings`](#load_settings) | `AppSettings` | 从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。 |
| *模块函数* | [`save_settings`](#save_settings) | `()` | 将应用设置序列化写入 JSON 文件。 |
| *模块函数* | [`load_ssh_hosts`](#load_ssh_hosts) | `Vec<SshHostEntry>` | 从旧版 JSON 文件加载 SSH 主机列表。 |
| *模块函数* | [`format_uptime`](#format_uptime) | `String` | Format Linux uptime output compactly, including values from older cached snapshots. |
| *模块函数* | [`format_uptime_seconds`](#format_uptime_seconds) | `String` | 将 `/proc/uptime` 浮点秒数格式化为标准英文 `up X days, Y hours, Z minutes` 字符串（可继续交给 [`format_uptime`] 本地化）。 |
| *模块函数* | [`t`](#t) | `&'static str` | 按当前语言环境 `locale` 将英文界面键翻译为对应文案。 |
| `LocalShellProfile` | [`from_custom`](#localshellprofile-from_custom) | `Self` | 从持久化的用户自定义本地终端配置构造 `LocalShellProfile`。 |
| *模块函数* | [`detect_local_shells`](#detect_local_shells) | `Vec<LocalShellProfile>` | 自动扫描本机可用的本地 Shell（PowerShell 7 / Windows PowerShell / CMD / Git Bash / WSL / Zsh / Bash）。 |
| *模块函数* | [`install_panic_hook`](#install_panic_hook) | `()` | 安装全局 Panic 崩溃日志钩子，将回溯信息追加写入 `~/.airtermis/<log_file_name>`。 |
| *模块函数* | [`activate_existing_instance`](#activate_existing_instance) | `Option<InstanceGuard>` | 尝试获取命名单实例锁；若同名实例已运行，则按**精确窗口标题**将其恢复并置前，返回 `None`。 |
| *模块函数* | [`activate_existing_instance`](#activate_existing_instance-2) | `Option<InstanceGuard>` | — |
| `RgbColor` | [`hex`](#rgbcolor-hex) | `Self` | 从 24 位十六进制 RGB 整数（如 `0x07111f`）构造 `RgbColor`。 |
| `RgbColor` | [`to_u32`](#rgbcolor-to_u32) | `u32` | 将 `RgbColor` 转换为 24 位 `0xRRGGBB` 整数。 |
| *模块函数* | [`all_themes`](#all_themes) | `&'static [AppTheme]` | 返回全部 15 套内置应用主题（11 套深色 + 4 套浅色）。 |
| *模块函数* | [`theme_by_id`](#theme_by_id) | `&'static AppTheme` | 按 `ThemeId` 查找对应的内置 `AppTheme` 配置。 |
| `CustomTerminalTheme` | [`to_palette`](#customterminaltheme-to_palette) | `TerminalPalette` | 将用户自定义的 20 色终端主题配置解析为运行时 `TerminalPalette`。 |
| *模块函数* | [`builtin_terminal_themes`](#builtin_terminal_themes) | `&'static [BuiltinTerminalTheme]` | 返回全部 7 套内置终端 ANSI 主题（Default / Dracula / Monokai 等）。 |
| *模块函数* | [`resolve_terminal_palette`](#resolve_terminal_palette) | `TerminalPalette` | 按终端主题 ID 解析最终生效的 `TerminalPalette`（优先匹配内置，其次自定义主题）。 |

## 方法详情（Method Detail）

### `default_mcp_denied_commands` {#default_mcp_denied_commands}

```rust
pub fn default_mcp_denied_commands() -> Vec<String>
```

- **作用**：返回推荐的 MCP 高危与防敏感信息泄露默认拒绝规则列表。
- **源码**：`config.rs:142`

- **返回值**：`Vec<String>`

---

### `FileTypeMapping::display_label` {#filetypemapping-display_label}

```rust
pub fn display_label(&self, locale: Locale) -> &str
```

- **作用**：返回 SSH 主机的展示标签（优先使用自定义名称，否则回退为 `username@hostname`）。
- **源码**：`config.rs:223`

| 参数 | 类型 |
| :--- | :--- |
| `locale` | `Locale` |

- **返回值**：`&str`

---

### `default_file_type_mappings` {#default_file_type_mappings}

```rust
pub fn default_file_type_mappings() -> Vec<FileTypeMapping>
```

- **作用**：返回内置默认 SFTP 文件扩展名到文件类型名称的映射表。
- **源码**：`config.rs:291`

- **返回值**：`Vec<FileTypeMapping>`

---

### `SftpSettings::resolved_backup_dir` {#sftpsettings-resolved_backup_dir}

```rust
pub fn resolved_backup_dir(&self) -> PathBuf
```

- **作用**：解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.airtermis/backups`）。
- **源码**：`config.rs:438`

- **返回值**：`PathBuf`

---

### `resolve_file_type_label` {#resolve_file_type_label}

```rust
pub fn resolve_file_type_label( name: &str, is_dir: bool, locale: Locale, mappings: &[FileTypeMapping], ) -> String
```

- **作用**：根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。
- **源码**：`config.rs:468`

| 参数 | 类型 |
| :--- | :--- |
| `name` | `&str` |
| `is_dir` | `bool` |
| `locale` | `Locale` |
| `appings` | `&[FileTypeMapping]` |

- **返回值**：`String`

---

### `config_dir` {#config_dir}

```rust
pub fn config_dir() -> PathBuf
```

- **作用**：获取 AirTermis 配置与数据根目录（`~/.airtermis`，首次自动从旧目录迁移）。
- **源码**：`config.rs:770`

- **返回值**：`PathBuf`

---

### `db_path` {#db_path}

```rust
pub fn db_path() -> PathBuf
```

- **作用**：返回默认 SQLite 数据库文件路径（`~/.airtermis/airtermis.db`）。
- **源码**：`config.rs:810`

- **返回值**：`PathBuf`

---

### `hosts_config_path` {#hosts_config_path}

```rust
pub fn hosts_config_path() -> PathBuf
```

- **作用**：返回旧版 JSON 主机配置文件路径。
- **源码**：`config.rs:818`

- **返回值**：`PathBuf`

---

### `settings_config_path` {#settings_config_path}

```rust
pub fn settings_config_path() -> PathBuf
```

- **作用**：返回旧版 JSON 应用配置文件路径。
- **源码**：`config.rs:826`

- **返回值**：`PathBuf`

---

### `load_settings` {#load_settings}

```rust
pub fn load_settings() -> AppSettings
```

- **作用**：从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。
- **源码**：`config.rs:834`

- **返回值**：`AppSettings`

---

### `save_settings` {#save_settings}

```rust
pub fn save_settings(settings: &AppSettings)
```

- **作用**：将应用设置序列化写入 JSON 文件。
- **源码**：`config.rs:846`

| 参数 | 类型 |
| :--- | :--- |
| `settings` | `&AppSettings` |

---

### `load_ssh_hosts` {#load_ssh_hosts}

```rust
pub fn load_ssh_hosts() -> Vec<SshHostEntry>
```

- **作用**：从旧版 JSON 文件加载 SSH 主机列表。
- **源码**：`config.rs:860`

- **返回值**：`Vec<SshHostEntry>`

---

### `format_uptime` {#format_uptime}

```rust
pub fn format_uptime(raw: &str, locale: Locale) -> String
```

- **作用**：Format Linux uptime output compactly, including values from older cached snapshots.
- **源码**：`duration.rs:13`

| 参数 | 类型 |
| :--- | :--- |
| `raw` | `&str` |
| `locale` | `Locale` |

- **返回值**：`String`

---

### `format_uptime_seconds` {#format_uptime_seconds}

```rust
pub fn format_uptime_seconds(secs_f: f64) -> String
```

- **作用**：将 `/proc/uptime` 浮点秒数格式化为标准英文 `up X days, Y hours, Z minutes` 字符串（可继续交给 [`format_uptime`] 本地化）。
- **源码**：`duration.rs:43`

| 参数 | 类型 |
| :--- | :--- |
| `secs_f` | `f64` |

- **返回值**：`String`

---

### `t` {#t}

```rust
pub fn t(locale: Locale, key: &'static str) -> &'static str
```

- **作用**：按当前语言环境 `locale` 将英文界面键翻译为对应文案。
- **源码**：`i18n.rs:22`

| 参数 | 类型 |
| :--- | :--- |
| `locale` | `Locale` |
| `key` | `&'static str` |

- **返回值**：`&'static str`

---

### `LocalShellProfile::from_custom` {#localshellprofile-from_custom}

```rust
pub fn from_custom(cp: &CustomLocalProfile) -> Self
```

- **作用**：从持久化的用户自定义本地终端配置构造 `LocalShellProfile`。
- **源码**：`shells.rs:36`

| 参数 | 类型 |
| :--- | :--- |
| `cp` | `&CustomLocalProfile` |

- **返回值**：`Self`

---

### `detect_local_shells` {#detect_local_shells}

```rust
pub fn detect_local_shells() -> Vec<LocalShellProfile>
```

- **作用**：自动扫描本机可用的本地 Shell（PowerShell 7 / Windows PowerShell / CMD / Git Bash / WSL / Zsh / Bash）。
- **源码**：`shells.rs:117`

- **返回值**：`Vec<LocalShellProfile>`

---

### `install_panic_hook` {#install_panic_hook}

```rust
pub fn install_panic_hook(log_file_name: &'static str)
```

- **作用**：安装全局 Panic 崩溃日志钩子，将回溯信息追加写入 `~/.airtermis/<log_file_name>`。
- **源码**：`startup.rs:6`

| 参数 | 类型 |
| :--- | :--- |
| `log_file_name` | `&'static str` |

---

### `activate_existing_instance` {#activate_existing_instance}

```rust
pub fn activate_existing_instance( mutex_name: &str, exact_window_title: &str, ) -> Option<InstanceGuard>
```

- **作用**：尝试获取命名单实例锁；若同名实例已运行，则按**精确窗口标题**将其恢复并置前，返回 `None`。
- **源码**：`startup.rs:40`

| 参数 | 类型 |
| :--- | :--- |
| `ex_name` | `&str` |
| `exact_window_title` | `&str` |

- **返回值**：`Option<InstanceGuard>`

---

### `activate_existing_instance` {#activate_existing_instance-2}

```rust
pub fn activate_existing_instance( _mutex_name: &str, _exact_window_title: &str, ) -> Option<InstanceGuard>
```

- **源码**：`startup.rs:101`

| 参数 | 类型 |
| :--- | :--- |
| `_mutex_name` | `&str` |
| `_exact_window_title` | `&str` |

- **返回值**：`Option<InstanceGuard>`

---

### `RgbColor::hex` {#rgbcolor-hex}

```rust
pub const fn hex(hex: u32) -> Self
```

- **作用**：从 24 位十六进制 RGB 整数（如 `0x07111f`）构造 `RgbColor`。
- **源码**：`theme.rs:47`

| 参数 | 类型 |
| :--- | :--- |
| `hex` | `u32` |

- **返回值**：`Self`

---

### `RgbColor::to_u32` {#rgbcolor-to_u32}

```rust
pub const fn to_u32(self) -> u32
```

- **作用**：将 `RgbColor` 转换为 24 位 `0xRRGGBB` 整数。
- **源码**：`theme.rs:59`

- **返回值**：`u32`

---

### `all_themes` {#all_themes}

```rust
pub fn all_themes() -> &'static [AppTheme]
```

- **作用**：返回全部 15 套内置应用主题（11 套深色 + 4 套浅色）。
- **源码**：`theme.rs:299`

- **返回值**：`&'static [AppTheme]`

---

### `theme_by_id` {#theme_by_id}

```rust
pub fn theme_by_id(id: ThemeId) -> &'static AppTheme
```

- **作用**：按 `ThemeId` 查找对应的内置 `AppTheme` 配置。
- **源码**：`theme.rs:310`

| 参数 | 类型 |
| :--- | :--- |
| `id` | `ThemeId` |

- **返回值**：`&'static AppTheme`

---

### `CustomTerminalTheme::to_palette` {#customterminaltheme-to_palette}

```rust
pub fn to_palette(&self) -> TerminalPalette
```

- **作用**：将用户自定义的 20 色终端主题配置解析为运行时 `TerminalPalette`。
- **源码**：`theme.rs:401`

- **返回值**：`TerminalPalette`

---

### `builtin_terminal_themes` {#builtin_terminal_themes}

```rust
pub fn builtin_terminal_themes() -> &'static [BuiltinTerminalTheme]
```

- **作用**：返回全部 7 套内置终端 ANSI 主题（Default / Dracula / Monokai 等）。
- **源码**：`theme.rs:563`

- **返回值**：`&'static [BuiltinTerminalTheme]`

---

### `resolve_terminal_palette` {#resolve_terminal_palette}

```rust
pub fn resolve_terminal_palette( terminal_theme_id: &str, custom_themes: &[CustomTerminalTheme], ) -> TerminalPalette
```

- **作用**：按终端主题 ID 解析最终生效的 `TerminalPalette`（优先匹配内置，其次自定义主题）。
- **源码**：`theme.rs:575`

| 参数 | 类型 |
| :--- | :--- |
| `erminal_theme_id` | `&str` |
| `custom_themes` | `&[CustomTerminalTheme]` |

- **返回值**：`TerminalPalette`

---
