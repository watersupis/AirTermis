# `hypershell-plugin-docker-manager` API 参考

> 路径：`plugins/external/docker-manager` · 版本：`v0.1.4` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `plugins/external/docker-manager/src/lib.rs` | 129 | 外置容器管理插件：支持 Docker 与 Podman 容器列表、启停重启与日志拉取。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `enum` | **`ContainerRuntime`** | `lib.rs:10` | — |
| `struct` | **`DockerContainer`** | `lib.rs:33` | — |
| `struct` | **`DockerManagerPlugin`** | `lib.rs:120` | — |

## 字段与枚举变体（Field / Variant Summary）

### `enum ContainerRuntime`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `Docker` | `variant` |
| `Podman` | `variant` |

### `struct DockerContainer`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `id` | `String` |
| `name` | `String` |
| `image` | `String` |
| `status` | `String` |
| `state` | `String` |
| `ports` | `String` |
| `runtime` | `ContainerRuntime` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| `ContainerRuntime` | [`cli`](#containerruntime-cli) | `&'static str` | — |
| `ContainerRuntime` | [`label`](#containerruntime-label) | `&'static str` | — |
| *模块函数* | [`fetch_containers`](#fetch_containers) | `Result<Vec<DockerContainer>>` | — |
| *模块函数* | [`fetch_docker_containers`](#fetch_docker_containers) | `Result<Vec<DockerContainer>>` | — |
| *模块函数* | [`container_action`](#container_action) | `Result<String>` | — |
| *模块函数* | [`fetch_container_logs`](#fetch_container_logs) | `Result<String>` | — |
| *模块函数* | [`docker_action`](#docker_action) | `Result<String>` | — |

## 方法详情（Method Detail）

### `ContainerRuntime::cli` {#containerruntime-cli}

```rust
pub fn cli(&self) -> &'static str
```

- **源码**：`lib.rs:17`

- **返回值**：`&'static str`

---

### `ContainerRuntime::label` {#containerruntime-label}

```rust
pub fn label(&self) -> &'static str
```

- **源码**：`lib.rs:24`

- **返回值**：`&'static str`

---

### `fetch_containers` {#fetch_containers}

```rust
pub fn fetch_containers( host: &SshHostEntry, runtime: ContainerRuntime, ) -> Result<Vec<DockerContainer>>
```

- **源码**：`lib.rs:44`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `runtime` | `ContainerRuntime` |

- **返回值**：`Result<Vec<DockerContainer>>`

---

### `fetch_docker_containers` {#fetch_docker_containers}

```rust
pub fn fetch_docker_containers(host: &SshHostEntry) -> Result<Vec<DockerContainer>>
```

- **源码**：`lib.rs:74`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<Vec<DockerContainer>>`

---

### `container_action` {#container_action}

```rust
pub fn container_action( host: &SshHostEntry, runtime: ContainerRuntime, container_id: &str, action: &str, ) -> Result<String>
```

- **源码**：`lib.rs:78`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `runtime` | `ContainerRuntime` |
| `container_id` | `&str` |
| `action` | `&str` |

- **返回值**：`Result<String>`

---

### `fetch_container_logs` {#fetch_container_logs}

```rust
pub fn fetch_container_logs( host: &SshHostEntry, runtime: ContainerRuntime, container_id: &str, tail: usize, ) -> Result<String>
```

- **源码**：`lib.rs:97`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `runtime` | `ContainerRuntime` |
| `container_id` | `&str` |
| `ail` | `usize` |

- **返回值**：`Result<String>`

---

### `docker_action` {#docker_action}

```rust
pub fn docker_action(host: &SshHostEntry, container_id: &str, action: &str) -> Result<String>
```

- **源码**：`lib.rs:116`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `container_id` | `&str` |
| `action` | `&str` |

- **返回值**：`Result<String>`

---
