# 架构与代码地图

HyperShell v0.4.0 采用标准 Cargo Workspace 分层架构，将核心配置、SQLite 存储、本地终端、SSH/SFTP 传输、原生 MCP 服务、插件接口与 GPUI 0.3 桌面工作台清晰解耦。

## Workspace 目录总览

```text
HyperShell/
├── apps/
│   └── hypershell/               # 桌面可执行入口（CLI 参数、窗口启动、Windows 图标与无黑窗配置）
├── crates/
│   ├── core/                     # AppSettings / SftpSettings / McpSettings、15 套主题、中英 i18n
│   ├── storage/                  # SQLite 持久化（hosts、connection_history、host_properties、system_logs、tunnels）
│   ├── terminal/                 # portable-pty 本地/WSL 终端探测、alacritty_terminal 0.26、EntityInputHandler IME
│   ├── ssh/                      # russh 0.66 SSH 会话、russh-sftp 4.0 持久连接池、断点续传、主机属性采集、隧道
│   ├── mcp/                      # Axum 原生 HTTP MCP 服务（Bearer 鉴权 + 全链路审计日志）
│   ├── plugin-api/               # PluginDescriptor、PluginPermission、PluginCapability、PluginSlot、HostContext
│   ├── plugins/                  # 内置/外置插件发现、.hsplugin 打包/批量安装更新/卸载、权限门控执行网关
│   └── ui/                       # GPUI 0.3 工作区、VS Code 风格页签栏、SFTP 面板、模态弹窗、右侧边栏、Toast
├── plugins/
│   ├── builtin/                  # sftp (0.1.1)、tunnels (0.1.1)、mcp (0.1.1)
│   └── external/                 # host-monitor (0.1.0)、process-manager (0.1.1)、docker-manager (0.1.1)
└── wiki/                         # VitePress 中英文文档站
```

## 核心子系统设计

### 1. GPUI 0.3 工作区与输入系统（`crates/ui/`、`crates/terminal/`）
- **标签与分屏**：`WorkspaceTab` + 递归 `SplitNode`；标签栏与 SFTP 面包屑均采用 `ScrollHandle` 横向平移（`<` / `>` 边缘自动隐藏，新建页签/进入目录自动滚动至末尾），激活标签与下方页面背景无缝联动。
- **原生 IME 与文本输入**：`TextInput` 与 `NativeTerminalView` 均实现 GPUI `EntityInputHandler`，支持原生中文输入法、`CapsLock ^ Shift` 大小写识别与基于 `ShapedLine::closest_index_for_x` 的单通道流畅拖选。

### 2. 零耦合插件与槽位架构（`crates/plugin-api/`、`crates/plugins/`）
- 所有内置与外置插件声明 `permissions`、`capabilities` 与 `contributions`（挂载至 `ActivityBar` / `TerminalToolbar` / `HostContextMenu` / `HostPropertiesAction` / `SettingsTab` / `OpsTab`）。
- 主框架 `crates/ui` 不硬编码任何具体插件 ID，统一通过 `has_capability`、`plugin_has_permission` 与 `slot_contributions` 动态装配界面。
- 所有插件采用独立 `0.1.0` 起步版本号，安装/更新/卸载/启停变更通过可关闭提示框 + 关闭「插件管理」页签时的不可关闭强制重启弹窗确保生效。

### 3. SSH 与 SFTP 持久连接池（`crates/ssh/src/sftp.rs`、`crates/ui/src/sftp_ops.rs`）
- 按主机维护可复用的 `russh-sftp 4.0` 会话池；协议层错误（`Permission denied`、`No such file`、`Failure`）绝不驱逐健康连接。
- 统一传输/冲突管线覆盖上传、下载、本地复制/移动、远程复制/移动；支持本地 WSL 目录（`\\wsl.localhost\<distro>\`）自动探测、原地重命名（按原名估算宽度、点击空白或刷新自动保存）及全局可撤销操作日志。

### 4. 原生 MCP 服务（`crates/mcp/src/lib.rs`）
- 基于 Axum 暴露 `/mcp` HTTP 接口与 Bearer Token 鉴权，启动前经 `mcp_server` 能力与 `network_listen` 权限校验，每次工具调用的上下文与结果完整写入 SQLite 审计日志。
