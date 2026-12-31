# 历史决策摘要

本页记录影响当前 AirTermis 架构的关键演进决策，帮助贡献者理解设计取舍。

## 1. 从 Electron / TypeScript 迁移至原生 Rust + GPUI（v1.0.0）
- **背景**：旧版 v0.3.3 基于 Electron + React + xterm.js + Node.js，存在较高常驻内存占用、原生模块 ABI 重建复杂及多进程 IPC 序列化开销。
- **决策**：采用纯 Rust Workspace + `gpui 0.3` + `alacritty_terminal 0.26` + `russh 0.66` + `russh-sftp 4.0` + `rusqlite 0.44` 重构；旧版 v0.3.3 完整归档于 `legacy/electron` 分支与 `v0.3.3-electron-archive` 标签。
- **收益**：原生二进制启动、无 Chromium 开销、无黑窗运行，且保持 `~/.airtermis/` 数据向后兼容。

## 2. 三款独立产物与彻底的编译期解耦
- **背景**：早期 `airtermis-mcp` 因调用 `detect_local_shells()` 间接拉入了 `airtermis-terminal` 与整套 `gpui` 引擎，且 `airtermis-plugins` 反向重导出了 `airtermis-mcp` / `airtermis-ssh`。
- **决策**：
  - 将 `LocalShellProfile`、`detect_local_shells()` 与共享单实例/崩溃钩子下沉至 `crates/core`（`shells.rs` / `startup.rs`），使 `apps/airtermis-mcp` 真正做到**零 GPUI、零终端引擎依赖**。
  - 将 `plugins/builtin/{sftp,tunnels,mcp}` 收口为仅依赖 `airtermis-plugin-api` 的纯清单声明；`crates/ui` 无条件复用 `crates/plugin-api`，消除 `full_stubs.rs` 中的插件类型影子副本。
  - 将 SSH、SFTP 与 MCP 分别隔离在三套独立命名的 Tokio Runtime 上，并通过 `spawn_sftp` 纯异步桥接避免阻塞 GPUI 线程池。

## 3. 零耦合插件槽位与独立版本体系
- **决策**：
  - 在 `crates/plugin-api` 中确立 `PluginPermission`、`PluginCapability`、`PluginSlot`、`PluginContribution` 与 `PluginInvocationContext` 契约。
  - 所有内置/外置插件从 `0.1.0` 起步独立维护版本号，每更新一次功能递增对应插件版本。
  - 主界面统一遍历 `slot_contributions`，插件变更通过「可关闭提示框 + 关闭插件管理页签强制重启弹窗」保证一致性。

## 4. 安全默认化（TOFU 公钥校验、凭据落盘加密与全链路脱敏）
- **决策**：
  - SSH 连接默认启用 `~/.airtermis/known_hosts.json` TOFU SHA-256 指纹校验；SQLite `hosts` 表凭据默认经本地 `.vault.key` 加密为 `enc:v1` 密文落盘（透明兼容旧明文）。
  - MCP 服务与远程错误日志统一经 `sanitize_host_error` 脱敏，仅展示主机别名；非回环 `0.0.0.0` 监听强制要求非空 Bearer Token；远程命令执行超时必须显式报错，绝不静默返回 `exit_code = 0`。
- **SFTP 连接池与非强制校验**：仅对明确的协议状态错误保留连接，底层通道断连立即驱逐重建；上传/下载全程采用 256 KB 恒定内存流式分块，并采用非强制传输后 SHA-256 校验与 `0700` 私有临时目录备份。
