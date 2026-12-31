# `airtermis-mcp` API Reference

> Path: `crates/mcp` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/mcp/src/lib.rs` | 738 | 内置 HTTP/JSON-RPC MCP 服务器（基于 `axum`）：向外部 AI 客户端安全暴露主机别名列表（隐去 IP/端口）、远程/本地命令执行与 SFTP 文件操作。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`McpServerHandle`** | `lib.rs:78` | 后台运行中的 MCP HTTP 服务器控制句柄（支持优雅停机）。 |

## Field & Variant Summary

### `struct McpServerHandle`

后台运行中的 MCP HTTP 服务器控制句柄（支持优雅停机）。

| Field / Variant | Type |
| :--- | :--- |
| `bind_addr` | `String` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| `McpServerHandle` | [`stop`](#mcpserverhandle-stop) | `()` | 优雅关闭后台运行中的 MCP HTTP 服务器。 |
| *free fn* | [`spawn_mcp_server_background`](#spawn_mcp_server_background) | `McpServerHandle` | 在后台 Tokio 任务中启动 MCP HTTP/JSON-RPC 服务并返回控制句柄。 |
| *free fn* | [`run_mcp_server_blocking`](#run_mcp_server_blocking) | `Result<()>` | 以阻塞方式运行无界面 MCP HTTP/JSON-RPC 服务（供 `--mcp-only` 与 `airtermis-mcp` 使用）。 |
| *free fn* | [`run_mcp_server_on_dedicated_runtime`](#run_mcp_server_on_dedicated_runtime) | `Result<()>` | 在 `airtermis-mcp` 专用独立 Tokio 运行时上以阻塞方式启动无界面 MCP 服务。 |

## Method Detail

### `McpServerHandle::stop` {#mcpserverhandle-stop}

```rust
pub fn stop(&mut self)
```

- **Description**: 优雅关闭后台运行中的 MCP HTTP 服务器。
- **Source**: `lib.rs:86`

---

### `spawn_mcp_server_background` {#spawn_mcp_server_background}

```rust
pub fn spawn_mcp_server_background(storage: Storage, settings: McpSettings) -> McpServerHandle
```

- **Description**: 在后台 Tokio 任务中启动 MCP HTTP/JSON-RPC 服务并返回控制句柄。
- **Source**: `lib.rs:107`

| Parameter | Type |
| :--- | :--- |
| `storage` | `Storage` |
| `settings` | `McpSettings` |

- **Returns**: `McpServerHandle`

---

### `run_mcp_server_blocking` {#run_mcp_server_blocking}

```rust
pub async fn run_mcp_server_blocking(storage: Storage, settings: McpSettings) -> Result<()>
```

- **Description**: 以阻塞方式运行无界面 MCP HTTP/JSON-RPC 服务（供 `--mcp-only` 与 `airtermis-mcp` 使用）。
- **Source**: `lib.rs:138`

| Parameter | Type |
| :--- | :--- |
| `storage` | `Storage` |
| `settings` | `McpSettings` |

- **Returns**: `Result<()>`

---

### `run_mcp_server_on_dedicated_runtime` {#run_mcp_server_on_dedicated_runtime}

```rust
pub fn run_mcp_server_on_dedicated_runtime(storage: Storage, settings: McpSettings) -> Result<()>
```

- **Description**: 在 `airtermis-mcp` 专用独立 Tokio 运行时上以阻塞方式启动无界面 MCP 服务。
- **Source**: `lib.rs:144`

| Parameter | Type |
| :--- | :--- |
| `storage` | `Storage` |
| `settings` | `McpSettings` |

- **Returns**: `Result<()>`

---
