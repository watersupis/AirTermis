# MCP 接口、跨进程交接与 CLI 参数参考

AirTermis 内部界面与后台任务通过 GPUI Entity 与三套隔离的 Tokio 运行时异步协作；跨进程 SFTP 页签拆出/移回通过本地原子交接队列完成；对外自动化集成通过**原生 HTTP MCP 协议**与三款可执行程序的 **CLI 参数**提供。

## 1. 原生 HTTP MCP 服务（`crates/mcp/src/lib.rs`）

- **端点**：`POST http://<host>:<port>/mcp` 与 `GET /health`（默认 `127.0.0.1:17891`，开启局域网/WSL 访问后为 `0.0.0.0:17891`）。
- **鉴权安全**：
  - 使用常量时间比对校验 `Authorization: Bearer <token>`。
  - 当绑定地址为非回环地址（如 `0.0.0.0`）时，**强制要求配置非空 Token**，空令牌请求一律返回 `401 Unauthorized`。
- **启动门控与运行时隔离**：运行于专属 `airtermis-mcp` Tokio Runtime，无 GPUI 与终端引擎依赖；桌面端与 `airtermis --mcp-only` 启动前均校验 `mcp` 插件已启用且具备 `mcp_server` 能力与 `network_listen` 权限。
- **指令拒绝列表与脱敏**：`exec_command` 与 `exec_local_command` 均经过 `denied_commands` 检查（不区分大小写且规整连续空白，防止多空格绕过）；所有远程报错均经 `sanitize_host_error` 脱敏，不暴露 IP、端口、用户名与私钥路径。
- **暴露工具（受设置页细粒度权限开关控制）**：
  - `list_hosts`：仅列出主机 `id`、别名 `name` 与分组 `group`（**绝不暴露 IP、端口、用户名、密码与私钥**）。
  - `exec_command`：按 `hostId` / `hostName` 在远程主机执行命令，支持 `timeoutSecs`（超时明确返回错误，绝不静默返回 `exitCode = 0`；需 `allow_remote_exec`）。
  - `list_local_shells` / `exec_local_command`：探测并执行本机/WSL 命令，支持指定 `shellId`（如 `pwsh` / `powershell` / `cmd` / `wsl:<distro>` / `bash`）与 `cwd`；Windows 未指定 `shellId` 时自动按可用 Shell 回退（需 `allow_local_exec`）。
  - `list_files` / `read_remote_file` / `download_file`：远程 SFTP 浏览、文本读取（受 16 MiB 内存读取上限保护）与流式分块下载（需 `allow_file_read`）。
  - `write_remote_file` / `upload_file`：远程 SFTP 写入与流式分块上传（需 `allow_file_write`）。
- **审计明细**：按客户端会话标识（`mcp-session-id` / `x-client-name` / `user-agent`）独立记录来源客户端，每次调用的时间、耗时、参数与结果均写入 SQLite `system_logs`。

## 2. 跨进程 SFTP 标签页交接（`crates/ui/src/workspace/handoff.rs`）

- 交接目录：`~/.airtermis/handoff/`，通过 `to-sftp-<nanos>.json` 与 `to-main-<nanos>.json`（先写 `.tmp` 再原子 `rename`）传递 `host_id`、`local_dir`、`remote_dir`。
- `airtermis`（窗口标题 `"AirTermis"`）与 `airtermis-sftp`（窗口标题 `"AirTermis SFTP"`）使用各自独立的 Windows 单实例互斥锁与精确窗口标题唤醒逻辑，互不干扰。

## 3. 三款可执行程序 CLI 参数

### 主程序 `airtermis`（`apps/airtermis/src/main.rs`）
| 参数 | 说明 |
| --- | --- |
| `--sftp-only [--host <名称或ID>]` | 以独立 SFTP 模式启动（仅显示左侧主机列表与 SFTP 页签） |
| `--mcp-only [--mcp-host <IP>] [--mcp-port <端口>]` | 在专属 `airtermis-mcp` 运行时上无头启动原生 HTTP MCP 服务 |
| `--pack-plugin <目录> [--out <路径>]` | 将包含 `plugin.json` 的目录打包为 `.hsplugin` |
| `--install-plugin <包路径>` | 安装或更新 `.hsplugin` 外置插件至 `~/.airtermis/plugins/` |
| `--uninstall-plugin <插件ID>` | 卸载指定外置插件 |

### 独立 SFTP `airtermis-sftp`（`apps/airtermis-sftp/src/main.rs`）
| 参数 | 说明 |
| --- | --- |
| `--host <名称或ID>` | 启动后自动连接并打开指定主机的双栏 SFTP |

### 独立无头 MCP `airtermis-mcp`（`apps/airtermis-mcp/src/main.rs`）
| 参数 | 说明 |
| --- | --- |
| `--host <IP>` | 覆盖监听地址（如 `127.0.0.1` 或 `0.0.0.0`） |
| `--port <端口>` | 覆盖监听端口 |
| `--token <令牌>` | 覆盖 Bearer 访问认证令牌 |
