# `hypershell-plugin-process-manager` API 参考

> 路径：`plugins/external/process-manager` · 版本：`v0.1.4` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `plugins/external/process-manager/src/lib.rs` | 127 | 外置进程与端口管理插件：远程进程列表、监听端口映射、工作目录探测与进程终止。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`RemoteProcess`** | `lib.rs:10` | — |
| `struct` | **`RemotePort`** | `lib.rs:20` | — |
| `struct` | **`ProcessManagerPlugin`** | `lib.rs:118` | — |

## 字段与枚举变体（Field / Variant Summary）

### `struct RemoteProcess`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `pid` | `u32` |
| `user` | `String` |
| `cpu` | `String` |
| `mem` | `String` |
| `elapsed` | `String` |
| `command` | `String` |

### `struct RemotePort`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `proto` | `String` |
| `local_addr` | `String` |
| `port` | `String` |
| `program` | `String` |
| `pid` | `String` |
| `state` | `String` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| *模块函数* | [`fetch_processes`](#fetch_processes) | `Result<Vec<RemoteProcess>>` | — |
| *模块函数* | [`fetch_process_cwd`](#fetch_process_cwd) | `Result<String>` | — |
| *模块函数* | [`kill_remote_process`](#kill_remote_process) | `Result<String>` | — |
| *模块函数* | [`fetch_ports`](#fetch_ports) | `Result<Vec<RemotePort>>` | — |

## 方法详情（Method Detail）

### `fetch_processes` {#fetch_processes}

```rust
pub fn fetch_processes(host: &SshHostEntry) -> Result<Vec<RemoteProcess>>
```

- **源码**：`lib.rs:29`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<Vec<RemoteProcess>>`

---

### `fetch_process_cwd` {#fetch_process_cwd}

```rust
pub fn fetch_process_cwd(host: &SshHostEntry, pid: u32) -> Result<String>
```

- **源码**：`lib.rs:59`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `pid` | `u32` |

- **返回值**：`Result<String>`

---

### `kill_remote_process` {#kill_remote_process}

```rust
pub fn kill_remote_process(host: &SshHostEntry, pid: u32, force: bool) -> Result<String>
```

- **源码**：`lib.rs:67`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `pid` | `u32` |
| `force` | `bool` |

- **返回值**：`Result<String>`

---

### `fetch_ports` {#fetch_ports}

```rust
pub fn fetch_ports(host: &SshHostEntry) -> Result<Vec<RemotePort>>
```

- **源码**：`lib.rs:78`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<Vec<RemotePort>>`

---
