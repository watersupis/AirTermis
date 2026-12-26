# 版本更新记录

## v0.4.0 — 原生 Rust + GPUI 0.3 架构重构与零耦合插件体系

HyperShell v0.4.0 将桌面端全面重构为 **Rust + GPUI 0.3** 原生工作台，彻底移除 Electron / Chromium 运行时，并将 Rust Workspace 正式提升为仓库主线：

- **全量核心依赖升级**：升级至 `gpui 0.3.0`、`gpui_platform 0.3`、`russh 0.66`、`russh-sftp 4.0`、`alacritty_terminal 0.26`、`rusqlite 0.44`、`zip 9.10`、`tokio 1.55`。
- **零耦合插件架构与独立版本**：
  - 引入 `PluginPermission`、`PluginCapability`、`PluginSlot`（活动栏 / 终端浮动栏 / 主机右键菜单 / 主机属性按钮 / 设置页签 / 运维子页签）与 `HostContext` 权限网关，消除主系统硬编码与插件间耦合。
  - 所有内置与外置插件版本号独立从 `0.1.0` 起步按插件变更自动递增；支持多选批量安装/更新 `.hsplugin`、全量外置插件卸载与强制重启生效流。
- **快捷指令与广播深度联动**：支持多行快捷指令增删改查、主机 SSH 终端聚焦守卫与右侧面板内半透明毛玻璃提示蒙板。
- **SFTP 与交互体验打磨**：
  - 支持本地盘符与 WSL 目录（`\\wsl.localhost\<distro>\`）自动探测、点击名称原地重命名（宽度贴合原名、点击空白与刷新自动保存）、远程文件编辑与删除明细审计。
  - 支持 VS Code 风格页签栏与 SFTP 面包屑横向 `<` / `>` 平移、激活页签与下方页面无缝背景联动。
  - 原生 Windows 中文输入法（IME）与 CapsLock/Shift 大小写输入修复；文本拖选重构为 GPUI 单通道 `ShapedLine` 精准命中。
- **原生 MCP 服务与审计**：支持 `--sftp-only` / `--mcp-only` 独立启动模式，MCP 工具调用全链路上下文写入 SQLite 系统日志。

> **旧版归档**：原 Electron / TypeScript 最终版本（v0.3.3）已完整保留在 Git 分支 `legacy/electron` 与标签 `v0.3.3-electron-archive`。

## v0.3.x 及更早版本

完整的历史变更记录请参阅仓库根目录的 `CHANGELOG.md` 或查看 [GitHub Releases](https://github.com/watersupis/HyperShell/releases)。
