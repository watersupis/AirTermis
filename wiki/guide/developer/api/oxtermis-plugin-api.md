# `oxtermis-plugin-api` API 参考

> 路径：`crates/plugin-api` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/plugin-api/src/lib.rs` | 176 | OxTermis 插件契约定义：插件清单 `PluginManifest`、能力枚举 `PluginCapability`、权限模型 `PluginPermission` 与声明式 UI 插槽 `PluginSlot`。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `enum` | **`PluginCategory`** | `lib.rs:9` | 插件功能分类枚举。 |
| `enum` | **`PluginPermission`** | `lib.rs:17` | Fine-grained permissions a plugin must declare to access host resources. |
| `enum` | **`PluginCapability`** | `lib.rs:49` | Decoupled capabilities/slots contributed by plugins. The host UI queries capabilities rather than hardcoding specific plugin IDs. |
| `enum` | **`PluginSlot`** | `lib.rs:67` | Generic UI extension slots that any external or built-in plugin can contribute to via `plugin.json` without hardcoding anything in the host UI framework. |
| `struct` | **`PluginContribution`** | `lib.rs:90` | A declarative UI contribution registered by a plugin in `plugin.json`. |
| `struct` | **`PluginInvocationContext`** | `lib.rs:116` | Safe, non-secret runtime context passed to a plugin invocation (never contains credentials). |
| `trait` | **`HostContext`** | `lib.rs:126` | Permission-checked gateway through which plugins request host services. |
| `struct` | **`PluginDescriptor`** | `lib.rs:133` | 插件完整元数据清单（含版本、权限、能力、插槽与入口命令）。 |
| `trait` | **`OxTermisPlugin`** | `lib.rs:166` | Unified Rust trait implemented by every built-in and external OxTermis plugin crate. |

## 字段与枚举变体（Field / Variant Summary）

### `enum PluginCategory`

插件功能分类枚举。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `Builtin` | `variant` |
| `External` | `variant` |

### `enum PluginPermission`

Fine-grained permissions a plugin must declare to access host resources.

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `SshExec` | `variant` |
| `SftpAccess` | `variant` |
| `TerminalWrite` | `variant` |
| `LocalExec` | `variant` |
| `NetworkListen` | `variant` |
| `SystemLogs` | `variant` |
| `UiPanel` | `variant` |

### `enum PluginCapability`

Decoupled capabilities/slots contributed by plugins. The host UI queries capabilities rather than hardcoding specific plugin IDs.

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `LocalTerminal` | `variant` |
| `SshClient` | `variant` |
| `SftpBrowser` | `variant` |
| `SshTunnels` | `variant` |
| `McpServer` | `variant` |
| `SystemLogs` | `variant` |
| `QuickCommands` | `variant` |
| `CommandBroadcast` | `variant` |
| `HostMonitor` | `variant` |
| `ProcessManager` | `variant` |
| `DockerManager` | `variant` |

### `enum PluginSlot`

Generic UI extension slots that any external or built-in plugin can contribute to via `plugin.json` without hardcoding anything in the host UI framework.

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `ActivityBar` | `variant` |
| `TerminalToolbar` | `variant` |
| `HostContextMenu` | `variant` |
| `HostPropertiesAction` | `variant` |
| `SettingsTab` | `variant` |
| `OpsTab` | `variant` |
| `TabBarAction` | `variant` |
| `WorkspaceHeader` | `variant` |
| `PluginAction` | `variant` |

### `struct PluginContribution`

A declarative UI contribution registered by a plugin in `plugin.json`.

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `String` |
| `slot` | `PluginSlot` |
| `label` | `String` |
| `icon` | `Option<String>` |
| `tooltip` | `Option<String>` |
| `required_permissions` | `Vec<PluginPermission>` |
| `command` | `Option<String>` |
| `args` | `Vec<String>` |

### `struct PluginInvocationContext`

Safe, non-secret runtime context passed to a plugin invocation (never contains credentials).

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `host_id` | `Option<String>` |
| `host_name` | `Option<String>` |
| `active_tab_title` | `Option<String>` |

### `struct PluginDescriptor`

插件完整元数据清单（含版本、权限、能力、插槽与入口命令）。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `String` |
| `name` | `String` |
| `version` | `String` |
| `description` | `String` |
| `builtin` | `bool` |
| `permissions` | `Vec<PluginPermission>` |
| `capabilities` | `Vec<PluginCapability>` |
| `contributions` | `Vec<PluginContribution>` |
| `command` | `Option<String>` |
| `args` | `Vec<String>` |
| `root_dir` | `Option<PathBuf>` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| `PluginPermission` | [`label_zh`](#pluginpermission-label_zh) | `&'static str` | 返回插件能力或权限的简体中文显示名称。 |

## 方法详情（Method Detail）

### `PluginPermission::label_zh` {#pluginpermission-label_zh}

```rust
pub fn label_zh(self) -> &'static str
```

- **作用**：返回插件能力或权限的简体中文显示名称。
- **源码**：`lib.rs:32`

- **返回值**：`&'static str`

---
