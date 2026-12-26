# 环境搭建与启动

HyperShell v0.4.0 为纯 **Rust + GPUI 0.3** 原生项目，无需 Node.js、Electron 或 `pnpm` 即可构建与运行桌面端（仅本地预览 VitePress 文档站时需要 Node.js）。

## 1. 前置环境

- **Rust 工具链**：建议最新 Stable Rust（通过 `rustup` 安装，支持 Rust 2024 Edition）。
- **Windows**：Visual Studio Build Tools（MSVC C++ 工具集，用于 GPUI DirectX/Win32 后端编译）。
- **Linux / macOS**：对应平台的标准 C/C++ 编译工具链与图形库（Linux 下需 `libxcb` / `libxkbcommon` / Vulkan 等 GPUI 依赖）。

## 2. 克隆与验证编译

```powershell
git clone https://github.com/watersupis/HyperShell.git
cd HyperShell

# 全工作区类型与编译检查
cargo check --workspace

# 运行单元测试
cargo test --workspace
```

## 3. 常用运行模式

```powershell
# 启动完整桌面工作台
cargo run --bin hypershell

# 独立 SFTP 模式（仅左侧主机列表 + SFTP 页签）
cargo run --bin hypershell -- --sftp-only
cargo run --bin hypershell -- --sftp-only --host my-server

# 无头 MCP 服务模式（受 mcp 插件启停与 network_listen 权限校验）
cargo run --bin hypershell -- --mcp-only

# Release 发布构建（Windows 下启用 windows_subsystem = "windows"，无黑窗）
cargo build --release --bin hypershell
```

## 4. 预览文档站（可选）

```powershell
cd wiki
npm install
npm run docs:dev
```
