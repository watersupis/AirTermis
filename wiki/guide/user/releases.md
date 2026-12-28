# 版本更新记录

> 当前版本：**v1.0.0** · 本页面由 `scripts/gen_releases_wiki.py` 在每次提交推送时自动从 Git 提交记录生成。

## 最新发布版本

- **OxTermis v1.0.0** — 原生 Rust + GPUI 0.3 桌面端 SSH / SFTP / MCP 终端工作台，支持独立打包 `oxtermis.exe`、`oxtermis-sftp.exe`、`oxtermis-mcp.exe`。
- 前往 [GitHub Releases](https://github.com/watersupis/OxTermis/releases) 下载预编译安装包或查看发行说明。

## 提交更新历史（自动同步）

### 2026-12-27

**✨ 新功能**

- feat: add local terminal hover submenu, iconize local sidebar toolbar, enforce plugin dependency cascade, and complete button tooltips ([`01e98e4`](https://github.com/watersupis/OxTermis/commit/01e98e49940b1d0d57eea49ac086a16414cfd209))
- feat: release OxTermis v1.0.0 with isolated SSH/SFTP/MCP runtimes, EditPlus editor, SFTP tab handoff, auto-backup, and auto-synced wiki ([`5a4af51`](https://github.com/watersupis/OxTermis/commit/5a4af514392f328321342f4b420e2d53d8f2e698))

**🐛 问题修复**

- fix(ci): install vitepress locally before building wiki ([`c6acb73`](https://github.com/watersupis/OxTermis/commit/c6acb73c395c906a28e9d6bf5b2638ff70de0d9a))

### 2026-12-26

**✨ 新功能**

- feat: polish themes, terminal auto-highlight, cursor shapes, privacy, about page, and standalone mcp/sftp binaries ([`336e84d`](https://github.com/watersupis/OxTermis/commit/336e84dc1abb552a71a986050ed396bb8dd75bde))

**⚡ 优化与重构**

- refactor: modularize UI crates, strip SFTP compile-time deps, add Javadoc-style API docs and release profile ([`2f0e50a`](https://github.com/watersupis/OxTermis/commit/2f0e50aec531c8e8720f8383a324e17e3c2df4ef))

**📚 文档与工程**

- chore: rebrand project to OxTermis with new logo, icon, migration, and API docs ([`7cce8f8`](https://github.com/watersupis/OxTermis/commit/7cce8f82e10a800d79772c76a6f541595f5d8c9e))

### 2026-12-23

**📚 文档与工程**

- Prevent duplicate HyperShell GUI instances ([`a5a2084`](https://github.com/watersupis/OxTermis/commit/a5a2084cdd3d5a287e65be7984da20d694cb83bc))

### 2026-12-22

**✨ 新功能**

- feat: upgrade deps, decouple plugin capabilities/versions, polish tabs and SFTP inline rename ([`4343e17`](https://github.com/watersupis/OxTermis/commit/4343e17a52a11b3c0f34ebced0be09e45bad0251))
- feat: add GPUI IME Chinese input, WSL SFTP drives, inline rename/editor, MCP audit logs, and SFTP delete details ([`6432d7e`](https://github.com/watersupis/OxTermis/commit/6432d7e9b9e333c0665d243287cf60ee658bcbcd))

**🐛 问题修复**

- fix(sftp): align inline rename TextInput height inside file list rows ([`2036ae9`](https://github.com/watersupis/OxTermis/commit/2036ae9745fc912fd555ec5c4f799151d71be9ae))

### 2026-12-20

**✨ 新功能**

- feat: initial OxTermis Rust/GPUI workspace (inspired by HyperShell, MIT) ([`a169e1f`](https://github.com/watersupis/OxTermis/commit/a169e1f18ee00684af0f434e4dc5c57e5478d98e))

**📚 文档与工程**

- docs: remove CLAUDE.md, rewrite AGENTS.md/CONTEXT.md, update bilingual Wiki, and optimize .gitignore ([`ea6e85f`](https://github.com/watersupis/OxTermis/commit/ea6e85f04fb2143522873a2fc18a200d1f6a4965))
- chore: rename app crate and binary from hypershell-gpui to hypershell ([`b5e67fd`](https://github.com/watersupis/OxTermis/commit/b5e67fd52cdf6d7ff6bc24bf71cc06fe9f1b59d9))

