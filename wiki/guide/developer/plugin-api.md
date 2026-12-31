# 插件 API 与扩展槽位参考

AirTermis 的插件契约由 [`crates/plugin-api/src/lib.rs`](https://github.com/watersupis/AirTermis/blob/main/crates/plugin-api/src/lib.rs) 定义，内置与外置插件共用统一的描述清单（`PluginDescriptor` / `plugin.json`）、权限模型（`PluginPermission`）、能力声明（`PluginCapability`）和通用 UI 扩展槽位（`PluginSlot` / `PluginContribution`）。

## 1. `plugin.json` 清单字段

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `string` | 唯一插件标识；外置插件须使用 `org.<vendor>.<name>` 反向域名格式，仅允许字母、数字、`.`、`-`、`_` |
| `name` | `string` | 插件展示名称 |
| `version` | `string` | 独立语义化版本号，统一从 `0.1.0` 起步，每更新一次该插件功能自动递增（如 `0.1.1`） |
| `description` | `string` | 简短功能描述 |
| `builtin` | `bool` | 是否内置插件（外置安装时宿主会强制覆写为 `false`） |
| `permissions` | `PluginPermission[]` | 插件声明的最小权限集合；展示在插件卡片上，运行前由宿主强校验 |
| `capabilities` | `PluginCapability[]` | 插件提供的核心能力标识 |
| `contributions` | `PluginContribution[]` | 插件向宿主通用 UI 槽位动态注册的按钮、页签或菜单项 |
| `command` | `string?` | 外置插件默认可执行命令（可选） |
| `args` | `string[]` | 默认命令参数（可选） |

## 2. 权限模型（`PluginPermission`）

| 权限值（JSON） | 中文标签 | 说明 |
| --- | --- | --- |
| `ssh_exec` | SSH命令 | 允许在远程 SSH 主机执行命令 |
| `sftp_access` | SFTP文件 | 允许读写远程 SFTP 文件系统 |
| `terminal_write` | 终端写入 | 允许向已聚焦或广播目标终端发送命令输入 |
| `local_exec` | 本地终端 | 允许通过宿主网关执行本地命令 / 外置插件进程 |
| `network_listen` | 网络监听 | 允许监听本地或局域网端口（如 MCP 服务、隧道转发） |
| `system_logs` | 系统日志 | 允许读取或展示全局 SQLite 系统审计日志 |
| `ui_panel` | 界面扩展 | 允许通过 `contributions` 向宿主 UI 槽位注册界面控件 |

> **最小权限与零信任原则**：未声明 `ui_panel` 的插件不会挂载任何 UI 槽位；未声明 `local_exec` 或缺少某扩展项 `required_permissions` 的调用会被执行网关直接拒绝并记录审计日志。

## 3. 通用 UI 扩展槽位（`PluginSlot`）

主框架与任意插件均不得为特定插件 ID 编写条件分支；所有界面入口统一由插件在 `contributions` 中声明，宿主遍历 `slot_contributions(slot)` 动态渲染：

| 槽位值（JSON） | 宿主挂载位置 | 透传上下文 |
| --- | --- | --- |
| `activity_bar` | 左侧活动栏图标按钮 | 当前选中的 `host_id` / `host_name` |
| `terminal_toolbar` | SSH 终端右上角浮动工具栏 | 当前终端对应的 `host_id` / `host_name` / `active_tab_title` |
| `host_context_menu` | 左侧主机列表右键菜单 | 右键目标主机的 `host_id` / `host_name` |
| `host_properties_action` | 主机属性弹窗底部操作栏 | 当前查看主机的 `host_id` / `host_name` |
| `settings_tab` | 设置弹窗左侧导航页签 | 全局设置上下文 |
| `ops_tab` | 运维管理面板顶部子页签 | 运维面板当前选中的 `host_id` |
| `plugin_action` | 插件管理卡片操作区 | 全局上下文 |

`PluginContribution` 支持字段：`id`、`slot`、`label`、`icon`（可选：`folder` / `server` / `docker` / `network` / `activity` / `logs` / `terminal` / `puzzle`）、`tooltip`、`required_permissions`、`command`、`args`。

## 4. 宿主权限网关与安全上下文（`PluginInvocationContext`）

- 宿主通过 `run_plugin_contribution` 网关执行外置插件扩展项，强校验插件是否声明 `local_exec` 及该贡献项的全部 `required_permissions`，并仅注入**非敏感环境变量**：
  - `AIRTERMIS_PLUGIN_ID`
  - `AIRTERMIS_PLUGIN_VERSION`
  - `AIRTERMIS_HOST_ID`（如有）
  - `AIRTERMIS_HOST_NAME`（如有）
  - `AIRTERMIS_ACTIVE_TAB`（如有）
- 宿主**绝不**向插件进程透传密码、私钥内容或明文凭据；执行输出与错误自动写入 SQLite `system_logs` 并弹出 Toast。

## 5. 生命周期、依赖级联与重启语义

- 所有插件均可在「插件管理」中独立启用/禁用；禁用核心插件（如 `ssh`）时自动级联停用依赖它的下游功能（`sftp`、`tunnels`、`host-monitor`、`process-manager`、`docker-manager`），禁用 `mcp` 或 `tunnels` 会即时停止对应后台监听。
- 所有外置插件支持卸载及多选 `.hsplugin` 批量安装/更新（同 ID 覆盖更新，新 ID 新增安装）。
- 任一装卸/启停操作会立即刷新可见槽位并弹出**可关闭**重启提示框（方便连续操作多个插件）；当关闭「插件管理」页签时若存在未生效变更，将弹出**不可关闭**的强制重启弹窗以确保所有插件状态与后台服务完全同步。
