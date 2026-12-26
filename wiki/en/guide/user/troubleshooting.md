# Troubleshooting

## A Feature Button or Panel Is Missing

Open **Plugins** from the left activity bar and verify that the plugin providing that capability is enabled. After enabling, disabling, installing, updating, or uninstalling any plugin, **restart HyperShell** so all permissions and UI slots take full effect.

## Quick Commands Shows a Frosted-Glass Overlay

Quick Commands and Command Broadcast enforce a **Host Terminal Focus Guard**:
- When Broadcast is OFF, switch to an active **SSH host terminal tab** and the overlay clears automatically.
- To send commands to multiple hosts at once, focus an SSH host terminal tab and toggle **Broadcast**.

## SSH Connection Fails or Hangs

1. Verify hostname, port, username, and authentication method (key file / password / SSH agent), and test with `ssh -v user@host` in your system shell to confirm network and `ProxyJump` reachability.
2. Check the reachability dot next to each host in the sidebar (green = TCP reachable, red = unreachable).
3. Strip passwords, private keys, and sensitive hostnames before sharing logs.

## SFTP Remote Delete Fails or Directory Loads Slowly

- HyperShell uses a persistent `russh-sftp` connection pool and isolates protocol errors (`Permission denied`, `No such file`) from transport drops so healthy connections are never evicted. Non-empty remote directory deletion safely falls back to recursive cleanup while blocking root `/` deletion.
- High-latency hosts display a centered loading spinner while remote directory listings load.

## Inline Rename or CJK IME Input

- Single-click a selected filename in SFTP to enter inline rename; press `Enter`, click any blank area (including the blank space on the same row), or click Refresh to auto-save and close (`Esc` cancels).
- Both the terminal and all inputs implement GPUI's native `EntityInputHandler` for CJK IME composition and `CapsLock` + `Shift` uppercase handling.

## MCP Clients Cannot Reach HyperShell

1. Ensure the built-in `mcp` plugin is enabled and **Settings → MCP** has the server turned on.
2. For WSL2 or LAN clients connecting to a Windows host, enable **Allow WSL / LAN (`0.0.0.0`)** and pass `Authorization: Bearer <token>`.
3. Open **System Logs** and filter by `MCP` to inspect timestamps, tool names, arguments, and error responses.
