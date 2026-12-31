# `airtermis-terminal` API Reference

> Path: `crates/terminal` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/terminal/src/input.rs` | 130 | 键盘事件到 VT/ANSI 终端字节序列编码器（兼容 CapsLock、Shift、修饰键与功能键）。 |
| `crates/terminal/src/lib.rs` | 10 | 原生 GPUI 终端模拟器库：导出 `NativeTerminalView`、`TerminalOptions` 与本地 PTY 启动器。 |
| `crates/terminal/src/pty.rs` | 114 | 跨平台本地伪终端（ConPTY / Unix PTY）启动器，并重导出 `airtermis-core` 的本地 Shell 发现能力。 |
| `crates/terminal/src/view.rs` | 1713 | GPUI Canvas 终端渲染视图：ANSI 16/256/TrueColor 渲染、客户端自动提示符与日志高亮、4 种光标形态与 `Cursor Accent`、IME 输入法与文本选区。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`PtyStreams`** | `pty.rs:12` | 本地伪终端（PTY）子进程的读写流与主控句柄集合。 |
| `struct` | **`TerminalOptions`** | `view.rs:91` | 原生 GPUI 终端视图 `NativeTerminalView` 的初始化与渲染选项。 |
| `struct` | **`NativeTerminalView`** | `view.rs:149` | 基于 `alacritty_terminal` 的原生 GPUI 终端模拟器视图实体。 |

## Field & Variant Summary

### `struct PtyStreams`

本地伪终端（PTY）子进程的读写流与主控句柄集合。

| Field / Variant | Type |
| :--- | :--- |
| `writer` | `Box<dyn Write + Send>` |
| `reader` | `Box<dyn Read + Send>` |
| `master` | `Arc<Mutex<Box<dyn MasterPty + Send>>>` |
| `child` | `Box<dyn Child + Send + Sync>` |

### `struct TerminalOptions`

原生 GPUI 终端视图 `NativeTerminalView` 的初始化与渲染选项。

| Field / Variant | Type |
| :--- | :--- |
| `cols` | `usize` |
| `rows` | `usize` |
| `font_family` | `Option<String>` |
| `font_size` | `f32` |
| `line_height_multiplier` | `f32` |
| `scrollback` | `usize` |
| `padding` | `Edges<Pixels>` |
| `palette` | `TerminalPalette` |
| `cursor_blink` | `bool` |
| `auto_highlight` | `bool` |
| `copy_on_select` | `bool` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| *free fn* | [`keystroke_to_bytes`](#keystroke_to_bytes) | `Option<Vec<u8>>` | 将 GPUI 键盘事件编码为 VT/ANSI 终端输入字节序列。 |
| *free fn* | [`keystroke_to_bytes_with_capslock`](#keystroke_to_bytes_with_capslock) | `Option<Vec<u8>>` | 结合 CapsLock 锁定状态将 GPUI 键盘事件编码为终端输入字节序列。 |
| *free fn* | [`spawn_local_pty`](#spawn_local_pty) | `Result<PtyStreams>` | 启动本地伪终端（ConPTY / Unix PTY）进程并返回读写流与子进程句柄。 |
| *free fn* | [`spawn_local_pty_in_dir`](#spawn_local_pty_in_dir) | `Result<PtyStreams>` | 在指定初始工作目录中启动本地伪终端（PTY）子进程并返回读写流与控制器。 |
| `TerminalOptions` | [`with_palette`](#terminaloptions-with_palette) | `Self` | 使用指定终端调色板构造默认 `TerminalOptions`。 |
| `NativeTerminalView` | [`new`](#nativeterminalview-new) | `Self` | 创建新的原生 GPUI 终端视图 `NativeTerminalView` 并启动后台输出读取线程。 |
| `NativeTerminalView` | [`with_resize_callback`](#nativeterminalview-with_resize_callback) | `Self` | 注册终端行列尺寸变更回调（用于通知本地 PTY 或远程 SSH PTY 同步调整）。 |
| `NativeTerminalView` | [`with_input_callback`](#nativeterminalview-with_input_callback) | `Self` | 注册用户输入字节监听回调（用于多终端实时命令广播）。 |
| `NativeTerminalView` | [`clone_writer`](#nativeterminalview-clone_writer) | `Arc<dyn Fn(&[u8]) + Send + Sync>` | 克隆线程安全的终端标准输入写入句柄（供快捷指令与广播发送使用）。 |
| `NativeTerminalView` | [`with_title_callback`](#nativeterminalview-with_title_callback) | `Self` | 注册终端 OSC 窗口标题变更回调。 |
| `NativeTerminalView` | [`focus_handle`](#nativeterminalview-focus_handle) | `&FocusHandle` | 获取终端视图的 GPUI 焦点句柄。 |
| `NativeTerminalView` | [`set_palette`](#nativeterminalview-set_palette) | `()` | 动态更新终端调色板并触发重绘。 |
| `NativeTerminalView` | [`set_cursor_blink`](#nativeterminalview-set_cursor_blink) | `()` | 动态切换终端光标闪烁开关并触发重绘。 |
| `NativeTerminalView` | [`set_auto_highlight`](#nativeterminalview-set_auto_highlight) | `()` | 动态切换客户端自动提示符与日志关键词高亮开关并触发重绘。 |
| `NativeTerminalView` | [`set_font_size`](#nativeterminalview-set_font_size) | `()` | 动态调整终端字号（限制在 `10.0..=28.0`）并触发重绘。 |
| `NativeTerminalView` | [`set_line_height`](#nativeterminalview-set_line_height) | `()` | 动态调整终端行间距倍数并触发重绘。 |
| `NativeTerminalView` | [`set_copy_on_select`](#nativeterminalview-set_copy_on_select) | `()` | 动态切换鼠标选中自动复制开关。 |
| `NativeTerminalView` | [`resolved_font_name`](#nativeterminalview-resolved_font_name) | `SharedString` | 返回当前实际匹配生效的等宽字体名称。 |
| `NativeTerminalView` | [`send_text`](#nativeterminalview-send_text) | `()` | 向终端写入 UTF-8 文本（自动转为字节发送）。 |
| `NativeTerminalView` | [`write_raw_bytes`](#nativeterminalview-write_raw_bytes) | `()` | 直接向终端底层的 PTY/SSH 输入通道写入原始字节。 |
| `NativeTerminalView` | [`is_logging_transcript`](#nativeterminalview-is_logging_transcript) | `bool` | 返回当前终端是否正在录制纯文本会话日志。 |
| `NativeTerminalView` | [`set_transcript_file`](#nativeterminalview-set_transcript_file) | `()` | 开启或关闭终端纯文本日志记录目标文件。 |
| `NativeTerminalView` | [`is_recording`](#nativeterminalview-is_recording) | `bool` | 返回当前终端是否正在进行带时间戳的回放录制。 |
| `NativeTerminalView` | [`set_recording_file`](#nativeterminalview-set_recording_file) | `()` | 开启或关闭终端会话回放录制目标文件。 |
| `NativeTerminalView` | [`detect_remote_cwd`](#nativeterminalview-detect_remote_cwd) | `Option<String>` | Best-effort detection of the remote shell's current working directory from OSC title (e.g. `user@host:/path` or `file://host/path`) or the active prompt line in the terminal grid. |

