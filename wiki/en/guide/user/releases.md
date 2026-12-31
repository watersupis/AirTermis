# Release Notes

> Current version: **v1.0.0** · Automatically generated from Git commit history by `scripts/gen_releases_wiki.py` on every push.

## Latest Release

- **AirTermis v1.0.0** — Native Rust + GPUI 0.3 desktop SSH / SFTP / MCP workbench with standalone `airtermis`, `airtermis-sftp`, and `airtermis-mcp` binaries.
- Visit [GitHub Releases](https://github.com/watersupis/AirTermis/releases) for prebuilt binaries and release artifacts.

## Commit History (Auto-Synced)

### 2026-12-30

**🐛 Bug Fixes**

- fix(docs): deduplicate generated VitePress heading anchors in gen_api_docs.py ([`6f5ce623`](https://github.com/watersupis/AirTermis/commit/6f5ce6230bd07bcb655e68b3815abcc7d2154906))

**⚡ Improvements & Refactors**

- refactor(core,ssh,storage,mcp,ui): decouple crates, harden security, wire settings, upgrade CodeEditor, and sync docs ([`cee7184e`](https://github.com/watersupis/AirTermis/commit/cee7184e84245d2fb72d82f39420ecaac53fb621))

**📚 Docs & Maintenance**

- docs(wiki): split VitePress sidebars for User Guide, Developer Guide, and API Reference ([`7aa528d2`](https://github.com/watersupis/AirTermis/commit/7aa528d24173f5cfbf79dc39bd46505f01c32b0a))

### 2026-12-28

**✨ Features**

- feat(ci): generate structured GitHub Release notes from commits between tags ([`5756cb7c`](https://github.com/watersupis/AirTermis/commit/5756cb7c347690004797e056b3fd7b4be192c4ff))
- feat: fix submenu clipping, persist panel layout ratios, style desktop drag pill, and complete Rust API docs for v1.0.0 ([`e25c03cd`](https://github.com/watersupis/AirTermis/commit/e25c03cd63ffe21a135665b00319d3ac08994f8a))

**🐛 Bug Fixes**

- fix(ui,mcp): hide console window on background commands, offset tooltips, and unify spinning refresh indicators ([`bd660503`](https://github.com/watersupis/AirTermis/commit/bd6605039874711896fbb5efebc0b3230ecee0cb))
- fix(ci): update release workflows to build and package oxtermis, oxtermis-sftp, and oxtermis-mcp ([`ec65e708`](https://github.com/watersupis/AirTermis/commit/ec65e708df854a5f29ef8e329aaacc91d656a53e))

### 2026-12-27

**✨ Features**

- feat: add local terminal hover submenu, iconize local sidebar toolbar, enforce plugin dependency cascade, and complete button tooltips ([`01e98e49`](https://github.com/watersupis/AirTermis/commit/01e98e49940b1d0d57eea49ac086a16414cfd209))
- feat: release OxTermis v1.0.0 with isolated SSH/SFTP/MCP runtimes, EditPlus editor, SFTP tab handoff, auto-backup, and auto-synced wiki ([`5a4af514`](https://github.com/watersupis/AirTermis/commit/5a4af514392f328321342f4b420e2d53d8f2e698))

**🐛 Bug Fixes**

- fix(ci): install vitepress locally before building wiki ([`c6acb73c`](https://github.com/watersupis/AirTermis/commit/c6acb73c395c906a28e9d6bf5b2638ff70de0d9a))

### 2026-12-26

**✨ Features**

- feat: polish themes, terminal auto-highlight, cursor shapes, privacy, about page, and standalone mcp/sftp binaries ([`336e84dc`](https://github.com/watersupis/AirTermis/commit/336e84dc1abb552a71a986050ed396bb8dd75bde))

**⚡ Improvements & Refactors**

- refactor: modularize UI crates, strip SFTP compile-time deps, add Javadoc-style API docs and release profile ([`2f0e50ae`](https://github.com/watersupis/AirTermis/commit/2f0e50aec531c8e8720f8383a324e17e3c2df4ef))

**📚 Docs & Maintenance**

- chore: rebrand project to OxTermis with new logo, icon, migration, and API docs ([`7cce8f82`](https://github.com/watersupis/AirTermis/commit/7cce8f82e10a800d79772c76a6f541595f5d8c9e))

### 2026-12-23

**📚 Docs & Maintenance**

- Prevent duplicate HyperShell GUI instances ([`a5a2084c`](https://github.com/watersupis/AirTermis/commit/a5a2084cdd3d5a287e65be7984da20d694cb83bc))

### 2026-12-22

**✨ Features**

- feat: upgrade deps, decouple plugin capabilities/versions, polish tabs and SFTP inline rename ([`4343e17a`](https://github.com/watersupis/AirTermis/commit/4343e17a52a11b3c0f34ebced0be09e45bad0251))
- feat: add GPUI IME Chinese input, WSL SFTP drives, inline rename/editor, MCP audit logs, and SFTP delete details ([`6432d7e9`](https://github.com/watersupis/AirTermis/commit/6432d7e9b9e333c0665d243287cf60ee658bcbcd))

**🐛 Bug Fixes**

- fix(sftp): align inline rename TextInput height inside file list rows ([`2036ae97`](https://github.com/watersupis/AirTermis/commit/2036ae9745fc912fd555ec5c4f799151d71be9ae))

### 2026-12-20

**✨ Features**

- feat: initial OxTermis Rust/GPUI workspace (inspired by HyperShell, MIT) ([`a169e1f1`](https://github.com/watersupis/AirTermis/commit/a169e1f18ee00684af0f434e4dc5c57e5478d98e))

**📚 Docs & Maintenance**

- docs: remove CLAUDE.md, rewrite AGENTS.md/CONTEXT.md, update bilingual Wiki, and optimize .gitignore ([`ea6e85f0`](https://github.com/watersupis/AirTermis/commit/ea6e85f04fb2143522873a2fc18a200d1f6a4965))
- chore: rename app crate and binary from hypershell-gpui to hypershell ([`b5e67fd5`](https://github.com/watersupis/AirTermis/commit/b5e67fd52cdf6d7ff6bc24bf71cc06fe9f1b59d9))

