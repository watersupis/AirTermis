# `hypershell-plugin-docker-manager` API Reference

> Path: `plugins/external/docker-manager` · Version: `v0.1.4` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `plugins/external/docker-manager/src/lib.rs` | 129 | 外置容器管理插件：支持 Docker 与 Podman 容器列表、启停重启与日志拉取。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `enum` | **`ContainerRuntime`** | `lib.rs:10` | — |
| `struct` | **`DockerContainer`** | `lib.rs:33` | — |
| `struct` | **`DockerManagerPlugin`** | `lib.rs:120` | — |

## Field & Variant Summary

### `enum ContainerRuntime`

| Field / Variant | Type |
| :--- | :--- |
| `Docker` | `variant` |
| `Podman` | `variant` |

### `struct DockerContainer`

| Field / Variant | Type |
| :--- | :--- |
| `id` | `String` |
| `name` | `String` |
| `image` | `String` |
| `status` | `String` |
| `state` | `String` |
| `ports` | `String` |
| `runtime` | `ContainerRuntime` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| `ContainerRuntime` | [`cli`](#containerruntime-cli) | `&'static str` | — |
| `ContainerRuntime` | [`label`](#containerruntime-label) | `&'static str` | — |
| *free fn* | [`fetch_containers`](#fetch_containers) | `Result<Vec<DockerContainer>>` | — |
| *free fn* | [`fetch_docker_containers`](#fetch_docker_containers) | `Result<Vec<DockerContainer>>` | — |
| *free fn* | [`container_action`](#container_action) | `Result<String>` | — |
| *free fn* | [`fetch_container_logs`](#fetch_container_logs) | `Result<String>` | — |
| *free fn* | [`docker_action`](#docker_action) | `Result<String>` | — |

## Method Detail

### `ContainerRuntime::cli` {#containerruntime-cli}

```rust
pub fn cli(&self) -> &'static str
```

- **Source**: `lib.rs:17`

- **Returns**: `&'static str`

---

### `ContainerRuntime::label` {#containerruntime-label}

```rust
pub fn label(&self) -> &'static str
```

- **Source**: `lib.rs:24`

- **Returns**: `&'static str`

---

### `fetch_containers` {#fetch_containers}

```rust
pub fn fetch_containers( host: &SshHostEntry, runtime: ContainerRuntime, ) -> Result<Vec<DockerContainer>>
```

- **Source**: `lib.rs:44`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `runtime` | `ContainerRuntime` |

- **Returns**: `Result<Vec<DockerContainer>>`

---

### `fetch_docker_containers` {#fetch_docker_containers}

```rust
pub fn fetch_docker_containers(host: &SshHostEntry) -> Result<Vec<DockerContainer>>
```

- **Source**: `lib.rs:74`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<Vec<DockerContainer>>`

---

### `container_action` {#container_action}

```rust
pub fn container_action( host: &SshHostEntry, runtime: ContainerRuntime, container_id: &str, action: &str, ) -> Result<String>
```

- **Source**: `lib.rs:78`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `runtime` | `ContainerRuntime` |
| `container_id` | `&str` |
| `action` | `&str` |

- **Returns**: `Result<String>`

---

### `fetch_container_logs` {#fetch_container_logs}

```rust
pub fn fetch_container_logs( host: &SshHostEntry, runtime: ContainerRuntime, container_id: &str, tail: usize, ) -> Result<String>
```

- **Source**: `lib.rs:97`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `runtime` | `ContainerRuntime` |
| `container_id` | `&str` |
| `ail` | `usize` |

- **Returns**: `Result<String>`

---

### `docker_action` {#docker_action}

```rust
pub fn docker_action(host: &SshHostEntry, container_id: &str, action: &str) -> Result<String>
```

- **Source**: `lib.rs:116`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `container_id` | `&str` |
| `action` | `&str` |

- **Returns**: `Result<String>`

---
