# Decision History

Key architectural decisions shaping HyperShell v0.4.0.

## 1. Native Rust + GPUI Rewrite (v0.4.0)
- **Context**: Legacy v0.3.3 (Electron + React + xterm.js) incurred high memory overhead, native Node ABI rebuild friction, and cross-process IPC serialization costs.
- **Decision**: Rebuilt on a pure Rust workspace (`gpui 0.3`, `alacritty_terminal 0.26`, `russh 0.66`, `russh-sftp 4.0`, `rusqlite 0.44`), archiving v0.3.3 on branch `legacy/electron` and tag `v0.3.3-electron-archive`.

## 2. Zero-Coupling Plugin Slots & Independent Semver (v0.4.0)
- **Context**: Earlier builds hardcoded plugin IDs in the host UI, allowed cross-plugin buttons, and coupled all plugin versions to the main app version.
- **Decision**:
  - Defined `PluginPermission`, `PluginCapability`, `PluginSlot`, `PluginContribution`, and `HostContext` in `crates/plugin-api`.
  - Adopted independent plugin semver starting at `0.1.0`, incrementing per plugin on each update.
  - Replaced host and cross-plugin conditional checks with generic `slot_contributions` iteration across ActivityBar, TerminalToolbar, HostContextMenu, HostPropertiesAction, SettingsTab, and OpsTab.
  - Enforced dismissible-then-mandatory restart prompts on plugin lifecycle changes.

## 3. Persistent SFTP Pool & Unified Conflict Pipeline
- **Decision**: Isolated SFTP protocol errors from transport drops so healthy pooled sessions are never evicted; unified uploads, downloads, and local/remote copy-move into one conflict-decision and progress pipeline with pre-delete local backups and global undoable logs.
