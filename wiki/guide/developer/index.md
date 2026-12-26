# 开发者指南

本指南面向 HyperShell 贡献者与插件作者。仓库内的 Cargo Workspace 源码、`plugin.json` 清单与自动化检查是当前行为的权威事实来源。

## 开发路径

- [环境搭建与启动](./getting-started)：安装 Rust 工具链、运行桌面端、`--sftp-only` 与 `--mcp-only` 模式。
- [架构与代码地图](./architecture)：理解 Cargo Workspace 分层、GPUI 0.3 渲染与零耦合插件槽位体系。
- [MCP 与 CLI 接口参考](./ipc-reference)、[数据模型与存储](./data-model)：定位原生 HTTP MCP 协议、CLI 参数与 SQLite 表结构。
- [配置与数据目录](./configuration)：查看 `~/.hypershell/` 文件布局与 `AppSettings` 字段约定。
- [外置插件开发](./plugins/)：一键脚手架、声明 `PluginSlot` 贡献项、打包 `.hsplugin` 与批量安装更新。
- [插件 API 与扩展槽位参考](./plugin-api)：查看 `crates/plugin-api` 权限模型、槽位协议与安全边界。
- [构建、测试与打包](./build-test)：运行 `cargo check` / `cargo test` / Release 构建与发布流程。
- [历史决策摘要](./decision-history)：了解从 Electron 迁移至 Rust + GPUI 及插件零耦合演进的关键取舍。

## 工程红线

- **独立插件版本**：所有内置/外置插件从 `0.1.0` 起步，每更新一次某插件功能自动递增该插件版本号（`Cargo.toml` + `plugin.json` 同步）。
- **零耦合与最小权限**：主框架不得硬编码具体插件 ID，插件之间不得相互依赖；UI 入口通过 `PluginSlot` 动态注册，执行经权限网关校验。
- **向后兼容存储**：`AppSettings` 新增字段必须加 `#[serde(default)]`，保持 `~/.hypershell/` 存量用户配置平滑升级。
