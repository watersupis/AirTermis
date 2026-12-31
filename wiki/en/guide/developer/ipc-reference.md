# MCP API, Cross-Process Handoff & CLI Reference

Internal UI and background work run in-process via GPUI entities and three isolated Tokio runtimes. Cross-process SFTP tab tear-out/dock-back uses an atomic local handoff queue, while external automation uses the **native HTTP MCP server** and **CLI flags** across the three binaries.

## 1. Native HTTP MCP Server (`crates/mcp/src/lib.rs`)

- **Endpoints**: `POST http://<host>:<port>/mcp` and `GET /health` (default `127.0.0.1:17891`, or `0.0.0.0:17891` when WSL/LAN access is enabled).
- **Authentication**:
  - Constant-time comparison of `Authorization: Bearer <token>`.
  - Non-loopback bindings (e.g. `0.0.0.0`) **strictly reject empty tokens** with `401 Unauthorized`.
- **Runtime & Capability Gate**: Runs on its own `airtermis-mcp` Tokio runtime with zero GPUI or terminal engine dependencies. In-app and `airtermis --mcp-only` modes verify `mcp_server` capability and `network_listen` permission.
- **Command Denylist & Desensitization**: Both `exec_command` and `exec_local_command` enforce whitespace-normalized `denied_commands` rules; all remote errors pass through `sanitize_host_error` so raw IPs, ports, usernames, and private key paths are never leaked.
- **Exposed Tools (controlled by granular toggles in Settings → MCP)**:
  - `list_hosts`: Lists only `id`, alias `name`, and `group` (never exposes IPs, ports, usernames, passwords, or keys).
  - `exec_command`: Executes remote SSH commands by `hostId` / `hostName` with explicit timeout error reporting (`allow_remote_exec`).
  - `list_local_shells` / `exec_local_command`: Discovers and runs local/WSL commands with `shellId` routing (`pwsh` / `powershell` / `cmd` / `wsl:<distro>` / `bash`) and automatic Windows shell fallback (`allow_local_exec`).
  - `list_files` / `read_remote_file` / `download_file`: SFTP listing, 16 MiB-capped text read, and streaming chunked download (`allow_file_read`).
  - `write_remote_file` / `upload_file`: SFTP write and streaming chunked upload (`allow_file_write`).
- **Audit Logging**: Tracks concurrent clients separately via session headers (`mcp-session-id` / `x-client-name` / `user-agent`) and records full context into SQLite `system_logs`.

## 2. Cross-Process SFTP Handoff (`crates/ui/src/workspace/handoff.rs`)

- Queue directory: `~/.airtermis/handoff/` using atomic `.tmp` → `.json` writes (`to-sftp-*.json` / `to-main-*.json`).
- `airtermis` (`"AirTermis"`) and `airtermis-sftp` (`"AirTermis SFTP"`) hold separate Windows single-instance mutexes and activate by exact window title.

## 3. CLI Flags Across the Three Binaries

### Main Workbench `airtermis` (`apps/airtermis/src/main.rs`)
| Flag | Description |
| --- | --- |
| `--sftp-only [--host <name-or-id>]` | Launch standalone SFTP mode (host sidebar + SFTP tab only) |
| `--mcp-only [--mcp-host <ip>] [--mcp-port <port>]` | Run headless MCP server on its dedicated `airtermis-mcp` runtime |
| `--pack-plugin <dir> [--out <path>]` | Package a plugin directory containing `plugin.json` into `.hsplugin` |
| `--install-plugin <package>` | Install or update a `.hsplugin` archive under `~/.airtermis/plugins/` |
| `--uninstall-plugin <plugin-id>` | Uninstall an external plugin |

### Standalone SFTP `airtermis-sftp` (`apps/airtermis-sftp/src/main.rs`)
| Flag | Description |
| --- | --- |
| `--host <name-or-id>` | Auto-connect and open dual-pane SFTP for the given host on startup |

### Standalone Headless MCP `airtermis-mcp` (`apps/airtermis-mcp/src/main.rs`)
| Flag | Description |
| --- | --- |
| `--host <ip>` | Override bind host (e.g. `127.0.0.1` or `0.0.0.0`) |
| `--port <port>` | Override listen port |
| `--token <token>` | Override Bearer auth token |
