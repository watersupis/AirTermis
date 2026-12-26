# `hypershell-ui-kit` API 参考

> 路径：`crates/ui-kit` · 版本：`v0.4.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/ui-kit/src/icons.rs` | 244 | 内置 SVG 矢量图标常量（`ICON_*`）、`EmbeddedAssets` 资源源与 `icon()` 渲染辅助函数。 |
| `crates/ui-kit/src/lib.rs` | 10 | HyperShell 零终端/零 MCP 依赖的纯 GPUI 基础组件库，供主工作台与独立桌面应用复用。 |
| `crates/ui-kit/src/scrollbar.rs` | 139 | 半透明悬浮滚动条组件（`wrap_v_scroll` / `render_v_scrollbar`）与区域加载遮罩（`render_loading_overlay`）。 |
| `crates/ui-kit/src/text_input.rs` | 1366 | 自研 GPUI 单行/多行文本输入框组件：支持鼠标拖选、双击选词、密码掩码、IME 中文输入与全局主题同步。 |
| `crates/ui-kit/src/tooltip.rs` | 46 | 轻量级悬浮文字提示组件（`text_tooltip`）。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`EmbeddedAssets`** | `icons.rs:76` | — |
| `struct` | **`TextInput`** | `text_input.rs:78` | — |
| `struct` | **`SimpleTooltip`** | `tooltip.rs:5` | — |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| *模块函数* | [`icon`](#icon) | `Svg` | 按内置 SVG 路径、像素尺寸与 24 位 RGB 颜色构建 GPUI `Svg` 图标元素。 |
| *模块函数* | [`render_v_scrollbar`](#render_v_scrollbar) | `Option<Div>` | Renders a sleek, translucent vertical overlay scrollbar bound to a GPUI `ScrollHandle`. Returns `None` when the content fits inside the viewport without scrolling. |
| *模块函数* | [`wrap_v_scroll`](#wrap_v_scroll) | `Div` | Wraps a scrollable `Stateful<Div>` with `track_scroll(handle)` inside a `relative()` container and overlays an automatic thin vertical scrollbar whenever content overflows. Reserves a stable right gutter so overflow changes do not shift the content. |
| *模块函数* | [`render_loading_overlay`](#render_loading_overlay) | `Div` | Renders a centered GPU-animated rotating loading overlay inside any `relative()` container. |
| *模块函数* | [`set_global_input_theme`](#set_global_input_theme) | `()` | 同步更新全局 `TextInput` 控件的主题色板（适配深色/浅色切换）。 |
| `TextInput` | [`new`](#textinput-new) | `Self` | 创建带占位提示文本的单行 `TextInput` 实例。 |
| `TextInput` | [`with_value`](#textinput-with_value) | `Self` | 设置 `TextInput` 的初始文本内容（链式构建）。 |
| `TextInput` | [`password`](#textinput-password) | `Self` | 启用密码掩码显示模式（输入内容渲染为圆点）。 |
| `TextInput` | [`with_select_all_on_focus`](#textinput-with_select_all_on_focus) | `Self` | 配置输入框获得焦点时是否自动全选文本。 |
| `TextInput` | [`with_compact_height`](#textinput-with_compact_height) | `Self` | 自定义输入框紧凑高度（像素）。 |
| `TextInput` | [`with_soft_wrap`](#textinput-with_soft_wrap) | `Self` | 启用多行软换行编辑与显示模式。 |
| `TextInput` | [`value`](#textinput-value) | `&str` | 获取输入框当前的完整字符串内容。 |
| `TextInput` | [`set_value`](#textinput-set_value) | `()` | 以编程方式覆盖输入框内容并将光标移至末尾。 |
| `TextInput` | [`select_all`](#textinput-select_all) | `()` | 全选输入框中的全部文本。 |
| `TextInput` | [`focus_handle`](#textinput-focus_handle) | `&FocusHandle` | 获取输入框的 GPUI 焦点句柄。 |
| *模块函数* | [`text_tooltip`](#text_tooltip) | `impl Fn(&mut Window, &mut App) -> AnyView + 'static` | Build a GPUI tooltip closure styled for the current theme. |

## 方法详情（Method Detail）

### `icon` {#icon}

```rust
pub fn icon(path: &'static str, size_px: f32, color: u32) -> Svg
```

- **作用**：按内置 SVG 路径、像素尺寸与 24 位 RGB 颜色构建 GPUI `Svg` 图标元素。
- **源码**：`icons.rs:237`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&'static str` |
| `size_px` | `f32` |
| `color` | `u32` |

- **返回值**：`Svg`

---

### `render_v_scrollbar` {#render_v_scrollbar}

```rust
pub fn render_v_scrollbar(handle: &ScrollHandle, theme: &AppTheme) -> Option<Div>
```

- **作用**：Renders a sleek, translucent vertical overlay scrollbar bound to a GPUI `ScrollHandle`. Returns `None` when the content fits inside the viewport without scrolling.
- **源码**：`scrollbar.rs:14`

| 参数 | 类型 |
| :--- | :--- |
| `handle` | `&ScrollHandle` |
| `heme` | `&AppTheme` |

- **返回值**：`Option<Div>`

---

### `wrap_v_scroll` {#wrap_v_scroll}

```rust
pub fn wrap_v_scroll( scroll_el: gpui::Stateful<Div>, handle: &ScrollHandle, flex_fill: bool, theme: &AppTheme, ) -> Div
```

- **作用**：Wraps a scrollable `Stateful<Div>` with `track_scroll(handle)` inside a `relative()` container and overlays an automatic thin vertical scrollbar whenever content overflows. Reserves a stable right gutter so overflow changes do not shift the content.
- **源码**：`scrollbar.rs:61`

| 参数 | 类型 |
| :--- | :--- |
| `scroll_el` | `gpui::Stateful<Div>` |
| `handle` | `&ScrollHandle` |
| `flex_fill` | `bool` |
| `heme` | `&AppTheme` |

- **返回值**：`Div`

---

### `render_loading_overlay` {#render_loading_overlay}

```rust
pub fn render_loading_overlay( id: impl Into<ElementId>, label: impl Into<String>, theme: &AppTheme, ) -> Div
```

- **作用**：Renders a centered GPU-animated rotating loading overlay inside any `relative()` container.
- **源码**：`scrollbar.rs:90`

| 参数 | 类型 |
| :--- | :--- |
| `id` | `impl Into<ElementId>` |
| `label` | `impl Into<String>` |
| `heme` | `&AppTheme` |

- **返回值**：`Div`

---

### `set_global_input_theme` {#set_global_input_theme}

```rust
pub fn set_global_input_theme(theme: &AppTheme)
```

- **作用**：同步更新全局 `TextInput` 控件的主题色板（适配深色/浅色切换）。
- **源码**：`text_input.rs:51`

| 参数 | 类型 |
| :--- | :--- |
| `heme` | `&AppTheme` |

---

### `TextInput::new` {#textinput-new}

```rust
pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self
```

- **作用**：创建带占位提示文本的单行 `TextInput` 实例。
- **源码**：`text_input.rs:107`

| 参数 | 类型 |
| :--- | :--- |
| `placeholder` | `impl Into<SharedString>` |
| `cx` | `&mut Context<Self>` |

- **返回值**：`Self`

---

### `TextInput::with_value` {#textinput-with_value}

```rust
pub fn with_value(mut self, value: impl Into<String>) -> Self
```

- **作用**：设置 `TextInput` 的初始文本内容（链式构建）。
- **源码**：`text_input.rs:136`

| 参数 | 类型 |
| :--- | :--- |
| `value` | `impl Into<String>` |

- **返回值**：`Self`

---

### `TextInput::password` {#textinput-password}

```rust
pub fn password(mut self) -> Self
```

- **作用**：启用密码掩码显示模式（输入内容渲染为圆点）。
- **源码**：`text_input.rs:147`

- **返回值**：`Self`

---

### `TextInput::with_select_all_on_focus` {#textinput-with_select_all_on_focus}

```rust
pub fn with_select_all_on_focus(mut self) -> Self
```

- **作用**：配置输入框获得焦点时是否自动全选文本。
- **源码**：`text_input.rs:156`

- **返回值**：`Self`

---

### `TextInput::with_compact_height` {#textinput-with_compact_height}

```rust
pub fn with_compact_height(mut self, height: f32) -> Self
```

- **作用**：自定义输入框紧凑高度（像素）。
- **源码**：`text_input.rs:168`

| 参数 | 类型 |
| :--- | :--- |
| `height` | `f32` |

- **返回值**：`Self`

---

### `TextInput::with_soft_wrap` {#textinput-with_soft_wrap}

```rust
pub fn with_soft_wrap(mut self) -> Self
```

- **作用**：启用多行软换行编辑与显示模式。
- **源码**：`text_input.rs:177`

- **返回值**：`Self`

---

### `TextInput::value` {#textinput-value}

```rust
pub fn value(&self) -> &str
```

- **作用**：获取输入框当前的完整字符串内容。
- **源码**：`text_input.rs:186`

- **返回值**：`&str`

---

### `TextInput::set_value` {#textinput-set_value}

```rust
pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>)
```

- **作用**：以编程方式覆盖输入框内容并将光标移至末尾。
- **源码**：`text_input.rs:195`

| 参数 | 类型 |
| :--- | :--- |
| `value` | `impl Into<String>` |
| `cx` | `&mut Context<Self>` |

---

### `TextInput::select_all` {#textinput-select_all}

```rust
pub fn select_all(&mut self, cx: &mut Context<Self>)
```

- **作用**：全选输入框中的全部文本。
- **源码**：`text_input.rs:217`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `TextInput::focus_handle` {#textinput-focus_handle}

```rust
pub fn focus_handle(&self) -> &FocusHandle
```

- **作用**：获取输入框的 GPUI 焦点句柄。
- **源码**：`text_input.rs:234`

- **返回值**：`&FocusHandle`

---

### `text_tooltip` {#text_tooltip}

```rust
pub fn text_tooltip( label: impl Into<SharedString>, bg: u32, border: u32, fg: u32, ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static
```

- **作用**：Build a GPUI tooltip closure styled for the current theme.
- **源码**：`tooltip.rs:29`

| 参数 | 类型 |
| :--- | :--- |
| `label` | `impl Into<SharedString>` |
| `bg` | `u32` |
| `border` | `u32` |
| `fg` | `u32` |

- **返回值**：`impl Fn(&mut Window, &mut App) -> AnyView + 'static`

---
