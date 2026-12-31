# `airtermis-storage` API Reference

> Path: `crates/storage` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/storage/src/lib.rs` | 1062 | SQLite 嵌入式本地存储引擎：主机凭据、连接历史、隧道配置、系统日志、全局 SFTP 操作记录与 Electron 历史库迁移。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`ConnectionHistoryEntry`** | `lib.rs:151` | 单次 SSH 主机连接历史记录条目。 |
| `struct` | **`Storage`** | `lib.rs:168` | 基于 SQLite（WAL 模式）的线程安全本地持久化存储封装。 |

## Field & Variant Summary

### `struct ConnectionHistoryEntry`

单次 SSH 主机连接历史记录条目。

| Field / Variant | Type |
| :--- | :--- |
| `id` | `i64` |
| `host_id` | `Option<String>` |
| `host_name` | `String` |
| `target` | `String` |
| `kind` | `String` |
| `connected_at` | `String` |

## Method Summary

| Owner | Method | Returns | Summary |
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

## Method Detail

### `Storage::backup_to` {#storage-backup_to}

```rust
pub fn backup_to(&self, path: &Path) -> Result<()>
```

- **Description**: 使用 SQLite 在线备份 API 将当前数据库完整热备到目标路径。
- **Source**: `lib.rs:180`

| Parameter | Type |
| :--- | :--- |
| `path` | `&Path` |

- **Returns**: `Result<()>`

---

### `Storage::restore_from` {#storage-restore_from}

```rust
pub fn restore_from(&self, path: &Path) -> Result<()>
```

- **Description**: 从指定备份文件恢复当前 SQLite 数据库内容。
- **Source**: `lib.rs:196`

| Parameter | Type |
| :--- | :--- |
| `path` | `&Path` |

- **Returns**: `Result<()>`

---

### `Storage::open_default` {#storage-open_default}

```rust
pub fn open_default() -> Result<Self>
```

- **Description**: 打开默认路径下的 SQLite 存储实例，并自动建表与迁移旧数据。
- **Source**: `lib.rs:206`

- **Returns**: `Result<Self>`

---

### `Storage::open_at` {#storage-open_at}

```rust
pub fn open_at(path: &Path) -> Result<Self>
```

- **Description**: 在指定路径打开或初始化 SQLite 存储实例。
- **Source**: `lib.rs:222`

| Parameter | Type |
| :--- | :--- |
| `path` | `&Path` |

- **Returns**: `Result<Self>`

---

### `Storage::electron_hypershell_db_path` {#storage-electron_hypershell_db_path}

```rust
pub fn electron_hypershell_db_path() -> Option<PathBuf>
```

- **Description**: 探测旧版 Electron HyperShell 的数据库路径（用于首次自动导入主机）。
- **Source**: `lib.rs:295`

- **Returns**: `Option<PathBuf>`

---

### `Storage::import_from_electron_hypershell` {#storage-import_from_electron_hypershell}

```rust
pub fn import_from_electron_hypershell(&self) -> Result<usize>
```

- **Description**: 从旧版 Electron AirTermis 数据库导入主机与分组记录。
- **Source**: `lib.rs:329`

- **Returns**: `Result<usize>`

---

### `Storage::import_sshmanager_database` {#storage-import_sshmanager_database}

```rust
pub fn import_sshmanager_database(&self, path: &Path) -> Result<usize>
```

- **Description**: 从外部 SSHManager SQLite 数据库导入主机列表。
- **Source**: `lib.rs:402`

| Parameter | Type |
| :--- | :--- |
| `path` | `&Path` |

- **Returns**: `Result<usize>`

---

### `Storage::load_settings` {#storage-load_settings}

```rust
pub fn load_settings(&self) -> AppSettings
```

- **Description**: 从 `settings` 表读取应用全局配置 `AppSettings`。
- **Source**: `lib.rs:538`

- **Returns**: `AppSettings`

---

### `Storage::save_settings` {#storage-save_settings}

```rust
pub fn save_settings(&self, settings: &AppSettings) -> Result<()>
```

- **Description**: 将应用全局配置 `AppSettings` 持久化到 `settings` 表。
- **Source**: `lib.rs:558`

| Parameter | Type |
| :--- | :--- |
| `settings` | `&AppSettings` |

- **Returns**: `Result<()>`

---

### `Storage::list_hosts` {#storage-list_hosts}

```rust
pub fn list_hosts(&self) -> Result<Vec<SshHostEntry>>
```

- **Description**: 按分组与名称排序查询所有已保存的 SSH 主机。
- **Source**: `lib.rs:572`

- **Returns**: `Result<Vec<SshHostEntry>>`

---

### `Storage::get_host` {#storage-get_host}

```rust
pub fn get_host(&self, id: &str) -> Result<Option<SshHostEntry>>
```

- **Description**: 按主键 `id` 查询单台 SSH 主机配置。
- **Source**: `lib.rs:606`

| Parameter | Type |
| :--- | :--- |
| `id` | `&str` |

- **Returns**: `Result<Option<SshHostEntry>>`

---

### `Storage::upsert_host` {#storage-upsert_host}

```rust
pub fn upsert_host(&self, host: &SshHostEntry) -> Result<String>
```

- **Description**: 新增或更新一台 SSH 主机配置并返回其主键 ID。
- **Source**: `lib.rs:639`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<String>`