## Method Detail

### `keystroke_to_bytes` {#keystroke_to_bytes}

```rust
pub fn keystroke_to_bytes(keystroke: &Keystroke, mode: TermMode) -> Option<Vec<u8>>
```

- **Description**: 将 GPUI 键盘事件编码为 VT/ANSI 终端输入字节序列。
- **Source**: `input.rs:30`

| Parameter | Type |
| :--- | :--- |
| `keystroke` | `&Keystroke` |
| `ode` | `TermMode` |

- **Returns**: `Option<Vec<u8>>`

---

### `keystroke_to_bytes_with_capslock` {#keystroke_to_bytes_with_capslock}

```rust
pub fn keystroke_to_bytes_with_capslock( keystroke: &Keystroke, mode: TermMode, capslock_on: bool, ) -> Option<Vec<u8>>
```

- **Description**: 结合 CapsLock 锁定状态将 GPUI 键盘事件编码为终端输入字节序列。
- **Source**: `input.rs:43`

| Parameter | Type |
| :--- | :--- |
| `keystroke` | `&Keystroke` |
| `ode` | `TermMode` |
| `capslock_on` | `bool` |

- **Returns**: `Option<Vec<u8>>`

---

### `spawn_local_pty` {#spawn_local_pty}

```rust
pub fn spawn_local_pty(profile: &LocalShellProfile, cols: u16, rows: u16) -> Result<PtyStreams>
```

- **Description**: 启动本地伪终端（ConPTY / Unix PTY）进程并返回读写流与子进程句柄。
- **Source**: `pty.rs:32`

| Parameter | Type |
| :--- | :--- |
| `profile` | `&LocalShellProfile` |
| `cols` | `u16` |
| `rows` | `u16` |

- **Returns**: `Result<PtyStreams>`

---

### `spawn_local_pty_in_dir` {#spawn_local_pty_in_dir}

