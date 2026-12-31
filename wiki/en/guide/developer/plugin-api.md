# Plugin API & Extension Slots Reference

AirTermis's plugin contract is defined in [`crates/plugin-api/src/lib.rs`](https://github.com/watersupis/AirTermis/blob/main/crates/plugin-api/src/lib.rs). Built-in and external plugins share a single manifest schema (`PluginDescriptor` / `plugin.json`), permission model (`PluginPermission`), capability flags (`PluginCapability`), and declarative UI extension slots (`PluginSlot` / `PluginContribution`).

## 1. `plugin.json` Manifest Fields

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` | Globally unique plugin ID; external plugins use reverse-domain `org.<vendor>.<name>` (alphanumeric, `.`, `-`, `_` only) |
| `name` | `string` | Human-readable display name |
| `version` | `string` | Independent semver starting at `0.1.0`; incremented on every update to that plugin (e.g., `0.1.1`) |
| `description` | `string` | Short summary shown in Plugins panel |
| `builtin` | `bool` | Built-in flag (always forced to `false` for externally installed packages) |
| `permissions` | `PluginPermission[]` | Least-privilege permissions displayed as badges and enforced by the host gateway |
| `capabilities` | `PluginCapability[]` | Core capabilities provided by the plugin |
| `contributions` | `PluginContribution[]` | Declarative UI entries registered into generic host slots |
| `command` | `string?` | Default executable for external plugins |
| `args` | `string[]` | Default command arguments |

## 2. Permission Model (`PluginPermission`)

| JSON Value | Meaning |
| --- | --- |
| `ssh_exec` | Execute commands on remote SSH hosts |
| `sftp_access` | Read/write remote SFTP filesystems |
| `terminal_write` | Send input to focused or broadcast terminal sessions |
| `local_exec` | Run local commands / external plugin executables through the host gateway |
| `network_listen` | Bind local/LAN network sockets (e.g., MCP HTTP server, SSH tunnels) |
| `system_logs` | Read or display global SQLite audit logs |
| `ui_panel` | Register UI contributions into host slots |

## 3. Generic UI Extension Slots (`PluginSlot`)

Neither the host framework nor any plugin may hardcode conditions for another plugin ID. Every UI entry is declared via `contributions` and rendered dynamically by iterating `slot_contributions(slot)`:

| JSON Value | Host Mount Point | Passed Context |
| --- | --- | --- |
| `activity_bar` | Left activity bar icon button | Selected `host_id` / `host_name` |
| `terminal_toolbar` | Floating toolbar in SSH terminal tabs | Active terminal's `host_id` / `host_name` / `active_tab_title` |
| `host_context_menu` | SSH host right-click menu | Target `host_id` / `host_name` |
| `host_properties_action` | Host Properties modal footer | Inspected `host_id` / `host_name` |
| `settings_tab` | Settings modal sidebar navigation | Global settings context |
| `ops_tab` | Ops panel top sub-tabs | Active Ops `host_id` |
| `plugin_action` | Plugins panel card actions | Global context |

## 4. Permission-Gated Execution Gateway (`PluginInvocationContext`)

- External plugin contributions execute via `run_plugin_contribution`, which verifies `local_exec` plus every `required_permissions` entry declared on the contribution.
- Only **non-secret** environment variables are injected (`AIRTERMIS_PLUGIN_ID`, `AIRTERMIS_PLUGIN_VERSION`, `AIRTERMIS_HOST_ID`, `AIRTERMIS_HOST_NAME`, `AIRTERMIS_ACTIVE_TAB`). Passwords and private keys are never passed.
- Outputs and failures are audited in SQLite `system_logs` and surfaced via Toast notifications.

## 5. Lifecycle, Dependency Cascade & Mandatory Restart

- All plugins support enable/disable; disabling core plugins such as `ssh` cascades to dependent capabilities (`sftp`, `tunnels`, `host-monitor`, `process-manager`, `docker-manager`), and disabling `mcp` or `tunnels` stops their background listeners immediately.
- All external plugins support uninstall and multi-select `.hsplugin` batch install/update.
- Each change opens a dismissible restart prompt (allowing batch plugin management), and closing the Plugins tab with pending changes shows a non-dismissible restart modal so all state and background services reload cleanly.
