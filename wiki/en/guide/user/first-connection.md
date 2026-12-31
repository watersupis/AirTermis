# First Connection and File Transfer

This guide assumes AirTermis is installed and you have authorized access to the target SSH host.

## Add and Connect to a Host

1. Create a host entry and fill in its name, address, port, and username. Optionally configure groups, color bar, keepalive interval, custom environment variables, auto-reconnect, or post-connect `tmux` detection.
2. Choose password or private-key authentication. Saved passwords and passphrases are automatically encrypted at rest (`enc:v1`) in `~/.airtermis/airtermis.db` using the local `.vault.key` (backward-compatible with legacy plaintext rows), while private key files stay on local disk.
3. Save and double-click the host to connect, or use the Welcome inline Quick Connect form / `Ctrl+K` Quick Search.
4. **TOFU Server Public Key Verification**: On first connection to `host:port`, AirTermis records the server's public key algorithm and SHA-256 fingerprint in `~/.airtermis/known_hosts.json`. If the remote key changes unexpectedly on a future connection, AirTermis blocks the connection to prevent MITM attacks. If the server was legitimately reinstalled, reset trusted fingerprints in **Settings → Security** before reconnecting.

Error messages and logs automatically mask raw IPs, ports, usernames, and private key paths, displaying only the host alias.

## Use the Terminal Workspace

Connected SSH sessions open in the central tab workspace, with live RTT latency (`ms`) and session duration (`HH:MM:SS`) in the status bar. Tabs switch between sessions, while split panes organize layout without merging sessions.

## Open and Tear Out SFTP

1. Ensure the built-in `sftp` plugin (and its `ssh` dependency) are enabled.
2. Select a host and click the folder icon in the Hosts toolbar or choose **Open SFTP** from the context menu.
3. **Cross-Process Tear-Out & Dock-Back**: Drag an SFTP tab outside the main `AirTermis` window to launch or hand it off to the standalone `airtermis-sftp` window; drag a tab out of `airtermis-sftp` to dock it back into `AirTermis` and automatically bring the main window to the foreground.

## Transfer Files & Directory Actions

- Drag from Local to Remote to upload; drag from Remote to Local to download; drag within a pane to move.
- Right-click any blank area in either pane to **Refresh**, create a **New Folder / New File** (auto-focusing inline rename immediately after creation), **Paste Here**, **Open Terminal Here**, or **Copy Path**.
- Name conflicts open a unified conflict resolution dialog (Overwrite / Skip / Cancel / Decide per item with Rename Copy).
- **Post-Transfer SHA-256 Verification**: When enabled in **Settings → SFTP**, completed uploads and downloads compare local and remote SHA-256 digests. If the remote server lacks `sha256sum` / `openssl` / `python3`, transfers still succeed without blocking, and a red install suggestion tailored to the remote package manager appears at the top of the transfer box until a future verification passes.
- Remote deletion offers **Backup before Delete**, archiving targets inside a private `0700` remote temp directory (`mktemp -d`), downloading the archive locally, and verifying non-empty local storage before deleting remote items.

## Bookmarks, Sync, and Operation History

The SFTP bottom drawer integrates **Bookmarks**, **Operation Logs** (synced to global System Logs with local and remote undo, including restoring deleted remote backups), **Sync** (local-to-remote, remote-to-local, or bidirectional with comma-separated exclude patterns; orphan deletion disabled), and **Transfers**.

## Built-In Code Editor

Double-clicking a local or remote text file (or choosing **Edit**) opens the **EditPlus-style popup CodeEditor**:
- Features line numbers, word wrap, font-size controls, auto-indent, CRLF/LF preservation, native CJK IME input, `Ctrl+A` select-all, `Ctrl+C` / `Ctrl+X` / `Ctrl+V`, `Ctrl+Z` undo, click-to-column cursor placement, and viewport row virtualization for large files (`> 400` lines).
- Built-in pure-Rust formatter supports JSON prettify/minify, XML/HTML tag indentation, and brace-style code indentation.
- **Data Safety Guard**: Binary files and files larger than **2 MB** are safely blocked from in-app text editing to prevent truncated saves from corrupting the original file.

See [Troubleshooting](./troubleshooting) if you encounter a changed host key or network error.
