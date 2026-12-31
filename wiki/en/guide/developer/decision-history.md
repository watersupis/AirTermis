# Decision History

Key architectural decisions shaping AirTermis v1.0.0.

## 1. Native Rust + GPUI Rewrite (v1.0.0)
- **Context**: Legacy v0.3.3 (Electron + React + xterm.js) incurred high memory overhead, native Node ABI rebuild friction, and cross-process IPC serialization costs.
- **Decision**: Rebuilt on a pure Rust workspace (`gpui 0.3`, `alacritty_terminal 0.26`, `russh 0.66`, `russh-sftp 4.0`, `rusqlite 0.44`), archiving v0.3.3 on branch `legacy/electron` and tag `v0.3.3-electron-archive`.

## 2. Three Independent Binaries & Strict Compile-Time Decoupling
- **Context**: Early builds pulled `airtermis-terminal` and `gpui` into headless `airtermis-mcp` just for `detect_local_shells()`, and `airtermis-plugins` re-exported `airtermis-mcp` / `airtermis-ssh`.
- **Decision**:
  - Moved `LocalShellProfile`, `detect_local_shells()`, and shared single-instance/panic-hook startup helpers into `crates/core` (`shells.rs` / `startup.rs`), making `apps/airtermis-mcp` genuinely **zero-GPUI and zero-terminal**.
  - Reduced `plugins/builtin/{sftp,tunnels,mcp}` to pure metadata crates (`airtermis-plugin-api` only) and made `crates/ui` depend unconditionally on `crates/plugin-api` to eliminate drifted stub enums in `full_stubs.rs`.
  - Isolated SSH, SFTP, and MCP onto three separate named Tokio runtimes, bridging SFTP operations asynchronously via `spawn_sftp`.

## 3. Zero-Coupling Plugin Slots & Independent Semver
- **Decision**:
  - Defined `PluginPermission`, `PluginCapability`, `PluginSlot`, `PluginContribution`, and `PluginInvocationContext` in `crates/plugin-api`.
  - Adopted independent plugin semver starting at `0.1.0`, incrementing per plugin on each update, with dependency cascading (`ssh` → downstream plugins) and dismissible-then-mandatory restart prompts.

## 4. Secure Defaults (TOFU, Encrypted Vault & Alias Desensitization)
- **Decision**:
  - Enabled `~/.airtermis/known_hosts.json` TOFU SHA-256 server key verification by default and `enc:v1` (`SHA-256-CTR + MAC` via `.vault.key`) credential encryption in SQLite with transparent legacy plaintext reads.
  - Sanitized all SSH/MCP errors to host aliases, enforced mandatory non-empty Bearer tokens on non-loopback (`0.0.0.0`) MCP bindings, and ensured SSH command timeouts always return explicit errors rather than `exit_code = 0`.
  - Kept SFTP connection pool eviction strictly tied to transport failures (never broad `"failure"` substrings), streamed all uploads/downloads in constant 256 KB chunks, and used `umask 077 && mktemp -d` for remote backups.
