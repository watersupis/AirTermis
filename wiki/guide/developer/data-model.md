# 数据模型与 SQLite 存储

HyperShell v0.4.0 使用 `rusqlite 0.44`（bundled SQLite）将持久化状态存储在 `~/.hypershell/hypershell.db`，由 `crates/storage/src/lib.rs` 统一管理初始化与读写。

## 核心数据表

| 数据表 | 用途 | 关键内容 |
| --- | --- | --- |
| `hosts` | 已保存的 SSH 主机 | `id`、`name`、`hostname`、`port`、`username`、`group_name`、`color`、`password`、`identity_file`、`passphrase` |
| `connection_history` | 主机与本地终端连接历史 | `host_id`、`label`、`target`、`kind`（`ssh` / `local` / `sftp`）、`connected_at` |
| `host_properties` | 主机系统属性缓存 | 连接 SSH 后自动采集并缓存 OS、内核、CPU、内存、磁盘、运行时间（Uptime）与 SSH 协商算法，查看「属性」无需重复握手 |
| `system_logs` | 全局审计日志 | `timestamp`、`level`、`source`（`app` / `ssh` / `sftp` / `mcp` / `plugin`）、`message`、`detail`（含 MCP 调用上下文与 SFTP 删除明细） |
| `tunnels` | SSH 端口转发配置 | `id`、`host_id`、`name`、`local_host`、`local_port`、`remote_host`、`remote_port` |

## JSON 配置文件（非关系型偏好）

- `settings.json`：全局 `AppSettings`（主题、终端、SFTP、MCP、插件禁用/卸载列表、多行快捷指令、主机扩展配置 `host_extras` 与自定义本地终端 `custom_local_profiles`）。
- `sftp_bookmarks.json`：本地与远程收藏书签。
- `workspaces.json`：多会话分屏工作区预设。

## 备份与恢复

- 支持在「设置 → 备份」中一键创建 SQLite 备份至 `~/.hypershell/backups/` 并随时回滚恢复。
- SFTP 删除确认框提供「先打包下载到本地备份目录再删除」选项，并将删除文件明细写入全局系统日志。
