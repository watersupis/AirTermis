# Settings and Data

## Data Directory Layout

AirTermis stores all configuration and persistent state under `~/.airtermis/` (automatically migrating legacy `~/.hypershell` data once on first launch):

| File / Directory | Purpose |
| --- | --- |
| `~/.airtermis/airtermis.db` | SQLite WAL database: global `AppSettings` (`settings` table), encrypted SSH host credentials (`hosts` table), connection history (auto-pruned to latest 2,000 rows), cached host properties, tunnels, and global system logs (auto-pruned to latest 5,000 rows) |
| `~/.airtermis/.vault.key` | Local 256-bit master key (`0600` on Unix) sealing SQLite `password` & `passphrase` fields (`enc:v1` SHA-256-CTR + MAC) |
| `~/.airtermis/known_hosts.json` | TOFU SSH server public key SHA-256 fingerprints |
| `~/.airtermis/sftp_bookmarks.json` | Local and remote SFTP bookmarks |
| `~/.airtermis/workspaces.json` | Saved multi-session workspace presets |
| `~/.airtermis/handoff/` | Atomic cross-process SFTP tab handoff queue |
| `~/.airtermis/plugins/` | User-installed external `.hsplugin` packages |
| `~/.airtermis/backups/` | Manual SQLite backups, scheduled auto-backups (`airtermis-auto-backup-*.db`, max 5 retained), and SFTP backup-before-delete archives |

## Key Settings

### General, Appearance & Terminal
- **General**: Interface language (ZH/EN), session recovery prompt, and dynamic OSC running-program tab titles.
- **Appearance**: 15 app themes decoupled from 7 built-in ANSI terminal themes + 20-color custom terminal theme editor (`Cursor Accent`).
- **Terminal**: Auto session recording, idle auto-disconnect timeout, font size (10–24 px, synced live to open tabs), line height (1.00–1.80, synced live), cursor blink, client-side prompt/log auto-highlight, scrollback buffer (5,000–50,000 lines), and copy-on-select.

### Security
- **Encrypted Local Credential Vault**: Shows live `.vault.key` / `enc:v1` encryption status for saved passwords and passphrases.
- **SSH Server Public Key Verification (TOFU)**: Displays the count of trusted hosts in `known_hosts.json` and provides a one-click **Reset Trusted Fingerprints** action.

### SFTP
- **Initial Directories**: Default local and remote directories opened for new SFTP tabs.
- **File Browser**: Multi-tab per host, show hidden files, and live connection-pool keepalive interval.
- **Transfers**: Max concurrent transfers (1–4), non-blocking post-transfer SHA-256 verification, optional temporary `sha256sum` helper binary, resume support, chunk size (64–1024 KB), and auto-hide completed transfers.
- **Backup Directory & File Type Mappings**: Local archive directory for backup-before-delete and customizable bilingual extension labels.

### MCP
- **Enable Local MCP Server**: Start/stop the native HTTP MCP server with live status and spinning refresh/restart control.
- **Allow WSL / LAN Access (`0.0.0.0`)**: Binds `0.0.0.0`; non-loopback bindings strictly require a non-empty `Authorization: Bearer <token>` (constant-time check).
- **Port, Token & Permissions**: Custom port (`1024–65535`), token reveal/copy/reset, and granular read/write/exec toggles.
- **Command Denylist (`denied_commands`)**: Tag-chip editor with 11 built-in defaults (whitespace-normalized) enforced on both remote and local execution.

### Backup & Updates / About
- **Manual & Scheduled Auto-Backup**: One-click SQLite hot backup/restore plus configurable auto-backup intervals (1/6/12/24/72h) retaining up to **5** auto-backups without touching manual backups.
- **Updates & About**: Unified page showing version info, GitHub release check, and complete open-source component licenses.
