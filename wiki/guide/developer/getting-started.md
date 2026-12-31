# 环境搭建与启动

AirTermis v1.0.0 为纯 **Rust + GPUI 0.3** 原生项目，无需 Node.js、Electron 或 `pnpm` 即可构建与运行三款桌面/无头可执行程序（仅本地预览 VitePress 文档站时需要 Node.js）。

## 1. 前置环境

- **Rust 工具链**：最新 Stable Rust（通过 `rustup` 安装，支持 Rust 2024 Edition）。
- **Windows**：Visual Studio Build Tools（MSVC C++ 工具集，用于 GPUI DirectX/Win32 后端编译）。
- **Linux / macOS**：对应平台的标准 C/C++ 编译工具链与图形库（Linux 下需 `libxcb` / `libxkbcommon` / Vulkan 等 GPUI 依赖）。

## 2. 克隆与验证编译

```powershell
git clone https://github.com/watersupis/AirTermis.git
cd AirTermis

# 全工作区类型与编译检查
cargo check --workspace --all-targets

# 验证独立 SFTP 精简构建（--no-default-features，无终端/MCP/插件依赖）
cargo check -p airtermis-sftp

# 验证无头 MCP 服务端构建（零 GPUI 依赖）
cargo check -p airtermis-mcp-server

# 运行全工作区单元测试
cargo test --workspace
```

## 3. 常用运行模式

```powershell
# 启动完整桌面工作台
cargo run --bin airtermis

# 启动独立 SFTP 文件管理器（独立单实例锁，可与主程序并行运行并互相拖拽交接页签）
cargo run --bin airtermis-sftp
cargo run --bin airtermis-sftp -- --host my-server

# 启动独立无界面 MCP 服务端（零 GPUI 依赖，共享 ~/.airtermis/airtermis.db）
cargo run --bin airtermis-mcp
cargo run --bin airtermis-mcp -- --host 0.0.0.0 --port 17891

# 通过主程序 CLI 参数快速进入单模式
cargo run --bin airtermis -- --sftp-only --host my-server
cargo run --bin airtermis -- --mcp-only

# 一次性构建全部 3 个 Release 优化二进制（启用 strip + thin LTO）
cargo build --release --bins
```

## 4. 刷新 API 文档与预览文档站（可选）

```powershell
# 从 Rust //! 与 /// 注解重新生成中英文 Javadoc 风格 Wiki API 文档
python3 scripts/gen_api_docs.py

# 本地预览 VitePress 文档站
cd wiki
npm install
npm run docs:dev
```
