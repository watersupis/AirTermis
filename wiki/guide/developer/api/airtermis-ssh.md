# `airtermis-ssh` API 参考

> 路径：`crates/ssh` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/ssh/src/host_info.rs` | 255 | SSH 主机系统信息与协商算法（KEX / Cipher / MAC / HostKey）异步探测。 |
| `crates/ssh/src/lib.rs` | 705 | 纯 Rust 异步 SSH2 会话核心（基于 `russh`）：密钥/密码认证、交互式 PTY 会话、远程命令执行与共享 Tokio 运行时。 |
| `crates/ssh/src/sftp.rs` | 1453 | 纯 Rust 异步 SFTP 文件操作层（基于 `russh-sftp`）：目录列表、断点续传、并发分片传输、权限修改与文件读写。 |
| `crates/ssh/src/tunnel.rs` | 108 | SSH 本地端口转发（`direct-tcpip`）异步隧道实现与生命周期句柄。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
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

## 字段与枚举变体（Field / Variant Summary）

### `struct HostSystemProperties`

远程 Linux/Unix 主机系统属性与实时资源监控快照。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `stdout` | `String` |
| `stderr` | `String` |
| `exit_code` | `u32` |

### `struct SshStreams`

交互式 SSH PTY 会话的读写流与终端尺寸变更回调集合。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `writer` | `SshStreamWriter` |
| `reader` | `SshStreamReader` |
| `resizer` | `Box<dyn Fn(usize` |

### `struct SshSessionOptions`

交互式 SSH 终端会话的高级连接参数（保活间隔、空闲超时、环境变量与断线自动重连）。

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `keepalive_secs` | `Option<u32>` |
| `idle_timeout_secs` | `Option<u64>` |
| `env_vars` | `Vec<(String` |
| `auto_reconnect` | `bool` |

### `struct RemoteFileEntry`

SFTP 远程目录列表中的单个文件或目录元数据条目。

| 字段 / 变体 | 类型 |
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

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `profile_id` | `String` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| *模块函数* | [`fetch_host_properties_async`](#fetch_host_properties_async) | `Result<HostSystemProperties>` | 异步连接 SSH 主机并采集系统信息（OS/内核/CPU/内存/运行时间）与主机密钥及算法套件。 |
| *模块函数* | [`fetch_host_properties`](#fetch_host_properties) | `Result<HostSystemProperties>` | 同步阻塞版主机系统属性与 SSH 协商算法采集入口。 |
| *模块函数* | [`runtime`](#runtime) | `&'static Runtime` | 获取 SSH 交互终端与端口转发专用的多线程 Tokio 异步运行时（线程名 `airtermis-ssh`）。 |
| *模块函数* | [`sftp_runtime`](#sftp_runtime) | `&'static Runtime` | 获取 SFTP 文件操作与大文件传输专用的独立多线程 Tokio 运行时（线程名 `airtermis-sftp`）。 与 `airtermis-ssh` 运行时隔离，避免 SFTP 满速传输或校验抢占交互式 SSH 终端调度。 |
| *模块函数* | [`spawn_sftp`](#spawn_sftp) | `SftpTask<T>` | 将 SFTP 异步任务投递到独立的 `airtermis-sftp` Tokio 运行时并返回可 `.await` 的句柄。 |
| *模块函数* | [`host_alias`](#host_alias) | `&str` | 返回用于日志与错误提示的安全主机别名（绝不回退到 IP、端口或用户名）。 |
| *模块函数* | [`sanitize_host_error`](#sanitize_host_error) | `String` | 对底层错误文本进行脱敏，抹除主机的 IP/主机名、端口、用户名、私钥路径与密码/口令。 |
| *模块函数* | [`forget_known_host`](#forget_known_host) | `()` | 清除某台已保存主机的本地 TOFU 公钥指纹记录（供重装系统后重新信任主机密钥）。 |
| *模块函数* | [`exec_ssh_command_async`](#exec_ssh_command_async) | `Result<ExecOutput>` | 在远程 SSH 主机上异步执行单条命令并返回标准输出、标准错误与退出码。 |
| *模块函数* | [`exec_ssh_command`](#exec_ssh_command) | `Result<ExecOutput>` | 同步阻塞版远程 SSH 命令执行入口。 |
| *模块函数* | [`spawn_ssh_session_with_options`](#spawn_ssh_session_with_options) | `SshStreams` | 启动带高级配置选项的交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。 |
| *模块函数* | [`spawn_ssh_session`](#spawn_ssh_session) | `SshStreams` | 启动交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。 |
| *模块函数* | [`set_sftp_keepalive_secs`](#set_sftp_keepalive_secs) | `()` | 动态更新 SFTP 持久连接池新建会话的保活心跳秒数（0 表示禁用）。 |
| *模块函数* | [`sftp_list_dir_async`](#sftp_list_dir_async) | `Result<Vec<RemoteFileEntry>>` | 异步列出远程 SFTP 目录下的所有文件与子目录条目。 |
| *模块函数* | [`sftp_list_dir`](#sftp_list_dir) | `Result<Vec<RemoteFileEntry>>` | 同步阻塞版远程 SFTP 目录列表查询。 |
| *模块函数* | [`sftp_read_file_async`](#sftp_read_file_async) | `Result<Vec<u8>>` | 异步读取远程 SFTP 文件内容（受最大字节数上限保护）。 |
| *模块函数* | [`sftp_read_file`](#sftp_read_file) | `Result<Vec<u8>>` | 同步阻塞版远程 SFTP 文件读取。 |
| *模块函数* | [`sftp_write_file_async`](#sftp_write_file_async) | `Result<()>` | 异步将字节内容写入远程 SFTP 文件。 |
| *模块函数* | [`sftp_write_file`](#sftp_write_file) | `Result<()>` | 同步阻塞版远程 SFTP 文件写入。 |
| *模块函数* | [`sftp_upload_file_async`](#sftp_upload_file_async) | `Result<usize>` | 异步将本地文件上传至远程 SFTP 路径。 |
| *模块函数* | [`sftp_upload_file`](#sftp_upload_file) | `Result<usize>` | 同步阻塞版单文件 SFTP 上传。 |
| *模块函数* | [`sftp_download_file_async`](#sftp_download_file_async) | `Result<usize>` | 异步将远程 SFTP 文件下载至本地路径。 |
| *模块函数* | [`sftp_download_file`](#sftp_download_file) | `Result<usize>` | 同步阻塞版单文件 SFTP 下载。 |
| *模块函数* | [`sftp_mkdir_async`](#sftp_mkdir_async) | `Result<()>` | 异步在远程 SFTP 主机上创建目录。 |
| *模块函数* | [`sftp_mkdir`](#sftp_mkdir) | `Result<()>` | 同步阻塞版远程 SFTP 目录创建。 |
| *模块函数* | [`sftp_remove_async`](#sftp_remove_async) | `Result<()>` | 异步删除远程 SFTP 文件或递归删除目录。 |
| *模块函数* | [`sftp_remove`](#sftp_remove) | `Result<()>` | 同步阻塞版远程 SFTP 文件/目录删除。 |
| *模块函数* | [`sftp_rename_async`](#sftp_rename_async) | `Result<()>` | 异步重命名或移动远程 SFTP 文件/目录。 |
| *模块函数* | [`sftp_rename`](#sftp_rename) | `Result<()>` | 同步阻塞版远程 SFTP 重命名/移动。 |
| *模块函数* | [`sftp_chmod_async`](#sftp_chmod_async) | `Result<()>` | 异步修改远程 SFTP 文件或目录的 POSIX 权限位。 |
| *模块函数* | [`sftp_chmod`](#sftp_chmod) | `Result<()>` | 同步阻塞版远程 SFTP 权限修改。 |
| *模块函数* | [`sftp_local_file_sha256`](#sftp_local_file_sha256) | `Result<String>` | 计算本地文件的 SHA-256 十六进制摘要（用于断点续传校验）。 |
| *模块函数* | [`sftp_remote_file_sha256`](#sftp_remote_file_sha256) | `Result<Option<String>>` | 通过远程校验工具计算远程文件的 SHA-256 摘要。 |
| `TemporarySha256Tool` | [`upload`](#temporarysha256tool-upload) | `Result<Self>` | 向远程临时目录上传轻量级 SHA-256 校验脚本。 |
| `TemporarySha256Tool` | [`file_sha256`](#temporarysha256tool-file_sha256) | `Result<String>` | 调用已上传的临时校验脚本计算远程文件 SHA-256。 |
| `TemporarySha256Tool` | [`cleanup`](#temporarysha256tool-cleanup) | `Result<()>` | 清理远程临时目录中上传的校验脚本。 |
| *模块函数* | [`sftp_detect_sha256_install_cmd`](#sftp_detect_sha256_install_cmd) | `String` | 根据远端系统的包管理器返回建议安装 SHA-256 工具的命令提示。 |
| *模块函数* | [`sftp_upload_file_with_progress_async`](#sftp_upload_file_with_progress_async) | `Result<u64>` | 带实时进度回调、断点续传与多线程分片的异步 SFTP 上传。 |
| *模块函数* | [`sftp_upload_file_with_progress`](#sftp_upload_file_with_progress) | `Result<u64>` | 同步阻塞版带进度回调的 SFTP 上传入口。 |
| *模块函数* | [`sftp_download_file_with_progress_async`](#sftp_download_file_with_progress_async) | `Result<u64>` | 带实时进度回调与断点续传的异步 SFTP 下载。 |
| *模块函数* | [`sftp_download_file_with_progress`](#sftp_download_file_with_progress) | `Result<u64>` | 同步阻塞版带进度回调的 SFTP 下载入口。 |
| *模块函数* | [`sftp_extract_archive_async`](#sftp_extract_archive_async) | `Result<String>` | 在远程主机上异步解压常见归档文件（`.zip` / `.tar.gz` / `.tar` 等）。 |
| *模块函数* | [`sftp_extract_archive`](#sftp_extract_archive) | `Result<String>` | 同步阻塞版远程归档解压入口。 |
| *模块函数* | [`sftp_compress_paths_async`](#sftp_compress_paths_async) | `Result<String>` | 在远程主机上异步将指定路径打包压缩为归档文件。 |
| *模块函数* | [`sftp_compress_paths`](#sftp_compress_paths) | `Result<String>` | 同步阻塞版远程文件打包压缩入口。 |
| *模块函数* | [`sftp_backup_and_delete_async`](#sftp_backup_and_delete_async) | `Result<PathBuf>` | 先将远程待删目标打包下载到本地备份目录，确认备份成功后再异步执行删除。 |
| *模块函数* | [`sftp_backup_and_delete`](#sftp_backup_and_delete) | `Result<PathBuf>` | 同步阻塞版远程“先备份再删除”入口。 |
| `TunnelHandle` | [`stop`](#tunnelhandle-stop) | `()` | 停止当前运行中的 SSH 端口转发隧道并释放监听端口。 |
| *模块函数* | [`start_local_tunnel`](#start_local_tunnel) | `Result<TunnelHandle>` | 在本地端口启动 SSH `direct-tcpip` 转发监听并返回控制句柄。 |

## 方法详情（Method Detail）

### `fetch_host_properties_async` {#fetch_host_properties_async}

```rust
pub async fn fetch_host_properties_async(host: &SshHostEntry) -> Result<HostSystemProperties>
```

- **作用**：异步连接 SSH 主机并采集系统信息（OS/内核/CPU/内存/运行时间）与主机密钥及算法套件。
- **源码**：`host_info.rs:114`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<HostSystemProperties>`

---

### `fetch_host_properties` {#fetch_host_properties}

```rust
pub fn fetch_host_properties(host: &SshHostEntry) -> Result<HostSystemProperties>
```

- **作用**：同步阻塞版主机系统属性与 SSH 协商算法采集入口。
- **源码**：`host_info.rs:253`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<HostSystemProperties>`

---

### `runtime` {#runtime}

```rust
pub fn runtime() -> &'static Runtime
```

- **作用**：获取 SSH 交互终端与端口转发专用的多线程 Tokio 异步运行时（线程名 `airtermis-ssh`）。
- **源码**：`lib.rs:36`

- **返回值**：`&'static Runtime`

---

### `sftp_runtime` {#sftp_runtime}

```rust
pub fn sftp_runtime() -> &'static Runtime
```

- **作用**：获取 SFTP 文件操作与大文件传输专用的独立多线程 Tokio 运行时（线程名 `airtermis-sftp`）。 与 `airtermis-ssh` 运行时隔离，避免 SFTP 满速传输或校验抢占交互式 SSH 终端调度。
- **源码**：`lib.rs:52`

- **返回值**：`&'static Runtime`

---

### `spawn_sftp` {#spawn_sftp}

```rust
pub fn spawn_sftp<F, T>(fut: F) -> SftpTask<T> where F: std::future::Future<Output = T> + Send + 'static, T: Send + 'static,
```

- **作用**：将 SFTP 异步任务投递到独立的 `airtermis-sftp` Tokio 运行时并返回可 `.await` 的句柄。
- **源码**：`lib.rs:88`

| 参数 | 类型 |
| :--- | :--- |
| `fut` | `F` |

- **返回值**：`SftpTask<T>`

---

### `host_alias` {#host_alias}

```rust
pub fn host_alias(host: &SshHostEntry) -> &str
```

- **作用**：返回用于日志与错误提示的安全主机别名（绝不回退到 IP、端口或用户名）。
- **源码**：`lib.rs:107`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`&str`

---

### `sanitize_host_error` {#sanitize_host_error}

```rust
pub fn sanitize_host_error(host: &SshHostEntry, raw: &str) -> String
```

- **作用**：对底层错误文本进行脱敏，抹除主机的 IP/主机名、端口、用户名、私钥路径与密码/口令。
- **源码**：`lib.rs:124`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `raw` | `&str` |

- **返回值**：`String`

---

### `forget_known_host` {#forget_known_host}

```rust
pub fn forget_known_host(host: &SshHostEntry)
```

- **作用**：清除某台已保存主机的本地 TOFU 公钥指纹记录（供重装系统后重新信任主机密钥）。
- **源码**：`lib.rs:212`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

---

### `exec_ssh_command_async` {#exec_ssh_command_async}

```rust
pub async fn exec_ssh_command_async( host: &SshHostEntry, command: &str, timeout_secs: u64, ) -> Result<ExecOutput>
```

- **作用**：在远程 SSH 主机上异步执行单条命令并返回标准输出、标准错误与退出码。
- **源码**：`lib.rs:379`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `command` | `&str` |
| `imeout_secs` | `u64` |

- **返回值**：`Result<ExecOutput>`

---

### `exec_ssh_command` {#exec_ssh_command}

```rust
pub fn exec_ssh_command(host: &SshHostEntry, command: &str, timeout_secs: u64) -> Result<ExecOutput>
```

- **作用**：同步阻塞版远程 SSH 命令执行入口。
- **源码**：`lib.rs:438`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `command` | `&str` |
| `imeout_secs` | `u64` |

- **返回值**：`Result<ExecOutput>`

---

### `spawn_ssh_session_with_options` {#spawn_ssh_session_with_options}

```rust
pub fn spawn_ssh_session_with_options( host: SshHostEntry, cols: u16, rows: u16, opts: SshSessionOptions, ) -> SshStreams
```

- **作用**：启动带高级配置选项的交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。
- **源码**：`lib.rs:665`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `SshHostEntry` |
| `cols` | `u16` |
| `rows` | `u16` |
| `opts` | `SshSessionOptions` |

- **返回值**：`SshStreams`

---

### `spawn_ssh_session` {#spawn_ssh_session}

```rust
pub fn spawn_ssh_session(host: SshHostEntry, cols: u16, rows: u16) -> SshStreams
```

- **作用**：启动交互式 SSH PTY 终端会话并返回读写流及窗口尺寸回调句柄。
- **源码**：`lib.rs:703`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `SshHostEntry` |
| `cols` | `u16` |
| `rows` | `u16` |

- **返回值**：`SshStreams`

---

### `set_sftp_keepalive_secs` {#set_sftp_keepalive_secs}

```rust
pub fn set_sftp_keepalive_secs(secs: u32)
```

- **作用**：动态更新 SFTP 持久连接池新建会话的保活心跳秒数（0 表示禁用）。
- **源码**：`sftp.rs:29`

| 参数 | 类型 |
| :--- | :--- |
| `secs` | `u32` |

---

### `sftp_list_dir_async` {#sftp_list_dir_async}

```rust
pub async fn sftp_list_dir_async( host: &SshHostEntry, remote_path: &str, ) -> Result<Vec<RemoteFileEntry>>
```

- **作用**：异步列出远程 SFTP 目录下的所有文件与子目录条目。
- **源码**：`sftp.rs:185`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<Vec<RemoteFileEntry>>`

---

### `sftp_list_dir` {#sftp_list_dir}

```rust
pub fn sftp_list_dir(host: &SshHostEntry, remote_path: &str) -> Result<Vec<RemoteFileEntry>>
```

- **作用**：同步阻塞版远程 SFTP 目录列表查询。
- **源码**：`sftp.rs:207`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<Vec<RemoteFileEntry>>`

---

### `sftp_read_file_async` {#sftp_read_file_async}

```rust
pub async fn sftp_read_file_async(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>>
```

- **作用**：异步读取远程 SFTP 文件内容（受最大字节数上限保护）。
- **源码**：`sftp.rs:246`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<Vec<u8>>`

---

### `sftp_read_file` {#sftp_read_file}

```rust
pub fn sftp_read_file(host: &SshHostEntry, remote_path: &str) -> Result<Vec<u8>>
```

- **作用**：同步阻塞版远程 SFTP 文件读取。
- **源码**：`sftp.rs:265`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<Vec<u8>>`

---

### `sftp_write_file_async` {#sftp_write_file_async}

```rust
pub async fn sftp_write_file_async( host: &SshHostEntry, remote_path: &str, data: &[u8], ) -> Result<()>
```

- **作用**：异步将字节内容写入远程 SFTP 文件。
- **源码**：`sftp.rs:297`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `data` | `&[u8]` |

- **返回值**：`Result<()>`

---

### `sftp_write_file` {#sftp_write_file}

```rust
pub fn sftp_write_file(host: &SshHostEntry, remote_path: &str, data: &[u8]) -> Result<()>
```

- **作用**：同步阻塞版远程 SFTP 文件写入。
- **源码**：`sftp.rs:321`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `data` | `&[u8]` |

- **返回值**：`Result<()>`

---

### `sftp_upload_file_async` {#sftp_upload_file_async}

```rust
pub async fn sftp_upload_file_async( host: &SshHostEntry, local_path: &Path, remote_path: &str, ) -> Result<usize>
```

- **作用**：异步将本地文件上传至远程 SFTP 路径。
- **源码**：`sftp.rs:334`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |

- **返回值**：`Result<usize>`

---

### `sftp_upload_file` {#sftp_upload_file}

```rust
pub fn sftp_upload_file( host: &SshHostEntry, local_path: &Path, remote_path: &str, ) -> Result<usize>
```

- **作用**：同步阻塞版单文件 SFTP 上传。
- **源码**：`sftp.rs:360`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |

- **返回值**：`Result<usize>`

---

### `sftp_download_file_async` {#sftp_download_file_async}

```rust
pub async fn sftp_download_file_async( host: &SshHostEntry, remote_path: &str, local_path: &Path, ) -> Result<usize>
```

- **作用**：异步将远程 SFTP 文件下载至本地路径。
- **源码**：`sftp.rs:377`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |

- **返回值**：`Result<usize>`

---

### `sftp_download_file` {#sftp_download_file}

```rust
pub fn sftp_download_file( host: &SshHostEntry, remote_path: &str, local_path: &Path, ) -> Result<usize>
```

- **作用**：同步阻塞版单文件 SFTP 下载。
- **源码**：`sftp.rs:403`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |

- **返回值**：`Result<usize>`

---

### `sftp_mkdir_async` {#sftp_mkdir_async}

```rust
pub async fn sftp_mkdir_async(host: &SshHostEntry, remote_path: &str) -> Result<()>
```

- **作用**：异步在远程 SFTP 主机上创建目录。
- **源码**：`sftp.rs:419`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<()>`

---

### `sftp_mkdir` {#sftp_mkdir}

```rust
pub fn sftp_mkdir(host: &SshHostEntry, remote_path: &str) -> Result<()>
```

- **作用**：同步阻塞版远程 SFTP 目录创建。
- **源码**：`sftp.rs:439`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<()>`

---

### `sftp_remove_async` {#sftp_remove_async}

```rust
pub async fn sftp_remove_async( host: &SshHostEntry, remote_path: &str, is_dir: bool, ) -> Result<()>
```

- **作用**：异步删除远程 SFTP 文件或递归删除目录。
- **源码**：`sftp.rs:470`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `is_dir` | `bool` |

- **返回值**：`Result<()>`

---

### `sftp_remove` {#sftp_remove}

```rust
pub fn sftp_remove(host: &SshHostEntry, remote_path: &str, is_dir: bool) -> Result<()>
```

- **作用**：同步阻塞版远程 SFTP 文件/目录删除。
- **源码**：`sftp.rs:530`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `is_dir` | `bool` |

- **返回值**：`Result<()>`

---

### `sftp_rename_async` {#sftp_rename_async}

```rust
pub async fn sftp_rename_async(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()>
```

- **作用**：异步重命名或移动远程 SFTP 文件/目录。
- **源码**：`sftp.rs:555`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `old_path` | `&str` |
| `new_path` | `&str` |

- **返回值**：`Result<()>`

---

### `sftp_rename` {#sftp_rename}

```rust
pub fn sftp_rename(host: &SshHostEntry, old_path: &str, new_path: &str) -> Result<()>
```

- **作用**：同步阻塞版远程 SFTP 重命名/移动。
- **源码**：`sftp.rs:575`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `old_path` | `&str` |
| `new_path` | `&str` |

- **返回值**：`Result<()>`

---

### `sftp_chmod_async` {#sftp_chmod_async}

```rust
pub async fn sftp_chmod_async(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()>
```

- **作用**：异步修改远程 SFTP 文件或目录的 POSIX 权限位。
- **源码**：`sftp.rs:602`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `ode` | `u32` |

- **返回值**：`Result<()>`

---

### `sftp_chmod` {#sftp_chmod}

```rust
pub fn sftp_chmod(host: &SshHostEntry, remote_path: &str, mode: u32) -> Result<()>
```

- **作用**：同步阻塞版远程 SFTP 权限修改。
- **源码**：`sftp.rs:622`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `ode` | `u32` |

- **返回值**：`Result<()>`

---

### `sftp_local_file_sha256` {#sftp_local_file_sha256}

```rust
pub fn sftp_local_file_sha256(path: &Path) -> Result<String>
```

- **作用**：计算本地文件的 SHA-256 十六进制摘要（用于断点续传校验）。
- **源码**：`sftp.rs:637`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&Path` |

- **返回值**：`Result<String>`

---

### `sftp_remote_file_sha256` {#sftp_remote_file_sha256}

```rust
pub fn sftp_remote_file_sha256(host: &SshHostEntry, remote_path: &str) -> Result<Option<String>>
```

- **作用**：通过远程校验工具计算远程文件的 SHA-256 摘要。
- **源码**：`sftp.rs:671`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |

- **返回值**：`Result<Option<String>>`

---

### `TemporarySha256Tool::upload` {#temporarysha256tool-upload}

```rust
pub fn upload(host: &SshHostEntry, local_path: &Path) -> Result<Self>
```

- **作用**：向远程临时目录上传轻量级 SHA-256 校验脚本。
- **源码**：`sftp.rs:711`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |

- **返回值**：`Result<Self>`

---

### `TemporarySha256Tool::file_sha256` {#temporarysha256tool-file_sha256}

```rust
pub fn file_sha256(&self, remote_path: &str) -> Result<String>
```

- **作用**：调用已上传的临时校验脚本计算远程文件 SHA-256。
- **源码**：`sftp.rs:752`

| 参数 | 类型 |
| :--- | :--- |
| `remote_path` | `&str` |

- **返回值**：`Result<String>`

---

### `TemporarySha256Tool::cleanup` {#temporarysha256tool-cleanup}

```rust
pub fn cleanup(&mut self) -> Result<()>
```

- **作用**：清理远程临时目录中上传的校验脚本。
- **源码**：`sftp.rs:765`

- **返回值**：`Result<()>`

---

### `sftp_detect_sha256_install_cmd` {#sftp_detect_sha256_install_cmd}

```rust
pub fn sftp_detect_sha256_install_cmd(host: &SshHostEntry) -> String
```

- **作用**：根据远端系统的包管理器返回建议安装 SHA-256 工具的命令提示。
- **源码**：`sftp.rs:791`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`String`

---

### `sftp_upload_file_with_progress_async` {#sftp_upload_file_with_progress_async}

```rust
pub async fn sftp_upload_file_with_progress_async<F>( host: &SshHostEntry, local_path: &Path, remote_path: &str, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **作用**：带实时进度回调、断点续传与多线程分片的异步 SFTP 上传。
- **源码**：`sftp.rs:821`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **返回值**：`Result<u64>`

---

### `sftp_upload_file_with_progress` {#sftp_upload_file_with_progress}

```rust
pub fn sftp_upload_file_with_progress<F>( host: &SshHostEntry, local_path: &Path, remote_path: &str, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **作用**：同步阻塞版带进度回调的 SFTP 上传入口。
- **源码**：`sftp.rs:919`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `local_path` | `&Path` |
| `remote_path` | `&str` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **返回值**：`Result<u64>`

---

### `sftp_download_file_with_progress_async` {#sftp_download_file_with_progress_async}

```rust
pub async fn sftp_download_file_with_progress_async<F>( host: &SshHostEntry, remote_path: &str, local_path: &Path, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **作用**：带实时进度回调与断点续传的异步 SFTP 下载。
- **源码**：`sftp.rs:952`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **返回值**：`Result<u64>`

---

### `sftp_download_file_with_progress` {#sftp_download_file_with_progress}

```rust
pub fn sftp_download_file_with_progress<F>( host: &SshHostEntry, remote_path: &str, local_path: &Path, resume: bool, chunk_size_kb: u32, on_progress: F, ) -> Result<u64> where F: Fn(u64, u64) + Send + 'static,
```

- **作用**：同步阻塞版带进度回调的 SFTP 下载入口。
- **源码**：`sftp.rs:1060`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_path` | `&str` |
| `local_path` | `&Path` |
| `resume` | `bool` |
| `chunk_size_kb` | `u32` |
| `on_progress` | `F` |

- **返回值**：`Result<u64>`

---

### `sftp_extract_archive_async` {#sftp_extract_archive_async}

```rust
pub async fn sftp_extract_archive_async( host: &SshHostEntry, remote_archive_path: &str, dest_dir: &str, ) -> Result<String>
```

- **作用**：在远程主机上异步解压常见归档文件（`.zip` / `.tar.gz` / `.tar` 等）。
- **源码**：`sftp.rs:1090`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_archive_path` | `&str` |
| `dest_dir` | `&str` |

- **返回值**：`Result<String>`

---

### `sftp_extract_archive` {#sftp_extract_archive}

```rust
pub fn sftp_extract_archive( host: &SshHostEntry, remote_archive_path: &str, dest_dir: &str, ) -> Result<String>
```

- **作用**：同步阻塞版远程归档解压入口。
- **源码**：`sftp.rs:1162`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_archive_path` | `&str` |
| `dest_dir` | `&str` |

- **返回值**：`Result<String>`

---

### `sftp_compress_paths_async` {#sftp_compress_paths_async}

```rust
pub async fn sftp_compress_paths_async( host: &SshHostEntry, base_dir: &str, names: &[String], archive_name: &str, ) -> Result<String>
```

- **作用**：在远程主机上异步将指定路径打包压缩为归档文件。
- **源码**：`sftp.rs:1184`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `base_dir` | `&str` |
| `names` | `&[String]` |
| `archive_name` | `&str` |

- **返回值**：`Result<String>`

---

### `sftp_compress_paths` {#sftp_compress_paths}

```rust
pub fn sftp_compress_paths( host: &SshHostEntry, base_dir: &str, names: &[String], archive_name: &str, ) -> Result<String>
```

- **作用**：同步阻塞版远程文件打包压缩入口。
- **源码**：`sftp.rs:1244`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `base_dir` | `&str` |
| `names` | `&[String]` |
| `archive_name` | `&str` |

- **返回值**：`Result<String>`

---

### `sftp_backup_and_delete_async` {#sftp_backup_and_delete_async}

```rust
pub async fn sftp_backup_and_delete_async( host: &SshHostEntry, remote_paths: &[(String, bool)], local_backup_dir: &Path, ) -> Result<PathBuf>
```

- **作用**：先将远程待删目标打包下载到本地备份目录，确认备份成功后再异步执行删除。
- **源码**：`sftp.rs:1291`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_paths` | `&[(String, bool)]` |
| `local_backup_dir` | `&Path` |

- **返回值**：`Result<PathBuf>`

---

### `sftp_backup_and_delete` {#sftp_backup_and_delete}

```rust
pub fn sftp_backup_and_delete( host: &SshHostEntry, remote_paths: &[(String, bool)], local_backup_dir: &Path, ) -> Result<PathBuf>
```

- **作用**：同步阻塞版远程“先备份再删除”入口。
- **源码**：`sftp.rs:1414`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |
| `remote_paths` | `&[(String, bool)]` |
| `local_backup_dir` | `&Path` |

- **返回值**：`Result<PathBuf>`

---

### `TunnelHandle::stop` {#tunnelhandle-stop}

```rust
pub fn stop(&mut self)
```

- **作用**：停止当前运行中的 SSH 端口转发隧道并释放监听端口。
- **源码**：`tunnel.rs:19`

---

### `start_local_tunnel` {#start_local_tunnel}

```rust
pub fn start_local_tunnel(host: SshHostEntry, profile: TunnelProfile) -> Result<TunnelHandle>
```

- **作用**：在本地端口启动 SSH `direct-tcpip` 转发监听并返回控制句柄。
- **源码**：`tunnel.rs:40`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `SshHostEntry` |
| `profile` | `TunnelProfile` |

- **返回值**：`Result<TunnelHandle>`

---
