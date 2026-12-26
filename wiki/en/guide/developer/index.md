# Developer Guide

This guide is for HyperShell contributors and plugin authors. The Cargo workspace source, `plugin.json` manifests, and automated checks are the source of truth for current behavior.

## Developer Paths

- [Getting Started](./getting-started): Install the Rust toolchain and launch the desktop app, `--sftp-only`, or `--mcp-only`.
- [Architecture & Code Map](./architecture): Cargo workspace crates, GPUI 0.3 rendering, and zero-coupling plugin slots.
- [MCP & CLI Reference](./ipc-reference) and [Data Model & Storage](./data-model): Native HTTP MCP API, CLI flags, and SQLite schema.
- [Configuration & Data Directory](./configuration): `~/.hypershell/` layout and `AppSettings` conventions.
- [External Plugin Development](./plugins/): In-app scaffolding, `PluginSlot` declarations, `.hsplugin` packaging, and batch install/update.
- [Plugin API & Extension Slots](./plugin-api): `crates/plugin-api` permission model, slots, and security boundaries.
- [Build, Test & Release](./build-test): `cargo check`, `cargo test`, and release packaging.
- [Decision History](./decision-history): Architectural rationale behind the Rust + GPUI rewrite and plugin decoupling.

## Engineering Rules

- **Independent Plugin Versioning**: Every plugin starts at `0.1.0` and increments its own version (`Cargo.toml` + `plugin.json`) on each change.
- **Zero Coupling & Least Privilege**: Never hardcode plugin IDs in `crates/ui` and never couple plugins directly to each other; register UI entries via `PluginSlot` and guard execution via `PluginPermission`.
- **Backward-Compatible Settings**: Always annotate new `AppSettings` fields with `#[serde(default)]`.
