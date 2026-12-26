# MCP API & CLI Reference

Following the v0.4.0 native Rust + GPUI rewrite, legacy Electron IPC channels have been removed. Internal UI and background work run in-process via GPUI entities and Tokio async tasks, while external integrations use the **native HTTP MCP server** and **CLI flags**.

## 1. Native HTTP MCP Server (`crates/mcp/src/lib.rs`)

- **Endpoint**: `http://<host>:<port>/mcp` (default `127.0.0.1:17891`, or `0.0.0.0:17891` when WSL/LAN access is enabled).
- **Authentication**: Every request requires `Authorization: Bearer <token>`.
- **Capability & Permission Gate**: Both in-app and `--mcp-only` startup verify that the `mcp` plugin is enabled and holds `mcp_server` capability + `network_listen` permission.
- **Exposed Tools (controlled by granular toggles in Settings → MCP)**:
  - `list_hosts`: Lists saved host aliases and groups (never exposes passwords or private keys).
  - `exec_command`: Executes remote SSH commands by `hostId` / `hostName` (`allow_remote_exec`).
  - `list_local_shells` / `exec_local_command`: Discovers and runs local/WSL commands (`allow_local_exec`).
  - `list_files` / `read_remote_file` / `download_file`: SFTP read/download (`allow_file_read`).
  - `write_remote_file` / `upload_file`: SFTP write/upload (`allow_file_write`).
- **Audit Logging**: Every MCP tool invocation records timestamp, client context, tool name, arguments, and result into SQLite `system_logs`.

## 2. CLI Flags (`apps/hypershell/src/main.rs`)

| Flag | Description |
| --- | --- |
| `--sftp-only [--host <name-or-id>]` | Launch standalone SFTP mode (host sidebar + SFTP tab only) |
| `--mcp-only [--mcp-host <ip>] [--mcp-port <port>]` | Run headless native HTTP MCP server |
| `--pack-plugin <dir> [--out <path>]` | Package a plugin directory containing `plugin.json` into `.hsplugin` |
| `--install-plugin <package>` | Install or update a `.hsplugin` archive under `~/.hypershell/plugins/` |
| `--uninstall-plugin <plugin-id>` | Uninstall an external plugin |
