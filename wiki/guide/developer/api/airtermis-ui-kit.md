# `airtermis-ui-kit` API 参考

> 路径：`crates/ui-kit` · 版本：`v1.0.0` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `crates/ui-kit/src/code_editor.rs` | 913 | 多行代码编辑器组件（EditPlus 风格）：支持行号槽、IME 中文输入法、全选/复制/剪切、点击定位列、大文件虚拟滚动、自动缩进、撤销与滚动条。 |
| `crates/ui-kit/src/icons.rs` | 324 | 内置 SVG 矢量图标常量（`ICON_*`）、`EmbeddedAssets` 资源源与 `icon()` 渲染辅助函数。 |
| `crates/ui-kit/src/lib.rs` | 12 | AirTermis 零终端/零 MCP 依赖的纯 GPUI 基础组件库，供主工作台与独立桌面应用复用。 |
| `crates/ui-kit/src/scrollbar.rs` | 163 | 半透明悬浮滚动条组件（`wrap_v_scroll` / `render_v_scrollbar`）与区域加载遮罩（`render_loading_overlay`）。 |
| `crates/ui-kit/src/text_input.rs` | 1367 | 自研 GPUI 单行/多行文本输入框组件：支持鼠标拖选、双击选词、密码掩码、IME 中文输入与全局主题同步。 |
| `crates/ui-kit/src/tooltip.rs` | 60 | 轻量级悬浮文字提示组件（`text_tooltip`）。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`CodeEditor`** | `code_editor.rs:25` | EditPlus 风格多行代码编辑器状态实体。 |
| `struct` | **`EmbeddedAssets`** | `icons.rs:79` | 编译期嵌入到可执行文件中的 SVG 图标静态资源提供者。 |
| `struct` | **`TextInput`** | `text_input.rs:79` | 支持选区、剪贴板、IME 输入法与软换行的纯 GPUI 文本输入框组件。 |
| `struct` | **`SimpleTooltip`** | `tooltip.rs:6` | 公开结构体 `SimpleTooltip`。 |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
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
| *模块函数* | [`icon`](#icon) | `Svg` | 按内置 SVG 路径、像素尺寸与 24 位 RGB 颜色构建 GPUI `Svg` 图标元素。 |
| *模块函数* | [`airtermis_logo_badge`](#airtermis_logo_badge) | `gpui::Div` | 渲染双色矢量 AirTermis 品牌徽标（深海蓝圆角底 + 天青 `A` 翼标 + 薄荷绿 `>_` 提示符）。 |
| *模块函数* | [`refresh_icon`](#refresh_icon) | `gpui::AnyElement` | 渲染刷新图标；当 `spinning` 为 `true` 时持续 360° 平滑旋转以清晰提示正在刷新。 |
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

### `CodeEditor::new` {#codeeditor-new}

```rust
pub fn new(initial: &str, theme: AppTheme, cx: &mut Context<Self>) -> Self
```

- **作用**：创建多行代码编辑器并加载初始文本内容。
- **源码**：`code_editor.rs:52`

| 参数 | 类型 |
| :--- | :--- |
| `initial` | `&str` |
| `heme` | `AppTheme` |
| `cx` | `&mut Context<Self>` |

- **返回值**：`Self`

---

### `CodeEditor::set_theme` {#codeeditor-set_theme}

```rust
pub fn set_theme(&mut self, theme: AppTheme)
```

- **作用**：更新编辑器渲染主题。
- **源码**：`code_editor.rs:76`

| 参数 | 类型 |
| :--- | :--- |
| `heme` | `AppTheme` |

---

### `CodeEditor::focus_handle` {#codeeditor-focus_handle}

```rust
pub fn focus_handle(&self) -> &FocusHandle
```

- **作用**：获取焦点句柄。
- **源码**：`code_editor.rs:84`

- **返回值**：`&FocusHandle`

---

### `CodeEditor::value_with_line_ending` {#codeeditor-value_with_line_ending}

```rust
pub fn value_with_line_ending(&self, crlf: bool) -> String
```

- **作用**：导出编辑器当前文本内容（使用指定的行尾符）。
- **源码**：`code_editor.rs:95`

| 参数 | 类型 |
| :--- | :--- |
| `crlf` | `bool` |

- **返回值**：`String`

---

### `CodeEditor::value` {#codeeditor-value}

```rust
pub fn value(&self) -> String
```

- **作用**：导出编辑器当前文本内容（LF 换行）。
- **源码**：`code_editor.rs:104`

- **返回值**：`String`

---

### `CodeEditor::set_value` {#codeeditor-set_value}

```rust
pub fn set_value(&mut self, text: &str, cx: &mut Context<Self>)
```

- **作用**：替换全部内容（记录撤销快照并标记为已修改）。
- **源码**：`code_editor.rs:113`

| 参数 | 类型 |
| :--- | :--- |
| `ext` | `&str` |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::cursor_pos` {#codeeditor-cursor_pos}

```rust
pub fn cursor_pos(&self) -> (usize, usize)
```

- **作用**：返回当前光标位置（1-based 行、列）。
- **源码**：`code_editor.rs:130`

- **返回值**：`(usize, usize)`

---

### `CodeEditor::line_count` {#codeeditor-line_count}

```rust
pub fn line_count(&self) -> usize
```

- **作用**：返回总行数。
- **源码**：`code_editor.rs:138`

- **返回值**：`usize`

---

### `CodeEditor::byte_len` {#codeeditor-byte_len}

```rust
pub fn byte_len(&self) -> usize
```

- **作用**：返回当前文本总字节数。
- **源码**：`code_editor.rs:146`

- **返回值**：`usize`

---

### `CodeEditor::is_modified` {#codeeditor-is_modified}

```rust
pub fn is_modified(&self) -> bool
```

- **作用**：是否存在未保存的修改。
- **源码**：`code_editor.rs:154`

- **返回值**：`bool`

---

### `CodeEditor::mark_saved` {#codeeditor-mark_saved}

```rust
pub fn mark_saved(&mut self, cx: &mut Context<Self>)
```

- **作用**：标记当前内容已保存。
- **源码**：`code_editor.rs:162`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::font_size` {#codeeditor-font_size}

```rust
pub fn font_size(&self) -> f32
```

- **作用**：获取当前字号。
- **源码**：`code_editor.rs:171`

- **返回值**：`f32`

---

### `CodeEditor::adjust_font_size` {#codeeditor-adjust_font_size}

```rust
pub fn adjust_font_size(&mut self, delta: f32, cx: &mut Context<Self>)
```

- **作用**：调整字号（限制在 10..=24）。
- **源码**：`code_editor.rs:180`

| 参数 | 类型 |
| :--- | :--- |
| `delta` | `f32` |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::show_line_numbers` {#codeeditor-show_line_numbers}

```rust
pub fn show_line_numbers(&self) -> bool
```

- **作用**：是否显示行号。
- **源码**：`code_editor.rs:189`

- **返回值**：`bool`

---

### `CodeEditor::toggle_line_numbers` {#codeeditor-toggle_line_numbers}

```rust
pub fn toggle_line_numbers(&mut self, cx: &mut Context<Self>)
```

- **作用**：切换行号显示。
- **源码**：`code_editor.rs:197`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::word_wrap` {#codeeditor-word_wrap}

```rust
pub fn word_wrap(&self) -> bool
```

- **作用**：是否启用自动换行。
- **源码**：`code_editor.rs:206`

- **返回值**：`bool`

---

### `CodeEditor::toggle_word_wrap` {#codeeditor-toggle_word_wrap}

```rust
pub fn toggle_word_wrap(&mut self, cx: &mut Context<Self>)
```

- **作用**：切换自动换行。
- **源码**：`code_editor.rs:214`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::undo` {#codeeditor-undo}

```rust
pub fn undo(&mut self, cx: &mut Context<Self>) -> bool
```

- **作用**：撤销上一步编辑。
- **源码**：`code_editor.rs:226`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

- **返回值**：`bool`

---

### `CodeEditor::trim_trailing_whitespace` {#codeeditor-trim_trailing_whitespace}

```rust
pub fn trim_trailing_whitespace(&mut self, cx: &mut Context<Self>)
```

- **作用**：清除所有行的行尾空白字符。
- **源码**：`code_editor.rs:243`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `CodeEditor::render_themed` {#codeeditor-render_themed}

```rust
pub fn render_themed( &self, theme: &AppTheme, window: &mut Window, cx: &mut Context<Self>, ) -> gpui::Stateful<gpui::Div>
```

- **作用**：按当前主题渲染 EditPlus 风格行号槽与多行编辑区。
- **源码**：`code_editor.rs:546`

| 参数 | 类型 |
| :--- | :--- |
| `heme` | `&AppTheme` |
| `window` | `&mut Window` |
| `cx` | `&mut Context<Self>` |

- **返回值**：`gpui::Stateful<gpui::Div>`

---

### `icon` {#icon}

```rust
pub fn icon(path: &'static str, size_px: f32, color: u32) -> Svg
```

- **作用**：按内置 SVG 路径、像素尺寸与 24 位 RGB 颜色构建 GPUI `Svg` 图标元素。
- **源码**：`icons.rs:244`

| 参数 | 类型 |
| :--- | :--- |
| `path` | `&'static str` |
| `size_px` | `f32` |
| `color` | `u32` |

- **返回值**：`Svg`

---

### `airtermis_logo_badge` {#airtermis_logo_badge}

```rust
pub fn airtermis_logo_badge(size_px: f32) -> gpui::Div
```

- **作用**：渲染双色矢量 AirTermis 品牌徽标（深海蓝圆角底 + 天青 `A` 翼标 + 薄荷绿 `>_` 提示符）。
- **源码**：`icons.rs:260`

| 参数 | 类型 |
| :--- | :--- |
| `size_px` | `f32` |

- **返回值**：`gpui::Div`

---

### `refresh_icon` {#refresh_icon}

```rust
pub fn refresh_icon( anim_id: impl Into<gpui::ElementId>, size_px: f32, color: u32, spinning: bool, ) -> gpui::AnyElement
```

- **作用**：渲染刷新图标；当 `spinning` 为 `true` 时持续 360° 平滑旋转以清晰提示正在刷新。
- **源码**：`icons.rs:306`

| 参数 | 类型 |
| :--- | :--- |
| `anim_id` | `impl Into<gpui::ElementId>` |
| `size_px` | `f32` |
| `color` | `u32` |
| `spinning` | `bool` |

- **返回值**：`gpui::AnyElement`

---

### `render_v_scrollbar` {#render_v_scrollbar}

```rust
pub fn render_v_scrollbar(handle: &ScrollHandle, theme: &AppTheme) -> Option<Div>
```

- **作用**：Renders a sleek, translucent vertical overlay scrollbar bound to a GPUI `ScrollHandle`. Returns `None` when the content fits inside the viewport without scrolling.
- **源码**：`scrollbar.rs:21`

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
- **源码**：`scrollbar.rs:77`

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
- **源码**：`scrollbar.rs:114`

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
- **源码**：`text_input.rs:108`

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
- **源码**：`text_input.rs:137`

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
- **源码**：`text_input.rs:148`

- **返回值**：`Self`

---

### `TextInput::with_select_all_on_focus` {#textinput-with_select_all_on_focus}

```rust
pub fn with_select_all_on_focus(mut self) -> Self
```

- **作用**：配置输入框获得焦点时是否自动全选文本。
- **源码**：`text_input.rs:157`

- **返回值**：`Self`

---

### `TextInput::with_compact_height` {#textinput-with_compact_height}

```rust
pub fn with_compact_height(mut self, height: f32) -> Self
```

- **作用**：自定义输入框紧凑高度（像素）。
- **源码**：`text_input.rs:169`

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
- **源码**：`text_input.rs:178`

- **返回值**：`Self`

---

### `TextInput::value` {#textinput-value}

```rust
pub fn value(&self) -> &str
```

- **作用**：获取输入框当前的完整字符串内容。
- **源码**：`text_input.rs:187`

- **返回值**：`&str`

---

### `TextInput::set_value` {#textinput-set_value}

```rust
pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>)
```

- **作用**：以编程方式覆盖输入框内容并将光标移至末尾。
- **源码**：`text_input.rs:196`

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
- **源码**：`text_input.rs:218`

| 参数 | 类型 |
| :--- | :--- |
| `cx` | `&mut Context<Self>` |

---

### `TextInput::focus_handle` {#textinput-focus_handle}

```rust
pub fn focus_handle(&self) -> &FocusHandle
```

- **作用**：获取输入框的 GPUI 焦点句柄。
- **源码**：`text_input.rs:235`

- **返回值**：`&FocusHandle`

---

### `text_tooltip` {#text_tooltip}

```rust
pub fn text_tooltip( label: impl Into<SharedString>, bg: u32, border: u32, fg: u32, ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static
```

- **作用**：Build a GPUI tooltip closure styled for the current theme.
- **源码**：`tooltip.rs:43`

| 参数 | 类型 |
| :--- | :--- |
| `label` | `impl Into<SharedString>` |
| `bg` | `u32` |
| `border` | `u32` |
| `fg` | `u32` |

- **返回值**：`impl Fn(&mut Window, &mut App) -> AnyView + 'static`

---
