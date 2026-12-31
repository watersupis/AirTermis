# `airtermis-ui` API Reference

> Path: `crates/ui` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/ui/src/context_menu.rs` | 1095 | 全局浮动右键菜单状态模型、颜色圆点选择器与动作分发器。 |
| `crates/ui/src/full_stubs.rs` | 228 | 独立 SFTP 构建（`--no-default-features`，剔除 `terminal / mcp / plugins` 依赖）所需的零开销类型与方法占位。  仅在 `#[cfg(not(feature = "full"))]` 下编译，所有非 SFTP 路径在 `LaunchMode::SftpOnly` 中均不可达， Release 构建时会被编译器完全内联消除。 |
| `crates/ui/src/lib.rs` | 22 | AirTermis 主桌面 UI 库：装配工作区、页签分屏、弹窗、右键菜单、右侧边栏、运维面板与 SFTP 面板。 |
| `crates/ui/src/modals/file_editor.rs` | 650 | EditPlus 风格弹窗代码编辑器（支持行号、自动缩进、内置 JSON/XML/HTML/代码格式化与直接保存）。 |
| `crates/ui/src/modals/host_form.rs` | 1019 | 新建/编辑 SSH 主机弹窗（含认证方式、私钥快选、标签、环境变量与跳板机）。 |
| `crates/ui/src/modals/local_profile.rs` | 530 | 新建/编辑本地终端配置弹窗（可执行路径、参数、起始目录、图标与颜色标记）。 |
| `crates/ui/src/modals/misc.rs` | 1367 | 通用弹窗：Ctrl+K 全局快速搜索、主机属性详情、连接历史、快捷指令发送确认、进程/端口详情与插件重启提示。 |
| `crates/ui/src/modals/mod.rs` | 543 | 全局模态弹窗分发中心与公共设置行、下拉框、开关、颜色圆点控件。 |
| `crates/ui/src/modals/settings_appearance.rs` | 795 | 外观设置分页：15 套应用主题、7 套内置终端主题、20 色自定义终端主题编辑器与标签颜色标记管理。 |
| `crates/ui/src/modals/settings_core.rs` | 1591 | 设置弹窗主框架与常规、安全、终端、SSH 密钥、主机导入、备份、更新、关于等分页。 |
| `crates/ui/src/modals/settings_mcp.rs` | 750 | MCP 设置分页（端口、绑定地址、认证 Token、服务启停与客户端配置示例）。 |
| `crates/ui/src/modals/settings_sftp.rs` | 511 | SFTP 设置分页（初始目录、并发/断点续传、自定义文件类型、删前备份目录）。 |
| `crates/ui/src/modals/sftp_modals.rs` | 826 | SFTP 专用弹窗：远程属性与权限修改、删前备份确认与文件冲突决策。 |
| `crates/ui/src/modals/workspaces_recordings.rs` | 905 | 工作区布局预设管理与终端会话录制回放弹窗。 |
| `crates/ui/src/panels/containers.rs` | 468 | Docker / Podman 容器管理面板（状态筛选、启停重启与日志查看）。 |
| `crates/ui/src/panels/logs.rs` | 300 | 全局系统日志与 MCP 调用审计明细面板（含 SFTP 历史撤销入口）。 |
| `crates/ui/src/panels/mod.rs` | 344 | 全页签功能面板入口与公共图表/进度条/徽章渲染组件。 |
| `crates/ui/src/panels/monitor.rs` | 514 | 主机性能持续监控仪表盘（5 张实时折线图与时间窗口切换）。 |
| `crates/ui/src/panels/ops.rs` | 820 | 远程进程与监听端口管理面板（排序、筛选、详情与信号终止）。 |
| `crates/ui/src/panels/plugins.rs` | 390 | 插件管理面板：内置/外置插件启停、安装、卸载、打包与脚手架创建。 |
| `crates/ui/src/panels/tunnels.rs` | 205 | SSH 端口转发隧道管理面板。 |
| `crates/ui/src/right_sidebar/broadcast.rs` | 317 | 顶部多终端实时命令广播条与右侧边栏分发器。 |
| `crates/ui/src/right_sidebar/mod.rs` | 349 | 右侧辅助边栏模型、公共指令库前缀树加载器与工作区预设持久化。 |
| `crates/ui/src/right_sidebar/monitor_sidebar.rs` | 654 | 右侧折叠式主机实时监控侧栏。 |
| `crates/ui/src/right_sidebar/quick_commands.rs` | 1469 | 快捷指令中心（个人片段、多行粘贴拆分、公共指令库与 `--help` 智能生成）。 |
| `crates/ui/src/sftp_ops/actions.rs` | 985 | 工作区 SFTP 页签打开、新建文件/目录、在线文件编辑器与剪贴板复制粘贴逻辑。 |
| `crates/ui/src/sftp_ops/archive_delete.rs` | 339 | SFTP 远程压缩/解压与删前打包本地备份删除引擎。 |
| `crates/ui/src/sftp_ops/io.rs` | 655 | 工作区 SFTP 书签切换、内联重命名、权限提交、删除、上传下载与远程目录刷新。 |
| `crates/ui/src/sftp_ops/mod.rs` | 289 | SFTP 操作数据模型：抽屉页签、操作日志、撤销条目、传输批次、冲突解决策略与文件过滤工具。 |
| `crates/ui/src/sftp_ops/nav_undo.rs` | 359 | SFTP 地址栏导航、本地/远程撤销回滚与终端联动打开。 |
| `crates/ui/src/sftp_ops/transfer.rs` | 1303 | SFTP 批量传输、冲突检测/决策、本地/远程复制移动与双向同步执行引擎。 |
| `crates/ui/src/sftp_panel/drawer.rs` | 1546 | SFTP 底部四页签统一管理抽屉（书签、操作日志、同步、传输管理）与居中悬浮传输进度卡片。 |
| `crates/ui/src/sftp_panel/local_pane.rs` | 1478 | SFTP 本地文件窗格：盘符/WSL 切换、可编辑地址栏、列宽调节、多选拖拽与内联重命名。 |
| `crates/ui/src/sftp_panel/mod.rs` | 797 | SFTP 面板主入口、顶部工具栏、筛选器与拖拽预览组件。 |
| `crates/ui/src/sftp_panel/remote_pane.rs` | 1554 | SFTP 远程文件窗格：文件类型列、可编辑地址栏、内联重命名、收藏标识与右键菜单。 |
| `crates/ui/src/sftp_standalone.rs` | 50 | 独立 SFTP 桌面应用启动入口（供 `apps/airtermis-sftp` 调用，复用 `crates/ui` 内同一套 SFTP 引擎）。 |
| `crates/ui/src/toast.rs` | 213 | 右下角上滑式统一消息提示卡片（带 3 秒倒计时进度条与手动关闭）。 |
| `crates/ui/src/workspace/actions.rs` | 1284 | 主机属性采集、连通性与延迟探测、导入导出、主题/语言/更新检测、表单保存与 MCP 启停。 |
| `crates/ui/src/workspace/handoff.rs` | 626 | 跨进程 SFTP 标签页交接（Handoff）：支持在主程序 `airtermis` 与独立 `airtermis-sftp` 之间拆出与移回标签页。 |
| `crates/ui/src/workspace/mod.rs` | 786 | 主工作区核心结构体 `AirTermisWorkspace`、初始化构造（含 `SftpOnly` 隔离）与单元测试。 |
| `crates/ui/src/workspace/ops_actions.rs` | 660 | 监控/进程/容器后台定时器刷新、进程终止、容器操作、隧道启停与全局快捷键处理。 |
| `crates/ui/src/workspace/plugins_ext.rs` | 724 | 工作区插件能力/权限门控、声明式插槽调用、插件安装/卸载/打包与广播快捷指令控制。 |
| `crates/ui/src/workspace/render.rs` | 2432 | 主窗口无边框标题栏、活动栏、左侧边栏、欢迎页快速连接与底部状态栏渲染。 |
| `crates/ui/src/workspace/sessions.rs` | 1081 | 会话生命周期管理：本地/SSH/单实例页签打开、分屏编排、会话恢复、欢迎页快速连接与录制。 |
| `crates/ui/src/workspace/tabs_render.rs` | 1077 | 页签栏平移渲染、终端浮动工具栏与递归分屏容器渲染。 |
| `crates/ui/src/workspace/types.rs` | 739 | 工作区共享状态类型：`LaunchMode`、`SessionKind`、`SftpState`、`SplitNode` 分屏树与本地目录枚举。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`StandaloneSftpConfig`** | `sftp_standalone.rs:11` | Launch configuration for the standalone AirTermis SFTP desktop application. |
| `enum` | **`ToastLevel`** | `toast.rs:16` | — |
| `struct` | **`ToastItem`** | `toast.rs:24` | — |
| `struct` | **`AirTermisWorkspace`** | `workspace/mod.rs:95` | — |
| `enum` | **`LaunchMode`** | `workspace/types.rs:6` | — |
| `enum` | **`SessionKind`** | `workspace/types.rs:12` | — |

