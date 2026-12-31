# Troubleshooting

## A Feature Button or Panel Is Missing

Open **Plugins** from the left activity bar and verify that the plugin providing that capability is enabled (note: disabling `ssh` cascades to SFTP, Tunnels, Host Monitor, Process Manager, and Docker Manager). After enabling, disabling, installing, updating, or uninstalling any plugin, **restart AirTermis** so all permissions and UI slots take full effect.

## Quick Commands Shows a Frosted-Glass Overlay

Quick Commands and Command Broadcast enforce a **Host Terminal Focus Guard**:
- When Broadcast is OFF, switch to an active **terminal tab** and the overlay clears automatically.
- To send commands to multiple hosts at once, focus an active terminal tab and toggle **Broadcast**.

## SSH Fails with “Host public key changed” or Connection Error

1. **TOFU Public Key Mismatch**: If the remote server was reinstalled or rotated its SSH host key, AirTermis rejects the connection to prevent MITM attacks. After verifying via a trusted channel, open **Settings → Security** and click **Reset Trusted Fingerprints** (or remove the host entry from `~/.airtermis/known_hosts.json`) before reconnecting.
2. **Other Connection Failures**: Verify hostname, port, username, and authentication method (key file / password), test with `ssh -v user@host`, and check the reachability dot in the sidebar (green = TCP reachable, red = unreachable).
3. In-app errors and MCP logs mask raw IPs, ports, usernames, and private key paths by default.

## SFTP Red SHA-256 Warning or Large Files Cannot Be Edited Directly

- **Missing Remote SHA-256 Tool**: When post-transfer SHA-256 verification is enabled and the remote host lacks `sha256sum` / `openssl` / `python3`, transfers still succeed and a red install command tailored to the remote package manager appears at the top of the transfer box until the next check succeeds.
- **Binary or `> 2 MB` Files**: To prevent truncated saves from corrupting original files, the built-in CodeEditor blocks binary files and files larger than 2 MB; download them and edit locally with an external editor.
- **Connection Pool & Non-Empty Delete**: Only explicit protocol errors (`Permission denied`, `No such file`, etc.) retain the pooled session; transport drops automatically evict and reconnect. Non-empty remote directory deletion safely falls back to recursive cleanup while blocking `/`.

## Inline Rename or CJK IME Input

- Single-click a selected filename in SFTP to enter inline rename; right-clicking blank space → **New Folder / New File** also creates and auto-focuses inline rename. Press `Enter`, click blank space, or Refresh to commit (`Esc` cancels).
- The terminal, all `TextInput` fields, and the popup `CodeEditor` implement GPUI's native `EntityInputHandler` for CJK IME input and `CapsLock` handling.

## MCP Clients Cannot Reach AirTermis

1. Ensure the built-in `mcp` plugin is enabled and **Settings → MCP** has the server running (or launch standalone `airtermis-mcp`).
2. For WSL2 or LAN clients (`0.0.0.0`), ensure **Bearer Token is non-empty** and passed via `Authorization: Bearer <token>` (non-loopback bindings reject empty tokens).
3. If a command is rejected, check **Settings → MCP → Command Denylist** and inspect per-client audit logs under **System Logs → MCP**.
