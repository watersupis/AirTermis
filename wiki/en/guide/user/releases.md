# Release Notes

> Current version: **v1.0.0** · Automatically generated from Git commit history by `scripts/gen_releases_wiki.py` on every push.

## Latest Release

- **OxTermis v1.0.0** — Native Rust + GPUI 0.3 desktop SSH / SFTP / MCP workbench with standalone `oxtermis`, `oxtermis-sftp`, and `oxtermis-mcp` binaries.
- Visit [GitHub Releases](https://github.com/watersupis/OxTermis/releases) for prebuilt binaries and release artifacts.

## Commit History (Auto-Synced)

### 2026-12-27

**✨ Features**

- feat: add local terminal hover submenu, iconize local sidebar toolbar, enforce plugin dependency cascade, and complete button tooltips ([`01e98e4`](https://github.com/watersupis/OxTermis/commit/01e98e49940b1d0d57eea49ac086a16414cfd209))
- feat: release OxTermis v1.0.0 with isolated SSH/SFTP/MCP runtimes, EditPlus editor, SFTP tab handoff, auto-backup, and auto-synced wiki ([`5a4af51`](https://github.com/watersupis/OxTermis/commit/5a4af514392f328321342f4b420e2d53d8f2e698))

**🐛 Bug Fixes**

- fix(ci): install vitepress locally before building wiki ([`c6acb73`](https://github.com/watersupis/OxTermis/commit/c6acb73c395c906a28e9d6bf5b2638ff70de0d9a))

### 2026-12-26

**✨ Features**

- feat: polish themes, terminal auto-highlight, cursor shapes, privacy, about page, and standalone mcp/sftp binaries ([`336e84d`](https://github.com/watersupis/OxTermis/commit/336e84dc1abb552a71a986050ed396bb8dd75bde))

**⚡ Improvements & Refactors**

- refactor: modularize UI crates, strip SFTP compile-time deps, add Javadoc-style API docs and release profile ([`2f0e50a`](https://github.com/watersupis/OxTermis/commit/2f0e50aec531c8e8720f8383a324e17e3c2df4ef))

**📚 Docs & Maintenance**

- chore: rebrand project to OxTermis with new logo, icon, migration, and API docs ([`7cce8f8`](https://github.com/watersupis/OxTermis/commit/7cce8f82e10a800d79772c76a6f541595f5d8c9e))

### 2026-12-23

**📚 Docs & Maintenance**

- Prevent duplicate HyperShell GUI instances ([`a5a2084`](https://github.com/watersupis/OxTermis/commit/a5a2084cdd3d5a287e65be7984da20d694cb83bc))

### 2026-12-22

**✨ Features**

- feat: upgrade deps, decouple plugin capabilities/versions, polish tabs and SFTP inline rename ([`4343e17`](https://github.com/watersupis/OxTermis/commit/4343e17a52a11b3c0f34ebced0be09e45bad0251))
- feat: add GPUI IME Chinese input, WSL SFTP drives, inline rename/editor, MCP audit logs, and SFTP delete details ([`6432d7e`](https://github.com/watersupis/OxTermis/commit/6432d7e9b9e333c0665d243287cf60ee658bcbcd))

**🐛 Bug Fixes**

- fix(sftp): align inline rename TextInput height inside file list rows ([`2036ae9`](https://github.com/watersupis/OxTermis/commit/2036ae9745fc912fd555ec5c4f799151d71be9ae))

### 2026-12-20

**✨ Features**

- feat: initial OxTermis Rust/GPUI workspace (inspired by HyperShell, MIT) ([`a169e1f`](https://github.com/watersupis/OxTermis/commit/a169e1f18ee00684af0f434e4dc5c57e5478d98e))

**📚 Docs & Maintenance**

- docs: remove CLAUDE.md, rewrite AGENTS.md/CONTEXT.md, update bilingual Wiki, and optimize .gitignore ([`ea6e85f`](https://github.com/watersupis/OxTermis/commit/ea6e85f04fb2143522873a2fc18a200d1f6a4965))
- chore: rename app crate and binary from hypershell-gpui to hypershell ([`b5e67fd`](https://github.com/watersupis/OxTermis/commit/b5e67fd52cdf6d7ff6bc24bf71cc06fe9f1b59d9))