```rust
pub fn spawn_local_pty_in_dir( profile: &LocalShellProfile, cols: u16, rows: u16, cwd: Option<&std::path::Path>, ) -> Result<PtyStreams>
```

- **Description**: 在指定初始工作目录中启动本地伪终端（PTY）子进程并返回读写流与控制器。
- **Source**: `pty.rs:46`

| Parameter | Type |
| :--- | :--- |
| `profile` | `&LocalShellProfile` |
| `cols` | `u16` |
| `rows` | `u16` |
| `cwd` | `Option<&std::path::Path>` |

- **Returns**: `Result<PtyStreams>`

---

### `TerminalOptions::with_palette` {#terminaloptions-with_palette}

```rust
pub fn with_palette(palette: TerminalPalette) -> Self
```

- **Description**: 使用指定终端调色板构造默认 `TerminalOptions`。
- **Source**: `view.rs:124`

| Parameter | Type |
| :--- | :--- |
| `palette` | `TerminalPalette` |

- **Returns**: `Self`

---

### `NativeTerminalView::new` {#nativeterminalview-new}

```rust
pub fn new<W, R>( writer: W, mut reader: R, options: TerminalOptions, cx: &mut Context<Self>, ) -> Self where W: Write + Send + 'static, R: Read + Send + 'static,
```

- **Description**: 创建新的原生 GPUI 终端视图 `NativeTerminalView` 并启动后台输出读取线程。
- **Source**: `view.rs:322`

| Parameter | Type |
| :--- | :--- |
| `writer` | `W` |
| `reader` | `R` |
| `options` | `TerminalOptions` |
| `cx` | `&mut Context<Self>` |

- **Returns**: `Self`

---

### `NativeTerminalView::with_resize_callback` {#nativeterminalview-with_resize_callback}

```rust
pub fn with_resize_callback( mut self, callback: impl Fn(usize, usize) + Send + Sync + 'static, ) -> Self
```

- **Description**: 注册终端行列尺寸变更回调（用于通知本地 PTY 或远程 SSH PTY 同步调整）。
- **Source**: `view.rs:483`

| Parameter | Type |
| :--- | :--- |
| `callback` | `impl Fn(usize, usize) + Send + Sync + 'static` |

- **Returns**: `Self`

---

### `NativeTerminalView::with_input_callback` {#nativeterminalview-with_input_callback}

```rust
pub fn with_input_callback( mut self, callback: impl Fn(&[u8]) + Send + Sync + 'static, ) -> Self
```

- **Description**: 注册用户输入字节监听回调（用于多终端实时命令广播）。
- **Source**: `view.rs:498`

| Parameter | Type |
| :--- | :--- |
| `callback` | `impl Fn(&[u8]) + Send + Sync + 'static` |

- **Returns**: `Self`

---

### `NativeTerminalView::clone_writer` {#nativeterminalview-clone_writer}

```rust
pub fn clone_writer(&self) -> Arc<dyn Fn(&[u8]) + Send + Sync>
```

- **Description**: 克隆线程安全的终端标准输入写入句柄（供快捷指令与广播发送使用）。
- **Source**: `view.rs:510`

- **Returns**: `Arc<dyn Fn(&[u8]) + Send + Sync>`

---

### `NativeTerminalView::with_title_callback` {#nativeterminalview-with_title_callback}

```rust
pub fn with_title_callback( mut self, callback: impl Fn(String, &mut Window, &mut Context<Self>) + 'static, ) -> Self
```

- **Description**: 注册终端 OSC 窗口标题变更回调。
- **Source**: `view.rs:526`

| Parameter | Type |
| :--- | :--- |
| `callback` | `impl Fn(String, &mut Window, &mut Context<Self>) + 'static` |

- **Returns**: `Self`

---

### `NativeTerminalView::focus_handle` {#nativeterminalview-focus_handle}

```rust
pub fn focus_handle(&self) -> &FocusHandle
```

- **Description**: 获取终端视图的 GPUI 焦点句柄。
- **Source**: `view.rs:538`

- **Returns**: `&FocusHandle`

---

### `NativeTerminalView::set_palette` {#nativeterminalview-set_palette}

```rust
pub fn set_palette(&mut self, palette: TerminalPalette, cx: &mut Context<Self>)
```

- **Description**: 动态更新终端调色板并触发重绘。
- **Source**: `view.rs:547`