---

### `Storage::delete_host` {#storage-delete_host}

```rust
pub fn delete_host(&self, id: &str) -> Result<()>
```

- **Description**: 按主键 `id` 删除指定的 SSH 主机记录。
- **Source**: `lib.rs:692`

| Parameter | Type |
| :--- | :--- |
| `id` | `&str` |

- **Returns**: `Result<()>`

---

### `Storage::list_tunnels` {#storage-list_tunnels}

```rust
pub fn list_tunnels(&self) -> Result<Vec<TunnelProfile>>
```

- **Description**: 查询所有已保存的 SSH 端口转发隧道配置。
- **Source**: `lib.rs:703`

- **Returns**: `Result<Vec<TunnelProfile>>`

---

### `Storage::upsert_tunnel` {#storage-upsert_tunnel}

```rust
pub fn upsert_tunnel(&self, tunnel: &TunnelProfile) -> Result<String>
```

- **Description**: 新增或更新一条 SSH 端口转发隧道配置。
- **Source**: `lib.rs:734`

| Parameter | Type |
| :--- | :--- |
| `nnel` | `&TunnelProfile` |

- **Returns**: `Result<String>`

---

### `Storage::delete_tunnel` {#storage-delete_tunnel}

```rust
pub fn delete_tunnel(&self, id: &str) -> Result<()>
```

- **Description**: 按主键 `id` 删除指定的隧道配置。
- **Source**: `lib.rs:772`

| Parameter | Type |
| :--- | :--- |
| `id` | `&str` |

- **Returns**: `Result<()>`

---

### `Storage::append_log` {#storage-append_log}

```rust
pub fn append_log( &self, level: &str, source: &str, message: &str, detail: Option<&str>, ) -> Result<()>
```

- **Description**: 向系统日志表追加一条带级别、分类与可选明细的日志记录。
- **Source**: `lib.rs:789`

| Parameter | Type |
| :--- | :--- |
| `level` | `&str` |
| `source` | `&str` |
| `essage` | `&str` |
| `detail` | `Option<&str>` |

- **Returns**: `Result<()>`

---

### `Storage::list_logs` {#storage-list_logs}

```rust
pub fn list_logs(&self, limit: usize) -> Result<Vec<SystemLogEntry>>
```

- **Description**: 按时间倒序查询最近的 `limit` 条系统日志。
- **Source**: `lib.rs:817`

| Parameter | Type |
| :--- | :--- |
| `limit` | `usize` |

- **Returns**: `Result<Vec<SystemLogEntry>>`

---

### `Storage::clear_logs` {#storage-clear_logs}

```rust
pub fn clear_logs(&self) -> Result<()>
```

- **Description**: 清空系统日志表中的所有记录。
- **Source**: `lib.rs:844`

- **Returns**: `Result<()>`

---

### `Storage::record_connection` {#storage-record_connection}

```rust
pub fn record_connection( &self, host_id: Option<&str>, host_name: &str, target: &str, kind: &str, ) -> Result<()>
```

- **Description**: 记录一次主机连接历史条目（用于最近连接时间与历史弹窗）。
- **Source**: `lib.rs:859`

| Parameter | Type |
| :--- | :--- |
| `host_id` | `Option<&str>` |
| `host_name` | `&str` |
| `arget` | `&str` |
| `kind` | `&str` |

- **Returns**: `Result<()>`

---

### `Storage::list_connection_history` {#storage-list_connection_history}

```rust
pub fn list_connection_history( &self, host_id: Option<&str>, limit: usize, ) -> Result<Vec<ConnectionHistoryEntry>>
```

- **Description**: 按时间倒序查询全部或指定主机的连接历史记录。
- **Source**: `lib.rs:888`

| Parameter | Type |
| :--- | :--- |
| `host_id` | `Option<&str>` |
| `limit` | `usize` |

- **Returns**: `Result<Vec<ConnectionHistoryEntry>>`

---

### `Storage::clear_connection_history` {#storage-clear_connection_history}

```rust
pub fn clear_connection_history(&self, host_id: Option<&str>) -> Result<()>
```

- **Description**: 清空全部连接历史记录。
- **Source**: `lib.rs:942`

| Parameter | Type |
| :--- | :--- |
| `host_id` | `Option<&str>` |

- **Returns**: `Result<()>`

---

### `Storage::save_host_properties` {#storage-save_host_properties}

```rust
pub fn save_host_properties(&self, host_id: &str, json_data: &str) -> Result<()>
```

- **Description**: 缓存指定主机的系统信息与 SSH 协商算法 JSON。
- **Source**: `lib.rs:960`

| Parameter | Type |
| :--- | :--- |
| `host_id` | `&str` |
| `json_data` | `&str` |

- **Returns**: `Result<()>`

---

### `Storage::load_host_properties` {#storage-load_host_properties}

```rust
pub fn load_host_properties(&self, host_id: &str) -> Result<Option<String>>
```

- **Description**: 读取指定主机缓存的系统属性 JSON。
- **Source**: `lib.rs:980`

| Parameter | Type |
| :--- | :--- |
| `host_id` | `&str` |

- **Returns**: `Result<Option<String>>`

---
