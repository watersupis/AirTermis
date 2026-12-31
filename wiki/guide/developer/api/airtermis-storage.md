# `airtermis-storage` API 参考

> 路径：`crates/storage` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/storage/src/lib.rs` | 1062 | SQLite 嵌入式本地存储引擎：主机凭据、连接历史、隧道配置、系统日志、全局 SFTP 操作记录与 Electron 历史库迁移。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`ConnectionHistoryEntry`** | `lib.rs:151` | 单次 SSH 主机连接历史记录条目。 |
| `struct` | **`Storage`** | `lib.rs:168` | 基于 SQLite（WAL 模式）的线程安全本地持久化存储封装。 |

## 字段与枚举变体（Field / Variant Summary）

### `struct ConnectionHistoryEntry`

单次 SSH 主机连接历史记录条目。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `i64` |
| `host_id` | `Option<String>` |
| `host_name` | `String` |
| `target` | `String` |
| `kind` | `String` |
| `connected_at` | `String` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| `Storage` | [`backup_to`](#storage-backup_to) | `Result<()>` | 使用 SQLite 在线备份 API 将当前数据库完整热备到目标路径。 |
| `Storage` | [`restore_from`](#storage-restore_from) | `Result<()>` | 从指定备份文件恢复当前 SQLite 数据库内容。 |
| `Storage` | [`open_default`](#storage-open_default) | `Result<Self>` | 打开默认路径下的 SQLite 存储实例，并自动建表与迁移旧数据。 |
| `Storage` | [`open_at`](#storage-open_at) | `Result<Self>` | 在指定路径打开或初始化 SQLite 存储实例。 |
| `Storage` | [`electron_hypershell_db_path`](#storage-electron_hypershell_db_path) | `Option<PathBuf>` | 探测旧版 Electron HyperShell 的数据库路径（用于首次自动导入主机）。 |
| `Storage` | [`import_from_electron_hypershell`](#storage-import_from_electron_hypershell) | `Result<usize>` | 从旧版 Electron AirTermis 数据库导入主机与分组记录。 |
| `Storage` | [`import_sshmanager_database`](#storage-import_sshmanager_database) | `Result<usize>` | 从外部 SSHManager SQLite 数据库导入主机列表。 |
| `Storage` | [`load_settings`](#storage-load_settings) | `AppSettings` | 从 `settings` 表读取应用全局配置 `AppSettings`。 |
| `Storage` | [`save_settings`](#storage-save_settings) | `Result<()>` | 将应用全局配置 `AppSettings` 持久化到 `settings` 表。 |
| `Storage` | [`list_hosts`](#storage-list_hosts) | `Result<Vec<SshHostEntry>>` | 按分组与名称排序查询所有已保存的 SSH 主机。 |
| `Storage` | [`get_host`](#storage-get_host) | `Result<Option<SshHostEntry>>` | 按主键 `id` 查询单台 SSH 主机配置。 |
| `Storage` | [`upsert_host`](#storage-upsert_host) | `Result<String>` | 新增或更新一台 SSH 主机配置并返回其主键 ID。 |
| `Storage` | [`delete_host`](#storage-delete_host) | `Result<()>` | 按主键 `id` 删除指定的 SSH 主机记录。 |
| `Storage` | [`list_tunnels`](#storage-list_tunnels) | `Result<Vec<TunnelProfile>>` | 查询所有已保存的 SSH 端口转发隧道配置。 |
| `Storage` | [`upsert_tunnel`](#storage-upsert_tunnel) | `Result<String>` | 新增或更新一条 SSH 端口转发隧道配置。 |
| `Storage` | [`delete_tunnel`](#storage-delete_tunnel) | `Result<()>` | 按主键 `id` 删除指定的隧道配置。 |
| `Storage` | [`append_log`](#storage-append_log) | `Result<()>` | 向系统日志表追加一条带级别、分类与可选明细的日志记录。 |
| `Storage` | [`list_logs`](#storage-list_logs) | `Result<Vec<SystemLogEntry>>` | 按时间倒序查询最近的 `limit` 条系统日志。 |
| `Storage` | [`clear_logs`](#storage-clear_logs) | `Result<()>` | 清空系统日志表中的所有记录。 |
| `Storage` | [`record_connection`](#storage-record_connection) | `Result<()>` | 记录一次主机连接历史条目（用于最近连接时间与历史弹窗）。 |
| `Storage` | [`list_connection_history`](#storage-list_connection_history) | `Result<Vec<ConnectionHistoryEntry>>` | 按时间倒序查询全部或指定主机的连接历史记录。 |
| `Storage` | [`clear_connection_history`](#storage-clear_connection_history) | `Result<()>` | 清空全部连接历史记录。 |
| `Storage` | [`save_host_properties`](#storage-save_host_properties) | `Result<()>` | 缓存指定主机的系统信息与 SSH 协商算法 JSON。 |
| `Storage` | [`load_host_properties`](#storage-load_host_properties) | `Result<Option<String>>` | 读取指定主机缓存的系统属性 JSON。 |

## 方法详情（Method Detail）

### `Storage::backup_to` {#storage-backup_to}

```rust
pub fn backup_to(&self, path: &Path) -> Result<()>
```

- **作用**：使用 SQLite 在线备份 API 将当前数据库完整热备到目标路径。
- **源码**：`lib.rs:180`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&Path` |

