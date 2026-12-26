# Releases

## v0.4.0 — Native Rust + GPUI 0.3 Rewrite & Zero-Coupling Plugin Architecture

HyperShell v0.4.0 rewrites the desktop workbench in **native Rust + GPUI 0.3**, eliminating Electron / Chromium overhead and promoting the Rust workspace to the main branch:

- **Modernized Rust Stack**: `gpui 0.3.0`, `gpui_platform 0.3`, `russh 0.66`, `russh-sftp 4.0`, `alacritty_terminal 0.26`, `rusqlite 0.44`, `zip 9.10`, `tokio 1.55`.
- **Zero-Coupling Plugin Architecture**:
  - Added `PluginPermission`, `PluginCapability`, declarative `PluginSlot` UI registration (`ActivityBar`, `TerminalToolbar`, `HostContextMenu`, `HostPropertiesAction`, `SettingsTab`, `OpsTab`), and `HostContext` permission gateway.
  - Independent plugin semver starting at `0.1.0`, multi-select `.hsplugin` batch install/update, universal external uninstall, and mandatory restart flow on closing the Plugins tab.
- **Quick Commands + Broadcast Integration**: Multiline command CRUD, SSH host terminal focus guard, and bounded frosted-glass overlay prompt inside the right sidebar.
- **SFTP & UI Refinements**:
  - Automatic `\\wsl.localhost\<distro>\` local roots, click-to-rename inline editing with auto-save on blank click/refresh, remote file editor, and detailed deletion audit logs.
  - VS Code–style `<` / `>` horizontal panning for tab bar and SFTP breadcrumbs, seamless active-tab background merge, native CJK IME, and CapsLock uppercase fix.
- **Native MCP & Standalone Modes**: `--sftp-only` and `--mcp-only` modes with full MCP tool audit logging in SQLite.

> **Legacy Archive**: The final Electron / TypeScript version (`v0.3.3`) is preserved on branch `legacy/electron` and tag `v0.3.3-electron-archive`.

## v0.3.x and Earlier

See `CHANGELOG.md` in the repository root or visit [GitHub Releases](https://github.com/watersupis/HyperShell/releases).
