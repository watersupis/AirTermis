# 数据模型与 SQLite 存储

AirTermis v1.0.0 使用 `rusqlite 0.44`（bundled SQLite，WAL 模式）将持久化状态存储在 `~/.airtermis/airtermis.db`，由 `crates/storage/src/lib.rs` 统一管理建表、加密读写、一次性迁移与容量裁剪。

## 核心数据表

| 数据表 | 用途 | 关键内容与治理策略 |
| --- | --- | --- |
| `settings` | 全局配置与迁移标记 | `key = 'app_settings'` 存储 `AppSettings` JSON；`key = 'electron_migrated_v1'` 保证旧版 Electron 库仅在首次空库时单次迁移，绝不反复覆盖用户改动 |
| `hosts` | 已保存的 SSH 主机 | `id`、`name`、`hostname`、`port`、`username`、`group_name`、`color`、`password`（`enc:v1` 加密）、`identity_file`、`passphrase`（`enc:v1` 加密） |
| `connection_history` | 主机与本地终端连接历史 | `host_id`、`host_name`、`target`、`kind`（`ssh` / `local` / `sftp`）、`connected_at`；写入时自动保留最新 **2,000 条** |
| `host_properties` | 主机系统属性缓存 | 连接 SSH 后自动采集并缓存 OS、内核、CPU、内存、运行时间（Uptime）与主机密钥/算法套件 |
| `system_logs` | 全局审计日志 | `timestamp`、`level`、`source`（`app` / `ssh` / `sftp` / `mcp` / `plugin`）、`message`、`detail`；写入时自动保留最新 **5,000 条** |
| `tunnels` | SSH 端口转发配置 | `id`、`host_id`、`name`、`local_host`、`local_port`、`remote_host`、`remote_port` |

## 凭据落盘加密（`enc:v1`）

- 首次写入非空 `password` 或 `passphrase` 时，存储层在 `~/.airtermis/.vault.key` 自动生成 256 位本地随机主密钥（Unix 权限 `0600`），并使用 `SHA-256-CTR + 128-bit Keyed MAC` 将凭据封装为 `enc:v1:<nonce_hex>:<cipher_hex>:<mac_hex>`。
- 读取时若遇到历史遗留明文记录会自动透明兼容返回，下一次更新主机时平滑升级为密文。

## 辅助本地状态文件

- `known_hosts.json`：SSH 服务端公钥 TOFU SHA-256 指纹表（`host:port` → `algorithm SHA256:...`）。
- `sftp_bookmarks.json`：本地与远程收藏书签。
- `workspaces.json`：多会话分屏工作区预设。
- `handoff/`：主程序与独立 `airtermis-sftp` 跨进程传递标签页状态的原子 JSON 文件队列（消费后立即删除）。
- `settings.json` / `hosts.json`：仅作旧版本初次升级时的单次导入源，当前运行时读写均以 SQLite `airtermis.db` 为准。

## 备份与恢复

- 支持在「设置 → 备份」中一键热备 SQLite 至 `~/.airtermis/backups/` 并随时回滚恢复。
- 主进程支持按配置间隔（1/6/12/24/72 小时）定时自动热备，自动滚动保留最新 **5 份** `airtermis-auto-backup-*.db`，绝不误删用户手动备份（独立 `airtermis-sftp` 进程不启动定时备份，避免并发争抢）。
- SFTP 删除确认框提供「先打包下载到本地备份目录再删除」选项，并将删除文件明细写入全局系统日志。
