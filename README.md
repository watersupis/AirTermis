<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/logo-light.svg">
    <img alt="AirTermis" src="assets/logo.svg" width="420">
  </picture>
</p>

<p align="center">
  A native Rust + GPUI desktop workbench for SSH operations, standalone dual-pane SFTP, AI MCP automation, and extensible plugins.
</p>

<p align="center">
  <a href="README_zh.md">简体中文</a> ·
  <a href="https://watersupis.github.io/AirTermis/en/">Wiki</a> ·
  <a href="https://watersupis.github.io/AirTermis/en/guide/developer/api-reference">API Reference</a> ·
  <a href="https://github.com/watersupis/AirTermis/releases">Download</a>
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
  <img alt="AirTermis Preview" src="assets/preview.gif" width="840">
</p>

**AirTermis v1.0.0** unifies SSH hosts, local shells (PowerShell / CMD / WSL), dual-pane SFTP, a native HTTP MCP server, and live server operations into a single GPU-accelerated native desktop workbench built with **Rust**, **GPUI 0.3**, **russh**, and **alacritty_terminal**.

## Highlights

- **SSH & Local Terminals**: Host grouping, color tags, key/password auth, TOFU `known_hosts` verification, SQLite `enc:v1` encrypted credential storage, auto-reconnect & `tmux` detection, env vars, TCP reachability & RTT latency (`ms`) + session uptime (`HH:MM:SS`) in the status bar, OSC dynamic tab titles, quick search (`Ctrl+K`), inline Welcome Quick Connect, split panes, and auto session recording.
- **Native Terminal Experience**: 15 app themes (11 dark + 4 light), 7 built-in terminal ANSI themes + 20-color custom theme editor (including `Cursor Accent` for block cursors), client-side auto-highlighting for uncolored shell prompts and log keywords (`ERROR`/`WARN`/`OK`), 4 cursor shapes (`Block`/`Beam`/`Underline`/`HollowBlock`), and full CJK IME support.
- **Dual-Pane SFTP & Standalone App**: Local + remote dual-pane or remote-only view, drag-and-drop upload/download/move, multi-file conflict resolution, resume & concurrent chunked transfer, non-blocking post-transfer SHA-256 verification, remote compress/extract, backup-before-delete, bookmarks, directory sync, undoable operation logs, and an EditPlus-style popup `CodeEditor` (built-in formatter, CJK IME, row virtualization, 2 MB safety guard). Also builds as a **standalone `airtermis-sftp.exe`** with `terminal / mcp / plugins` stripped at compile time and supports cross-process SFTP tab tear-out & dock-back.
- **Privacy-First Native MCP Server**: Built-in HTTP + Bearer Token MCP server on a dedicated `airtermis-mcp` Tokio runtime (plus standalone headless **`airtermis-mcp.exe`** with zero GPUI/terminal dependencies) for Claude Code, Codex, and Antigravity — exposes host aliases without leaking raw IP/port/credentials, enforces mandatory Bearer auth on non-loopback `0.0.0.0`, and includes a configurable command denylist (`denied_commands`) plus `shellId` local shell routing.
- **Ops & Plugin Ecosystem**: Continuous 5-chart host monitor, remote process & port manager, Docker/Podman container manager, SSH tunnels, multiline Quick Commands + live multi-terminal Broadcast, and `.hsplugin` external plugin packaging/installation.

## Three Standalone Binaries

| Binary | Role | Compile-Time Profile |
| :--- | :--- | :--- |
| `airtermis` | Full desktop workbench (SSH + Local + SFTP + MCP + Plugins) | `crates/ui` (`default = ["full"]`) |
| `airtermis-sftp` | Standalone SFTP File Manager (runs side-by-side with `airtermis`) | `crates/ui` (`default-features = false`, zero terminal/MCP/plugin deps) |
| `airtermis-mcp` | Headless MCP server sharing `~/.airtermis/airtermis.db` | Zero GPUI / terminal dependencies (~8 MB) |

## Workspace Layout

```text
apps/
  airtermis             # Full desktop workbench executable
  airtermis-sftp        # Standalone SFTP File Manager executable
  airtermis-mcp         # Standalone headless MCP server executable
crates/
  core                 # Config (~/.airtermis + auto-migration), themes, i18n, local shell discovery & startup helpers
  storage              # SQLite WAL persistence + enc:v1 encrypted credentials (hosts, logs, properties, history)
  terminal             # Local PTY & alacritty_terminal GPUI Canvas renderer
  ssh                  # Native russh SSH2, SFTP, host info & tunnels
  mcp                  # Native Axum HTTP/JSON-RPC MCP server (zero GPUI/terminal deps, command denylist)
  plugin-api           # Plugin manifest, capabilities, permissions & UI slots
  plugins              # Built-in & external plugin lifecycle manager
  ui-kit               # Reusable zero-business GPUI kit (icons, TextInput, CodeEditor, scrollbar, tooltip)
  ui                   # Modular GPUI UI (workspace, sftp_panel, sftp_ops, modals, panels, right_sidebar)
plugins/
  builtin              # Pure manifest crates (airtermis-plugin-api only): sftp, tunnels, mcp
  external             # host-monitor, process-manager, docker-manager
scripts/
  gen_api_docs.py      # Javadoc-style Wiki API generator from Rust //! and /// comments
```

## Build & Run from Source

Requirements: Rust (Edition 2024 / stable toolchain).

```powershell
# Run full desktop workbench
cargo run --bin airtermis

# Run standalone SFTP File Manager
cargo run --bin airtermis-sftp

# Run standalone headless MCP server
cargo run --bin airtermis-mcp

# Build all 3 optimized release binaries (with strip + thin LTO)
cargo build --release --bins

# Verify workspace & regenerate Javadoc-style Wiki API docs
cargo check --workspace
python3 scripts/gen_api_docs.py
```

## Documentation & API Reference

- Online Wiki: [https://watersupis.github.io/AirTermis/en/](https://watersupis.github.io/AirTermis/en/)
- Javadoc-Style Rust Crate & API Reference: [https://watersupis.github.io/AirTermis/en/guide/developer/api-reference](https://watersupis.github.io/AirTermis/en/guide/developer/api-reference)

## License & Acknowledgements

AirTermis is distributed under the [MIT License](LICENSE).  
Inspired by [HyperShell](https://github.com/tomertec/HyperShell) (MIT License).
