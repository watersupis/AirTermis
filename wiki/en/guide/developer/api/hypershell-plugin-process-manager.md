# `hypershell-plugin-process-manager` API Reference

> Path: `plugins/external/process-manager` · Version: `v0.1.4` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `plugins/external/process-manager/src/lib.rs` | 127 | 外置进程与端口管理插件：远程进程列表、监听端口映射、工作目录探测与进程终止。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`RemoteProcess`** | `lib.rs:10` | — |
| `struct` | **`RemotePort`** | `lib.rs:20` | — |
| `struct` | **`ProcessManagerPlugin`** | `lib.rs:118` | — |

## Field & Variant Summary

### `struct RemoteProcess`

| Field / Variant | Type |
| :--- | :--- |
| `pid` | `u32` |
| `user` | `String` |
| `cpu` | `String` |
| `mem` | `String` |
| `elapsed` | `String` |
| `command` | `String` |

### `struct RemotePort`

| Field / Variant | Type |
| :--- | :--- |
| `proto` | `String` |
| `local_addr` | `String` |
| `port` | `String` |
| `program` | `String` |
| `pid` | `String` |
| `state` | `String` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| *free fn* | [`fetch_processes`](#fetch_processes) | `Result<Vec<RemoteProcess>>` | — |
| *free fn* | [`fetch_process_cwd`](#fetch_process_cwd) | `Result<String>` | — |
| *free fn* | [`kill_remote_process`](#kill_remote_process) | `Result<String>` | — |
| *free fn* | [`fetch_ports`](#fetch_ports) | `Result<Vec<RemotePort>>` | — |

## Method Detail

### `fetch_processes` {#fetch_processes}

```rust
pub fn fetch_processes(host: &SshHostEntry) -> Result<Vec<RemoteProcess>>
```

- **Source**: `lib.rs:29`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<Vec<RemoteProcess>>`

---

### `fetch_process_cwd` {#fetch_process_cwd}

```rust
pub fn fetch_process_cwd(host: &SshHostEntry, pid: u32) -> Result<String>
```

- **Source**: `lib.rs:59`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `pid` | `u32` |

- **Returns**: `Result<String>`

---

### `kill_remote_process` {#kill_remote_process}

```rust
pub fn kill_remote_process(host: &SshHostEntry, pid: u32, force: bool) -> Result<String>
```

- **Source**: `lib.rs:67`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `pid` | `u32` |
| `force` | `bool` |

- **Returns**: `Result<String>`

---

### `fetch_ports` {#fetch_ports}

```rust
pub fn fetch_ports(host: &SshHostEntry) -> Result<Vec<RemotePort>>
```

- **Source**: `lib.rs:78`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<Vec<RemotePort>>`

---
