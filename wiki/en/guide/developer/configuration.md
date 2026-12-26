# Configuration & Data Directory

HyperShell v0.4.0 stores all local settings, SQLite databases, bookmarks, workspace presets, and installed external plugins under `~/.hypershell/` (retained for backward compatibility with existing installations).

## Directory Layout

```text
~/.hypershell/
├── hypershell.db          # SQLite database (hosts, connection_history, host_properties, system_logs, tunnels)
├── settings.json          # AppSettings JSON (theme, terminal, SFTP, MCP, plugin states, multiline quick snippets)
├── sftp_bookmarks.json    # SFTP local & remote bookmarks
├── workspaces.json        # Saved multi-session split workspace presets
├── plugins/               # Installed or scaffolded external plugins (<plugin-id>/plugin.json)
├── packages/              # Packaged .hsplugin archives created in-app
├── backups/               # Database backups & SFTP pre-delete backup archives
├── transcripts/           # Terminal text transcripts
└── recordings/            # Terminal session recordings
```

## Key `AppSettings` Fields (`crates/core/src/config.rs`)

- **Appearance & Terminal**: `theme`, `preferred_dark_theme`, `preferred_light_theme`, `locale`, `font_size`, `font_family`, `line_height`, `cursor_blink`, `scrollback_lines`, `copy_on_select`, `sync_terminal_theme`.
- **SFTP (`sftp`)**: `default_local_dir`, `default_remote_dir`, `max_concurrent_transfers`, `enable_resume`, `chunk_size_kb`, `backup_dir`, `file_type_mappings` (bilingual `label_zh` / `label_en`).
- **MCP (`mcp`)**: `enabled`, `host` (`127.0.0.1` or `0.0.0.0`), `port` (default `17891`), `token`, `allow_local_exec`, `allow_remote_exec`, `allow_file_read`, `allow_file_write`, `timeout_secs`.
- **Plugins & Quick Snippets**:
  - `disabled_plugins: Vec<String>`: Disabled built-in or external plugin IDs.
  - `uninstalled_plugins: Vec<String>`: Uninstalled external plugin IDs.
  - `quick_snippets: Option<Vec<QuickCommandSnippet>>`: User-defined multiline quick commands (`\n`-delimited).

> **Compatibility Rule**: All new `AppSettings` fields must carry `#[serde(default)]` so older `settings.json` files load cleanly.
