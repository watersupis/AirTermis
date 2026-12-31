# Getting Started

AirTermis v1.0.0 is a pure **Rust + GPUI 0.3** native desktop application. No Node.js, Electron, or `pnpm` toolchain is required to build or run the three binaries (Node.js is only needed if you preview the VitePress wiki locally).

## 1. Prerequisites

- **Rust Toolchain**: Latest Stable Rust via `rustup` (Rust 2024 Edition).
- **Windows**: Visual Studio Build Tools (MSVC C++ workload for GPUI DirectX/Win32 backend).
- **Linux / macOS**: Standard platform C/C++ toolchain and GPUI graphics libraries (`libxcb`, `libxkbcommon`, Vulkan on Linux).

## 2. Clone & Verify

```powershell
git clone https://github.com/watersupis/AirTermis.git
cd AirTermis

# Full workspace compile check
cargo check --workspace --all-targets

# Verify standalone SFTP profile (--no-default-features, no terminal/MCP/plugin deps)
cargo check -p airtermis-sftp

# Verify headless MCP server (zero GPUI dependencies)
cargo check -p airtermis-mcp-server

# Run all workspace unit tests
cargo test --workspace
```

## 3. Launch Modes

```powershell
# Full desktop workbench
cargo run --bin airtermis

# Standalone SFTP File Manager (runs side-by-side with airtermis with cross-process tab handoff)
cargo run --bin airtermis-sftp
cargo run --bin airtermis-sftp -- --host my-server

# Standalone headless MCP server (zero GPUI dependencies, shares ~/.airtermis/airtermis.db)
cargo run --bin airtermis-mcp
cargo run --bin airtermis-mcp -- --host 0.0.0.0 --port 17891

# Single-mode flags on the main binary
cargo run --bin airtermis -- --sftp-only --host my-server
cargo run --bin airtermis -- --mcp-only

# Build all 3 optimized release binaries (strip + thin LTO)
cargo build --release --bins
```

## 4. Regenerate API Docs & Preview Wiki Locally (Optional)

```powershell
# Regenerate bilingual Javadoc-style API reference from Rust //! and /// comments
python3 scripts/gen_api_docs.py

# Preview VitePress site locally
cd wiki
npm install
npm run docs:dev
```
