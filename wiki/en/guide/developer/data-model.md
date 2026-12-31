# Data Model & SQLite Storage

AirTermis v1.0.0 uses `rusqlite 0.44` (bundled SQLite in WAL mode) to persist state in `~/.airtermis/airtermis.db`, managed by `crates/storage/src/lib.rs`.

## Core Tables

| Table | Purpose | Key Fields & Governance |
| --- | --- | --- |
| `settings` | Global settings & migration markers | `key = 'app_settings'` holds `AppSettings` JSON; `key = 'electron_migrated_v1'` ensures legacy Electron DB import runs at most once on an empty database |
| `hosts` | Saved SSH hosts | `id`, `name`, `hostname`, `port`, `username`, `group_name`, `color`, `password` (`enc:v1` encrypted), `identity_file`, `passphrase` (`enc:v1` encrypted) |
| `connection_history` | Connection history | `host_id`, `host_name`, `target`, `kind` (`ssh` / `local` / `sftp`), `connected_at`; auto-pruned to latest **2,000 rows** |
| `host_properties` | Cached host system properties | Auto-collected on SSH connect: OS, kernel, CPU, memory, uptime, and server host key / algorithm suite |
| `system_logs` | Global audit logs | `timestamp`, `level`, `source` (`app` / `ssh` / `sftp` / `mcp` / `plugin`), `message`, `detail`; auto-pruned to latest **5,000 rows** |
| `tunnels` | SSH port-forward profiles | `id`, `host_id`, `name`, `local_host`, `local_port`, `remote_host`, `remote_port` |

## Credential Encryption at Rest (`enc:v1`)

- On first write of a non-empty `password` or `passphrase`, storage creates a 256-bit random local master key at `~/.airtermis/.vault.key` (`0600` on Unix) and seals values as `enc:v1:<nonce_hex>:<cipher_hex>:<mac_hex>` using `SHA-256-CTR + 128-bit Keyed MAC`.
- Legacy plaintext rows remain transparently readable and upgrade seamlessly to ciphertext on next host save.

## Companion Local Files

- `known_hosts.json`: TOFU SSH server public key SHA-256 fingerprints (`host:port` → `algorithm SHA256:...`).
- `sftp_bookmarks.json`: Local and remote SFTP bookmarks.
- `workspaces.json`: Saved multi-pane workspace presets.
- `handoff/`: Atomic JSON queue (`to-sftp-*.json` / `to-main-*.json`) for cross-process SFTP tab transfers.
- `settings.json` / `hosts.json`: Legacy one-time migration inputs only; runtime persistence uses SQLite `airtermis.db`.

## Backup & Recovery

- Create and restore SQLite hot backups under `~/.airtermis/backups/` from **Settings → Backup**.
- Scheduled auto-backups (1/6/12/24/72h) run only in the primary `airtermis` process and retain up to **5** rolling `airtermis-auto-backup-*.db` files without deleting manual backups.
- SFTP delete confirmation includes **Backup to local archive before deleting** and logs full deleted item details to `system_logs`.
