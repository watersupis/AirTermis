# `hypershell-plugins` API Reference

> Path: `crates/plugins` · Version: `v0.4.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/plugins/src/lib.rs` | 537 | 插件生命周期管理器：内置与外置插件发现、启停/卸载/打包（`.hsplugin`）与声明式贡献点分发。 |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| *free fn* | [`external_plugins_dir`](#external_plugins_dir) | `PathBuf` | 返回用户外置插件解压安装目录路径（`~/.hypershell/plugins`）。 |
| *free fn* | [`plugin_packages_dir`](#plugin_packages_dir) | `PathBuf` | 返回 `.hsplugin` 插件包输出目录路径。 |
| *free fn* | [`package_external_plugin`](#package_external_plugin) | `Result<PathBuf>` | Package an external plugin directory (must contain `plugin.json`) into a `.hsplugin` archive. |
| *free fn* | [`install_or_update_external_plugin`](#install_or_update_external_plugin) | `Result<(PluginDescriptor, bool)>` | Install or update an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`. Returns `(descriptor, was_update)`. |
| *free fn* | [`install_external_plugin`](#install_external_plugin) | `Result<PluginDescriptor>` | Install an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`. |
| *free fn* | [`uninstall_external_plugin`](#uninstall_external_plugin) | `Result<bool>` | Uninstall an external plugin. Removes `~/.hypershell/plugins/<id>/` if present. Returns `Ok(true)` if a directory was removed, `Ok(false)` if it was a bundled external plugin. |
| *free fn* | [`builtin_plugins`](#builtin_plugins) | `Vec<PluginDescriptor>` | Core + built-in plugin crates registered via `HyperShellPlugin` trait. |
| *free fn* | [`discover_external_plugins`](#discover_external_plugins) | `Vec<PluginDescriptor>` | External plugin crates (`org.*`) + dynamically discovered user plugins in `~/.hypershell/plugins/*/plugin.json`. User-installed packages override bundled external plugins with the same `id`. |
| *free fn* | [`list_all_plugins`](#list_all_plugins) | `Vec<PluginDescriptor>` | 列出全部内置与外置插件清单（含已卸载标记过滤前的完整集合）。 |
| *free fn* | [`list_active_plugins`](#list_active_plugins) | `Vec<PluginDescriptor>` | 列出排除已卸载插件后的所有可用内置与外置插件清单。 |
| *free fn* | [`scaffold_external_plugin`](#scaffold_external_plugin) | `Result<PathBuf>` | Scaffold a runnable external plugin template under `~/.hypershell/plugins/org.hypershell.<slug>/`. |
| *free fn* | [`run_plugin_contribution`](#run_plugin_contribution) | `Result<String>` | Permission-gated execution gateway for external plugins and their UI slot contributions. Injects only non-secret context environment variables (never passwords or private keys). |
| *free fn* | [`run_external_plugin`](#run_external_plugin) | `Result<String>` | 在子进程中执行指定外置插件入口命令并返回结果输出。 |

## Method Detail

### `external_plugins_dir` {#external_plugins_dir}

```rust
pub fn external_plugins_dir() -> PathBuf
```

- **Description**: 返回用户外置插件解压安装目录路径（`~/.hypershell/plugins`）。
- **Source**: `lib.rs:32`

- **Returns**: `PathBuf`

---

### `plugin_packages_dir` {#plugin_packages_dir}

```rust
pub fn plugin_packages_dir() -> PathBuf
```

- **Description**: 返回 `.hsplugin` 插件包输出目录路径。
- **Source**: `lib.rs:40`

- **Returns**: `PathBuf`

---

### `package_external_plugin` {#package_external_plugin}

```rust
pub fn package_external_plugin(plugin_dir: &Path, output_path: Option<&Path>) -> Result<PathBuf>
```

- **Description**: Package an external plugin directory (must contain `plugin.json`) into a `.hsplugin` archive.
- **Source**: `lib.rs:89`

| Parameter | Type |
| :--- | :--- |
| `plugin_dir` | `&Path` |
| `output_path` | `Option<&Path>` |

- **Returns**: `Result<PathBuf>`

---

### `install_or_update_external_plugin` {#install_or_update_external_plugin}

```rust
pub fn install_or_update_external_plugin( package_path: &Path, existing_ids: &[String], ) -> Result<(PluginDescriptor, bool)>
```

- **Description**: Install or update an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`. Returns `(descriptor, was_update)`.
- **Source**: `lib.rs:119`

| Parameter | Type |
| :--- | :--- |
| `package_path` | `&Path` |
| `existing_ids` | `&[String]` |

- **Returns**: `Result<(PluginDescriptor, bool)>`

---

### `install_external_plugin` {#install_external_plugin}

```rust
pub fn install_external_plugin(package_path: &Path) -> Result<PluginDescriptor>
```

- **Description**: Install an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`.
- **Source**: `lib.rs:196`

| Parameter | Type |
| :--- | :--- |
| `package_path` | `&Path` |

- **Returns**: `Result<PluginDescriptor>`

---

### `uninstall_external_plugin` {#uninstall_external_plugin}

```rust
pub fn uninstall_external_plugin(plugin_id: &str) -> Result<bool>
```

- **Description**: Uninstall an external plugin. Removes `~/.hypershell/plugins/<id>/` if present. Returns `Ok(true)` if a directory was removed, `Ok(false)` if it was a bundled external plugin.
- **Source**: `lib.rs:203`

| Parameter | Type |
| :--- | :--- |
| `plugin_id` | `&str` |

- **Returns**: `Result<bool>`

---

### `builtin_plugins` {#builtin_plugins}

```rust
pub fn builtin_plugins() -> Vec<PluginDescriptor>
```

- **Description**: Core + built-in plugin crates registered via `HyperShellPlugin` trait.
- **Source**: `lib.rs:215`

- **Returns**: `Vec<PluginDescriptor>`

---

### `discover_external_plugins` {#discover_external_plugins}

```rust
pub fn discover_external_plugins() -> Vec<PluginDescriptor>
```

- **Description**: External plugin crates (`org.*`) + dynamically discovered user plugins in `~/.hypershell/plugins/*/plugin.json`. User-installed packages override bundled external plugins with the same `id`.
- **Source**: `lib.rs:327`

- **Returns**: `Vec<PluginDescriptor>`

---

### `list_all_plugins` {#list_all_plugins}

```rust
pub fn list_all_plugins() -> Vec<PluginDescriptor>
```

- **Description**: 列出全部内置与外置插件清单（含已卸载标记过滤前的完整集合）。
- **Source**: `lib.rs:370`

- **Returns**: `Vec<PluginDescriptor>`

---

### `list_active_plugins` {#list_active_plugins}

```rust
pub fn list_active_plugins(uninstalled_ids: &[String]) -> Vec<PluginDescriptor>
```

- **Description**: 列出排除已卸载插件后的所有可用内置与外置插件清单。
- **Source**: `lib.rs:383`

| Parameter | Type |
| :--- | :--- |
| `ninstalled_ids` | `&[String]` |

- **Returns**: `Vec<PluginDescriptor>`

---

### `scaffold_external_plugin` {#scaffold_external_plugin}

```rust
pub fn scaffold_external_plugin(slug: &str) -> Result<PathBuf>
```

- **Description**: Scaffold a runnable external plugin template under `~/.hypershell/plugins/org.hypershell.<slug>/`.
- **Source**: `lib.rs:391`

| Parameter | Type |
| :--- | :--- |
| `slug` | `&str` |

- **Returns**: `Result<PathBuf>`

---

### `run_plugin_contribution` {#run_plugin_contribution}

```rust
pub fn run_plugin_contribution( plugin: &PluginDescriptor, contribution: Option<&PluginContribution>, inv_ctx: &PluginInvocationContext, ) -> Result<String>
```

- **Description**: Permission-gated execution gateway for external plugins and their UI slot contributions. Injects only non-secret context environment variables (never passwords or private keys).
- **Source**: `lib.rs:462`

| Parameter | Type |
| :--- | :--- |
| `plugin` | `&PluginDescriptor` |
| `contribution` | `Option<&PluginContribution>` |
| `inv_ctx` | `&PluginInvocationContext` |

- **Returns**: `Result<String>`

---

### `run_external_plugin` {#run_external_plugin}

```rust
pub fn run_external_plugin(plugin: &PluginDescriptor) -> Result<String>
```

- **Description**: 在子进程中执行指定外置插件入口命令并返回结果输出。
- **Source**: `lib.rs:535`

| Parameter | Type |
| :--- | :--- |
| `plugin` | `&PluginDescriptor` |

- **Returns**: `Result<String>`

---
