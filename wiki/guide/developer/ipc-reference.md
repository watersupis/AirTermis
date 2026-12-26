# MCP 接口与 CLI 参数参考

自 v0.4.0 全面迁移至原生 Rust + GPUI 后，HyperShell 已移除旧版 Electron 多进程 IPC 通道；应用内部通过 GPUI Entity 与 Tokio 异步任务通信，对外通过**原生 HTTP MCP 协议**与**命令行参数**提供自动化与集成能力。

## 1. 原生 HTTP MCP 服务（`crates/mcp/src/lib.rs`）

- **端点**：`http://<host>:<port>/mcp`（默认 `127.0.0.1:17891`，开启局域网/WSL 访问后为 `0.0.0.0:17891`）。
- **鉴权**：每次请求必须在 HTTP Header 携带 `Authorization: Bearer <token>`。
- **启动门控**：无论桌面端后台启动还是 `--mcp-only` 无头模式，均强制校验 `mcp` 插件已启用且具备 `mcp_server` 能力与 `network_listen` 权限。
- **暴露工具（受设置页细粒度权限开关控制）**：
  - `list_hosts`：列出已保存的 SSH 主机别名与分组（**不暴露密码与私钥**）。
  - `exec_command`：按 `hostId` / `hostName` 在远程主机执行命令（需 `allow_remote_exec`）。
  - `list_local_shells` / `exec_local_command`：探测并执行本机/WSL 命令（需 `allow_local_exec`）。
  - `list_files` / `read_remote_file` / `download_file`：远程 SFTP 读取与下载（需 `allow_file_read`）。
  - `write_remote_file` / `upload_file`：远程 SFTP 写入与上传（需 `allow_file_write`）。
- **审计明细**：每次 MCP 调用均将时间戳、客户端来源、工具名、参数上下文与返回结果写入 SQLite `system_logs`。

## 2. 桌面与插件 CLI 参数（`apps/hypershell/src/main.rs`）

| 参数 | 说明 |
| --- | --- |
| `--sftp-only [--host <名称或ID>]` | 以独立 SFTP 模式启动（仅显示左侧主机列表与 SFTP 页签） |
| `--mcp-only [--mcp-host <IP>] [--mcp-port <端口>]` | 无头启动原生 HTTP MCP 服务 |
| `--pack-plugin <目录> [--out <路径>]` | 将包含 `plugin.json` 的目录打包为 `.hsplugin` |
| `--install-plugin <包路径>` | 安装或更新 `.hsplugin` 外置插件至 `~/.hypershell/plugins/` |
| `--uninstall-plugin <插件ID>` | 卸载指定外置插件 |