## Field & Variant Summary

### `struct StandaloneSftpConfig`

Launch configuration for the standalone AirTermis SFTP desktop application.

| Field / Variant | Type |
| :--- | :--- |
| `initial_host` | `Option<String>` |
| `window_title` | `Option<String>` |

### `enum ToastLevel`

| Field / Variant | Type |
| :--- | :--- |
| `Info` | `variant` |
| `Success` | `variant` |
| `Warning` | `variant` |
| `Error` | `variant` |

### `struct ToastItem`

| Field / Variant | Type |
| :--- | :--- |
| `id` | `u64` |
| `level` | `ToastLevel` |
| `title` | `String` |
| `message` | `String` |

### `enum LaunchMode`

| Field / Variant | Type |
| :--- | :--- |
| `Normal` | `variant` |
| `SftpOnly` | `variant` |

### `enum SessionKind`

| Field / Variant | Type |
| :--- | :--- |
| `Local` | `variant` |
| `Ssh` | `variant` |
| `Sftp` | `variant` |
| `Monitor` | `variant` |
| `Ops` | `variant` |
| `Containers` | `variant` |
| `Tunnels` | `variant` |
| `Plugins` | `variant` |
| `Logs` | `variant` |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| `NativeTerminalView` | [`focus_handle`](#nativeterminalview-focus_handle) | `gpui::FocusHandle` | — |
| `NativeTerminalView` | [`set_palette`](#nativeterminalview-set_palette) | `()` | — |
| `NativeTerminalView` | [`set_cursor_blink`](#nativeterminalview-set_cursor_blink) | `()` | — |
| `NativeTerminalView` | [`set_auto_highlight`](#nativeterminalview-set_auto_highlight) | `()` | — |
| `NativeTerminalView` | [`set_font_size`](#nativeterminalview-set_font_size) | `()` | — |
| `NativeTerminalView` | [`set_line_height`](#nativeterminalview-set_line_height) | `()` | — |
| `NativeTerminalView` | [`set_copy_on_select`](#nativeterminalview-set_copy_on_select) | `()` | — |
| `NativeTerminalView` | [`send_text`](#nativeterminalview-send_text) | `()` | — |
| `NativeTerminalView` | [`set_transcript_file`](#nativeterminalview-set_transcript_file) | `()` | — |
| `NativeTerminalView` | [`set_recording_file`](#nativeterminalview-set_recording_file) | `()` | — |
| `NativeTerminalView` | [`is_recording`](#nativeterminalview-is_recording) | `bool` | — |
| `NativeTerminalView` | [`is_logging_transcript`](#nativeterminalview-is_logging_transcript) | `bool` | — |
| `NativeTerminalView` | [`detect_remote_cwd`](#nativeterminalview-detect_remote_cwd) | `Option<String>` | — |
| `McpServerHandle` | [`stop`](#mcpserverhandle-stop) | `()` | — |
| *free fn* | [`run_standalone_sftp_app`](#run_standalone_sftp_app) | `()` | Launch AirTermis SFTP as an independent desktop application. |
| `AirTermisWorkspace` | [`new`](#airtermisworkspace-new) | `Self` | 以默认完整桌面工作台模式创建 `AirTermisWorkspace` 实例。 |
| `AirTermisWorkspace` | [`new_with_mode`](#airtermisworkspace-new_with_mode) | `Self` | 按指定启动模式（完整模式或独立 SFTP 模式）初始化工作台状态与后台任务。 |
| `MonitorTimeRange` | [`label`](#monitortimerange-label) | `&'static str` | 返回监控时间窗口的中文显示标签。 |
| `MonitorTimeRange` | [`window_secs`](#monitortimerange-window_secs) | `u64` | 返回该时间范围对应的历史采样窗口时长（秒）。 |

## Method Detail

### `NativeTerminalView::focus_handle` {#nativeterminalview-focus_handle}

```rust
pub fn focus_handle(&self) -> gpui::FocusHandle
```

- **Source**: `full_stubs.rs:27`

- **Returns**: `gpui::FocusHandle`

---

### `NativeTerminalView::set_palette` {#nativeterminalview-set_palette}

```rust
pub fn set_palette(&mut self, _p: airtermis_core::theme::TerminalPalette, _cx: &mut Context<Self>)
```

- **Source**: `full_stubs.rs:30`

| Parameter | Type |
| :--- | :--- |
| `_p` | `airtermis_core::theme::TerminalPalette` |
| `_cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_cursor_blink` {#nativeterminalview-set_cursor_blink}

```rust
pub fn set_cursor_blink(&mut self, _b: bool, _cx: &mut Context<Self>)
```

- **Source**: `full_stubs.rs:31`

| Parameter | Type |
| :--- | :--- |
| `_b` | `bool` |
| `_cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_auto_highlight` {#nativeterminalview-set_auto_highlight}

```rust
pub fn set_auto_highlight(&mut self, _b: bool, _cx: &mut Context<Self>)
```

- **Source**: `full_stubs.rs:32`

| Parameter | Type |
| :--- | :--- |
| `_b` | `bool` |
| `_cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_font_size` {#nativeterminalview-set_font_size}

```rust
pub fn set_font_size(&mut self, _s: f32, _cx: &mut Context<Self>)
```

- **Source**: `full_stubs.rs:33`

| Parameter | Type |
| :--- | :--- |
| `_s` | `f32` |
| `_cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_line_height` {#nativeterminalview-set_line_height}

```rust
pub fn set_line_height(&mut self, _lh: f32, _cx: &mut Context<Self>)
```

- **Source**: `full_stubs.rs:34`

| Parameter | Type |
| :--- | :--- |
| `_lh` | `f32` |
| `_cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::set_copy_on_select` {#nativeterminalview-set_copy_on_select}

```rust
pub fn set_copy_on_select(&mut self, _b: bool, _cx: &mut Context<Self>)
```

- **Source**: `full_stubs.rs:35`

| Parameter | Type |
| :--- | :--- |
| `_b` | `bool` |
| `_cx` | `&mut Context<Self>` |

---

### `NativeTerminalView::send_text` {#nativeterminalview-send_text}

```rust
pub fn send_text(&self, _text: &str)
```

- **Source**: `full_stubs.rs:36`

| Parameter | Type |
| :--- | :--- |
| `_text` | `&str` |

---

### `NativeTerminalView::set_transcript_file` {#nativeterminalview-set_transcript_file}

```rust
pub fn set_transcript_file(&self, _f: Option<std::fs::File>)
```

- **Source**: `full_stubs.rs:37`

| Parameter | Type |
| :--- | :--- |
| `_f` | `Option<std::fs::File>` |

---

### `NativeTerminalView::set_recording_file` {#nativeterminalview-set_recording_file}

```rust
pub fn set_recording_file(&self, _f: Option<std::fs::File>)
```

- **Source**: `full_stubs.rs:38`

| Parameter | Type |
| :--- | :--- |
| `_f` | `Option<std::fs::File>` |

---

### `NativeTerminalView::is_recording` {#nativeterminalview-is_recording}

```rust
pub fn is_recording(&self) -> bool
```

- **Source**: `full_stubs.rs:39`

- **Returns**: `bool`

---

### `NativeTerminalView::is_logging_transcript` {#nativeterminalview-is_logging_transcript}

```rust
pub fn is_logging_transcript(&self) -> bool
```

- **Source**: `full_stubs.rs:40`

- **Returns**: `bool`

---

### `NativeTerminalView::detect_remote_cwd` {#nativeterminalview-detect_remote_cwd}

```rust
pub fn detect_remote_cwd(&self) -> Option<String>
```

- **Source**: `full_stubs.rs:41`

- **Returns**: `Option<String>`

---

### `McpServerHandle::stop` {#mcpserverhandle-stop}

```rust
pub fn stop(&mut self)
```

- **Source**: `full_stubs.rs:53`

---

### `run_standalone_sftp_app` {#run_standalone_sftp_app}

```rust
pub fn run_standalone_sftp_app(config: StandaloneSftpConfig)
```

- **Description**: Launch AirTermis SFTP as an independent desktop application.
- **Source**: `sftp_standalone.rs:19`

| Parameter | Type |
| :--- | :--- |
| `config` | `StandaloneSftpConfig` |

---

### `AirTermisWorkspace::new` {#airtermisworkspace-new}

```rust
pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self
```

- **Description**: 以默认完整桌面工作台模式创建 `AirTermisWorkspace` 实例。
- **Source**: `workspace/mod.rs:216`

| Parameter | Type |
| :--- | :--- |
| `window` | `&mut Window` |
| `cx` | `&mut Context<Self>` |

- **Returns**: `Self`

---

### `AirTermisWorkspace::new_with_mode` {#airtermisworkspace-new_with_mode}

```rust
pub fn new_with_mode(mode: LaunchMode, _window: &mut Window, cx: &mut Context<Self>) -> Self
```

- **Description**: 按指定启动模式（完整模式或独立 SFTP 模式）初始化工作台状态与后台任务。
- **Source**: `workspace/mod.rs:249`

| Parameter | Type |
| :--- | :--- |
| `ode` | `LaunchMode` |
| `_window` | `&mut Window` |
| `cx` | `&mut Context<Self>` |

- **Returns**: `Self`

---

### `MonitorTimeRange::label` {#monitortimerange-label}

```rust
pub fn label(&self) -> &'static str
```

- **Description**: 返回监控时间窗口的中文显示标签。
- **Source**: `workspace/types.rs:202`

- **Returns**: `&'static str`

---

### `MonitorTimeRange::window_secs` {#monitortimerange-window_secs}

```rust
pub fn window_secs(&self) -> u64
```

- **Description**: 返回该时间范围对应的历史采样窗口时长（秒）。
- **Source**: `workspace/types.rs:215`

- **Returns**: `u64`

---