- **返回值**：`Result<()>`

---

### `Storage::restore_from` {#storage-restore_from}

```rust
pub fn restore_from(&self, path: &Path) -> Result<()>
```

- **作用**：从指定备份文件恢复当前 SQLite 数据库内容。
- **源码**：`lib.rs:196`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&Path` |

- **返回值**：`Result<()>`

---

### `Storage::open_default` {#storage-open_default}

```rust
pub fn open_default() -> Result<Self>
```

- **作用**：打开默认路径下的 SQLite 存储实例，并自动建表与迁移旧数据。
- **源码**：`lib.rs:206`

- **返回值**：`Result<Self>`

---

### `Storage::open_at` {#storage-open_at}

```rust
pub fn open_at(path: &Path) -> Result<Self>
```

- **作用**：在指定路径打开或初始化 SQLite 存储实例。
- **源码**：`lib.rs:222`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&Path` |

- **返回值**：`Result<Self>`

---

### `Storage::electron_hypershell_db_path` {#storage-electron_hypershell_db_path}

```rust
pub fn electron_hypershell_db_path() -> Option<PathBuf>
```

- **作用**：探测旧版 Electron HyperShell 的数据库路径（用于首次自动导入主机）。
- **源码**：`lib.rs:295`

- **返回值**：`Option<PathBuf>`

---

### `Storage::import_from_electron_hypershell` {#storage-import_from_electron_hypershell}

```rust
pub fn import_from_electron_hypershell(&self) -> Result<usize>
```

- **作用**：从旧版 Electron AirTermis 数据库导入主机与分组记录。
- **源码**：`lib.rs:329`

- **返回值**：`Result<usize>`

---

### `Storage::import_sshmanager_database` {#storage-import_sshmanager_database}

```rust
pub fn import_sshmanager_database(&self, path: &Path) -> Result<usize>
```

- **作用**：从外部 SSHManager SQLite 数据库导入主机列表。
- **源码**：`lib.rs:402`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&Path` |

- **返回值**：`Result<usize>`

---

### `Storage::load_settings` {#storage-load_settings}

```rust
pub fn load_settings(&self) -> AppSettings
```

- **作用**：从 `settings` 表读取应用全局配置 `AppSettings`。
- **源码**：`lib.rs:538`

- **返回值**：`AppSettings`

---

### `Storage::save_settings` {#storage-save_settings}

```rust
pub fn save_settings(&self, settings: &AppSettings) -> Result<()>
```

- **作用**：将应用全局配置 `AppSettings` 持久化到 `settings` 表。
- **源码**：`lib.rs:558`

| 参数 | 类型 |
| :--- | :--- |
| `settings` | `&AppSettings` |

- **返回值**：`Result<()>`

---

### `Storage::list_hosts` {#storage-list_hosts}

```rust
pub fn list_hosts(&self) -> Result<Vec<SshHostEntry>>
```

- **作用**：按分组与名称排序查询所有已保存的 SSH 主机。
- **源码**：`lib.rs:572`

- **返回值**：`Result<Vec<SshHostEntry>>`

---

### `Storage::get_host` {#storage-get_host}

```rust
pub fn get_host(&self, id: &str) -> Result<Option<SshHostEntry>>
```

- **作用**：按主键 `id` 查询单台 SSH 主机配置。
- **源码**：`lib.rs:606`

| 参数 | 类型 |
| :--- | :--- |
| `id` | `&str` |

- **返回值**：`Result<Option<SshHostEntry>>`

---

### `Storage::upsert_host` {#storage-upsert_host}

```rust
pub fn upsert_host(&self, host: &SshHostEntry) -> Result<String>
```

- **作用**：新增或更新一台 SSH 主机配置并返回其主键 ID。
- **源码**：`lib.rs:639`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<String>`

---

### `Storage::delete_host` {#storage-delete_host}

```rust
pub fn delete_host(&self, id: &str) -> Result<()>
```

- **作用**：按主键 `id` 删除指定的 SSH 主机记录。
- **源码**：`lib.rs:692`

| 参数 | 类型 |
| :--- | :--- |
| `id` | `&str` |

- **返回值**：`Result<()>`

---

