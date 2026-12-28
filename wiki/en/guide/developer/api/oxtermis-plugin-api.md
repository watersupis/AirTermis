# `oxtermis-plugin-api` API Reference

> Path: `crates/plugin-api` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/plugin-api/src/lib.rs` | 176 | OxTermis 插件契约定义：插件清单 `PluginManifest`、能力枚举 `PluginCapability`、权限模型 `PluginPermission` 与声明式 UI 插槽 `PluginSlot`。 |

## Type Summary

| Kind | Name | Source | Description |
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

## Field & Variant Summary

### `enum PluginCategory`

插件功能分类枚举。

| Field / Variant | Type |
| :--- | :--- |
| `Builtin` | `variant` |
| `External` | `variant` |

### `enum PluginPermission`

Fine-grained permissions a plugin must declare to access host resources.

| Field / Variant | Type |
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

| Field / Variant | Type |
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

| Field / Variant | Type |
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

| Field / Variant | Type |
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

| Field / Variant | Type |
| :--- | :--- |
| `host_id` | `Option<String>` |
| `host_name` | `Option<String>` |
| `active_tab_title` | `Option<String>` |

### `struct PluginDescriptor`

插件完整元数据清单（含版本、权限、能力、插槽与入口命令）。

| Field / Variant | Type |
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

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| `PluginPermission` | [`label_zh`](#pluginpermission-label_zh) | `&'static str` | 返回插件能力或权限的简体中文显示名称。 |

## Method Detail

### `PluginPermission::label_zh` {#pluginpermission-label_zh}

```rust
pub fn label_zh(self) -> &'static str
```

- **Description**: 返回插件能力或权限的简体中文显示名称。
- **Source**: `lib.rs:32`

- **Returns**: `&'static str`

---
