# Rust Crate 与 API 参考（Javadoc 风格）

> 本文档由 `scripts/gen_api_docs.py` 直接从工作区 Rust 源码的 `//!` 模块注解与 `///` 方法级文档（作用、参数、返回值）自动生成。点击下方任意 Crate 名称可进入对应的 Javadoc 风格详情页（含类型摘要、字段清单、方法摘要表与方法参数/返回值详情）。

## 工作区架构与编译期依赖边界

```mermaid
flowchart LR
  app_main["apps/oxtermis (Full GUI)"] --> ui_full["crates/ui (feature=full)"]
  app_sftp["apps/oxtermis-sftp (Standalone SFTP)"] --> ui_sftp["crates/ui (default-features=false)"]
  app_mcp["apps/oxtermis-mcp (Headless MCP)"] --> mcp["crates/mcp"]
  ui_full --> ui_kit["crates/ui-kit"]
  ui_full --> terminal["crates/terminal"]
  ui_full --> plugins["crates/plugins"]
  ui_full --> ssh["crates/ssh"]
  ui_full --> storage["crates/storage"]
  ui_sftp --> ui_kit
  ui_sftp --> ssh
  ui_sftp --> storage
  mcp --> ssh
  mcp --> storage
  mcp --> terminal
  plugins --> plugin_api["crates/plugin-api"]
  ui_kit --> core["crates/core"]
  ssh --> core
  storage --> core
```

## Crate 文档索引（Package Index）

| 层级 | Crate（点击进入详情） | 路径 | 模块数 | 公开类型 | 公开方法 |
| :--- | :--- | :--- | ---: | ---: | ---: |
| 核心基础层 | [`oxtermis-core`](./api/oxtermis-core) | `crates/core` | 5 | 19 | 20 |
| 核心基础层 | [`oxtermis-plugin-api`](./api/oxtermis-plugin-api) | `crates/plugin-api` | 1 | 9 | 1 |
| 核心基础层 | [`oxtermis-storage`](./api/oxtermis-storage) | `crates/storage` | 1 | 2 | 24 |
| 核心基础层 | [`oxtermis-ssh`](./api/oxtermis-ssh) | `crates/ssh` | 4 | 8 | 43 |
| 核心基础层 | [`oxtermis-terminal`](./api/oxtermis-terminal) | `crates/terminal` | 4 | 4 | 23 |
| 核心基础层 | [`oxtermis-mcp`](./api/oxtermis-mcp) | `crates/mcp` | 1 | 1 | 3 |
| 核心基础层 | [`oxtermis-plugins`](./api/oxtermis-plugins) | `crates/plugins` | 1 | 0 | 13 |
| 桌面 UI 与组件库层 | [`oxtermis-ui-kit`](./api/oxtermis-ui-kit) | `crates/ui-kit` | 5 | 3 | 16 |
| 桌面 UI 与组件库层 | [`oxtermis-ui`](./api/oxtermis-ui) | `crates/ui` | 44 | 6 | 18 |
| 内置与外置插件 | [`oxtermis-plugin-sftp`](./api/oxtermis-plugin-sftp) | `plugins/builtin/sftp` | 1 | 1 | 0 |
| 内置与外置插件 | [`oxtermis-plugin-tunnels`](./api/oxtermis-plugin-tunnels) | `plugins/builtin/tunnels` | 1 | 1 | 0 |
| 内置与外置插件 | [`oxtermis-plugin-mcp`](./api/oxtermis-plugin-mcp) | `plugins/builtin/mcp` | 1 | 1 | 0 |
| 内置与外置插件 | [`oxtermis-plugin-host-monitor`](./api/oxtermis-plugin-host-monitor) | `plugins/external/host-monitor` | 1 | 2 | 1 |
| 内置与外置插件 | [`oxtermis-plugin-process-manager`](./api/oxtermis-plugin-process-manager) | `plugins/external/process-manager` | 1 | 3 | 4 |
| 内置与外置插件 | [`oxtermis-plugin-docker-manager`](./api/oxtermis-plugin-docker-manager) | `plugins/external/docker-manager` | 1 | 3 | 7 |
| 可执行程序入口 | [`oxtermis`](./api/oxtermis) | `apps/oxtermis` | 1 | 0 | 0 |
| 可执行程序入口 | [`oxtermis-sftp`](./api/oxtermis-sftp) | `apps/oxtermis-sftp` | 1 | 0 | 0 |
| 可执行程序入口 | [`oxtermis-mcp-server`](./api/oxtermis-mcp-server) | `apps/oxtermis-mcp` | 1 | 0 | 0 |

## 重新生成与本地 Rustdoc

```bash
# 重新从源码 //! 和 /// 注解生成全部中英文 Wiki API 页面
python3 scripts/gen_api_docs.py

# 也可直接运行 Rust 官方 Rustdoc 离线浏览
cargo doc --workspace --no-deps --open
```
