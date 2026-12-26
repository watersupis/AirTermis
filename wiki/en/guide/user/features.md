# Features & Plugin Catalog

HyperShell v0.4.0 is built on **native Rust + GPUI 0.3**, unifying SSH terminal sessions, dual-pane SFTP, local shells, a native MCP server, multiline Quick Commands + Broadcast, and a zero-coupling plugin architecture in a fast, GPU-accelerated desktop workbench.

## Core Workbench Capabilities

- **SSH Host Management**: Groups, color bars, reusable tags, key/password/agent auth, `ProxyJump`, keepalive intervals, per-host env vars, live TCP reachability dots, cached host system properties (including uptime and negotiated SSH algorithms), and connection history.
- **Tabs & Recursive Split Panes**:
  - VS Code–style horizontal tab panning with auto-hiding `<` / `>` chevrons and automatic scroll-to-end when opening new tabs.
  - Seamless active-tab background matching with the active page (zero bottom divider line), recursive horizontal/vertical splits, `Ctrl+K` Quick Search, saved Workspace presets, and session recovery.
- **Local Shells & Native IME**:
  - Auto-detects PowerShell 7, Windows PowerShell, CMD, Git Bash, and all installed WSL distros; supports custom local profiles (executable, args, starting dir, icon, color, env vars, Claude Code session flag).
  - Native GPUI `EntityInputHandler` support for CJK IME input, `CapsLock` + `Shift` uppercase handling, and smooth single-pass `ShapedLine` drag selection.
- **Dual-Pane SFTP File Manager**:
  - Toggle between dual-pane (Local + Remote) and Remote-only views, with configurable initial directories and automatic Windows drive + `\\wsl.localhost\<distro>\` root discovery.
  - Dual-mode breadcrumb / editable address bar with `<` / `>` horizontal panning; click-to-rename inline editing sized to the original filename with auto-commit on blank click or refresh.
  - Multi-select drag upload/download/move/copy, unified conflict resolution modal (Overwrite / Skip / Cancel / Decide per item with Rename Copy), resumable chunked transfers, remote file editing, remote archive compress/extract, visual chmod, and backup-before-delete with detailed deletion audit logs.
  - Unified bottom drawer with **Bookmarks** (Local/Remote split), **Operation Logs** (synced to global System Logs with local & remote undo), **Sync**, and **Transfers**.
- **Quick Commands & Command Broadcast**:
  - Integrated inside the `quick-command-center` built-in plugin with **multiline command** CRUD and categorized public command library.
  - Enforces a **Host Terminal Focus Guard**: sending commands or enabling Broadcast requires an active SSH host terminal tab; otherwise, a translucent frosted-glass notice overlay is shown neatly inside the right sidebar.
- **Native MCP Server**:
  - Built-in Axum HTTP + Bearer Token MCP server with optional `0.0.0.0` binding for WSL2/LAN, dynamic port configuration, token management, granular permissions, and full audit logging in System Logs.
- **Standalone Launch Modes**:
  - `hypershell --sftp-only [--host <name>]`: Launches only the host sidebar and SFTP tab.
  - `hypershell --mcp-only`: Headless MCP server mode (enforces `mcp_server` capability and `network_listen` permission).

## Plugin Catalog & Independent Versioning

Every built-in and external plugin maintains an **independent semver starting at `0.1.0`** and increments its own version (`0.1.1`, etc.) whenever that plugin's behavior changes.

### Built-in Plugins
| Plugin ID | Name | Version | Capabilities / Registered Slots |
| --- | --- | --- | --- |
| `local-terminal` | Local Terminal | `0.1.0` | `local_terminal` |
| `ssh` | SSH Client | `0.1.0` | `ssh_client` |
| `system-logs` | System Logs | `0.1.0` | `system_logs` |
| `quick-command-center` | Quick Command Center | `0.1.0` | `quick_commands`, `command_broadcast` |
| `sftp` | SFTP File Manager | `0.1.1` | `sftp_browser`; slots: `settings_tab`, `host_properties_action` |
| `tunnels` | SSH Port Forwarding | `0.1.1` | `ssh_tunnels`; slot: `ops_tab` |
| `mcp` | Native MCP Server | `0.1.1` | `mcp_server`; slot: `settings_tab` |

### External Plugins (`plugins/external/` & `.hsplugin`)
| Plugin ID | Name | Version | Capabilities / Registered Slots |
| --- | --- | --- | --- |
| `org.hypershell.host-monitor` | Host Monitor | `0.1.0` | `host_monitor` |
| `org.hypershell.process-manager` | Process & Port Manager | `0.1.1` | `process_manager`; slot: `ops_tab` (Processes / Ports) |
| `org.hypershell.docker-manager` | Docker Manager | `0.1.1` | `docker_manager`; slot: `ops_tab` (Docker) |

- Every plugin supports enable/disable; every external plugin supports uninstall and multi-select batch install/update (updates matching IDs, installs new IDs).
- Plugin changes trigger a dismissible restart prompt so multiple changes can be batched, followed by a mandatory non-dismissible restart modal when closing the Plugins tab.
