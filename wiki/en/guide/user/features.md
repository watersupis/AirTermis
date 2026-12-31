# Features & Plugin Catalog

AirTermis v1.0.0 is built on **native Rust + GPUI 0.3**, unifying SSH terminal operations, dual-pane SFTP (with cross-process standalone tear-out/dock-back), local shells, a zero-GPUI headless MCP server, multiline Quick Commands + Broadcast, and a zero-coupling plugin ecosystem.

## Core Workbench Capabilities

- **SSH Host Management & Security Hardening**:
  - Groups, color bars, reusable tags, key/password auth, keepalive intervals, per-host env vars, auto-reconnect, post-connect `tmux` detection, live TCP reachability dots, status bar RTT latency (`ms`) + session uptime (`HH:MM:SS`), cached host system properties, and connection history.
  - **TOFU Public Key Verification & Encrypted Vault**: Records `~/.airtermis/known_hosts.json` SHA-256 fingerprints to block MITM key changes; encrypts `password` and `passphrase` at rest (`enc:v1`) via `~/.airtermis/.vault.key`; masks raw IPs, ports, usernames, and private key paths in errors and audit logs.
- **Tabs, Splits & Native Terminal**:
  - VS Code–style horizontal tab panning, recursive horizontal/vertical splits, `Ctrl+K` Quick Search, saved Workspace presets, session recovery, auto session recording, idle auto-disconnect, copy-on-select, and dynamic OSC running-program tab titles.
  - 15 app themes decoupled from 7 built-in ANSI terminal themes + 20-color custom theme editor (including `Cursor Accent`), client-side auto-highlighting for uncolored prompts & log keywords, 4 cursor shapes, and full CJK IME support.
  - Persists left/right sidebar widths, SFTP split ratio, and bottom drawer height across restarts.
- **Local Shells & WSL**:
  - Auto-detects PowerShell 7, Windows PowerShell, CMD, Git Bash, and all installed WSL distros; custom local profiles inject both `starting_dir` and `env_vars` directly into spawned PTYs.
- **Dual-Pane SFTP & Standalone Mode**:
  - Local + Remote dual-pane or Remote-only view, configurable initial dirs, automatic Windows drive & `\\wsl.localhost\<distro>\` discovery, and **cross-process SFTP tab tear-out / dock-back** between `airtermis` and `airtermis-sftp`.
  - Multi-select drag upload/download/move/copy, unified conflict resolution modal, resumable streaming transfers, non-blocking post-transfer SHA-256 verification with package-manager-aware install hints, blank-area right-click inline folder/file creation, remote compress/extract, visual chmod, and private-temp-dir backup-before-delete.
  - **EditPlus-style popup CodeEditor** with built-in JSON/XML/HTML/brace formatting, native CJK IME, select-all/cut/click-to-column, `> 400`-line row virtualization, and `> 2 MB` safety guard.
- **Quick Commands & Command Broadcast**:
  - Bundled in `quick-command-center` with multiline snippet CRUD, categorized public command library, `--help` auto-generation, and Host Terminal Focus Guard.
- **Privacy-First Native MCP Server**:
  - Built-in Axum HTTP + Bearer Token MCP server running on its own `airtermis-mcp` Tokio runtime; enforces non-empty constant-time Bearer auth whenever bound to non-loopback addresses (`0.0.0.0`).
  - `list_hosts` exposes only host aliases & groups; configurable **MCP Command Denylist** (`denied_commands`, 11 built-in defaults, whitespace-normalized); `exec_local_command` honors `shellId` with automatic Windows shell fallback; per-client session audit logging in SQLite.
- **Three Standalone Binaries**:
  - `airtermis`: Full desktop workbench (also supports `--sftp-only`, `--mcp-only`, and plugin CLI).
  - `airtermis-sftp`: Standalone SFTP File Manager (`default-features = false`, zero terminal/MCP/plugin deps).
  - `airtermis-mcp`: Standalone headless MCP server (**zero GPUI / terminal engine dependencies**).

## Plugin Catalog & Independent Versioning

Every built-in and external plugin maintains an **independent semver starting at `0.1.0`** and increments its own version whenever that plugin changes.

### Built-in Plugins
| Plugin ID | Name | Version | Capabilities / Registered Slots |
| --- | --- | --- | --- |
| `local-terminal` | Local Terminal | `0.1.0` | `local_terminal` |
| `ssh` | SSH Client | `0.1.0` | `ssh_client` (depended on by SFTP / Tunnels / Monitor / Process / Docker plugins) |
| `system-logs` | System Logs | `0.1.0` | `system_logs` |
| `quick-command-center` | Quick Command Center | `0.1.1` | `quick_commands`, `command_broadcast`; slots: `tab_bar_action`, `workspace_header` |
| `sftp` | SFTP File Manager | `0.1.3` | `sftp_browser`; slots: `settings_tab`, `host_properties_action` |
| `tunnels` | SSH Port Forwarding | `0.1.2` | `ssh_tunnels`; slot: `ops_tab` |
| `mcp` | Native MCP Server | `0.1.1` | `mcp_server`; slot: `settings_tab` |

### External Plugins (`plugins/external/` & `.hsplugin`)
| Plugin ID | Name | Version | Capabilities / Registered Slots |
| --- | --- | --- | --- |
| `org.airtermis.host-monitor` | Host Monitor | `0.1.3` | `host_monitor` |
| `org.airtermis.process-manager` | Process & Port Manager | `0.1.4` | `process_manager`; slot: `ops_tab` (Processes / Ports) |
| `org.airtermis.docker-manager` | Docker / Podman Manager | `0.1.4` | `docker_manager`; slot: `ops_tab` (Containers) |

- Disabling a base plugin such as `ssh` cascades to dependent plugins, and disabling `mcp` or `tunnels` immediately stops their background listeners.
- Every external plugin supports uninstall and multi-select batch `.hsplugin` install/update, with dismissible-then-mandatory restart prompts on lifecycle changes.
