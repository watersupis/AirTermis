# 配置与数据目录

HyperShell v0.4.0 将所有本地配置、数据库、书签、工作区与外置插件统一存放在用户主目录下的 `~/.hypershell/`（为保持存量配置向后兼容，目录名保持稳定）。

## 目录结构

```text
~/.hypershell/
├── hypershell.db          # SQLite 数据库（主机、连接历史、主机系统属性缓存、系统审计日志、隧道）
├── settings.json          # AppSettings JSON（主题、终端、SFTP、MCP、插件启停/卸载列表、多行快捷指令）
├── sftp_bookmarks.json    # SFTP 本地与远程收藏书签
├── workspaces.json        # 已保存的多会话分屏工作区预设
├── plugins/               # 用户安装或新建的外置 .hsplugin 解压目录（<plugin-id>/plugin.json）
├── packages/              # 应用内打包生成的 .hsplugin 归档输出目录
├── backups/               # 数据库备份与 SFTP 删除前自动备份压缩包
├── transcripts/           # 终端文本记录文件
└── recordings/            # 终端会话录制文件
```

## `AppSettings` 关键字段（`crates/core/src/config.rs`）

- **外观与终端**：`theme`、`preferred_dark_theme`、`preferred_light_theme`、`locale`、`font_size`、`font_family`、`line_height`、`cursor_blink`、`scrollback_lines`、`copy_on_select`、`sync_terminal_theme`。
- **SFTP 配置（`sftp`）**：`default_local_dir`、`default_remote_dir`、`max_concurrent_transfers`、`enable_resume`、`chunk_size_kb`、`backup_dir`、`file_type_mappings`（支持中英文双语 `label_zh` / `label_en`）。
- **MCP 配置（`mcp`）**：`enabled`、`host`（默认 `127.0.0.1`，可选 `0.0.0.0`）、`port`（默认 `17891`）、`token`、`allow_local_exec`、`allow_remote_exec`、`allow_file_read`、`allow_file_write`、`timeout_secs`。
- **插件与快捷指令**：
  - `disabled_plugins: Vec<String>`：已禁用的内置/外置插件 ID 列表。
  - `uninstalled_plugins: Vec<String>`：已卸载的外置插件 ID 列表。
  - `quick_snippets: Option<Vec<QuickCommandSnippet>>`：用户自定义多行快捷指令列表（`\n` 分隔多行）。

> **兼容性约定**：在 `AppSettings` 中新增字段时必须添加 `#[serde(default)]`，确保老版本 `settings.json` 可无损反序列化。
