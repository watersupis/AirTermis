# `airtermis-mcp` API 参考

> 路径：`crates/mcp` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/mcp/src/lib.rs` | 738 | 内置 HTTP/JSON-RPC MCP 服务器（基于 `axum`）：向外部 AI 客户端安全暴露主机别名列表（隐去 IP/端口）、远程/本地命令执行与 SFTP 文件操作。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`McpServerHandle`** | `lib.rs:78` | 后台运行中的 MCP HTTP 服务器控制句柄（支持优雅停机）。 |

## 字段与枚举变体（Field / Variant Summary）

### `struct McpServerHandle`

后台运行中的 MCP HTTP 服务器控制句柄（支持优雅停机）。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `bind_addr` | `String` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| `McpServerHandle` | [`stop`](#mcpserverhandle-stop) | `()` | 优雅关闭后台运行中的 MCP HTTP 服务器。 |
| *模块函数* | [`spawn_mcp_server_background`](#spawn_mcp_server_background) | `McpServerHandle` | 在后台 Tokio 任务中启动 MCP HTTP/JSON-RPC 服务并返回控制句柄。 |
| *模块函数* | [`run_mcp_server_blocking`](#run_mcp_server_blocking) | `Result<()>` | 以阻塞方式运行无界面 MCP HTTP/JSON-RPC 服务（供 `--mcp-only` 与 `airtermis-mcp` 使用）。 |
| *模块函数* | [`run_mcp_server_on_dedicated_runtime`](#run_mcp_server_on_dedicated_runtime) | `Result<()>` | 在 `airtermis-mcp` 专用独立 Tokio 运行时上以阻塞方式启动无界面 MCP 服务。 |

## 方法详情（Method Detail）

### `McpServerHandle::stop` {#mcpserverhandle-stop}

```rust
pub fn stop(&mut self)
```

- **作用**：优雅关闭后台运行中的 MCP HTTP 服务器。
- **源码**：`lib.rs:86`

---

### `spawn_mcp_server_background` {#spawn_mcp_server_background}

```rust
pub fn spawn_mcp_server_background(storage: Storage, settings: McpSettings) -> McpServerHandle
```

- **作用**：在后台 Tokio 任务中启动 MCP HTTP/JSON-RPC 服务并返回控制句柄。
- **源码**：`lib.rs:107`

| 参数 | 类型 |
| :--- | :--- |
| `storage` | `Storage` |
| `settings` | `McpSettings` |

- **返回值**：`McpServerHandle`

---

### `run_mcp_server_blocking` {#run_mcp_server_blocking}

```rust
pub async fn run_mcp_server_blocking(storage: Storage, settings: McpSettings) -> Result<()>
```

- **作用**：以阻塞方式运行无界面 MCP HTTP/JSON-RPC 服务（供 `--mcp-only` 与 `airtermis-mcp` 使用）。
- **源码**：`lib.rs:138`

| 参数 | 类型 |
| :--- | :--- |
| `storage` | `Storage` |
| `settings` | `McpSettings` |

- **返回值**：`Result<()>`

---

### `run_mcp_server_on_dedicated_runtime` {#run_mcp_server_on_dedicated_runtime}

```rust
pub fn run_mcp_server_on_dedicated_runtime(storage: Storage, settings: McpSettings) -> Result<()>
```

- **作用**：在 `airtermis-mcp` 专用独立 Tokio 运行时上以阻塞方式启动无界面 MCP 服务。
- **源码**：`lib.rs:144`

| 参数 | 类型 |
| :--- | :--- |
| `storage` | `Storage` |
| `settings` | `McpSettings` |

- **返回值**：`Result<()>`

---
