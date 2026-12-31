# 架构与代码地图

AirTermis v1.0.0 采用严格分层的 Cargo Workspace 架构，将核心配置/启动/Shell 探测、SQLite 加密存储、本地终端、SSH/SFTP 传输、零 GPUI 依赖的原生 MCP 服务、插件契约与 GPUI 0.3 桌面工作台清晰解耦。

## Workspace 目录总览

```text
AirTermis/
├── apps/
│   ├── airtermis/                 # 完整桌面工作台入口（CLI 参数、单实例锁、GPUI 窗口启动）
│   ├── airtermis-sftp/            # 独立 SFTP 文件管理器入口（airtermis-ui default-features = false）
│   └── airtermis-mcp/             # 独立无界面 MCP 服务端入口（零 GPUI / 零终端引擎依赖）
├── crates/
│   ├── core/                     # AppSettings / SftpSettings / McpSettings、15 套主题、i18n、shells.rs、startup.rs
│   ├── storage/                  # SQLite WAL 持久化、enc:v1 本地凭据加密、一次性迁移与日志容量自动裁剪
│   ├── terminal/                 # portable-pty 伪终端、alacritty_terminal 0.26、EntityInputHandler IME
│   ├── ssh/                      # russh 0.66 SSH2（TOFU known_hosts）、独立 SFTP Runtime 与流式连接池、隧道、主机探测
│   ├── mcp/                      # Axum 原生 HTTP MCP 服务（独立 airtermis-mcp Runtime、Bearer 鉴权、拒绝列表与审计）
│   ├── plugin-api/               # 零重依赖（仅 serde）插件契约：PluginDescriptor / Permission / Capability / Slot
│   ├── plugins/                  # 纯插件注册表与 .hsplugin 打包/批量安装/卸载/权限执行网关（不反向耦合 MCP/SSH）
│   ├── ui-kit/                   # 零业务通用 GPUI 基础控件库（图标、TextInput、CodeEditor、滚动条、提示）
│   └── ui/                       # 模块化 GPUI 0.3 界面（workspace、sftp_panel、sftp_ops、modals、panels、right_sidebar）
├── plugins/
│   ├── builtin/                  # 纯清单声明：sftp (0.1.3)、tunnels (0.1.2)、mcp (0.1.1)
│   └── external/                 # host-monitor (0.1.3)、process-manager (0.1.4)、docker-manager (0.1.4)
├── scripts/                      # gen_api_docs.py、gen_releases_wiki.py、gen_release_notes.py
└── wiki/                         # VitePress 中英文文档站与自动生成的 Javadoc 风格 API 参考
```

## 核心子系统设计

### 1. 三套独立 Tokio 运行时与零 GPUI MCP 边界
- **`airtermis-ssh` Runtime**（`crates/ssh/src/lib.rs`）：承载交互式 SSH 终端会话、端口转发隧道与远程命令执行。
- **`airtermis-sftp` Runtime**（`crates/ssh/src/lib.rs` + `spawn_sftp`）：专职 SFTP 目录列表、流式分块上传/下载、压缩/解压与删前备份，通过 `SftpTask` 纯异步桥接至 GPUI `cx.spawn`，避免大文件传输阻塞交互终端。
- **`airtermis-mcp` Runtime**（`crates/mcp/src/lib.rs`，2 工作线程）：承载 Axum HTTP/JSON-RPC MCP 服务；因 `LocalShellProfile` 与 `detect_local_shells()` 已下沉至 `crates/core/src/shells.rs`，`airtermis-mcp` 彻底移除了对 `airtermis-terminal` 与 `gpui` 的依赖。

### 2. GPUI 0.3 工作区、通用控件与跨进程交接（`crates/ui-kit/`、`crates/ui/`）
- **标签与分屏**：`WorkspaceTab` + 递归 `SplitNode`；支持横向平滑平移、持久化布局比例与跨进程 SFTP 页签交接（`workspace/handoff.rs` 配合 Windows 置顶圆角拖拽浮窗及精确窗口标题唤醒）。
- **原生 IME 与大文件编辑**：`TextInput`、`NativeTerminalView` 与 EditPlus 风格 `CodeEditor` 均实现 GPUI `EntityInputHandler`；`CodeEditor` 在超过 400 行时自动启用视口行虚拟化。
- **公共启动支撑**：`crates/core/src/startup.rs` 统一提供崩溃日志钩子与 Windows 精确标题单实例互斥锁，由三个 `apps/*` 二进制共同复用。

### 3. 零耦合插件与槽位架构（`crates/plugin-api/`、`crates/plugins/`）
- `crates/ui` 无条件复用 `crates/plugin-api`（仅依赖 `serde`），内置插件 crate 仅保留纯 `plugin.json` 清单声明，彻底解除 `crates/plugins` 对 `airtermis-mcp` / `airtermis-ssh` 的反向重依赖。
- 宿主通过 `has_capability`、`plugin_has_permission` 与 `slot_contributions` 动态装配界面，并维护 `ssh` → 下游插件的依赖级联与实时后台服务停机。

### 4. 安全 SSH / SFTP 与加密存储（`crates/ssh/`、`crates/storage/`）
- **SSH 安全**：`connect_and_auth_with_handler` 统一承载交互终端、命令执行、主机属性采集与 SFTP 认证，内置 `~/.airtermis/known_hosts.json` TOFU SHA-256 指纹校验、强制超时错误返回与全链路主机别名脱敏。
- **SFTP 连接池与流式传输**：连接池 Key 包含 `host.id` 与凭据摘要，仅对明确的协议状态错误（`Permission denied`、`No such file` 等）保留连接，底层断连即时驱逐重建；内存读取受 16 MiB 上限保护，上传/下载全程 256 KB 恒定内存流式分块，远程备份/恢复使用 `umask 077 && mktemp -d` 私有临时目录。
- **加密持久化**：SQLite `hosts` 表凭据经 `.vault.key` 加密为 `enc:v1` 密文落盘，自动备份循环仅在主进程执行以避免双进程数据库锁竞争。
