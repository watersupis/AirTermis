# Architecture & Code Map

AirTermis v1.0.0 uses a strictly layered Cargo workspace separating core config/startup/shell discovery, encrypted SQLite storage, local terminals, SSH/SFTP transport, a zero-GPUI native MCP server, plugin contracts, and the GPUI 0.3 desktop UI.

## Workspace Layout

```text
AirTermis/
├── apps/
│   ├── airtermis/                 # Full desktop workbench binary (CLI, single-instance lock, GPUI window)
│   ├── airtermis-sftp/            # Standalone SFTP File Manager binary (airtermis-ui default-features = false)
│   └── airtermis-mcp/             # Standalone headless MCP server binary (zero GPUI / terminal dependencies)
├── crates/
│   ├── core/                     # AppSettings / SftpSettings / McpSettings, 15 themes, i18n, shells.rs, startup.rs
│   ├── storage/                  # SQLite WAL persistence, enc:v1 credential sealing, one-time migration & pruning
│   ├── terminal/                 # portable-pty PTY launcher, alacritty_terminal 0.26, EntityInputHandler IME
│   ├── ssh/                      # russh 0.66 SSH2 (TOFU known_hosts), dedicated SFTP runtime & streaming pool, tunnels
│   ├── mcp/                      # Axum HTTP MCP server (dedicated airtermis-mcp runtime, Bearer auth, denylist, audit)
│   ├── plugin-api/               # Zero-heavy-dep (serde-only) plugin contract: Descriptor / Permission / Capability / Slot
│   ├── plugins/                  # Pure plugin registry, .hsplugin pack/install/uninstall & permission execution gateway
│   ├── ui-kit/                   # Reusable zero-business GPUI controls (icons, TextInput, CodeEditor, scrollbar, tooltip)
│   └── ui/                       # Modular GPUI 0.3 UI (workspace, sftp_panel, sftp_ops, modals, panels, right_sidebar)
├── plugins/
│   ├── builtin/                  # Pure manifest crates: sftp (0.1.3), tunnels (0.1.2), mcp (0.1.1)
│   └── external/                 # host-monitor (0.1.3), process-manager (0.1.4), docker-manager (0.1.4)
├── scripts/                      # gen_api_docs.py, gen_releases_wiki.py, gen_release_notes.py
└── wiki/                         # Bilingual VitePress documentation & generated Javadoc-style API reference
```

## Core Subsystems

### 1. Three Isolated Tokio Runtimes & Zero-GPUI MCP Boundary
- **`airtermis-ssh` Runtime** (`crates/ssh/src/lib.rs`): Interactive SSH terminals, port-forward tunnels, and remote command execution.
- **`airtermis-sftp` Runtime** (`crates/ssh/src/lib.rs` + `spawn_sftp`): SFTP directory listing, streaming chunked uploads/downloads, archive operations, and backup-before-delete, bridged purely asynchronously via `SftpTask` into GPUI `cx.spawn`.
- **`airtermis-mcp` Runtime** (`crates/mcp/src/lib.rs`, 2 worker threads): Axum HTTP/JSON-RPC MCP server. Because `LocalShellProfile` and `detect_local_shells()` live in `crates/core/src/shells.rs`, `airtermis-mcp` has **zero dependency on `airtermis-terminal` or `gpui`**.

### 2. GPUI 0.3 Workspace, Reusable Kit & Cross-Process Handoff (`crates/ui-kit/`, `crates/ui/`)
- **Tabs & Splits**: `WorkspaceTab` + recursive `SplitNode`, persisted layout widths/ratios, and cross-process SFTP tab handoff (`workspace/handoff.rs` with Windows topmost rounded drag pill and exact-title window activation).
- **Native IME & Virtualized CodeEditor**: `TextInput`, `NativeTerminalView`, and `CodeEditor` all implement GPUI's `EntityInputHandler`; `CodeEditor` switches to viewport row virtualization above 400 lines.
- **Shared Startup Utilities**: `crates/core/src/startup.rs` provides shared panic-log hooks and exact-title Windows single-instance guards across all three `apps/*` binaries.

### 3. Zero-Coupling Plugin Registry (`crates/plugin-api/`, `crates/plugins/`)
- `crates/ui` unconditionally depends on `crates/plugin-api` (`serde`-only), and built-in plugin crates only export `PluginDescriptor` metadata without pulling `airtermis-mcp` or `airtermis-ssh` into `crates/plugins`.
- The host UI dynamically mounts contributions via `has_capability`, `plugin_has_permission`, and `slot_contributions`, enforcing dependency cascades (`ssh` → downstream plugins) and immediate background service shutdown when disabled.

### 4. Hardened SSH / SFTP & Encrypted Storage (`crates/ssh/`, `crates/storage/`)
- **SSH Hardening**: Shared `connect_and_auth_with_handler` backs terminals, command exec, host properties, and SFTP with `~/.airtermis/known_hosts.json` TOFU SHA-256 verification, explicit timeout errors, and full alias-only error sanitization.
- **SFTP Pool & Streaming**: Pool keys include `host.id` + credential digest; only explicit SFTP status errors retain pooled connections while transport failures evict immediately; in-memory reads are capped at 16 MiB, uploads/downloads stream in constant 256 KB chunks, and remote backup/restore uses `umask 077 && mktemp -d`.
- **Encrypted Persistence**: SQLite `hosts` credentials are sealed (`enc:v1`) via `.vault.key`, and periodic auto-backups run only in the primary `airtermis` process to prevent dual-process lock contention.
