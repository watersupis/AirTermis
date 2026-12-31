# `airtermis-ui-kit` API Reference

> Path: `crates/ui-kit` · Version: `v1.0.0` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `crates/ui-kit/src/code_editor.rs` | 913 | 多行代码编辑器组件（EditPlus 风格）：支持行号槽、IME 中文输入法、全选/复制/剪切、点击定位列、大文件虚拟滚动、自动缩进、撤销与滚动条。 |
| `crates/ui-kit/src/icons.rs` | 324 | 内置 SVG 矢量图标常量（`ICON_*`）、`EmbeddedAssets` 资源源与 `icon()` 渲染辅助函数。 |
| `crates/ui-kit/src/lib.rs` | 12 | AirTermis 零终端/零 MCP 依赖的纯 GPUI 基础组件库，供主工作台与独立桌面应用复用。 |
| `crates/ui-kit/src/scrollbar.rs` | 163 | 半透明悬浮滚动条组件（`wrap_v_scroll` / `render_v_scrollbar`）与区域加载遮罩（`render_loading_overlay`）。 |
| `crates/ui-kit/src/text_input.rs` | 1367 | 自研 GPUI 单行/多行文本输入框组件：支持鼠标拖选、双击选词、密码掩码、IME 中文输入与全局主题同步。 |
| `crates/ui-kit/src/tooltip.rs` | 60 | 轻量级悬浮文字提示组件（`text_tooltip`）。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`CodeEditor`** | `code_editor.rs:25` | EditPlus 风格多行代码编辑器状态实体。 |
| `struct` | **`EmbeddedAssets`** | `icons.rs:79` | 编译期嵌入到可执行文件中的 SVG 图标静态资源提供者。 |
| `struct` | **`TextInput`** | `text_input.rs:79` | 支持选区、剪贴板、IME 输入法与软换行的纯 GPUI 文本输入框组件。 |
| `struct` | **`SimpleTooltip`** | `tooltip.rs:6` | 公开结构体 `SimpleTooltip`。 |

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| `CodeEditor` | [`new`](#codeeditor-new) | `Self` | 创建多行代码编辑器并加载初始文本内容。 |
| `CodeEditor` | [`set_theme`](#codeeditor-set_theme) | `()` | 更新编辑器渲染主题。 |
| `CodeEditor` | [`focus_handle`](#codeeditor-focus_handle) | `&FocusHandle` | 获取焦点句柄。 |
| `CodeEditor` | [`value_with_line_ending`](#codeeditor-value_with_line_ending) | `String` | 导出编辑器当前文本内容（使用指定的行尾符）。 |
| `CodeEditor` | [`value`](#codeeditor-value) | `String` | 导出编辑器当前文本内容（LF 换行）。 |
| `CodeEditor` | [`set_value`](#codeeditor-set_value) | `()` | 替换全部内容（记录撤销快照并标记为已修改）。 |
| `CodeEditor` | [`cursor_pos`](#codeeditor-cursor_pos) | `(usize, usize)` | 返回当前光标位置（1-based 行、列）。 |
| `CodeEditor` | [`line_count`](#codeeditor-line_count) | `usize` | 返回总行数。 |
| `CodeEditor` | [`byte_len`](#codeeditor-byte_len) | `usize` | 返回当前文本总字节数。 |
| `CodeEditor` | [`is_modified`](#codeeditor-is_modified) | `bool` | 是否存在未保存的修改。 |
| `CodeEditor` | [`mark_saved`](#codeeditor-mark_saved) | `()` | 标记当前内容已保存。 |
| `CodeEditor` | [`font_size`](#codeeditor-font_size) | `f32` | 获取当前字号。 |
| `CodeEditor` | [`adjust_font_size`](#codeeditor-adjust_font_size) | `()` | 调整字号（限制在 10..=24）。 |
| `CodeEditor` | [`show_line_numbers`](#codeeditor-show_line_numbers) | `bool` | 是否显示行号。 |
| `CodeEditor` | [`toggle_line_numbers`](#codeeditor-toggle_line_numbers) | `()` | 切换行号显示。 |
| `CodeEditor` | [`word_wrap`](#codeeditor-word_wrap) | `bool` | 是否启用自动换行。 |
| `CodeEditor` | [`toggle_word_wrap`](#codeeditor-toggle_word_wrap) | `()` | 切换自动换行。 |
| `CodeEditor` | [`undo`](#codeeditor-undo) | `bool` | 撤销上一步编辑。 |
| `CodeEditor` | [`trim_trailing_whitespace`](#codeeditor-trim_trailing_whitespace) | `()` | 清除所有行的行尾空白字符。 |
| `CodeEditor` | [`render_themed`](#codeeditor-render_themed) | `gpui::Stateful<gpui::Div>` | 按当前主题渲染 EditPlus 风格行号槽与多行编辑区。 |
| *free fn* | [`icon`](#icon) | `Svg` | 按内置 SVG 路径、像素尺寸与 24 位 RGB 颜色构建 GPUI `Svg` 图标元素。 |
| *free fn* | [`airtermis_logo_badge`](#airtermis_logo_badge) | `gpui::Div` | 渲染双色矢量 AirTermis 品牌徽标（深海蓝圆角底 + 天青 `A` 翼标 + 薄荷绿 `>_` 提示符）。 |
| *free fn* | [`refresh_icon`](#refresh_icon) | `gpui::AnyElement` | 渲染刷新图标；当 `spinning` 为 `true` 时持续 360° 平滑旋转以清晰提示正在刷新。 |
| *free fn* | [`render_v_scrollbar`](#render_v_scrollbar) | `Option<Div>` | Renders a sleek, translucent vertical overlay scrollbar bound to a GPUI `ScrollHandle`. Returns `None` when the content fits inside the viewport without scrolling. |
| *free fn* | [`wrap_v_scroll`](#wrap_v_scroll) | `Div` | Wraps a scrollable `Stateful<Div>` with `track_scroll(handle)` inside a `relative()` container and overlays an automatic thin vertical scrollbar whenever content overflows. Reserves a stable right gutter so overflow changes do not shift the content. |
| *free fn* | [`render_loading_overlay`](#render_loading_overlay) | `Div` | Renders a centered GPU-animated rotating loading overlay inside any `relative()` container. |
| *free fn* | [`set_global_input_theme`](#set_global_input_theme) | `()` | 同步更新全局 `TextInput` 控件的主题色板（适配深色/浅色切换）。 |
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
| *free fn* | [`text_tooltip`](#text_tooltip) | `impl Fn(&mut Window, &mut App) -> AnyView + 'static` | Build a GPUI tooltip closure styled for the current theme. |

## Method Detail

### `CodeEditor::new` {#codeeditor-new}

```rust
pub fn new(initial: &str, theme: AppTheme, cx: &mut Context<Self>) -> Self
```

- **Description**: 创建多行代码编辑器并加载初始文本内容。
- **Source**: `code_editor.rs:52`

| Parameter | Type |
| :--- | :--- |
| `initial` | `&str` |
| `heme` | `AppTheme` |
| `cx` | `&mut Context<Self>` |

- **Returns**: `Self`

---

### `CodeEditor::set_theme` {#codeeditor-set_theme}

```rust
pub fn set_theme(&mut self, theme: AppTheme)
```

- **Description**: 更新编辑器渲染主题。
- **Source**: `code_editor.rs:76`

| Parameter | Type |
| :--- | :--- |
| `heme` | `AppTheme` |

---

### `CodeEditor::focus_handle` {#codeeditor-focus_handle}

```rust
pub fn focus_handle(&self) -> &FocusHandle
```

- **Description**: 获取焦点句柄。
- **Source**: `code_editor.rs:84`

- **Returns**: `&FocusHandle`

---

### `CodeEditor::value_with_line_ending` {#codeeditor-value_with_line_ending}

```rust
pub fn value_with_line_ending(&self, crlf: bool) -> String
```

- **Description**: 导出编辑器当前文本内容（使用指定的行尾符）。
- **Source**: `code_editor.rs:95`

| Parameter | Type |
| :--- | :--- |
| `crlf` | `bool` |

- **Returns**: `String`

---

### `CodeEditor::value` {#codeeditor-value}

```rust
pub fn value(&self) -> String
```

- **Description**: 导出编辑器当前文本内容（LF 换行）。
- **Source**: `code_editor.rs:104`

- **Returns**: `String`

---

### `CodeEditor::set_value` {#codeeditor-set_value}

```rust
pub fn set_value(&mut self, text: &str, cx: &mut Context<Self>)
```

- **Description**: 替换全部内容（记录撤销快照并标记为已修改）。
- **Source**: `code_editor.rs:113`

| Parameter | Type |
| :--- | :--- |
| `ext` | `&str` |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::cursor_pos` {#codeeditor-cursor_pos}

```rust
pub fn cursor_pos(&self) -> (usize, usize)
```

- **Description**: 返回当前光标位置（1-based 行、列）。
- **Source**: `code_editor.rs:130`

- **Returns**: `(usize, usize)`

---

### `CodeEditor::line_count` {#codeeditor-line_count}

```rust
pub fn line_count(&self) -> usize
```

- **Description**: 返回总行数。
- **Source**: `code_editor.rs:138`

- **Returns**: `usize`

---

### `CodeEditor::byte_len` {#codeeditor-byte_len}

```rust
pub fn byte_len(&self) -> usize
```

- **Description**: 返回当前文本总字节数。
- **Source**: `code_editor.rs:146`

- **Returns**: `usize`

---

### `CodeEditor::is_modified` {#codeeditor-is_modified}

```rust
pub fn is_modified(&self) -> bool
```

- **Description**: 是否存在未保存的修改。
- **Source**: `code_editor.rs:154`

- **Returns**: `bool`

---

### `CodeEditor::mark_saved` {#codeeditor-mark_saved}

```rust
pub fn mark_saved(&mut self, cx: &mut Context<Self>)
```

- **Description**: 标记当前内容已保存。
- **Source**: `code_editor.rs:162`

| Parameter | Type |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::font_size` {#codeeditor-font_size}

```rust
pub fn font_size(&self) -> f32
```

- **Description**: 获取当前字号。
- **Source**: `code_editor.rs:171`

- **Returns**: `f32`

---

### `CodeEditor::adjust_font_size` {#codeeditor-adjust_font_size}

```rust
pub fn adjust_font_size(&mut self, delta: f32, cx: &mut Context<Self>)
```

- **Description**: 调整字号（限制在 10..=24）。
- **Source**: `code_editor.rs:180`

| Parameter | Type |
| :--- | :--- |
| `delta` | `f32` |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::show_line_numbers` {#codeeditor-show_line_numbers}

```rust
pub fn show_line_numbers(&self) -> bool
```

- **Description**: 是否显示行号。
- **Source**: `code_editor.rs:189`

- **Returns**: `bool`

---

### `CodeEditor::toggle_line_numbers` {#codeeditor-toggle_line_numbers}

```rust
pub fn toggle_line_numbers(&mut self, cx: &mut Context<Self>)
```

- **Description**: 切换行号显示。
- **Source**: `code_editor.rs:197`

| Parameter | Type |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::word_wrap` {#codeeditor-word_wrap}

```rust
pub fn word_wrap(&self) -> bool
```

- **Description**: 是否启用自动换行。
- **Source**: `code_editor.rs:206`

- **Returns**: `bool`

---

### `CodeEditor::toggle_word_wrap` {#codeeditor-toggle_word_wrap}

```rust
pub fn toggle_word_wrap(&mut self, cx: &mut Context<Self>)
```

- **Description**: 切换自动换行。
- **Source**: `code_editor.rs:214`

| Parameter | Type |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::undo` {#codeeditor-undo}

```rust
pub fn undo(&mut self, cx: &mut Context<Self>) -> bool
```

- **Description**: 撤销上一步编辑。
- **Source**: `code_editor.rs:226`

| Parameter | Type |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

- **Returns**: `bool`

---

### `CodeEditor::trim_trailing_whitespace` {#codeeditor-trim_trailing_whitespace}

```rust
pub fn trim_trailing_whitespace(&mut self, cx: &mut Context<Self>)
```

- **Description**: 清除所有行的行尾空白字符。
- **Source**: `code_editor.rs:243`

| Parameter | Type |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::render_themed` {#codeeditor-render_themed}

```rust
pub fn render_themed( &self, theme: &AppTheme, window: &mut Window, cx: &mut Context<Self>, ) -> gpui::Stateful<gpui::Div>
```

- **Description**: 按当前主题渲染 EditPlus 风格行号槽与多行编辑区。
- **Source**: `code_editor.rs:546`

| Parameter | Type |
| :--- | :--- |
| `heme` | `&AppTheme` |
| `window` | `&mut Window` |
| `cx` | `&mut Context<Self>` |

- **Returns**: `gpui::Stateful<gpui::Div>`

---

### `icon` {#icon}

```rust
pub fn icon(path: &'static str, size_px: f32, color: u32) -> Svg
```

- **Description**: 按内置 SVG 路径、像素尺寸与 24 位 RGB 颜色构建 GPUI `Svg` 图标元素。
- **Source**: `icons.rs:244`

| Parameter | Type |
| :--- | :--- |
| `path` | `&'static str` |
| `size_px` | `f32` |
| `color` | `u32` |

- **Returns**: `Svg`

---

### `airtermis_logo_badge` {#airtermis_logo_badge}

```rust
pub fn airtermis_logo_badge(size_px: f32) -> gpui::Div
```

- **Description**: 渲染双色矢量 AirTermis 品牌徽标（深海蓝圆角底 + 天青 `A` 翼标 + 薄荷绿 `>_` 提示符）。
- **Source**: `icons.rs:260`

| Parameter | Type |
| :--- | :--- |
| `size_px` | `f32` |

- **Returns**: `gpui::Div`

---

### `refresh_icon` {#refresh_icon}

```rust
pub fn refresh_icon( anim_id: impl Into<gpui::ElementId>, size_px: f32, color: u32, spinning: bool, ) -> gpui::AnyElement
```

- **Description**: 渲染刷新图标；当 `spinning` 为 `true` 时持续 360° 平滑旋转以清晰提示正在刷新。
- **Source**: `icons.rs:306`

| Parameter | Type |
| :--- | :--- |
| `anim_id` | `impl Into<gpui::ElementId>` |
| `size_px` | `f32` |
| `color` | `u32` |
| `spinning` | `bool` |

- **Returns**: `gpui::AnyElement`

---

### `render_v_scrollbar` {#render_v_scrollbar}

```rust
pub fn render_v_scrollbar(handle: &ScrollHandle, theme: &AppTheme) -> Option<Div>
```

- **Description**: Renders a sleek, translucent vertical overlay scrollbar bound to a GPUI `ScrollHandle`. Returns `None` when the content fits inside the viewport without scrolling.
- **Source**: `scrollbar.rs:21`

| Parameter | Type |
| :--- | :--- |
| `handle` | `&ScrollHandle` |
| `heme` | `&AppTheme` |

- **Returns**: `Option<Div>`

---

### `wrap_v_scroll` {#wrap_v_scroll}

```rust
pub fn wrap_v_scroll( scroll_el: gpui::Stateful<Div>, handle: &ScrollHandle, flex_fill: bool, theme: &AppTheme, ) -> Div
```

- **Description**: Wraps a scrollable `Stateful<Div>` with `track_scroll(handle)` inside a `relative()` container and overlays an automatic thin vertical scrollbar whenever content overflows. Reserves a stable right gutter so overflow changes do not shift the content.
- **Source**: `scrollbar.rs:77`

| Parameter | Type |
| :--- | :--- |
| `scroll_el` | `gpui::Stateful<Div>` |
| `handle` | `&ScrollHandle` |
| `flex_fill` | `bool` |
| `heme` | `&AppTheme` |

- **Returns**: `Div`

---

### `render_loading_overlay` {#render_loading_overlay}

```rust
pub fn render_loading_overlay( id: impl Into<ElementId>, label: impl Into<String>, theme: &AppTheme, ) -> Div
```

- **Description**: Renders a centered GPU-animated rotating loading overlay inside any `relative()` container.
- **Source**: `scrollbar.rs:114`

| Parameter | Type |
| :--- | :--- |
| `id` | `impl Into<ElementId>` |
| `label` | `impl Into<String>` |
| `heme` | `&AppTheme` |

- **Returns**: `Div`

---

### `set_global_input_theme` {#set_global_input_theme}

```rust
pub fn set_global_input_theme(theme: &AppTheme)
```

- **Description**: 同步更新全局 `TextInput` 控件的主题色板（适配深色/浅色切换）。
- **Source**: `text_input.rs:51`

| Parameter | Type |
| :--- | :--- |
| `heme` | `&AppTheme` |

---

### `TextInput::new` {#textinput-new}

```rust
pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self
```

- **Description**: 创建带占位提示文本的单行 `TextInput` 实例。
- **Source**: `text_input.rs:108`

| Parameter | Type |
| :--- | :--- |
| `placeholder` | `impl Into<SharedString>` |
| `cx` | `&mut Context<Self>` |

- **Returns**: `Self`

---

### `TextInput::with_value` {#textinput-with_value}

```rust
pub fn with_value(mut self, value: impl Into<String>) -> Self
```

- **Description**: 设置 `TextInput` 的初始文本内容（链式构建）。
- **Source**: `text_input.rs:137`

| Parameter | Type |
| :--- | :--- |
| `value` | `impl Into<String>` |

- **Returns**: `Self`

---

### `TextInput::password` {#textinput-password}

```rust
pub fn password(mut self) -> Self
```

- **Description**: 启用密码掩码显示模式（输入内容渲染为圆点）。
- **Source**: `text_input.rs:148`

- **Returns**: `Self`

---

### `TextInput::with_select_all_on_focus` {#textinput-with_select_all_on_focus}

```rust
pub fn with_select_all_on_focus(mut self) -> Self
```

- **Description**: 配置输入框获得焦点时是否自动全选文本。
- **Source**: `text_input.rs:157`

- **Returns**: `Self`

---

### `TextInput::with_compact_height` {#textinput-with_compact_height}

```rust
pub fn with_compact_height(mut self, height: f32) -> Self
```

- **Description**: 自定义输入框紧凑高度（像素）。
- **Source**: `text_input.rs:169`

| Parameter | Type |
| :--- | :--- |
| `height` | `f32` |

- **Returns**: `Self`

---

### `TextInput::with_soft_wrap` {#textinput-with_soft_wrap}

```rust
pub fn with_soft_wrap(mut self) -> Self
```

- **Description**: 启用多行软换行编辑与显示模式。
- **Source**: `text_input.rs:178`

- **Returns**: `Self`

---

### `TextInput::value` {#textinput-value}

```rust
pub fn value(&self) -> &str
```

- **Description**: 获取输入框当前的完整字符串内容。
- **Source**: `text_input.rs:187`

- **Returns**: `&str`

---

### `TextInput::set_value` {#textinput-set_value}

```rust
pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>)
```

- **Description**: 以编程方式覆盖输入框内容并将光标移至末尾。
- **Source**: `text_input.rs:196`

| Parameter | Type |
| :--- | :--- |
| `value` | `impl Into<String>` |
| `cx` | `&mut Context<Self>` |

---

### `TextInput::select_all` {#textinput-select_all}

```rust
pub fn select_all(&mut self, cx: &mut Context<Self>)
```

- **Description**: 全选输入框中的全部文本。
- **Source**: `text_input.rs:218`

| Parameter | Type |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `TextInput::focus_handle` {#textinput-focus_handle}

```rust
pub fn focus_handle(&self) -> &FocusHandle
```

- **Description**: 获取输入框的 GPUI 焦点句柄。
- **Source**: `text_input.rs:235`

- **Returns**: `&FocusHandle`

---

### `text_tooltip` {#text_tooltip}

```rust
pub fn text_tooltip( label: impl Into<SharedString>, bg: u32, border: u32, fg: u32, ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static
```

- **Description**: Build a GPUI tooltip closure styled for the current theme.
- **Source**: `tooltip.rs:43`

| Parameter | Type |
| :--- | :--- |
| `label` | `impl Into<SharedString>` |
| `bg` | `u32` |
| `border` | `u32` |
| `fg` | `u32` |

- **Returns**: `impl Fn(&mut Window, &mut App) -> AnyView + 'static`

---
