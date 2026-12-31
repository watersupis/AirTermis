<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/logo-light.svg">
    <img alt="AirTermis" src="assets/logo.svg" width="420">
  </picture>
</p>

<p align="center">
  基于原生 Rust + GPUI 0.3 构建的桌面 SSH 运维工作台，支持独立 SFTP 客户端、无界面 MCP 服务与可扩展插件生态。
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="https://watersupis.github.io/AirTermis/">中文 Wiki</a> ·
  <a href="https://watersupis.github.io/AirTermis/guide/developer/api-reference">API 文档</a> ·
  <a href="https://github.com/watersupis/AirTermis/releases">下载</a>
</p>

<p align="center">
  <img alt="Version 1.0.0" src="https://img.shields.io/badge/Version-v1.0.0-f97316">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0078D4?logo=windows">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20%2F%20x64-000000?logo=apple">
  <img alt="Linux x64" src="https://img.shields.io/badge/Linux-x64-FCC624?logo=linux&logoColor=black">
  <img alt="Rust + GPUI" src="https://img.shields.io/badge/Rust-GPUI%200.3-dea584?logo=rust">
  <img alt="MIT License" src="https://img.shields.io/badge/License-MIT-green">
</p>

<p align="center">
  <img alt="AirTermis 软件预览" src="assets/preview.gif" width="840">
</p>

**AirTermis v1.0.0** 将 SSH 主机管理、本地终端（PowerShell / CMD / WSL）、双栏 SFTP 文件管理器、原生 HTTP MCP 服务与服务器实时运维工具整合在一个轻量、GPU 加速的原生桌面工作台中，基于 **Rust**、**GPUI 0.3**、**russh** 与 **alacritty_terminal** 打造。

## 核心特性

- **SSH 与本地终端**：主机分组、颜色标记、私钥/密码认证、TOFU `known_hosts` 主机指纹校验、SQLite `enc:v1` 凭据加密存储、自动重连与 `tmux` 检测、环境变量、TCP 连通探测、状态栏实时显示连接延迟（`ms`）与会话时长（`HH:MM:SS`）、OSC 动态页签标题、`Ctrl+K` 全局搜索、欢迎页内联快速连接、多标签任意分屏与会话自动录制。
- **高颜值原生终端体验**：15 套应用主题（11 深色 + 4 浅色）与 7 套内置终端 ANSI 主题严格解耦，内置 20 色自定义终端主题编辑器（含块状光标反显色 `Cursor Accent`）、客户端自动提示符与日志关键词高亮（`ERROR`/`WARN`/`OK`，不影响 `vim`/`htop`）、4 种光标形态（块状/竖线/下划线/空心块）以及完整中文 IME 输入支持。
- **双栏 SFTP 与独立软件形态**：支持双栏/仅远程切换、可编辑地址栏、初始目录、多选拖拽上传/下载/移动、统一冲突决策弹窗（替换/跳过/重命名副本）、断点续传与并发分片传输、传输后非阻塞 SHA-256 校验、远程压缩/解压、删除前自动打包备份到本地、书签管理、目录同步、可撤销操作日志，以及 EditPlus 风格独立代码编辑器（内置格式化、中文 IME、大文件行虚拟化与 2 MB 安全保护）；同时支持编译期剔除终端/MCP/插件依赖的**独立 `airtermis-sftp.exe`** 与跨进程 SFTP 页签拖出/拖回。
- **隐私优先的原生 MCP 服务**：运行于独立 `airtermis-mcp` Tokio 运行时的内置 HTTP + Bearer Token MCP 服务，并提供零图形与零终端依赖的独立无界面 **`airtermis-mcp.exe`**，让 Claude Code、Codex、Antigravity 仅通过主机别名安全操作服务器，不泄露真实 IP、端口与凭据；非回环地址 `0.0.0.0` 强制启用 Bearer Token 鉴权，并支持可配置命令黑名单（`denied_commands`）与 `shellId` 本地终端路由。
- **运维工具与零耦合插件体系**：5 图实时主机性能监控、远程进程与监听端口管理、Docker / Podman 容器管理、SSH 隧道、多行快捷指令中心 + 多终端实时命令广播，以及 `.hsplugin` 外置插件打包/安装/启停。

## 三款独立可执行程序

| 可执行程序 | 定位 | 编译期依赖裁剪 |
| :--- | :--- | :--- |
| `airtermis.exe` | 完整桌面工作台（SSH + 本地终端 + SFTP + MCP + 全插件） | `crates/ui`（`default = ["full"]`） |
| `airtermis-sftp.exe` | 独立 SFTP 文件管理器（独立单实例锁，可与主程序并行） | `crates/ui`（`default-features = false`，编译期剔除终端/MCP/插件） |
| `airtermis-mcp.exe` | 纯无界面独立 MCP 服务端（共享 `~/.airtermis/airtermis.db`） | 零 GPUI / 终端依赖（~8 MB） |

## 仓库结构

```text
apps/
  airtermis             # 完整桌面工作台入口
  airtermis-sftp        # 独立 SFTP 文件管理器入口
  airtermis-mcp         # 独立无界面 MCP 服务端入口
crates/
  core                 # 配置（~/.airtermis，支持旧目录平滑迁移）、主题、多语言、本地 Shell 探测与启动辅助
  storage              # SQLite WAL 持久化与 enc:v1 凭据加密（主机、日志、属性缓存、连接历史）
  terminal             # 本地 PTY 与 alacritty_terminal GPUI 渲染引擎
  ssh                  # 纯 Rust 异步 SSH2、SFTP、主机探测与端口隧道
  mcp                  # 原生 Axum HTTP/JSON-RPC MCP 服务（零 GPUI/终端依赖，支持命令黑名单）
  plugin-api           # 插件清单、能力、权限与声明式 UI 插槽契约
  plugins              # 内置与外置插件生命周期管理器
  ui-kit               # 零业务通用 GPUI 基础控件库（图标、TextInput、CodeEditor、滚动条、提示）
  ui                   # 模块化业务界面（workspace、sftp_panel、sftp_ops、modals、panels、right_sidebar）
plugins/
  builtin              # 纯清单 crate（仅依赖 airtermis-plugin-api）：sftp、tunnels、mcp
  external             # host-monitor、process-manager、docker-manager
scripts/
  gen_api_docs.py      # 从 Rust //! 与 /// 注解自动生成 Javadoc 风格 Wiki API 文档
```

## 从源码构建与运行

环境要求：Rust（Edition 2024 / stable 工具链）。

```powershell
# 运行完整桌面工作台
cargo run --bin airtermis

# 单独运行 SFTP 文件管理器
cargo run --bin airtermis-sftp

# 单独运行无界面 MCP 服务端
cargo run --bin airtermis-mcp

# 一次性构建全部 3 个 Release 优化版本（自动启用 strip + thin LTO）
cargo build --release --bins

# 全工作区检查与刷新 Javadoc 风格 Wiki API 文档
cargo check --workspace
python3 scripts/gen_api_docs.py
```

## 在线文档与 API 参考

- 中文 Wiki：[https://watersupis.github.io/AirTermis/](https://watersupis.github.io/AirTermis/)
- Javadoc 风格 Rust Crate & API 文档：[https://watersupis.github.io/AirTermis/guide/developer/api-reference](https://watersupis.github.io/AirTermis/guide/developer/api-reference)

## 许可证与致谢

AirTermis 使用 [MIT 许可证](LICENSE)发布。  
项目灵感源自 [HyperShell](https://github.com/tomertec/HyperShell)（MIT License）。
