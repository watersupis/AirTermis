# 配置与数据目录

AirTermis v1.0.0 将所有本地配置、加密数据库、主机指纹、书签、工作区与外置插件统一存放在用户主目录下的 `~/.airtermis/`（首次启动自动检测并平滑迁移旧版 `~/.hypershell` 目录及数据库）。

## 目录结构

```text
~/.airtermis/
├── airtermis.db          # SQLite WAL 数据库（AppSettings、加密主机凭据、连接历史、属性缓存、审计日志、隧道）
├── .vault.key           # 本地 256 位凭据加密主密钥（Unix 0600 权限）
├── known_hosts.json     # SSH 服务端公钥 TOFU SHA-256 指纹库
├── sftp_bookmarks.json  # SFTP 本地与远程收藏书签
├── workspaces.json      # 已保存的多会话分屏工作区预设
├── handoff/             # 跨进程 SFTP 标签页拆出/移回临时交接队列
├── plugins/             # 用户安装或新建的外置 .hsplugin 解压目录（<plugin-id>/plugin.json）
├── packages/            # 应用内打包生成的 .hsplugin 归档输出目录
├── backups/             # SQLite 手动/自动备份（自动备份最多保留 5 份）与 SFTP 删除前备份包
├── transcripts/         # 终端文本记录文件
└── recordings/          # 终端会话录制文件
```

## `AppSettings` 关键字段（`crates/core/src/config.rs`）

- **外观与终端**：`theme`、`preferred_dark_theme`、`preferred_light_theme`、`locale`、`font_size`、`font_family`、`line_height`、`cursor_blink`、`terminal_auto_highlight`、`scrollback_lines`、`copy_on_select`、`auto_record_sessions`、`idle_disconnect_minutes`、`show_running_program_in_tab`、`sync_terminal_theme`、`terminal_theme`、`custom_terminal_themes`。
- **界面布局持久化**：`sidebar_width`、`right_sidebar_width`、`sftp_split_ratio`、`sftp_drawer_height`。
- **自动备份**：`auto_backup_enabled`、`auto_backup_interval_hours`。
- **SFTP 配置（`sftp` 与关联项）**：`default_local_dir`、`default_remote_dir`、`max_concurrent_transfers`、`enable_resume`、`verify_upload_sha256`、`sha256_helper_path`、`chunk_size_kb`、`backup_dir`、`file_type_mappings`（中英双语 `label_zh` / `label_en`）、`sftp_keepalive_secs`、`sftp_show_hidden`、`sftp_allow_multiple`、`sftp_auto_hide_transfers`。
- **MCP 配置（`mcp`）**：`enabled`、`host`（默认 `127.0.0.1`，可选 `0.0.0.0`）、`port`（默认 `17891`）、`token`、`allow_local_exec`、`allow_remote_exec`、`allow_file_read`、`allow_file_write`、`timeout_secs`、`denied_commands`（指令拒绝规则列表）。
- **主机与本地终端扩展**：`host_extras`（按主机保存 `keepalive_secs`、`env_vars`、`auto_reconnect`、`detect_tmux`、`show_running_cmd`、`tags`）、`custom_local_profiles`（保存可执行文件、参数、`starting_dir`、`env_vars`、颜色与图标）。
- **插件与快捷指令**：`disabled_plugins`、`uninstalled_plugins`、`hidden_local_shells`、`quick_snippets`。

> **兼容性约定**：在 `AppSettings` 中新增字段时必须添加 `#[serde(default)]`，确保老版本 SQLite `app_settings` 记录可无损反序列化。
