# Getting Started

HyperShell v0.4.0 is a pure **Rust + GPUI 0.3** native desktop application. No Node.js, Electron, or `pnpm` toolchain is required to build or run the app (Node.js is only needed if you preview the VitePress wiki locally).

## 1. Prerequisites

- **Rust Toolchain**: Latest Stable Rust via `rustup` (Rust 2024 Edition).
- **Windows**: Visual Studio Build Tools (MSVC C++ workload for GPUI DirectX/Win32 backend).
- **Linux / macOS**: Standard platform C/C++ toolchain and GPUI graphics libraries (`libxcb`, `libxkbcommon`, Vulkan on Linux).

## 2. Clone & Verify

```powershell
git clone https://github.com/watersupis/HyperShell.git
cd HyperShell

# Workspace type & compile check
cargo check --workspace

# Run unit tests
cargo test --workspace
```

## 3. Launch Modes

```powershell
# Full desktop workbench
cargo run --bin hypershell

# Standalone SFTP window (host sidebar + SFTP tab only)
cargo run --bin hypershell -- --sftp-only
cargo run --bin hypershell -- --sftp-only --host my-server

# Headless MCP server (enforces mcp_server capability & network_listen permission)
cargo run --bin hypershell -- --mcp-only

# Optimized release binary (no console window on Windows)
cargo build --release --bin hypershell
```

## 4. Preview Wiki Locally (Optional)

```powershell
cd wiki
npm install
npm run docs:dev
```
