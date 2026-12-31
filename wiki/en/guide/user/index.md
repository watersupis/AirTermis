# User Guide

AirTermis v1.0.0 is a native desktop SSH operations workbench built with **Rust + GPUI**. Manage SSH hosts, local shells, and WSL distros alongside dual-pane SFTP, SSH tunnels, a native HTTP MCP server, multiline Quick Commands with Broadcast, and modular `.hsplugin` extensions.

## Getting Started

- [First Connection & File Transfer](./first-connection): Add hosts, configure key/password auth, open terminals, tear out standalone SFTP tabs, and use the built-in code editor.
- [Local Shells & WSL](./local-and-serial): Auto-detect PowerShell / CMD / Git Bash / WSL and configure custom local profiles.
- [Settings & Data](./settings): Configure themes, terminal options, SFTP transfer policies, MCP server, and SQLite backups.
- [Features & Plugin Catalog](./features): Full feature matrix, built-in/external plugin list, and versioning rules.
- [Releases](./releases): Highlights of the v1.0.0 Rust + GPUI rewrite and legacy archive info.
- [Troubleshooting](./troubleshooting): Diagnose SSH/SFTP, IME input, MCP auth, and plugin lifecycle issues.

## Common Workflows

1. **Single-click** a host in the sidebar to select it, **double-click** to open an SSH terminal, or click the folder icon in the Hosts header to open SFTP for the selected host.
2. Press `Ctrl+K` for Quick Search to jump across hosts, local shells, and workbench views.
3. Open **Quick Commands** on the right sidebar to run multiline snippets, or focus a host SSH terminal and toggle **Broadcast** to dispatch commands to multiple hosts simultaneously.
4. Open **Plugins** from the left activity bar to enable/disable built-in or external plugins, multi-select install/update `.hsplugin` archives, and restart when prompted.
