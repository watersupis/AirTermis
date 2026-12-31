# Build, Test, and Package

## Local Development Checks

```powershell
# Full workspace check (main app, standalone SFTP, headless MCP)
cargo check --workspace --all-targets

# Verify standalone SFTP profile (default-features = false)
cargo check -p airtermis-sftp

# Verify headless MCP server (zero GPUI dependency)
cargo check -p airtermis-mcp-server

# Run all unit tests (33 test suites)
cargo test --workspace
```

## Release Builds

```powershell
cargo build --release --bins
```

Artifacts under `target/release/` (`strip = "symbols"`, `lto = "thin"`):
- **Windows**: `airtermis.exe`, `airtermis-sftp.exe` (embedded app icon, console window hidden), `airtermis-mcp.exe`
- **macOS / Linux**: `airtermis`, `airtermis-sftp`, `airtermis-mcp`

## CI & Release Workflows (GitHub Actions)

| Workflow | Trigger | Description |
| --- | --- | --- |
| `pr-gates.yml` | Pull Request / Merge Group | Runs `cargo check --workspace` and `cargo test --workspace` on Windows, Ubuntu, and macOS |
| `windows-release.yml` | `v*` tag / manual dispatch | Runs `cargo build --release --bins` and uploads `AirTermis-<ver>-win-x64.zip` to GitHub Release |
| `macos-release.yml` | `v*` tag / manual dispatch | Builds all 3 binaries and uploads `AirTermis-<ver>-macos.tar.gz` to GitHub Release |
| `linux-release.yml` | `v*` tag / manual dispatch | Installs Linux GUI dependencies, builds all 3 binaries, and uploads `AirTermis-<ver>-linux-x64.tar.gz` |
| `wiki-pages.yml` | `main` push / release | Runs `gen_api_docs.py` / `gen_releases_wiki.py` and deploys VitePress via `npx vitepress build wiki` |
