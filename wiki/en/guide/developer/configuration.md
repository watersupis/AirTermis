# Configuration & Data Directory

AirTermis v1.0.0 stores all local settings, encrypted SQLite databases, host key fingerprints, bookmarks, workspace presets, and installed external plugins under `~/.airtermis/` (auto-migrating legacy `~/.hypershell` directories once on first launch).

## Directory Layout

```text
~/.airtermis/
├── airtermis.db          # SQLite WAL DB (AppSettings, encrypted host credentials, history, properties, logs, tunnels)
├── .vault.key           # Local 256-bit credential sealing key (0600 on Unix)
├── known_hosts.json     # TOFU SSH server public key SHA-256 fingerprints
├── sftp_bookmarks.json  # SFTP local & remote bookmarks
├── workspaces.json      # Saved multi-session split workspace presets
├── handoff/             # Cross-process SFTP tab handoff queue
├── plugins/             # Installed or scaffolded external plugins (<plugin-id>/plugin.json)
├── packages/            # Packaged .hsplugin archives created in-app
├── backups/             # Manual & rolling auto SQLite backups (max 5) + SFTP pre-delete archives
├── transcripts/         # Terminal text transcripts
└── recordings/          # Terminal session recordings
```

## Key `AppSettings` Fields (`crates/core/src/config.rs`)

- **Appearance & Terminal**: `theme`, `preferred_dark_theme`, `preferred_light_theme`, `locale`, `font_size`, `font_family`, `line_height`, `cursor_blink`, `terminal_auto_highlight`, `scrollback_lines`, `copy_on_select`, `auto_record_sessions`, `idle_disconnect_minutes`, `show_running_program_in_tab`, `sync_terminal_theme`, `terminal_theme`, `custom_terminal_themes`.
- **Layout Persistence**: `sidebar_width`, `right_sidebar_width`, `sftp_split_ratio`, `sftp_drawer_height`.
- **Auto-Backup**: `auto_backup_enabled`, `auto_backup_interval_hours`.
- **SFTP (`sftp` & browser options)**: `default_local_dir`, `default_remote_dir`, `max_concurrent_transfers`, `enable_resume`, `verify_upload_sha256`, `sha256_helper_path`, `chunk_size_kb`, `backup_dir`, `file_type_mappings` (bilingual `label_zh` / `label_en`), `sftp_keepalive_secs`, `sftp_show_hidden`, `sftp_allow_multiple`, `sftp_auto_hide_transfers`.
- **MCP (`mcp`)**: `enabled`, `host` (`127.0.0.1` or `0.0.0.0`), `port` (default `17891`), `token`, `allow_local_exec`, `allow_remote_exec`, `allow_file_read`, `allow_file_write`, `timeout_secs`, `denied_commands`.
- **Per-Host & Local Shell Extras**: `host_extras` (`keepalive_secs`, `env_vars`, `auto_reconnect`, `detect_tmux`, `show_running_cmd`, `tags`), `custom_local_profiles` (`executable`, `args`, `starting_dir`, `env_vars`, `color`, `icon`).
- **Plugins & Quick Snippets**: `disabled_plugins`, `uninstalled_plugins`, `hidden_local_shells`, `quick_snippets`.

> **Compatibility Rule**: All new `AppSettings` fields must carry `#[serde(default)]` so existing SQLite `app_settings` records deserialize cleanly.
