# `airtermis-ssh` API Reference

> Path: `crates/ssh` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/ssh/src/host_info.rs` | 255 | SSH 主机系统信息与协商算法（KEX / Cipher / MAC / HostKey）异步探测。 |
| `crates/ssh/src/lib.rs` | 705 | 纯 Rust 异步 SSH2 会话核心（基于 `russh`）：密钥/密码认证、交互式 PTY 会话、远程命令执行与共享 Tokio 运行时。 |
| `crates/ssh/src/sftp.rs` | 1453 | 纯 Rust 异步 SFTP 文件操作层（基于 `russh-sftp`）：目录列表、断点续传、并发分片传输、权限修改与文件读写。 |
| `crates/ssh/src/tunnel.rs` | 108 | SSH 本地端口转发（`direct-tcpip`）异步隧道实现与生命周期句柄。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`HostSystemProperties`** | `host_info.rs:17` | 远程 Linux/Unix 主机系统属性与实时资源监控快照。 |
| `struct` | **`SftpTask`** | `lib.rs:66` | 在独立 `airtermis-sftp` Tokio 运行时上运行的异步任务句柄。 实现了 [`std::future::Future`]，可在 GPUI 的 `cx.spawn` 中直接 `.await`， 无需在 GPUI 后台线程池内调用 `block_on`。 |
| `struct` | **`ExecOutput`** | `lib.rs:361` | 远程 SSH 单次命令执行的输出结果（标准输出、标准错误与退出码）。 |
| `struct` | **`SshStreamReader`** | `lib.rs:449` | 交互式 SSH 会话的阻塞读取端适配器（实现 `std::io::Read`）。 |
| `struct` | **`SshStreamWriter`** | `lib.rs:487` | 交互式 SSH 会话的写入端适配器（实现 `std::io::Write`）。 |
| `struct` | **`SshStreams`** | `lib.rs:511` | 交互式 SSH PTY 会话的读写流与终端尺寸变更回调集合。 |
| `struct` | **`SshSessionOptions`** | `lib.rs:522` | 交互式 SSH 终端会话的高级连接参数（保活间隔、空闲超时、环境变量与断线自动重连）。 |
| `struct` | **`RemoteFileEntry`** | `sftp.rs:35` | SFTP 远程目录列表中的单个文件或目录元数据条目。 |
| `struct` | **`TemporarySha256Tool`** | `sftp.rs:695` | A user-approved sha256sum-compatible executable in a private remote directory. Explicit cleanup reports failures; Drop also attempts cleanup on early returns. |
| `struct` | **`TunnelHandle`** | `tunnel.rs:11` | 运行中的 SSH 本地端口转发隧道控制句柄（Drop 时自动释放监听）。 |

## Field & Variant Summary

### `struct HostSystemProperties`

远程 Linux/Unix 主机系统属性与实时资源监控快照。

| Field / Variant | Type |
| :--- | :--- |
| `os_name` | `String` |
| `hostname` | `String` |
| `kernel` | `String` |
| `arch` | `String` |
| `cpu` | `String` |
| `memory` | `String` |
| `uptime` | `String` |
| `kex_algorithm` | `Option<String>` |
| `host_key_algorithm` | `Option<String>` |
| `cipher_c2s` | `Option<String>` |
| `mac_c2s` | `Option<String>` |
| `cipher_s2c` | `Option<String>` |
| `mac_s2c` | `Option<String>` |
| `collected_at` | `String` |

### `struct ExecOutput`

远程 SSH 单次命令执行的输出结果（标准输出、标准错误与退出码）。

| Field / Variant | Type |
| :--- | :--- |
| `stdout` | `String` |
| `stderr` | `String` |
| `exit_code` | `u32` |

### `struct SshStreams`

交互式 SSH PTY 会话的读写流与终端尺寸变更回调集合。

| Field / Variant | Type |
| :--- | :--- |
| `writer` | `SshStreamWriter` |
| `reader` | `SshStreamReader` |
| `resizer` | `Box<dyn Fn(usize` |

### `struct SshSessionOptions`

交互式 SSH 终端会话的高级连接参数（保活间隔、空闲超时、环境变量与断线自动重连）。

| Field / Variant | Type |
| :--- | :--- |
| `keepalive_secs` | `Option<u32>` |
| `idle_timeout_secs` | `Option<u64>` |
| `env_vars` | `Vec<(String` |
| `auto_reconnect` | `bool` |

### `struct RemoteFileEntry`

SFTP 远程目录列表中的单个文件或目录元数据条目。

| Field / Variant | Type |
| :--- | :--- |
| `name` | `String` |
| `path` | `String` |
| `is_dir` | `bool` |
| `size` | `u64` |
| `permissions` | `u32` |
| `modified` | `u32` |
| `uid` | `u32` |
| `gid` | `u32` |

### `struct TunnelHandle`

运行中的 SSH 本地端口转发隧道控制句柄（Drop 时自动释放监听）。

| Field / Variant | Type |
| :--- | :--- |
| `profile_id` | `String` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| *free fn* | [`fetch_host_properties_async`](#fetch_host_properties_async) | `Result<HostSystemProperties>` | 异步连接 SSH 主机并采集系统信息（OS/内核/CPU/内存/运行时间）与主机密钥及算法套件。 |
| *free fn* | [`fetch_host_properties`](#fetch_host_properties) | `Result<HostSystemProperties>` | 同步阻塞版主机系统属性与 SSH 协商算法采集入口。 |
| *free fn* | [`runtime`](#runtime) | `&'static Runtime` | 获取 SSH 交互终端与端口转发专用的多线程 Tokio 异步运行时（线程名 `airtermis-ssh`）。 |
| *free fn* | [`sftp_runtime`](#sftp_runtime) | `&'static Runtime` | 获取 SFTP 文件操作与大文件传输专用的独立多线程 Tokio 运行时（线程名 `airtermis-sftp`）。 与 `airtermis-ssh` 运行时隔离，避免 SFTP 满速传输或校验抢占交互式 SSH 终端调度。 |
| *free fn* | [`spawn_sftp`](#spawn_sftp) | `SftpTask<T>` | 将 SFTP 异步任务投递到独立的 `airtermis-sftp` Tokio 运行时并返回可 `.await` 的句柄。 |
| *free fn* | [`host_alias`](#host_alias) | `&str` | 返回用于日志与错误提示的安全主机别名（绝不回退到 IP、端口或用户名）。 |
| *free fn* | [`sanitize_host_error`](#sanitize_host_error) | `String` | 对底层错误文本进行脱敏，抹除主机的 IP/主机名、端口、用户名、私钥路径与密码/口令。 |
| *free fn* | [`forget_known_host`](#forget_known_host) | `()` | 清除某台已保存主机的本地 TOFU 公钥指纹记录（供重装系统后重新信任主机密钥）。 |
| *free fn* | [`exec_ssh_command_async`](#exec_ssh_command_async) | `Result<ExecOutput>` | 在远程 SSH 主机上异步执行单条命令并返回标准输出、标准错误与退出码。 |
| *free fn* | [`exec_ssh_command`](#exec_ssh_command) | `Result<ExecOutput>` | 同步阻塞版远程 SSH 命令执行入口。 |
| *free fn* | [`spawn_ssh_session_with_options`](#spawn_ssh_session_with_options) | `SshStreams` | 启动带高级配置选项的交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。 |
| *free fn* | [`spawn_ssh_session`](#spawn_ssh_session) | `SshStreams` | 启动交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。 |
| *free fn* | [`set_sftp_keepalive_secs`](#set_sftp_keepalive_secs) | `()` | 动态更新 SFTP 持久连接池新建会话的保活心跳秒数（0 表示禁用）。 |
| *free fn* | [`sftp_list_dir_async`](#sftp_list_dir_async) | `Result<Vec<RemoteFileEntry>>` | 异步列出远程 SFTP 目录下的所有文件与子目录条目。 |
| *free fn* | [`sftp_list_dir`](#sftp_list_dir) | `Result<Vec<RemoteFileEntry>>` | 同步阻塞版远程 SFTP 目录列表查询。 |
| *free fn* | [`sftp_read_file_async`](#sftp_read_file_async) | `Result<Vec<u8>>` | 异步读取远程 SFTP 文件内容（受最大字节数上限保护）。 |
| *free fn* | [`sftp_read_file`](#sftp_read_file) | `Result<Vec<u8>>` | 同步阻塞版远程 SFTP 文件读取。 |
| *free fn* | [`sftp_write_file_async`](#sftp_write_file_async) | `Result<()>` | 异步将字节内容写入远程 SFTP 文件。 |
| *free fn* | [`sftp_write_file`](#sftp_write_file) | `Result<()>` | 同步阻塞版远程 SFTP 文件写入。 |
| *free fn* | [`sftp_upload_file_async`](#sftp_upload_file_async) | `Result<usize>` | 异步将本地文件上传至远程 SFTP 路径。 |
| *free fn* | [`sftp_upload_file`](#sftp_upload_file) | `Result<usize>` | 同步阻塞版单文件 SFTP 上传。 |
| *free fn* | [`sftp_download_file_async`](#sftp_download_file_async) | `Result<usize>` | 异步将远程 SFTP 文件下载至本地路径。 |
| *free fn* | [`sftp_download_file`](#sftp_download_file) | `Result<usize>` | 同步阻塞版单文件 SFTP 下载。 |
| *free fn* | [`sftp_mkdir_async`](#sftp_mkdir_async) | `Result<()>` | 异步在远程 SFTP 主机上创建目录。 |
| *free fn* | [`sftp_mkdir`](#sftp_mkdir) | `Result<()>` | 同步阻塞版远程 SFTP 目录创建。 |
| *free fn* | [`sftp_remove_async`](#sftp_remove_async) | `Result<()>` | 异步删除远程 SFTP 文件或递归删除目录。 |
| *free fn* | [`sftp_remove`](#sftp_remove) | `Result<()>` | 同步阻塞版远程 SFTP 文件/目录删除。 |
| *free fn* | [`sftp_rename_async`](#sftp_rename_async) | `Result<()>` | 异步重命名或移动远程 SFTP 文件/目录。 |
| *free fn* | [`sftp_rename`](#sftp_rename) | `Result<()>` | 同步阻塞版远程 SFTP 重命名/移动。 |
| *free fn* | [`sftp_chmod_async`](#sftp_chmod_async) | `Result<()>` | 异步修改远程 SFTP 文件或目录的 POSIX 权限位。 |
| *free fn* | [`sftp_chmod`](#sftp_chmod) | `Result<()>` | 同步阻塞版远程 SFTP 权限修改。 |
| *free fn* | [`sftp_local_file_sha256`](#sftp_local_file_sha256) | `Result<String>` | 计算本地文件的 SHA-256 十六进制摘要（用于断点续传校验）。 |
| *free fn* | [`sftp_remote_file_sha256`](#sftp_remote_file_sha256) | `Result<Option<String>>` | 通过远程校验工具计算远程文件的 SHA-256 摘要。 |
| `TemporarySha256Tool` | [`upload`](#temporarysha256tool-upload) | `Result<Self>` | 向远程临时目录上传轻量级 SHA-256 校验脚本。 |
| `TemporarySha256Tool` | [`file_sha256`](#temporarysha256tool-file_sha256) | `Result<String>` | 调用已上传的临时校验脚本计算远程文件 SHA-256。 |
| `TemporarySha256Tool` | [`cleanup`](#temporarysha256tool-cleanup) | `Result<()>` | 清理远程临时目录中上传的校验脚本。 |
| *free fn* | [`sftp_detect_sha256_install_cmd`](#sftp_detect_sha256_install_cmd) | `String` | 根据远端系统的包管理器返回建议安装 SHA-256 工具的命令提示。 |
| *free fn* | [`sftp_upload_file_with_progress_async`](#sftp_upload_file_with_progress_async) | `Result<u64>` | 带实时进度回调、断点续传与多线程分片的异步 SFTP 上传。 |
| *free fn* | [`sftp_upload_file_with_progress`](#sftp_upload_file_with_progress) | `Result<u64>` | 同步阻塞版带进度回调的 SFTP 上传入口。 |
| *free fn* | [`sftp_download_file_with_progress_async`](#sftp_download_file_with_progress_async) | `Result<u64>` | 带实时进度回调与断点续传的异步 SFTP 下载。 |
| *free fn* | [`sftp_download_file_with_progress`](#sftp_download_file_with_progress) | `Result<u64>` | 同步阻塞版带进度回调的 SFTP 下载入口。 |
| *free fn* | [`sftp_extract_archive_async`](#sftp_extract_archive_async) | `Result<String>` | 在远程主机上异步解压常见归档文件（`.zip` / `.tar.gz` / `.tar` 等）。 |
| *free fn* | [`sftp_extract_archive`](#sftp_extract_archive) | `Result<String>` | 同步阻塞版远程归档解压入口。 |
| *free fn* | [`sftp_compress_paths_async`](#sftp_compress_paths_async) | `Result<String>` | 在远程主机上异步将指定路径打包压缩为归档文件。 |
| *free fn* | [`sftp_compress_paths`](#sftp_compress_paths) | `Result<String>` | 同步阻塞版远程文件打包压缩入口。 |
| *free fn* | [`sftp_backup_and_delete_async`](#sftp_backup_and_delete_async) | `Result<PathBuf>` | 先将远程待删目标打包下载到本地备份目录，确认备份成功后再异步执行删除。 |
| *free fn* | [`sftp_backup_and_delete`](#sftp_backup_and_delete) | `Result<PathBuf>` | 同步阻塞版远程“先备份再删除”入口。 |
| `TunnelHandle` | [`stop`](#tunnelhandle-stop) | `()` | 停止当前运行中的 SSH 端口转发隧道并释放监听端口。 |
| *free fn* | [`start_local_tunnel`](#start_local_tunnel) | `Result<TunnelHandle>` | 在本地端口启动 SSH `direct-tcpip` 转发监听并返回控制句柄。 |

## Method Detail

### `fetch_host_properties_async` {#fetch_host_properties_async}

```rust
pub async fn fetch_host_properties_async(host: &SshHostEntry) -> Result<HostSystemProperties>
```

- **Description**: 异步连接 SSH 主机并采集系统信息（OS/内核/CPU/内存/运行时间）与主机密钥及算法套件。
- **Source**: `host_info.rs:114`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<HostSystemProperties>`

---

### `fetch_host_properties` {#fetch_host_properties}

```rust
pub fn fetch_host_properties(host: &SshHostEntry) -> Result<HostSystemProperties>
```

- **Description**: 同步阻塞版主机系统属性与 SSH 协商算法采集入口。
- **Source**: `host_info.rs:253`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<HostSystemProperties>`

---

### `runtime` {#runtime}

```rust
pub fn runtime() -> &'static Runtime
```

- **Description**: 获取 SSH 交互终端与端口转发专用的多线程 Tokio 异步运行时（线程名 `airtermis-ssh`）。
- **Source**: `lib.rs:36`

- **Returns**: `&'static Runtime`

---

### `sftp_runtime` {#sftp_runtime}

```rust
pub fn sftp_runtime() -> &'static Runtime
```

- **Description**: 获取 SFTP 文件操作与大文件传输专用的独立多线程 Tokio 运行时（线程名 `airtermis-sftp`）。 与 `airtermis-ssh` 运行时隔离，避免 SFTP 满速传输或校验抢占交互式 SSH 终端调度。
- **Source**: `lib.rs:52`

- **Returns**: `&'static Runtime`

---

### `spawn_sftp` {#spawn_sftp}

```rust
pub fn spawn_sftp<F, T>(fut: F) -> SftpTask<T> where F: std::future::Future<Output = T> + Send + 'static, T: Send + 'static,
```

- **Description**: 将 SFTP 异步任务投递到独立的 `airtermis-sftp` Tokio 运行时并返回可 `.await` 的句柄。
- **Source**: `lib.rs:88`

| Parameter | Type |
| :--- | :--- |
| `fut` | `F` |

- **Returns**: `SftpTask<T>`

---

### `host_alias` {#host_alias}

```rust
pub fn host_alias(host: &SshHostEntry) -> &str
```

- **Description**: 返回用于日志与错误提示的安全主机别名（绝不回退到 IP、端口或用户名）。
- **Source**: `lib.rs:107`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `&str`

---

### `sanitize_host_error` {#sanitize_host_error}

```rust
pub fn sanitize_host_error(host: &SshHostEntry, raw: &str) -> String
```

- **Description**: 对底层错误文本进行脱敏，抹除主机的 IP/主机名、端口、用户名、私钥路径与密码/口令。
- **Source**: `lib.rs:124`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `raw` | `&str` |

- **Returns**: `String`

---

### `forget_known_host` {#forget_known_host}

```rust
pub fn forget_known_host(host: &SshHostEntry)
```

- **Description**: 清除某台已保存主机的本地 TOFU 公钥指纹记录（供重装系统后重新信任主机密钥）。
- **Source**: `lib.rs:212`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

---

### `exec_ssh_command_async` {#exec_ssh_command_async}

```rust
pub async fn exec_ssh_command_async( host: &SshHostEntry, command: &str, timeout_secs: u64, ) -> Result<ExecOutput>
```

- **Description**: 在远程 SSH 主机上异步执行单条命令并返回标准输出、标准错误与退出码。
- **Source**: `lib.rs:379`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `command` | `&str` |
| `imeout_secs` | `u64` |

- **Returns**: `Result<ExecOutput>`

---

### `exec_ssh_command` {#exec_ssh_command}

```rust
pub fn exec_ssh_command(host: &SshHostEntry, command: &str, timeout_secs: u64) -> Result<ExecOutput>
```

- **Description**: 同步阻塞版远程 SSH 命令执行入口。
- **Source**: `lib.rs:438`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `command` | `&str` |
| `imeout_secs` | `u64` |

- **Returns**: `Result<ExecOutput>`

---

### `spawn_ssh_session_with_options` {#spawn_ssh_session_with_options}

```rust
pub fn spawn_ssh_session_with_options( host: SshHostEntry, cols: u16, rows: u16, opts: SshSessionOptions, ) -> SshStreams
```

- **Description**: 启动带高级配置选项的交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。
- **Source**: `lib.rs:665`

| Parameter | Type |
| :--- | :--- |
| `host` | `SshHostEntry` |
| `cols` | `u16` |
| `rows` | `u16` |
| `opts` | `SshSessionOptions` |

- **Returns**: `SshStreams`

---

### `spawn_ssh_session` {#spawn_ssh_session}

```rust
pub fn spawn_ssh_session(host: SshHostEntry, cols: u16, rows: u16) -> SshStreams
```

- **Description**: 启动交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。
- **Source**: `lib.rs:703`

| Parameter | Type |
| :--- | :--- |
| `host` | `SshHostEntry` |
| `cols` | `u16` |
| `rows` | `u16` |

- **Returns**: `SshStreams`

---

### `set_sftp_keepalive_secs` {#set_sftp_keepalive_secs}

```rust
pub fn set_sftp_keepalive_secs(secs: u32)
```

- **Description**: 动态更新 SFTP 持久连接池新建会话的保活心跳秒数（0 表示禁用）。
- **Source**: `sftp.rs:29`

| Parameter | Type |
| :--- | :--- |
| `secs` | `u32` |

---

### `sftp_list_dir_async` {#sftp_list_dir_async}

```rust
pub async fn sftp_list_dir_async( host: &SshHostEntry, remote_path: &str, ) -> Result<Vec<RemoteFileEntry>>
```

- **Description**: 异步列出远程 SFTP 目录下的所有文件与子目录条目。
- **Source**: `sftp.rs:185`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<Vec<RemoteFileEntry>>`

---

### `sftp_list_dir` {#sftp_list_dir}

```rust
pub fn sftp_list_dir(host: &SshHostEntry, remote_path: &str) -> Result<Vec<RemoteFileEntry>>
```

- **Description**: 同步阻塞版远程 SFTP 目录列表查询。
- **Source**: `sftp.rs:207`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<Vec<RemoteFileEntry>>`

---

### `sftp_read_file_async` {#sftp_read_file_async}

```rust
pub async fn sftp_read_file_async(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>>
```

- **Description**: 异步读取远程 SFTP 文件内容（受最大字节数上限保护）。
- **Source**: `sftp.rs:246`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<Vec<u8>>`

---

### `sftp_read_file` {#sftp_read_file}

```rust
pub fn sftp_read_file(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>>
```

- **Description**: 同步阻塞版远程 SFTP 文件读取。
- **Source**: `sftp.rs:265`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<Vec<u8>>`

---

### `sftp_write_file_async` {#sftp_write_file_async}

```rust
pub async fn sftp_write_file_async( host: &SshHostEntry, remote_path: &str, data: &[u8], ) -> Result<()>
```

- **Description**: 异步将字节内容写入远程 SFTP 文件。
- **Source**: `sftp.rs:297`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `data` | `&[u8]` |

- **Returns**: `Result<()>`

---

### `sftp_write_file` {#sftp_write_file}

```rust
pub fn sftp_write_file(host: &SshHostEntry, remote_path: &str, data: &[u8]) -> Result<()>
```

- **Description**: 同步阻塞版远程 SFTP 文件写入。
- **Source**: `sftp.rs:321`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `data` | `&[u8]` |

- **Returns**: `Result<()>`

---

### `sftp_upload_file_async` {#sftp_upload_file_async}

```rust
pub async fn sftp_upload_file_async( host: &SshHostEntry, local_path: &Path, remote_path: &str, ) -> Result<usize>
```

- **Description**: 异步将本地文件上传至远程 SFTP 路径。
- **Source**: `sftp.rs:334`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |

- **Returns**: `Result<usize>`

---

### `sftp_upload_file` {#sftp_upload_file}

```rust
pub fn sftp_upload_file( host: &SshHostEntry, local_path: &Path, remote_path: &str, ) -> Result<usize>
```

- **Description**: 同步阻塞版单文件 SFTP 上传。
- **Source**: `sftp.rs:360`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |

- **Returns**: `Result<usize>`

---

### `sftp_download_file_async` {#sftp_download_file_async}

```rust
pub async fn sftp_download_file_async( host: &SshHostEntry, remote_path: &str, local_path: &Path, ) -> Result<usize>
```

- **Description**: 异步将远程 SFTP 文件下载至本地路径。
- **Source**: `sftp.rs:377`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |

- **Returns**: `Result<usize>`

---

### `sftp_download_file` {#sftp_download_file}

```rust
pub fn sftp_download_file( host: &SshHostEntry, remote_path: &str, local_path: &Path, ) -> Result<usize>
```

- **Description**: 同步阻塞版单文件 SFTP 下载。
- **Source**: `sftp.rs:403`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |

- **Returns**: `Result<usize>`

---

### `sftp_mkdir_async` {#sftp_mkdir_async}

```rust
pub async fn sftp_mkdir_async(host: &SshHostEntry, remote_path: &str) -> Result<()>
```

- **Description**: 异步在远程 SFTP 主机上创建目录。
- **Source**: `sftp.rs:419`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<()>`

---

### `sftp_mkdir` {#sftp_mkdir}

```rust
pub fn sftp_mkdir(host: &SshHostEntry, remote_path: &str) -> Result<()>
```

- **Description**: 同步阻塞版远程 SFTP 目录创建。
- **Source**: `sftp.rs:439`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<()>`

---

### `sftp_remove_async` {#sftp_remove_async}

```rust
pub async fn sftp_remove_async( host: &SshHostEntry, remote_path: &str, is_dir: bool, ) -> Result<()>
```

- **Description**: 异步删除远程 SFTP 文件或递归删除目录。
- **Source**: `sftp.rs:470`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `is_dir` | `bool` |

- **Returns**: `Result<()>`

---

### `sftp_remove` {#sftp_remove}

```rust
pub fn sftp_remove(host: &SshHostEntry, remote_path: &str, is_dir: bool) -> Result<()>
```

- **Description**: 同步阻塞版远程 SFTP 文件/目录删除。
- **Source**: `sftp.rs:530`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `is_dir` | `bool` |

- **Returns**: `Result<()>`

---

### `sftp_rename_async` {#sftp_rename_async}

```rust
pub async fn sftp_rename_async(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()>
```

- **Description**: 异步重命名或移动远程 SFTP 文件/目录。
- **Source**: `sftp.rs:555`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `old_path` | `&str` |
| `new_path` | `&str` |

- **Returns**: `Result<()>`

---

### `sftp_rename` {#sftp_rename}

```rust
pub fn sftp_rename(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()>
```

- **Description**: 同步阻塞版远程 SFTP 重命名/移动。
- **Source**: `sftp.rs:575`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `old_path` | `&str` |
| `new_path` | `&str` |

- **Returns**: `Result<()>`

---

### `sftp_chmod_async` {#sftp_chmod_async}

```rust
pub async fn sftp_chmod_async(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()>
```

- **Description**: 异步修改远程 SFTP 文件或目录的 POSIX 权限位。
- **Source**: `sftp.rs:602`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `ode` | `u32` |

- **Returns**: `Result<()>`

---

### `sftp_chmod` {#sftp_chmod}

```rust
pub fn sftp_chmod(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()>
```

- **Description**: 同步阻塞版远程 SFTP 权限修改。
- **Source**: `sftp.rs:622`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `ode` | `u32` |

- **Returns**: `Result<()>`

---

### `sftp_local_file_sha256` {#sftp_local_file_sha256}

```rust
pub fn sftp_local_file_sha256(path: &Path) -> Result<String>
```

- **Description**: 计算本地文件的 SHA-256 十六进制摘要（用于断点续传校验）。
- **Source**: `sftp.rs:637`

| Parameter | Type |
| :--- | :--- |
| `path` | `&Path` |

- **Returns**: `Result<String>`

---

### `sftp_remote_file_sha256` {#sftp_remote_file_sha256}

```rust
pub fn sftp_remote_file_sha256(host: &SshHostEntry, remote_path: &str) -> Result<Option<String>>
```

- **Description**: 通过远程校验工具计算远程文件的 SHA-256 摘要。
- **Source**: `sftp.rs:671`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **Returns**: `Result<Option<String>>`

---

### `TemporarySha256Tool::upload` {#temporarysha256tool-upload}

```rust
pub fn upload(host: &SshHostEntry, local_path: &Path) -> Result<Self>
```

- **Description**: 向远程临时目录上传轻量级 SHA-256 校验脚本。
- **Source**: `sftp.rs:711`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |

- **Returns**: `Result<Self>`

---

### `TemporarySha256Tool::file_sha256` {#temporarysha256tool-file_sha256}

```rust
pub fn file_sha256(&self, remote_path: &str) -> Result<String>
```

- **Description**: 调用已上传的临时校验脚本计算远程文件 SHA-256。
- **Source**: `sftp.rs:752`

| Parameter | Type |
| :--- | :--- |
| `remote_path` | `&str` |

- **Returns**: `Result<String>`

---

### `TemporarySha256Tool::cleanup` {#temporarysha256tool-cleanup}

```rust
pub fn cleanup(&mut self) -> Result<()>
```

- **Description**: 清理远程临时目录中上传的校验脚本。
- **Source**: `sftp.rs:765`

- **Returns**: `Result<()>`

---

### `sftp_detect_sha256_install_cmd` {#sftp_detect_sha256_install_cmd}

```rust
pub fn sftp_detect_sha256_install_cmd(host: &SshHostEntry) -> String
```

- **Description**: 根据远端系统的包管理器返回建议安装 SHA-256 工具的命令提示。
- **Source**: `sftp.rs:791`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `String`

---

### `sftp_upload_file_with_progress_async` {#sftp_upload_file_with_progress_async}

```rust
pub async fn sftp_upload_file_with_progress_async<F>( host: &SshHostEntry, local_path: &Path, remote_path: &str, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **Description**: 带实时进度回调、断点续传与多线程分片的异步 SFTP 上传。
- **Source**: `sftp.rs:821`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **Returns**: `Result<u64>`

---

### `sftp_upload_file_with_progress` {#sftp_upload_file_with_progress}

```rust
pub fn sftp_upload_file_with_progress<F>( host: &SshHostEntry, local_path: &Path, remote_path: &str, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **Description**: 同步阻塞版带进度回调的 SFTP 上传入口。
- **Source**: `sftp.rs:919`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **Returns**: `Result<u64>`

---

### `sftp_download_file_with_progress_async` {#sftp_download_file_with_progress_async}

```rust
pub async fn sftp_download_file_with_progress_async<F>( host: &SshHostEntry, remote_path: &str, local_path: &Path, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **Description**: 带实时进度回调与断点续传的异步 SFTP 下载。
- **Source**: `sftp.rs:952`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **Returns**: `Result<u64>`

---

### `sftp_download_file_with_progress` {#sftp_download_file_with_progress}

```rust
pub fn sftp_download_file_with_progress<F>( host: &SshHostEntry, remote_path: &str, local_path: &Path, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **Description**: 同步阻塞版带进度回调的 SFTP 下载入口。
- **Source**: `sftp.rs:1060`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **Returns**: `Result<u64>`

---

### `sftp_extract_archive_async` {#sftp_extract_archive_async}

```rust
pub async fn sftp_extract_archive_async( host: &SshHostEntry, remote_archive_path: &str, dest_dir: &str, ) -> Result<String>
```

- **Description**: 在远程主机上异步解压常见归档文件（`.zip` / `.tar.gz` / `.tar` 等）。
- **Source**: `sftp.rs:1090`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_archive_path` | `&str` |
| `dest_dir` | `&str` |

- **Returns**: `Result<String>`

---

### `sftp_extract_archive` {#sftp_extract_archive}

```rust
pub fn sftp_extract_archive( host: &SshHostEntry, remote_archive_path: &str, dest_dir: &str, ) -> Result<String>
```

- **Description**: 同步阻塞版远程归档解压入口。
- **Source**: `sftp.rs:1162`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_archive_path` | `&str` |
| `dest_dir` | `&str` |

- **Returns**: `Result<String>`

---

### `sftp_compress_paths_async` {#sftp_compress_paths_async}

```rust
pub async fn sftp_compress_paths_async( host: &SshHostEntry, base_dir: &str, names: &[String], archive_name: &str, ) -> Result<String>
```

- **Description**: 在远程主机上异步将指定路径打包压缩为归档文件。
- **Source**: `sftp.rs:1184`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `base_dir` | `&str` |
| `names` | `&[String]` |
| `archive_name` | `&str` |

- **Returns**: `Result<String>`

---

### `sftp_compress_paths` {#sftp_compress_paths}

```rust
pub fn sftp_compress_paths( host: &SshHostEntry, base_dir: &str, names: &[String], archive_name: &str, ) -> Result<String>
```

- **Description**: 同步阻塞版远程文件打包压缩入口。
- **Source**: `sftp.rs:1244`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `base_dir` | `&str` |
| `names` | `&[String]` |
| `archive_name` | `&str` |

- **Returns**: `Result<String>`

---

### `sftp_backup_and_delete_async` {#sftp_backup_and_delete_async}

```rust
pub async fn sftp_backup_and_delete_async( host: &SshHostEntry, remote_paths: &[(String, bool)], local_backup_dir: &Path, ) -> Result<PathBuf>
```

- **Description**: 先将远程待删目标打包下载到本地备份目录，确认备份成功后再异步执行删除。
- **Source**: `sftp.rs:1291`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_paths` | `&[(String, bool)]` |
| `local_backup_dir` | `&Path` |

- **Returns**: `Result<PathBuf>`

---

### `sftp_backup_and_delete` {#sftp_backup_and_delete}

```rust
pub fn sftp_backup_and_delete( host: &SshHostEntry, remote_paths: &[(String, bool)], local_backup_dir: &Path, ) -> Result<PathBuf>
```

- **Description**: 同步阻塞版远程“先备份再删除”入口。
- **Source**: `sftp.rs:1414`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_paths` | `&[(String, bool)]` |
| `local_backup_dir` | `&Path` |

- **Returns**: `Result<PathBuf>`

---

### `TunnelHandle::stop` {#tunnelhandle-stop}

```rust
pub fn stop(&mut self)
```

- **Description**: 停止当前运行中的 SSH 端口转发隧道并释放监听端口。
- **Source**: `tunnel.rs:19`

---

### `start_local_tunnel` {#start_local_tunnel}

```rust
pub fn start_local_tunnel(host: SshHostEntry, profile: TunnelProfile) -> Result<TunnelHandle>
```

- **Description**: 在本地端口启动 SSH `direct-tcpip` 转发监听并返回控制句柄。
- **Source**: `tunnel.rs:40`

| Parameter | Type |
| :--- | :--- |
| `host` | `SshHostEntry` |
| `profile` | `TunnelProfile` |

- **Returns**: `Result<TunnelHandle>`

---
