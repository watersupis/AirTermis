# 构建、测试与打包

## 日常开发验证

```powershell
# 全工作区检查（覆盖完整主程序、独立 SFTP 与无头 MCP）
cargo check --workspace --all-targets

# 单独验证独立 SFTP 精简特性（default-features = false）
cargo check -p airtermis-sftp

# 单独验证无头 MCP（零 GPUI 依赖）
cargo check -p airtermis-mcp-server

# 运行全部单元测试（33 个测试套件）
cargo test --workspace
```

## Release 发布构建

```powershell
cargo build --release --bins
```

编译产物位于 `target/release/`（Release Profile 默认开启 `strip = "symbols"` 与 `lto = "thin"`）：
- **Windows**：`airtermis.exe`、`airtermis-sftp.exe`（均嵌入应用图标并隐藏控制台黑窗）、`airtermis-mcp.exe`
- **macOS / Linux**：`airtermis`、`airtermis-sftp`、`airtermis-mcp`

## CI 与自动发布（GitHub Actions）

仓库 `.github/workflows/` 包含以下自动化流程：

| Workflow | 触发条件 | 说明 |
| --- | --- | --- |
| `pr-gates.yml` | Pull Request / Merge Group | 在 Windows、Ubuntu、macOS 上执行 `cargo check --workspace` 与 `cargo test --workspace` |
| `windows-release.yml` | `v*` 标签或手动触发 | 执行 `cargo build --release --bins` 打包三款二进制为 `AirTermis-<ver>-win-x64.zip` 并发布至 GitHub Release |
| `macos-release.yml` | `v*` 标签或手动触发 | 构建三款二进制并打包 `AirTermis-<ver>-macos.tar.gz` 上传至 GitHub Release |
| `linux-release.yml` | `v*` 标签或手动触发 | 安装系统图形依赖后构建三款二进制并打包 `AirTermis-<ver>-linux-x64.tar.gz` 上传至 GitHub Release |
| `wiki-pages.yml` | `main` 分支变更或发布触发 | 运行 `gen_api_docs.py` / `gen_releases_wiki.py` 并通过 `npx vitepress build wiki` 发布至 GitHub Pages |
