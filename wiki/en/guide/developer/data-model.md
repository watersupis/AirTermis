# Data Model & SQLite Storage

HyperShell v0.4.0 uses `rusqlite 0.44` (bundled SQLite) to persist state in `~/.hypershell/hypershell.db`, managed by `crates/storage/src/lib.rs`.

## Core Tables

| Table | Purpose | Key Fields |
| --- | --- | --- |
| `hosts` | Saved SSH hosts | `id`, `name`, `hostname`, `port`, `username`, `group_name`, `color`, `password`, `identity_file`, `passphrase` |
| `connection_history` | Connection history | `host_id`, `label`, `target`, `kind` (`ssh` / `local` / `sftp`), `connected_at` |
| `host_properties` | Cached host system properties | Auto-collected on SSH connect: OS, kernel, CPU, memory, disk, uptime, and negotiated SSH algorithms |
| `system_logs` | Global audit logs | `timestamp`, `level`, `source` (`app` / `ssh` / `sftp` / `mcp` / `plugin`), `message`, `detail` (MCP contexts & SFTP delete details) |
| `tunnels` | SSH port-forward profiles | `id`, `host_id`, `name`, `local_host`, `local_port`, `remote_host`, `remote_port` |

## JSON Configuration Files

- `settings.json`: Global `AppSettings` (theme, terminal, SFTP, MCP, `disabled_plugins`, `uninstalled_plugins`, multiline `quick_snippets`, `host_extras`, `custom_local_profiles`).
- `sftp_bookmarks.json`: Local and remote SFTP bookmarks.
- `workspaces.json`: Saved multi-pane workspace presets.

## Backup & Recovery

- Create and restore SQLite backups under `~/.hypershell/backups/` from **Settings → Backup**.
- SFTP delete confirmation includes a **Backup to local archive before deleting** option and logs full deleted item details to `system_logs`.
