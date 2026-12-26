# External Plugin Development Guide

HyperShell external plugins are packaged as standard ZIP archives with the **`.hsplugin`** extension, installed under `~/.hypershell/plugins/<plugin-id>/`. By declaring permissions and UI slots in `plugin.json`, any external plugin can attach buttons and menu items to the workbench without modifying host code.

## 1. Quick Start (In-App Scaffold)

1. Open **Plugins** from the left activity bar.
2. Click **`+ New External Plugin Template`** to scaffold a runnable plugin under `~/.hypershell/plugins/org.hypershell.custom-plugin-N/`.
3. Customize `plugin.json` (`name`, `version`, `permissions`, `contributions`, `command`, `args`).
4. Refresh and restart HyperShell to see your new slot entries in the host context menu and SSH terminal toolbar.

## 2. Example `plugin.json`

```json
{
  "id": "org.example.health-check",
  "name": "Host Health Check",
  "version": "0.1.0",
  "description": "Runs a custom local diagnostic script for the selected host",
  "builtin": false,
  "permissions": ["local_exec", "ui_panel"],
  "capabilities": [],
  "contributions": [
    {
      "id": "health-check.host-menu",
      "slot": "host_context_menu",
      "label": "Run Health Check",
      "icon": "activity",
      "tooltip": "Execute diagnostic script via host gateway",
      "required_permissions": ["local_exec"]
    },
    {
      "id": "health-check.term-btn",
      "slot": "terminal_toolbar",
      "label": "Health Check",
      "icon": "activity",
      "required_permissions": ["local_exec"]
    }
  ],
  "command": "pwsh.exe",
  "args": [
    "-NoLogo",
    "-NoProfile",
    "-Command",
    "Write-Output \"Checked host: $env:HYPERSHELL_HOST_NAME ($env:HYPERSHELL_HOST_ID)\""
  ]
}
```

## 3. Packaging, Batch Install & Uninstall

### In-App UI
- **Package**: Click **Pack** on any directory-based external plugin to generate `~/.hypershell/packages/<id>-<version>.hsplugin`.
- **Multi-Select Install / Update**: Click **Install / Update Plugins (Multi-select)** to pick one or more `.hsplugin` / `.zip` files at once (existing IDs are updated; new IDs are installed).
- **Uninstall**: Every external plugin can be uninstalled from the Plugins panel.

### CLI Commands
```powershell
# Package a plugin directory into .hsplugin
cargo run --bin hypershell -- --pack-plugin path/to/my-plugin --out my-plugin-0.1.0.hsplugin

# Install or update a .hsplugin package
cargo run --bin hypershell -- --install-plugin my-plugin-0.1.0.hsplugin

# Uninstall an external plugin
cargo run --bin hypershell -- --uninstall-plugin org.example.health-check
```

## 4. Versioning & Decoupling Rules

- **Independent Semver**: Every plugin starts at `0.1.0` and increments its own version (`0.1.1`, etc.) on each update. Workspace Rust plugin crates keep `Cargo.toml` and `plugin.json` in sync.
- **Zero Coupling**: Plugins must not depend on each other or private host UI state; all UI entries and host interactions go through [`crates/plugin-api`](../plugin-api).
- **No Credential Leakage**: Only non-secret metadata (`HYPERSHELL_HOST_ID`, `HYPERSHELL_HOST_NAME`) is injected into external plugin processes.