| Parameter | Type |
| :--- | :--- |
| `palette` | `TerminalPalette` |
| `cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_cursor_blink` {#nativeterminalview-set_cursor_blink}

```rust
pub fn set_cursor_blink(&mut self, enabled: bool, cx: &mut Context<Self>)
```

- **Description**: 动态切换终端光标闪烁开关并触发重绘。
- **Source**: `view.rs:557`

| Parameter | Type |
| :--- | :--- |
| `enabled` | `bool` |
| `cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_auto_highlight` {#nativeterminalview-set_auto_highlight}

```rust
pub fn set_auto_highlight(&mut self, enabled: bool, cx: &mut Context<Self>)
```

- **Description**: 动态切换客户端自动提示符与日志关键词高亮开关并触发重绘。
- **Source**: `view.rs:567`

| Parameter | Type |
| :--- | :--- |
| `enabled` | `bool` |
| `cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_font_size` {#nativeterminalview-set_font_size}

```rust
pub fn set_font_size(&mut self, font_size: f32, cx: &mut Context<Self>)
```

- **Description**: 动态调整终端字号（限制在 `10.0..=28.0`）并触发重绘。
- **Source**: `view.rs:577`

| Parameter | Type |
| :--- | :--- |
| `font_size` | `f32` |
| `cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_line_height` {#nativeterminalview-set_line_height}

```rust
pub fn set_line_height(&mut self, line_height: f32, cx: &mut Context<Self>)
```

- **Description**: 动态调整终端行间距倍数并触发重绘。
- **Source**: `view.rs:583`

| Parameter | Type |
| :--- | :--- |
| `line_height` | `f32` |
| `cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_copy_on_select` {#nativeterminalview-set_copy_on_select}

```rust
pub fn set_copy_on_select(&mut self, enabled: bool, cx: &mut Context<Self>)
```

- **Description**: 动态切换鼠标选中自动复制开关。
- **Source**: `view.rs:589`

| Parameter | Type |
| :--- | :--- |
| `enabled` | `bool` |
| `cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::resolved_font_name` {#nativeterminalview-resolved_font_name}

```rust
pub fn resolved_font_name(&self) -> SharedString
```

- **Description**: 返回当前实际匹配生效的等宽字体名称。
- **Source**: `view.rs:598`

- **Returns**: `SharedString`

---

### `NativeTerminalView::send_text` {#nativeterminalview-send_text}

```rust
pub fn send_text(&self, text: &str)
```

- **Description**: 向终端写入 UTF-8 文本（自动转为字节发送）。
- **Source**: `view.rs:606`

| Parameter | Type |
| :--- | :--- |
| `ext` | `&str` |

---

### `NativeTerminalView::write_raw_bytes` {#nativeterminalview-write_raw_bytes}

```rust
pub fn write_raw_bytes(&self, bytes: &[u8])
```

- **Description**: 直接向终端底层的 PTY/SSH 输入通道写入原始字节。
- **Source**: `view.rs:614`

| Parameter | Type |
| :--- | :--- |
| `bytes` | `&[u8]` |

---

### `NativeTerminalView::is_logging_transcript` {#nativeterminalview-is_logging_transcript}

```rust
pub fn is_logging_transcript(&self) -> bool
```

- **Description**: 返回当前终端是否正在录制纯文本会话日志。
- **Source**: `view.rs:624`

- **Returns**: `bool`

---

### `NativeTerminalView::set_transcript_file` {#nativeterminalview-set_transcript_file}

```rust
pub fn set_transcript_file(&self, file: Option<std::fs::File>)
```

- **Description**: 开启或关闭终端纯文本日志记录目标文件。
- **Source**: `view.rs:632`

| Parameter | Type |
| :--- | :--- |
| `file` | `Option<std::fs::File>` |

---

### `NativeTerminalView::is_recording` {#nativeterminalview-is_recording}

```rust
pub fn is_recording(&self) -> bool
```

- **Description**: 返回当前终端是否正在进行带时间戳的回放录制。
- **Source**: `view.rs:640`

- **Returns**: `bool`

---

### `NativeTerminalView::set_recording_file` {#nativeterminalview-set_recording_file}

```rust
pub fn set_recording_file(&self, file: Option<std::fs::File>)
```

- **Description**: 开启或关闭终端会话回放录制目标文件。
- **Source**: `view.rs:648`

| Parameter | Type |
| :--- | :--- |
| `file` | `Option<std::fs::File>` |

---

### `NativeTerminalView::detect_remote_cwd` {#nativeterminalview-detect_remote_cwd}

```rust
pub fn detect_remote_cwd(&self) -> Option<String>
```

- **Description**: Best-effort detection of the remote shell's current working directory from OSC title (e.g. `user@host:/path` or `file://host/path`) or the active prompt line in the terminal grid.
- **Source**: `view.rs:658`

- **Returns**: `Option<String>`

---
