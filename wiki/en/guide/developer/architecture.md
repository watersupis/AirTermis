# Architecture & Code Map

HyperShell v0.4.0 uses a layered Cargo workspace separating core config, SQLite storage, local terminals, SSH/SFTP transport, native MCP HTTP server, plugin contracts, and the GPUI 0.3 desktop UI.

## Workspace Layout

```text
HyperShell/
├── apps/
│   └── hypershell/               # Desktop binary entry (CLI flags, window bootstrap, Windows icon)
├── crates/
│   ├── core/                     # AppSettings / SftpSettings / McpSettings, 15 themes, ZH/EN i18n
│   ├── storage/                  # SQLite persistence (hosts, connection_history, host_properties, system_logs, tunnels)
│   ├── terminal/                 # portable-pty local/WSL detection, alacritty_terminal 0.26, EntityInputHandler IME
│   ├── ssh/                      # russh 0.66 SSH, russh-sftp 4.0 connection pool, resume, host props, tunnels
│   ├── mcp/                      # Native Axum HTTP MCP server (Bearer auth + full audit logs)
│   ├── plugin-api/               # PluginDescriptor, PluginPermission, PluginCapability, PluginSlot, HostContext
│   ├── plugins/                  # Built-in/external discovery, .hsplugin pack/batch-install/uninstall, permission gateway
│   └── ui/                       # GPUI 0.3 workspace, VS Code-style tab bar, SFTP panel, modals, sidebars, toasts
├── plugins/
│   ├── builtin/                  # sftp (0.1.1), tunnels (0.1.1), mcp (0.1.1)
│   └── external/                 # host-monitor (0.1.0), process-manager (0.1.1), docker-manager (0.1.1)
└── wiki/                         # Bilingual VitePress documentation site
```

## Core Subsystems

### 1. GPUI 0.3 Workspace & Native Input (`crates/ui/`, `crates/terminal/`)
- **Tabs & Splits**: `WorkspaceTab` + recursive `SplitNode`; both the tab bar and SFTP breadcrumbs use `ScrollHandle` horizontal panning with auto-hiding `<` / `>` chevrons and seamless active-tab background matching.
- **Native IME & Selection**: `TextInput` and `NativeTerminalView` implement GPUI's `EntityInputHandler` for native CJK IME, `CapsLock ^ Shift` uppercase input, and single-pass `ShapedLine::closest_index_for_x` drag selection.

### 2. Zero-Coupling Plugin Slots (`crates/plugin-api/`, `crates/plugins/`)
- Plugins declare `permissions`, `capabilities`, and `contributions` targeting generic `PluginSlot`s (`ActivityBar`, `TerminalToolbar`, `HostContextMenu`, `HostPropertiesAction`, `SettingsTab`, `OpsTab`).
- `crates/ui` contains zero hardcoded plugin IDs and queries `has_capability`, `plugin_has_permission`, and `slot_contributions` dynamically.

### 3. Persistent SFTP Pool & Transfer Pipeline (`crates/ssh/src/sftp.rs`, `crates/ui/src/sftp_ops.rs`)
- Maintains per-host pooled `russh-sftp 4.0` sessions while keeping protocol errors (`Permission denied`, `No such file`, `Failure`) from evicting healthy connections.
- Unifies upload, download, local copy/move, and remote copy/move through a single conflict-decision and progress pipeline, with automatic `\\wsl.localhost\<distro>\` local roots, inline rename auto-commit, and global undoable operation logs.

### 4. Native MCP Server (`crates/mcp/src/lib.rs`)
- Exposes `/mcp` over Axum HTTP with Bearer token auth, gated by `mcp_server` capability and `network_listen` permission, with every tool invocation audited in SQLite `system_logs`.