### `Storage::list_tunnels` {#storage-list_tunnels}

```rust
pub fn list_tunnels(&self) -> Result<Vec<TunnelProfile>>
```

- **作用**：查询所有已保存的 SSH 端口转发隧道配置。
- **源码**：`lib.rs:703`

- **返回值**：`Result<Vec<TunnelProfile>>`

---

### `Storage::upsert_tunnel` {#storage-upsert_tunnel}

```rust
pub fn upsert_tunnel(&self, tunnel: &TunnelProfile) -> Result<String>
```

- **作用**：新增或更新一条 SSH 端口转发隧道配置。
- **源码**：`lib.rs:734`

| 参数 | 类型 |
| :--- | :--- |
| `nnel` | `&TunnelProfile` |

- **返回值**：`Result<String>`

---

### `Storage::delete_tunnel` {#storage-delete_tunnel}

```rust
pub fn delete_tunnel(&self, id: &str) -> Result<()>
```

- **作用**：按主键 `id` 删除指定的隧道配置。
- **源码**：`lib.rs:772`

| 参数 | 类型 |
| :--- | :--- |
| `id` | `&str` |

- **返回值**：`Result<()>`

---

### `Storage::append_log` {#storage-append_log}

```rust
pub fn append_log( &self, level: &str, source: &str, message: &str, detail: Option<&str>, ) -> Result<()>
```

- **作用**：向系统日志表追加一条带级别、分类与可选明细的日志记录。
- **源码**：`lib.rs:789`

| 参数 | 类型 |
| :--- | :--- |
| `level` | `&str` |
| `source` | `&str` |
| `essage` | `&str` |
| `detail` | `Option<&str>` |

- **返回值**：`Result<()>`

---

### `Storage::list_logs` {#storage-list_logs}

```rust
pub fn list_logs(&self, limit: usize) -> Result<Vec<SystemLogEntry>>
```

- **作用**：按时间倒序查询最近的 `limit` 条系统日志。
- **源码**：`lib.rs:817`

| 参数 | 类型 |
| :--- | :--- |
| `limit` | `usize` |

- **返回值**：`Result<Vec<SystemLogEntry>>`

---

### `Storage::clear_logs` {#storage-clear_logs}

```rust
pub fn clear_logs(&self) -> Result<()>
```

- **作用**：清空系统日志表中的所有记录。
- **源码**：`lib.rs:844`

- **返回值**：`Result<()>`

---

### `Storage::record_connection` {#storage-record_connection}

```rust
pub fn record_connection( &self, host_id: Option<&str>, host_name: &str, target: &str, kind: &str, ) -> Result<()>
```

- **作用**：记录一次主机连接历史条目（用于最近连接时间与历史弹窗）。
- **源码**：`lib.rs:859`

| 参数 | 类型 |
| :--- | :--- |
| `host_id` | `Option<&str>` |
| `host_name` | `&str` |
| `arget` | `&str` |
| `kind` | `&str` |

- **返回值**：`Result<()>`

---

### `Storage::list_connection_history` {#storage-list_connection_history}

```rust
pub fn list_connection_history( &self, host_id: Option<&str>, limit: usize, ) -> Result<Vec<ConnectionHistoryEntry>>
```

- **作用**：按时间倒序查询全部或指定主机的连接历史记录。
- **源码**：`lib.rs:888`

| 参数 | 类型 |
| :--- | :--- |
| `host_id` | `Option<&str>` |
| `limit` | `usize` |

- **返回值**：`Result<Vec<ConnectionHistoryEntry>>`

---

### `Storage::clear_connection_history` {#storage-clear_connection_history}

```rust
pub fn clear_connection_history(&self, host_id: Option<&str>) -> Result<()>
```

- **作用**：清空全部连接历史记录。
- **源码**：`lib.rs:942`

| 参数 | 类型 |
| :--- | :--- |
| `host_id` | `Option<&str>` |

- **返回值**：`Result<()>`

---

### `Storage::save_host_properties` {#storage-save_host_properties}

```rust
pub fn save_host_properties(&self, host_id: &str, json_data: &str) -> Result<()>
```

- **作用**：缓存指定主机的系统信息与 SSH 协商算法 JSON。
- **源码**：`lib.rs:960`

| 参数 | 类型 |
| :--- | :--- |
| `host_id` | `&str` |
| `json_data` | `&str` |

- **返回值**：`Result<()>`

---

### `Storage::load_host_properties` {#storage-load_host_properties}

```rust
pub fn load_host_properties(&self, host_id: &str) -> Result<Option<String>>
```

- **作用**：读取指定主机缓存的系统属性 JSON。
- **源码**：`lib.rs:980`

| 参数 | 类型 |
| :--- | :--- |
| `host_id` | `&str` |

- **返回值**：`Result<Option<String>>`

---
