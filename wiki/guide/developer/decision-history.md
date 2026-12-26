# 历史决策摘要

本页记录影响当前 HyperShell 架构的关键演进决策，帮助贡献者理解设计取舍。

## 1. 从 Electron / TypeScript 迁移至原生 Rust + GPUI（v0.4.0）
- **背景**：旧版 v0.3.3 基于 Electron + React + xterm.js + Node.js，存在较高常驻内存占用、原生模块 ABI 重建复杂及多进程 IPC 序列化开销。
- **决策**：采用纯 Rust Workspace + `gpui 0.3` + `alacritty_terminal 0.26` + `russh 0.66` + `russh-sftp 4.0` + `rusqlite 0.44` 重构；旧版 v0.3.3 完整归档于 `legacy/electron` 分支与 `v0.3.3-electron-archive` 标签。
- **收益**：单原生二进制启动、无 Chromium 开销、无黑窗运行，且保持 `~/.hypershell/` 数据向后兼容。

## 2. 零耦合插件槽位与独立版本体系（v0.4.0）
- **背景**：早期版本存在主 UI 硬编码插件 ID、跨插件按钮耦合及所有插件共享主工程版本号的问题。
- **决策**：
  - 在 `crates/plugin-api` 中确立 `PluginPermission`、`PluginCapability`、`PluginSlot`、`PluginContribution` 与 `HostContext` 权限网关。
  - 所有内置/外置插件从 `0.1.0` 起步独立维护版本号，每更新一次功能递增对应插件版本。
  - 主界面（设置页、主机属性、运维子页签、活动栏、终端浮动栏、右键菜单）统一遍历 `slot_contributions`，不再为单个插件写特判条件。
  - 插件变更后通过「可关闭提示框 + 关闭插件管理页签强制重启弹窗」保证状态与后台服务一致性。

## 3. SFTP 持久连接池与统一冲突管线
- **决策**：区分 SFTP 协议层错误与底层 SSH 断连，避免因单次权限/路径错误驱逐健康会话；将上传、下载、同端复制与移动统一收敛至同一冲突决策与进度弹窗管线，并支持删除前本地备份与全局日志撤销。
