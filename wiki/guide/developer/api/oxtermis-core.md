# `oxtermis-core` API 参考

> 路径：`crates/core` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/core/src/config.rs` | 731 | 应用与主机持久化配置结构（`AppSettings`、`SshHostEntry`、`SftpSettings`、`McpSettings` 等）及 `~/.oxtermis` 配置目录解析。 |
| `crates/core/src/duration.rs` | 47 | 时长解析与格式化辅助工具。 |
| `crates/core/src/i18n.rs` | 91 | 中英文国际化词典与 `Locale` / `t()` 翻译辅助函数。 |
| `crates/core/src/lib.rs` | 19 | OxTermis 核心基础库：配置模型、国际化词典、应用/终端主题调色板与公共类型导出。 |
| `crates/core/src/theme.rs` | 531 | 15 套内置应用主题（11 深色 + 4 浅色）、7 套内置终端 ANSI 调色板及 20 色自定义终端主题解析。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`SshHostEntry`** | `config.rs:10` | — |
| `struct` | **`TunnelProfile`** | `config.rs:57` | — |
| `struct` | **`SystemLogEntry`** | `config.rs:68` | — |
| `struct` | **`McpSettings`** | `config.rs:78` | — |
| `struct` | **`FileTypeMapping`** | `config.rs:161` | — |
| `struct` | **`SftpSettings`** | `config.rs:205` | — |
| `struct` | **`HostExtraConfig`** | `config.rs:300` | — |
| `struct` | **`QuickCommandSnippet`** | `config.rs:320` | — |
| `struct` | **`CustomLocalProfile`** | `config.rs:335` | — |
| `struct` | **`SavedSessionTab`** | `config.rs:446` | — |
| `struct` | **`AppSettings`** | `config.rs:453` | — |
| `enum` | **`Locale`** | `i18n.rs:6` | — |
| `enum` | **`ThemeId`** | `theme.rs:7` | — |
| `enum` | **`ThemeVariant`** | `theme.rs:28` | — |
| `struct` | **`RgbColor`** | `theme.rs:34` | — |
| `struct` | **`TerminalPalette`** | `theme.rs:62` | — |
| `struct` | **`AppTheme`** | `theme.rs:72` | — |
| `struct` | **`BuiltinTerminalTheme`** | `theme.rs:285` | — |
| `struct` | **`CustomTerminalTheme`** | `theme.rs:292` | — |

## 字段与枚举变体（Field / Variant Summary）

### `struct SshHostEntry`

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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `i64` |
| `timestamp` | `String` |
| `level` | `String` |
| `source` | `String` |
| `message` | `String` |
| `detail` | `Option<String>` |

### `struct McpSettings`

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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `extension` | `String` |
| `label_zh` | `String` |
| `label_en` | `String` |
| `label` | `String` |

### `struct SftpSettings`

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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `kind` | `String` |
| `target_id` | `String` |
| `label` | `String` |

### `struct AppSettings`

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
| `sftp_chunk_threads` | `u8` |
| `sftp` | `SftpSettings` |
| `mcp` | `McpSettings` |
| `disabled_plugins` | `Vec<String>` |
| `uninstalled_plugins` | `Vec<String>` |
| `hidden_local_shells` | `Vec<String>` |
| `saved_sessions` | `Vec<SavedSessionTab>` |
| `host_extras` | `std::collections::HashMap<String` |
| `host_tags_catalog` | `Vec<String>` |
| `custom_local_profiles` | `Vec<CustomLocalProfile>` |
| `quick_snippets` | `Option<Vec<QuickCommandSnippet>>` |
| `auto_backup_enabled` | `bool` |
| `auto_backup_interval_hours` | `u32` |

### `enum Locale`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `ZhCn` | `variant` |
| `En` | `variant` |

### `enum ThemeId`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `OxTermisDark` | `variant` |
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
| `OxTermisLight` | `variant` |
| `Latte` | `variant` |
| `RosePineDawn` | `variant` |
| `GruvboxLight` | `variant` |

### `enum ThemeVariant`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `Dark` | `variant` |
| `Light` | `variant` |

### `struct TerminalPalette`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `background` | `RgbColor` |
| `foreground` | `RgbColor` |
| `cursor` | `RgbColor` |
| `cursor_accent` | `RgbColor` |
| `selection_bg` | `RgbColor` |
| `ansi` | `[RgbColor; 16]` |

### `struct AppTheme`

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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `&'static str` |
| `label` | `&'static str` |
| `palette` | `TerminalPalette` |

