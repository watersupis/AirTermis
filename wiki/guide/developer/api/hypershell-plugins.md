# `hypershell-plugins` API 参考

> 路径：`crates/plugins` · 版本：`v0.4.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/plugins/src/lib.rs` | 537 | 插件生命周期管理器：内置与外置插件发现、启停/卸载/打包（`.hsplugin`）与声明式贡献点分发。 |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| *模块函数* | [`external_plugins_dir`](#external_plugins_dir) | `PathBuf` | 返回用户外置插件解压安装目录路径（`~/.hypershell/plugins`）。 |
| *模块函数* | [`plugin_packages_dir`](#plugin_packages_dir) | `PathBuf` | 返回 `.hsplugin` 插件包输出目录路径。 |
| *模块函数* | [`package_external_plugin`](#package_external_plugin) | `Result<PathBuf>` | Package an external plugin directory (must contain `plugin.json`) into a `.hsplugin` archive. |
| *模块函数* | [`install_or_update_external_plugin`](#install_or_update_external_plugin) | `Result<(PluginDescriptor, bool)>` | Install or update an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`. Returns `(descriptor, was_update)`. |
| *模块函数* | [`install_external_plugin`](#install_external_plugin) | `Result<PluginDescriptor>` | Install an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`. |
| *模块函数* | [`uninstall_external_plugin`](#uninstall_external_plugin) | `Result<bool>` | Uninstall an external plugin. Removes `~/.hypershell/plugins/<id>/` if present. Returns `Ok(true)` if a directory was removed, `Ok(false)` if it was a bundled external plugin. |
| *模块函数* | [`builtin_plugins`](#builtin_plugins) | `Vec<PluginDescriptor>` | Core + built-in plugin crates registered via `HyperShellPlugin` trait. |
| *模块函数* | [`discover_external_plugins`](#discover_external_plugins) | `Vec<PluginDescriptor>` | External plugin crates (`org.*`) + dynamically discovered user plugins in `~/.hypershell/plugins/*/plugin.json`. User-installed packages override bundled external plugins with the same `id`. |
| *模块函数* | [`list_all_plugins`](#list_all_plugins) | `Vec<PluginDescriptor>` | 列出全部内置与外置插件清单（含已卸载标记过滤前的完整集合）。 |
| *模块函数* | [`list_active_plugins`](#list_active_plugins) | `Vec<PluginDescriptor>` | 列出排除已卸载插件后的所有可用内置与外置插件清单。 |
| *模块函数* | [`scaffold_external_plugin`](#scaffold_external_plugin) | `Result<PathBuf>` | Scaffold a runnable external plugin template under `~/.hypershell/plugins/org.hypershell.<slug>/`. |
| *模块函数* | [`run_plugin_contribution`](#run_plugin_contribution) | `Result<String>` | Permission-gated execution gateway for external plugins and their UI slot contributions. Injects only non-secret context environment variables (never passwords or private keys). |
| *模块函数* | [`run_external_plugin`](#run_external_plugin) | `Result<String>` | 在子进程中执行指定外置插件入口命令并返回结果输出。 |

## 方法详情（Method Detail）

### `external_plugins_dir` {#external_plugins_dir}

```rust
pub fn external_plugins_dir() -> PathBuf
```

- **作用**：返回用户外置插件解压安装目录路径（`~/.hypershell/plugins`）。
- **源码**：`lib.rs:32`

- **返回值**：`PathBuf`

---

### `plugin_packages_dir` {#plugin_packages_dir}

```rust
pub fn plugin_packages_dir() -> PathBuf
```

- **作用**：返回 `.hsplugin` 插件包输出目录路径。
- **源码**：`lib.rs:40`

- **返回值**：`PathBuf`

---

### `package_external_plugin` {#package_external_plugin}

```rust
pub fn package_external_plugin(plugin_dir: &Path, output_path: Option<&Path>) -> Result<PathBuf>
```

- **作用**：Package an external plugin directory (must contain `plugin.json`) into a `.hsplugin` archive.
- **源码**：`lib.rs:89`

| 参数 | 类型 |
| :--- | :--- |
| `plugin_dir` | `&Path` |
| `output_path` | `Option<&Path>` |

- **返回值**：`Result<PathBuf>`

---

### `install_or_update_external_plugin` {#install_or_update_external_plugin}

```rust
pub fn install_or_update_external_plugin( package_path: &Path, existing_ids: &[String], ) -> Result<(PluginDescriptor, bool)>
```

- **作用**：Install or update an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`. Returns `(descriptor, was_update)`.
- **源码**：`lib.rs:119`

| 参数 | 类型 |
| :--- | :--- |
| `package_path` | `&Path` |
| `existing_ids` | `&[String]` |

- **返回值**：`Result<(PluginDescriptor, bool)>`

---

### `install_external_plugin` {#install_external_plugin}

```rust
pub fn install_external_plugin(package_path: &Path) -> Result<PluginDescriptor>
```

- **作用**：Install an external plugin from a `.hsplugin` (or `.zip`) package into `~/.hypershell/plugins/<id>/`.
- **源码**：`lib.rs:196`

| 参数 | 类型 |
| :--- | :--- |
| `package_path` | `&Path` |

- **返回值**：`Result<PluginDescriptor>`

---

### `uninstall_external_plugin` {#uninstall_external_plugin}

```rust
pub fn uninstall_external_plugin(plugin_id: &str) -> Result<bool>
```

- **作用**：Uninstall an external plugin. Removes `~/.hypershell/plugins/<id>/` if present. Returns `Ok(true)` if a directory was removed, `Ok(false)` if it was a bundled external plugin.
- **源码**：`lib.rs:203`

| 参数 | 类型 |
| :--- | :--- |
| `plugin_id` | `&str` |

- **返回值**：`Result<bool>`

---

### `builtin_plugins` {#builtin_plugins}

```rust
pub fn builtin_plugins() -> Vec<PluginDescriptor>
```

- **作用**：Core + built-in plugin crates registered via `HyperShellPlugin` trait.
- **源码**：`lib.rs:215`

- **返回值**：`Vec<PluginDescriptor>`

---

### `discover_external_plugins` {#discover_external_plugins}

```rust
pub fn discover_external_plugins() -> Vec<PluginDescriptor>
```

- **作用**：External plugin crates (`org.*`) + dynamically discovered user plugins in `~/.hypershell/plugins/*/plugin.json`. User-installed packages override bundled external plugins with the same `id`.
- **源码**：`lib.rs:327`

- **返回值**：`Vec<PluginDescriptor>`

---

### `list_all_plugins` {#list_all_plugins}

```rust
pub fn list_all_plugins() -> Vec<PluginDescriptor>
```

- **作用**：列出全部内置与外置插件清单（含已卸载标记过滤前的完整集合）。
- **源码**：`lib.rs:370`

- **返回值**：`Vec<PluginDescriptor>`

---

### `list_active_plugins` {#list_active_plugins}

```rust
pub fn list_active_plugins(uninstalled_ids: &[String]) -> Vec<PluginDescriptor>
```

- **作用**：列出排除已卸载插件后的所有可用内置与外置插件清单。
- **源码**：`lib.rs:383`

| 参数 | 类型 |
| :--- | :--- |
| `ninstalled_ids` | `&[String]` |

- **返回值**：`Vec<PluginDescriptor>`

---

### `scaffold_external_plugin` {#scaffold_external_plugin}

```rust
pub fn scaffold_external_plugin(slug: &str) -> Result<PathBuf>
```

- **作用**：Scaffold a runnable external plugin template under `~/.hypershell/plugins/org.hypershell.<slug>/`.
- **源码**：`lib.rs:391`

| 参数 | 类型 |
| :--- | :--- |
| `slug` | `&str` |

- **返回值**：`Result<PathBuf>`

---

### `run_plugin_contribution` {#run_plugin_contribution}

```rust
pub fn run_plugin_contribution( plugin: &PluginDescriptor, contribution: Option<&PluginContribution>, inv_ctx: &PluginInvocationContext, ) -> Result<String>
```

- **作用**：Permission-gated execution gateway for external plugins and their UI slot contributions. Injects only non-secret context environment variables (never passwords or private keys).
- **源码**：`lib.rs:462`

| 参数 | 类型 |
| :--- | :--- |
| `plugin` | `&PluginDescriptor` |
| `contribution` | `Option<&PluginContribution>` |
| `inv_ctx` | `&PluginInvocationContext` |

- **返回值**：`Result<String>`

---

### `run_external_plugin` {#run_external_plugin}

```rust
pub fn run_external_plugin(plugin: &PluginDescriptor) -> Result<String>
```

- **作用**：在子进程中执行指定外置插件入口命令并返回结果输出。
- **源码**：`lib.rs:535`

| 参数 | 类型 |
| :--- | :--- |
| `plugin` | `&PluginDescriptor` |

- **返回值**：`Result<String>`

---