### `struct CustomTerminalTheme`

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
| `SftpSettings` | [`resolved_backup_dir`](#sftpsettings-resolved_backup_dir) | `PathBuf` | 解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.oxtermis/backups`）。 |
| *模块函数* | [`resolve_file_type_label`](#resolve_file_type_label) | `String` | 根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。 |
| *模块函数* | [`config_dir`](#config_dir) | `PathBuf` | 获取 OxTermis 配置与数据根目录（`~/.oxtermis`，首次自动从旧目录迁移）。 |
| *模块函数* | [`db_path`](#db_path) | `PathBuf` | 返回默认 SQLite 数据库文件路径（`~/.oxtermis/oxtermis.db`）。 |
| *模块函数* | [`hosts_config_path`](#hosts_config_path) | `PathBuf` | 返回旧版 JSON 主机配置文件路径。 |
| *模块函数* | [`settings_config_path`](#settings_config_path) | `PathBuf` | 返回旧版 JSON 应用配置文件路径。 |
| *模块函数* | [`load_settings`](#load_settings) | `AppSettings` | 从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。 |
| *模块函数* | [`save_settings`](#save_settings) | `()` | 将应用设置序列化写入 JSON 文件。 |
| *模块函数* | [`load_ssh_hosts`](#load_ssh_hosts) | `Vec<SshHostEntry>` | 从旧版 JSON 文件加载 SSH 主机列表。 |
| *模块函数* | [`format_uptime`](#format_uptime) | `String` | Format Linux uptime output compactly, including values from older cached snapshots. |
| *模块函数* | [`t`](#t) | `&'static str` | 按当前语言环境 `locale` 将英文界面键翻译为对应文案。 |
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
- **源码**：`config.rs:103`

- **返回值**：`Vec<String>`

---

### `FileTypeMapping::display_label` {#filetypemapping-display_label}

```rust
pub fn display_label(&self, locale: Locale) -> &str
```

- **作用**：返回 SSH 主机的展示标签（优先使用自定义名称，否则回退为 `username@hostname`）。
- **源码**：`config.rs:180`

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
- **源码**：`config.rs:238`

- **返回值**：`Vec<FileTypeMapping>`

---

### `SftpSettings::resolved_backup_dir` {#sftpsettings-resolved_backup_dir}

```rust
pub fn resolved_backup_dir(&self) -> PathBuf
```

- **作用**：解析 SFTP 删前备份目录的最终绝对路径（留空时回退到 `~/.oxtermis/backups`）。
- **源码**：`config.rs:358`

- **返回值**：`PathBuf`

---

### `resolve_file_type_label` {#resolve_file_type_label}

```rust
pub fn resolve_file_type_label( name: &str, is_dir: bool, locale: Locale, mappings: &[FileTypeMapping], ) -> String
```

- **作用**：根据文件名与语言环境解析对应的文件类型描述文本（支持自定义类型映射）。
- **源码**：`config.rs:388`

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

- **作用**：获取 OxTermis 配置与数据根目录（`~/.oxtermis`，首次自动从旧目录迁移）。
- **源码**：`config.rs:612`

- **返回值**：`PathBuf`

---

### `db_path` {#db_path}

```rust
pub fn db_path() -> PathBuf
```

- **作用**：返回默认 SQLite 数据库文件路径（`~/.oxtermis/oxtermis.db`）。
- **源码**：`config.rs:647`

- **返回值**：`PathBuf`

---

### `hosts_config_path` {#hosts_config_path}

```rust
pub fn hosts_config_path() -> PathBuf
```

- **作用**：返回旧版 JSON 主机配置文件路径。
- **源码**：`config.rs:655`

- **返回值**：`PathBuf`

---

### `settings_config_path` {#settings_config_path}

```rust
pub fn settings_config_path() -> PathBuf
```

- **作用**：返回旧版 JSON 应用配置文件路径。
- **源码**：`config.rs:663`

- **返回值**：`PathBuf`

---

### `load_settings` {#load_settings}

```rust
pub fn load_settings() -> AppSettings
```

- **作用**：从旧版 JSON 文件加载应用设置（缺失时返回默认设置）。
- **源码**：`config.rs:671`

- **返回值**：`AppSettings`

---

### `save_settings` {#save_settings}

```rust
pub fn save_settings(settings: &AppSettings)
```

- **作用**：将应用设置序列化写入 JSON 文件。
- **源码**：`config.rs:683`

| 参数 | 类型 |
| :--- | :--- |
| `settings` | `&AppSettings` |

---

### `load_ssh_hosts` {#load_ssh_hosts}

```rust
pub fn load_ssh_hosts() -> Vec<SshHostEntry>
```

- **作用**：从旧版 JSON 文件加载 SSH 主机列表。
- **源码**：`config.rs:697`

- **返回值**：`Vec<SshHostEntry>`

---

### `format_uptime` {#format_uptime}

```rust
pub fn format_uptime(raw: &str, locale: Locale) -> String
```

- **作用**：Format Linux uptime output compactly, including values from older cached snapshots.
- **源码**：`duration.rs:6`

| 参数 | 类型 |
| :--- | :--- |
| `raw` | `&str` |
| `locale` | `Locale` |

- **返回值**：`String`

---

### `t` {#t}

```rust
pub fn t(locale: Locale, key: &'static str) -> &'static str
```

- **作用**：按当前语言环境 `locale` 将英文界面键翻译为对应文案。
- **源码**：`i18n.rs:21`

| 参数 | 类型 |
| :--- | :--- |
| `locale` | `Locale` |
| `key` | `&'static str` |

- **返回值**：`&'static str`

---

### `RgbColor::hex` {#rgbcolor-hex}

```rust
pub const fn hex(hex: u32) -> Self
```

- **作用**：从 24 位十六进制 RGB 整数（如 `0x07111f`）构造 `RgbColor`。
- **源码**：`theme.rs:44`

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
- **源码**：`theme.rs:56`

- **返回值**：`u32`

---

### `all_themes` {#all_themes}

```rust
pub fn all_themes() -> &'static [AppTheme]
```

- **作用**：返回全部 15 套内置应用主题（11 套深色 + 4 套浅色）。
- **源码**：`theme.rs:269`

- **返回值**：`&'static [AppTheme]`

---

### `theme_by_id` {#theme_by_id}

```rust
pub fn theme_by_id(id: ThemeId) -> &'static AppTheme
```

- **作用**：按 `ThemeId` 查找对应的内置 `AppTheme` 配置。
- **源码**：`theme.rs:280`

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
- **源码**：`theme.rs:343`

- **返回值**：`TerminalPalette`

---

### `builtin_terminal_themes` {#builtin_terminal_themes}

```rust
pub fn builtin_terminal_themes() -> &'static [BuiltinTerminalTheme]
```

- **作用**：返回全部 7 套内置终端 ANSI 主题（Default / Dracula / Monokai 等）。
- **源码**：`theme.rs:505`

- **返回值**：`&'static [BuiltinTerminalTheme]`

---

### `resolve_terminal_palette` {#resolve_terminal_palette}

```rust
pub fn resolve_terminal_palette( terminal_theme_id: &str, custom_themes: &[CustomTerminalTheme], ) -> TerminalPalette
```

- **作用**：按终端主题 ID 解析最终生效的 `TerminalPalette`（优先匹配内置，其次自定义主题）。
- **源码**：`theme.rs:517`

| 参数 | 类型 |
| :--- | :--- |
| `erminal_theme_id` | `&str` |
| `custom_themes` | `&[CustomTerminalTheme]` |

- **返回值**：`TerminalPalette`

---
