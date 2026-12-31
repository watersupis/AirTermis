//! 自研 GPUI 单行/多行文本输入框组件：支持鼠标拖选、双击选词、密码掩码、IME 中文输入与全局主题同步。

use gpui::{
    Animation, AnimationExt, App, Bounds, Context, DispatchPhase, ElementInputHandler,
    EntityInputHandler, FocusHandle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point,
    Render, ShapedLine, SharedString, Styled, TextRun, UTF16Selection, Window, canvas, div, fill,
    point, px, rgb, rgba, size,
};
use airtermis_core::{AppTheme, ThemeVariant};
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

#[derive(Clone, Copy)]
struct InputThemeColors {
    bg: u32,
    border: u32,
    accent: u32,
    text: u32,
    placeholder: u32,
    sel_bg: u32,
    sel_text: u32,
}

impl Default for InputThemeColors {
    fn default() -> Self {
        Self {
            bg: 0xffffff,
            border: 0x94a3b8,
            accent: 0x0284c7,
            text: 0x0f172a,
            placeholder: 0x94a3b8,
            sel_bg: 0xbfdbfe,
            sel_text: 0x1d4ed8,
        }
    }
}

fn input_theme_store() -> &'static RwLock<InputThemeColors> {
    static STORE: OnceLock<RwLock<InputThemeColors>> = OnceLock::new();
    STORE.get_or_init(|| RwLock::new(InputThemeColors::default()))
}

/// 同步更新全局 `TextInput` 控件的主题色板（适配深色/浅色切换）。
///
/// # 参数
/// - `heme` (`&AppTheme`)
pub fn set_global_input_theme(theme: &AppTheme) {
    let is_dark = matches!(theme.variant, ThemeVariant::Dark);
    let next = InputThemeColors {
        bg: if is_dark { theme.bg_canvas } else { theme.bg_surface },
        border: theme.border,
        accent: theme.accent,
        text: theme.text_primary,
        placeholder: theme.text_muted,
        sel_bg: if is_dark { 0x1e3a5f } else { 0xbfdbfe },
        sel_text: if is_dark { 0xe0f2fe } else { 0x1d4ed8 },
    };
    if let Ok(mut g) = input_theme_store().write() {
        *g = next;
    }
}

fn current_input_theme() -> InputThemeColors {
    input_theme_store()
        .read()
        .map(|g| *g)
        .unwrap_or_default()
}

fn rgb_hsla(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// 支持选区、剪贴板、IME 输入法与软换行的纯 GPUI 文本输入框组件。
pub struct TextInput {
    value: String,
    placeholder: SharedString,
    password: bool,
    focus_handle: FocusHandle,
    cursor: usize,
    selection_anchor: Option<usize>,
    marked_range: Option<Range<usize>>,
    dragging: bool,
    select_all_on_focus: bool,
    compact_height: Option<f32>,
    soft_wrap: bool,
    was_focused: bool,
    scroll_x: f32,
    last_shaped: Option<ShapedLine>,
    last_display: String,
    last_wrapped_lines: Vec<(usize, usize, String, ShapedLine)>,
    text_bounds: Rc<RefCell<Bounds<Pixels>>>,
}

impl TextInput {
    /// 创建带占位提示文本的单行 `TextInput` 实例。
    ///
    /// # 参数
    /// - `placeholder` (`impl Into<SharedString>`)
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `Self`
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            value: String::new(),
            placeholder: placeholder.into(),
            password: false,
            focus_handle: cx.focus_handle(),
            cursor: 0,
            selection_anchor: None,
            marked_range: None,
            dragging: false,
            select_all_on_focus: false,
            compact_height: None,
            soft_wrap: false,
            was_focused: false,
            scroll_x: 0.0,
            last_shaped: None,
            last_display: String::new(),
            last_wrapped_lines: Vec::new(),
            text_bounds: Rc::new(RefCell::new(Bounds::default())),
        }
    }

    /// 设置 `TextInput` 的初始文本内容（链式构建）。
    ///
    /// # 参数
    /// - `value` (`impl Into<String>`)
    ///
    /// # 返回
    /// - `Self`
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self.cursor = self.value.chars().count();
        self.selection_anchor = None;
        self
    }

    /// 启用密码掩码显示模式（输入内容渲染为圆点）。
    ///
    /// # 返回
    /// - `Self`
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    /// 配置输入框获得焦点时是否自动全选文本。
    ///
    /// # 返回
    /// - `Self`
    pub fn with_select_all_on_focus(mut self) -> Self {
        self.select_all_on_focus = true;
        self
    }

    /// 自定义输入框紧凑高度（像素）。
    ///
    /// # 参数
    /// - `height` (`f32`)
    ///
    /// # 返回
    /// - `Self`
    pub fn with_compact_height(mut self, height: f32) -> Self {
        self.compact_height = Some(height);
        self
    }

    /// 启用多行软换行编辑与显示模式。
    ///
    /// # 返回
    /// - `Self`
    pub fn with_soft_wrap(mut self) -> Self {
        self.soft_wrap = true;
        self
    }

    /// 获取输入框当前的完整字符串内容。
    ///
    /// # 返回
    /// - `&str`
    pub fn value(&self) -> &str {
        &self.value
    }

    /// 以编程方式覆盖输入框内容并将光标移至末尾。
    ///
    /// # 参数
    /// - `value` (`impl Into<String>`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        // Guard single-line DirectWrite/GPUI shape_line against NUL bytes, raw newlines, and huge blobs.
        let sanitized: String = value
            .into()
            .chars()
            .filter(|&c| c != '\0' && (!c.is_control() || matches!(c, '\t' | '\n' | '\r')))
            .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
            .take(8192)
            .collect();
        self.value = sanitized;
        self.cursor = self.value.chars().count();
        self.selection_anchor = None;
        self.marked_range = None;
        self.dragging = false;
        self.scroll_x = 0.0;
        cx.notify();
    }

    /// 全选输入框中的全部文本。
    ///
    /// # 参数
    /// - `cx` (`&mut Context<Self>`)
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        let len = self.char_len();
        if len > 0 {
            self.selection_anchor = Some(0);
            self.cursor = len;
        } else {
            self.selection_anchor = None;
            self.cursor = 0;
        }
        self.dragging = false;
        cx.notify();
    }

    /// 获取输入框的 GPUI 焦点句柄。
    ///
    /// # 返回
    /// - `&FocusHandle`
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn char_to_byte(text: &str, char_idx: usize) -> usize {
        text.char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(text.len())
    }

    fn byte_to_char(text: &str, byte_idx: usize) -> usize {
        let clamped = byte_idx.min(text.len());
        let mut safe = clamped;
        while safe > 0 && !text.is_char_boundary(safe) {
            safe -= 1;
        }
        text[..safe].chars().count()
    }

    fn char_to_utf16(&self, char_idx: usize) -> usize {
        self.value
            .chars()
            .take(char_idx)
            .map(|c| c.len_utf16())
            .sum()
    }

    fn utf16_to_char(&self, utf16_offset: usize) -> usize {
        let mut u16_acc = 0usize;
        let mut char_idx = 0usize;
        for c in self.value.chars() {
            if u16_acc >= utf16_offset {
                break;
            }
            u16_acc += c.len_utf16();
            char_idx += 1;
        }
        char_idx
    }

    fn index_for_mouse_x(&self, mouse_x: Pixels) -> usize {
        let len = self.char_len();
        if len == 0 {
            return 0;
        }
        let bounds = *self.text_bounds.borrow();
        let rel_x_f32: f32 = (mouse_x - bounds.left()).into();
        let content_x = rel_x_f32 + self.scroll_x;
        if content_x <= 0.0 {
            return 0;
        }
        if let Some(ref shaped) = self.last_shaped {
            let total_w: f32 = shaped.width.into();
            if content_x >= total_w {
                return len;
            }
            let byte_idx = shaped.closest_index_for_x(px(content_x));
            Self::byte_to_char(&self.last_display, byte_idx).min(len)
        } else {
            len
        }
    }

    fn index_for_mouse(&self, pos: Point<Pixels>) -> usize {
        if self.soft_wrap && !self.last_wrapped_lines.is_empty() {
            let bounds = *self.text_bounds.borrow();
            let rel_y: f32 = (pos.y - bounds.top()).into();
            let row_idx = ((rel_y - 2.0).max(0.0) / 17.0).floor() as usize;
            let row_idx = row_idx.min(self.last_wrapped_lines.len().saturating_sub(1));
            let (start_char, end_char, ref line_text, ref shaped) =
                self.last_wrapped_lines[row_idx];
            let rel_x: f32 = (pos.x - bounds.left()).into();
            if rel_x <= 0.0 {
                return start_char;
            }
            let w: f32 = shaped.width.into();
            if rel_x >= w {
                return end_char;
            }
            let byte_idx = shaped.closest_index_for_x(px(rel_x));
            return (start_char + Self::byte_to_char(line_text, byte_idx)).min(end_char);
        }
        self.index_for_mouse_x(pos.x)
    }

    fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            None
        } else {
            Some((anchor.min(self.cursor), anchor.max(self.cursor)))
        }
    }

    fn selected_text(&self) -> Option<&str> {
        let (s, e) = self.selection_range()?;
        let sb = Self::char_to_byte(&self.value, s);
        let eb = Self::char_to_byte(&self.value, e);
        Some(&self.value[sb..eb])
    }

    fn delete_selection(&mut self) -> bool {
        let Some((s, e)) = self.selection_range() else {
            return false;
        };
        let sb = Self::char_to_byte(&self.value, s);
        let eb = Self::char_to_byte(&self.value, e);
        self.value.replace_range(sb..eb, "");
        self.cursor = s;
        self.selection_anchor = None;
        true
    }

    fn insert_text(&mut self, text: &str) {
        self.delete_selection();
        let len = self.char_len();
        if self.cursor > len {
            self.cursor = len;
        }
        let b = Self::char_to_byte(&self.value, self.cursor);
        self.value.insert_str(b, text);
        self.cursor += text.chars().count();
        self.selection_anchor = None;
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control || ks.modifiers.platform;

        if ctrl && ks.key.eq_ignore_ascii_case("a") {
            self.select_all(cx);
            cx.stop_propagation();
            return;
        }
        if ctrl && ks.key.eq_ignore_ascii_case("c") {
            if !self.password {
                if let Some(sel) = self.selected_text() {
                    let copied = sel.to_string();
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(copied);
                    }
                }
            }
            cx.stop_propagation();
            return;
        }
        if ctrl && ks.key.eq_ignore_ascii_case("x") {
            if let Some(sel) = self.selected_text() {
                if !self.password {
                    let copied = sel.to_string();
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(copied);
                    }
                }
                self.delete_selection();
                cx.notify();
            }
            cx.stop_propagation();
            return;
        }
        if ctrl && ks.key.eq_ignore_ascii_case("v") {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                if let Ok(text) = cb.get_text() {
                    let cleaned = text.replace(['\r', '\n'], "");
                    if !cleaned.is_empty() {
                        self.insert_text(&cleaned);
                        cx.notify();
                    }
                }
            }
            cx.stop_propagation();
            return;
        }
        if ctrl && ks.key.eq_ignore_ascii_case("u") {
            self.value.clear();
            self.cursor = 0;
            self.selection_anchor = None;
            self.scroll_x = 0.0;
            cx.notify();
            cx.stop_propagation();
            return;
        }

        let len = self.char_len();
        if self.cursor > len {
            self.cursor = len;
        }

        match ks.key.as_str() {
            "left" => {
                if ks.modifiers.shift {
                    if self.selection_anchor.is_none() {
                        self.selection_anchor = Some(self.cursor);
                    }
                    self.cursor = self.cursor.saturating_sub(1);
                } else if let Some((s, _)) = self.selection_range() {
                    self.cursor = s;
                    self.selection_anchor = None;
                } else {
                    self.cursor = self.cursor.saturating_sub(1);
                    self.selection_anchor = None;
                }
                cx.notify();
                cx.stop_propagation();
            }
            "right" => {
                if ks.modifiers.shift {
                    if self.selection_anchor.is_none() {
                        self.selection_anchor = Some(self.cursor);
                    }
                    self.cursor = (self.cursor + 1).min(len);
                } else if let Some((_, e)) = self.selection_range() {
                    self.cursor = e;
                    self.selection_anchor = None;
                } else {
                    self.cursor = (self.cursor + 1).min(len);
                    self.selection_anchor = None;
                }
                cx.notify();
                cx.stop_propagation();
            }
            "home" => {
                if ks.modifiers.shift {
                    if self.selection_anchor.is_none() {
                        self.selection_anchor = Some(self.cursor);
                    }
                    self.cursor = 0;
                } else {
                    self.cursor = 0;
                    self.selection_anchor = None;
                }
                cx.notify();
                cx.stop_propagation();
            }
            "end" => {
                if ks.modifiers.shift {
                    if self.selection_anchor.is_none() {
                        self.selection_anchor = Some(self.cursor);
                    }
                    self.cursor = len;
                } else {
                    self.cursor = len;
                    self.selection_anchor = None;
                }
                cx.notify();
                cx.stop_propagation();
            }
            "backspace" => {
                if !self.delete_selection() && self.cursor > 0 {
                    let sb = Self::char_to_byte(&self.value, self.cursor - 1);
                    let eb = Self::char_to_byte(&self.value, self.cursor);
                    self.value.replace_range(sb..eb, "");
                    self.cursor -= 1;
                }
                cx.notify();
                cx.stop_propagation();
            }
            "delete" => {
                if !self.delete_selection() && self.cursor < len {
                    let sb = Self::char_to_byte(&self.value, self.cursor);
                    let eb = Self::char_to_byte(&self.value, self.cursor + 1);
                    self.value.replace_range(sb..eb, "");
                }
                cx.notify();
                cx.stop_propagation();
            }
            "escape" | "tab" | "enter" => {}
            _ => {
                // Printable characters and IME composition flow through EntityInputHandler
                // via GPUI's native WM_CHAR / WM_IME_COMPOSITION pipeline.
            }
        }
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let start = self.utf16_to_char(range_utf16.start);
        let end = self.utf16_to_char(range_utf16.end);
        let sb = Self::char_to_byte(&self.value, start);
        let eb = Self::char_to_byte(&self.value, end);
        adjusted_range.replace(self.char_to_utf16(start)..self.char_to_utf16(end));
        Some(self.value[sb..eb].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let (start, end, reversed) = if let Some((s, e)) = self.selection_range() {
            (s, e, self.selection_anchor.is_some_and(|a| a > self.cursor))
        } else {
            (self.cursor, self.cursor, false)
        };
        Some(UTF16Selection {
            range: self.char_to_utf16(start)..self.char_to_utf16(end),
            reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| self.char_to_utf16(r.start)..self.char_to_utf16(r.end))
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cleaned = text.replace(['\r', '\n'], "");
        let target_range = if let Some(r) = range_utf16 {
            Some(self.utf16_to_char(r.start)..self.utf16_to_char(r.end))
        } else if let Some(mr) = self.marked_range.take() {
            Some(mr)
        } else {
            self.selection_range().map(|(s, e)| s..e)
        };
        self.marked_range = None;

        let insert_at = if let Some(r) = target_range {
            let s = r.start.min(self.char_len());
            let e = r.end.min(self.char_len());
            let sb = Self::char_to_byte(&self.value, s);
            let eb = Self::char_to_byte(&self.value, e);
            self.value.replace_range(sb..eb, &cleaned);
            s
        } else {
            let s = self.cursor.min(self.char_len());
            let b = Self::char_to_byte(&self.value, s);
            self.value.insert_str(b, &cleaned);
            s
        };
        self.cursor = insert_at + cleaned.chars().count();
        self.selection_anchor = None;
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target_range = if let Some(r) = range_utf16 {
            Some(self.utf16_to_char(r.start)..self.utf16_to_char(r.end))
        } else if let Some(mr) = self.marked_range.clone() {
            Some(mr)
        } else {
            self.selection_range().map(|(s, e)| s..e)
        };

        let insert_at = if let Some(r) = target_range {
            let s = r.start.min(self.char_len());
            let e = r.end.min(self.char_len());
            let sb = Self::char_to_byte(&self.value, s);
            let eb = Self::char_to_byte(&self.value, e);
            self.value.replace_range(sb..eb, new_text);
            s
        } else {
            let s = self.cursor.min(self.char_len());
            let b = Self::char_to_byte(&self.value, s);
            self.value.insert_str(b, new_text);
            s
        };

        let new_chars = new_text.chars().count();
        if new_chars > 0 {
            self.marked_range = Some(insert_at..insert_at + new_chars);
        } else {
            self.marked_range = None;
        }
        if let Some(sel_u16) = new_selected_range_utf16 {
            let rel_u16_end = sel_u16.end;
            let mut u16_acc = 0usize;
            let mut rel_chars = 0usize;
            for c in new_text.chars() {
                if u16_acc >= rel_u16_end {
                    break;
                }
                u16_acc += c.len_utf16();
                rel_chars += 1;
            }
            self.cursor = insert_at + rel_chars;
        } else {
            self.cursor = insert_at + new_chars;
        }
        self.selection_anchor = None;
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let start_char = self.utf16_to_char(range_utf16.start);
        let x_f32: f32 = if let Some(ref sh) = self.last_shaped {
            let sb = Self::char_to_byte(&self.last_display, start_char);
            sh.x_for_index(sb).into()
        } else {
            0.0
        };
        let left = (x_f32 - self.scroll_x).max(0.0);
        Some(Bounds::new(
            point(element_bounds.left() + px(left), element_bounds.top()),
            size(px(2.0), element_bounds.size.height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        pt: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let ch_idx = self.index_for_mouse_x(pt.x);
        Some(self.char_to_utf16(ch_idx))
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);
        let len = self.char_len();
        if self.cursor > len {
            self.cursor = len;
        }
        if let Some(anchor) = self.selection_anchor {
            if anchor > len {
                self.selection_anchor = Some(len);
            }
        }

        if focused && !self.was_focused {
            self.was_focused = true;
            if self.select_all_on_focus && len > 0 {
                self.selection_anchor = Some(0);
                self.cursor = len;
            }
        } else if !focused {
            self.was_focused = false;
            self.dragging = false;
        }

        let is_empty = self.value.is_empty();
        let sel = self.selection_range();
        let show_caret = focused && sel.is_none();

        let display_text: String = if is_empty {
            self.placeholder.to_string()
        } else if self.password {
            "•".repeat(len)
        } else {
            self.value.clone()
        };

        // Shape the entire line once using GPUI's native text system
        let font = window.text_style().font();
        let font_size = px(12.0);
        let line_height = px(18.0);
        let itheme = current_input_theme();
        let normal_color = if is_empty {
            rgb_hsla(itheme.placeholder)
        } else {
            rgb_hsla(itheme.text)
        };
        let selected_color = rgb_hsla(itheme.sel_text);

        let mut runs: Vec<TextRun> = Vec::new();
        if !display_text.is_empty() {
            if !is_empty {
                if let Some((s, e)) = sel {
                    let sb = Self::char_to_byte(&display_text, s);
                    let eb = Self::char_to_byte(&display_text, e);
                    if sb > 0 {
                        runs.push(TextRun {
                            len: sb,
                            font: font.clone(),
                            color: normal_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        });
                    }
                    if eb > sb {
                        runs.push(TextRun {
                            len: eb - sb,
                            font: font.clone(),
                            color: selected_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        });
                    }
                    if eb < display_text.len() {
                        runs.push(TextRun {
                            len: display_text.len() - eb,
                            font: font.clone(),
                            color: normal_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        });
                    }
                } else {
                    runs.push(TextRun {
                        len: display_text.len(),
                        font: font.clone(),
                        color: normal_color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    });
                }
            } else {
                runs.push(TextRun {
                    len: display_text.len(),
                    font: font.clone(),
                    color: normal_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }
        }

        let viewport_w: f32 = (*self.text_bounds.borrow()).size.width.into();

        // ── Soft-wrap multi-line editing mode (e.g. long SFTP inline rename) ──
        if self.soft_wrap && !is_empty {
            let wrap_w = if viewport_w > 24.0 {
                (viewport_w - 2.0).max(24.0)
            } else {
                220.0
            };
            let wrap_line_h = px(17.0);
            let mut wrapped: Vec<(usize, usize, String, ShapedLine)> = Vec::new();
            let total_chars = display_text.chars().count();
            let mut start_c = 0usize;
            while start_c < total_chars {
                let start_b = Self::char_to_byte(&display_text, start_c);
                let rest = &display_text[start_b..];
                let probe_run = [TextRun {
                    len: rest.len(),
                    font: font.clone(),
                    color: normal_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }];
                let probe = window.text_system().shape_line(
                    SharedString::from(rest.to_string()),
                    font_size,
                    &probe_run,
                    None,
                );
                let probe_w: f32 = probe.width.into();
                let mut take_c = if probe_w <= wrap_w {
                    total_chars - start_c
                } else {
                    let b_idx = probe.closest_index_for_x(px(wrap_w));
                    let mut c = Self::byte_to_char(rest, b_idx);
                    if c > 0 {
                        let sub_b = Self::char_to_byte(rest, c);
                        let sub_w: f32 = probe.x_for_index(sub_b).into();
                        if sub_w > wrap_w && c > 1 {
                            c -= 1;
                        }
                    }
                    c.max(1)
                };
                if start_c + take_c > total_chars {
                    take_c = total_chars - start_c;
                }
                let end_c = start_c + take_c;
                let end_b = Self::char_to_byte(&display_text, end_c);
                let slice = display_text[start_b..end_b].to_string();

                let mut line_runs = Vec::new();
                if let Some((ss, se)) = sel {
                    let ov_s = ss.max(start_c).min(end_c) - start_c;
                    let ov_e = se.max(start_c).min(end_c) - start_c;
                    if ov_e > ov_s {
                        let sb = Self::char_to_byte(&slice, ov_s);
                        let eb = Self::char_to_byte(&slice, ov_e);
                        if sb > 0 {
                            line_runs.push(TextRun {
                                len: sb,
                                font: font.clone(),
                                color: normal_color,
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            });
                        }
                        line_runs.push(TextRun {
                            len: eb - sb,
                            font: font.clone(),
                            color: selected_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        });
                        if eb < slice.len() {
                            line_runs.push(TextRun {
                                len: slice.len() - eb,
                                font: font.clone(),
                                color: normal_color,
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            });
                        }
                    } else {
                        line_runs.push(TextRun {
                            len: slice.len(),
                            font: font.clone(),
                            color: normal_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        });
                    }
                } else {
                    line_runs.push(TextRun {
                        len: slice.len(),
                        font: font.clone(),
                        color: normal_color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    });
                }

                let sh = window.text_system().shape_line(
                    SharedString::from(slice.clone()),
                    font_size,
                    &line_runs,
                    None,
                );
                wrapped.push((start_c, end_c, slice, sh));
                start_c = end_c;
            }

            let num_lines = wrapped.len().max(1);
            let mut caret_row = num_lines - 1;
            let mut caret_x_wrap = 0.0f32;
            for (ri, (sc, ec, ltxt, sh)) in wrapped.iter().enumerate() {
                if self.cursor >= *sc && (self.cursor < *ec || (self.cursor == *ec && ri + 1 == num_lines)) {
                    caret_row = ri;
                    let cb = Self::char_to_byte(ltxt, self.cursor - *sc);
                    caret_x_wrap = sh.x_for_index(cb).into();
                    break;
                }
            }

            let mut sel_quads: Vec<(usize, f32, f32)> = Vec::new();
            if let Some((ss, se)) = sel {
                for (ri, (sc, ec, ltxt, sh)) in wrapped.iter().enumerate() {
                    let ov_s = ss.max(*sc).min(*ec) - *sc;
                    let ov_e = se.max(*sc).min(*ec) - *sc;
                    if ov_e > ov_s {
                        let sb = Self::char_to_byte(ltxt, ov_s);
                        let eb = Self::char_to_byte(ltxt, ov_e);
                        let x0: f32 = sh.x_for_index(sb).into();
                        let x1: f32 = sh.x_for_index(eb).into();
                        sel_quads.push((ri, x0, x1));
                    }
                }
            }

            self.last_wrapped_lines = wrapped.clone();
            self.last_shaped = None;
            self.last_display = display_text;

            let bounds_cell = self.text_bounds.clone();
            let is_dragging = self.dragging;
            let entity = cx.entity().clone();
            let focus_handle_for_ime = self.focus_handle.clone();
            let box_h = (num_lines as f32 * 17.0 + 6.0).max(self.compact_height.unwrap_or(22.0));
            let box_px = if self.compact_height.is_some() { 4.0 } else { 8.0 };

            let wrap_canvas = canvas(
                move |bounds, _window, _cx| {
                    *bounds_cell.borrow_mut() = bounds;
                    bounds
                },
                move |bounds, _, window: &mut Window, cx: &mut App| {
                    window.handle_input(
                        &focus_handle_for_ime,
                        ElementInputHandler::new(bounds, entity.clone()),
                        cx,
                    );
                    let top_pad = px(2.0);
                    for (ri, x0, x1) in &sel_quads {
                        if *x1 > *x0 {
                            let y = bounds.top() + top_pad + px(*ri as f32 * 17.0);
                            let sel_bounds = Bounds::new(
                                point(bounds.left() + px(*x0), y),
                                size(px(*x1 - *x0), wrap_line_h),
                            );
                            window.paint_quad(fill(sel_bounds, rgb_hsla(current_input_theme().sel_bg)));
                        }
                    }
                    for (ri, (_, _, _, sh)) in wrapped.iter().enumerate() {
                        let y = bounds.top() + top_pad + px(ri as f32 * 17.0);
                        let _ = sh.paint(
                            point(bounds.left(), y),
                            wrap_line_h,
                            gpui::TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    }
                    if is_dragging {
                        let entity_move = entity.clone();
                        window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _window, cx| {
                            if phase == DispatchPhase::Bubble {
                                entity_move.update(cx, |this, cx| {
                                    if this.dragging {
                                        if ev.pressed_button == Some(MouseButton::Left) {
                                            let idx = this.index_for_mouse(ev.position);
                                            if this.cursor != idx {
                                                this.cursor = idx;
                                                cx.notify();
                                            }
                                        } else {
                                            this.dragging = false;
                                            if this.selection_anchor == Some(this.cursor) {
                                                this.selection_anchor = None;
                                            }
                                            cx.notify();
                                        }
                                    }
                                });
                            }
                        });
                        let entity_up = entity.clone();
                        window.on_mouse_event(move |ev: &MouseUpEvent, phase, _window, cx| {
                            if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                                entity_up.update(cx, |this, cx| {
                                    if this.dragging {
                                        this.dragging = false;
                                        if this.selection_anchor == Some(this.cursor) {
                                            this.selection_anchor = None;
                                        }
                                        cx.notify();
                                    }
                                });
                            }
                        });
                    }
                },
            )
            .size_full();

            let mut inner = div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_hidden()
                .child(wrap_canvas);

            let itheme = current_input_theme();
            let caret_rgba = (itheme.accent << 8) | 0xff;
            if show_caret {
                inner = inner.child(
                    div()
                        .absolute()
                        .left(px(caret_x_wrap))
                        .top(px(3.5 + caret_row as f32 * 17.0))
                        .w(px(1.5))
                        .h(px(14.0))
                        .with_animation(
                            "text-input-caret-blink",
                            Animation::new(Duration::from_millis(1000)).repeat(),
                            move |el, delta| {
                                el.bg(if delta < 0.5 {
                                    rgba(caret_rgba)
                                } else {
                                    rgba(0x00000000)
                                })
                            },
                        ),
                );
            }

            return div()
                .h(px(box_h))
                .w_full()
                .px(px(box_px))
                .rounded(px(4.0))
                .flex()
                .items_start()
                .overflow_hidden()
                .cursor_text()
                .border_1()
                .border_color(if focused { rgb(itheme.accent) } else { rgb(itheme.border) })
                .bg(rgb(itheme.bg))
                .text_xs()
                .track_focus(&self.focus_handle)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        let was_focused = this.focus_handle.is_focused(window);
                        this.focus_handle.focus(window, cx);
                        if ev.click_count >= 2 {
                            this.was_focused = true;
                            this.select_all(cx);
                            return;
                        }
                        if !was_focused && this.select_all_on_focus && !this.value.is_empty() {
                            this.was_focused = true;
                            this.select_all(cx);
                            return;
                        }
                        this.was_focused = true;
                        let idx = this.index_for_mouse(ev.position);
                        if ev.modifiers.shift {
                            if this.selection_anchor.is_none() {
                                this.selection_anchor = Some(this.cursor);
                            }
                            this.cursor = idx;
                        } else {
                            this.cursor = idx;
                            this.selection_anchor = Some(idx);
                            this.dragging = true;
                        }
                        cx.notify();
                    }),
                )
                .on_key_down(cx.listener(Self::on_key_down))
                .child(inner);
        }
        self.last_wrapped_lines.clear();

        let shaped: Option<ShapedLine> = if display_text.is_empty() {
            None
        } else {
            Some(window.text_system().shape_line(
                SharedString::from(display_text.clone()),
                font_size,
                &runs,
                None,
            ))
        };

        let cursor_x_f32: f32 = if is_empty {
            0.0
        } else if let Some(ref sh) = shaped {
            let cb = Self::char_to_byte(&display_text, self.cursor);
            sh.x_for_index(cb).into()
        } else {
            0.0
        };

        // Keep caret inside the visible viewport horizontally
        if viewport_w > 4.0 {
            let total_w: f32 = shaped
                .as_ref()
                .map(|sh| -> f32 { sh.width.into() })
                .unwrap_or(0.0);
            if total_w <= viewport_w {
                self.scroll_x = 0.0;
            } else {
                if cursor_x_f32 < self.scroll_x {
                    self.scroll_x = cursor_x_f32;
                } else if cursor_x_f32 > self.scroll_x + viewport_w - 2.0 {
                    self.scroll_x = cursor_x_f32 - viewport_w + 2.0;
                }
                let max_scroll = (total_w - viewport_w + 4.0).max(0.0);
                self.scroll_x = self.scroll_x.clamp(0.0, max_scroll);
            }
        }

        let sel_rect_x: Option<(f32, f32)> = if !is_empty {
            if let (Some((s, e)), Some(sh)) = (sel, &shaped) {
                let sb = Self::char_to_byte(&display_text, s);
                let eb = Self::char_to_byte(&display_text, e);
                let x0: f32 = sh.x_for_index(sb).into();
                let x1: f32 = sh.x_for_index(eb).into();
                Some((x0, x1))
            } else {
                None
            }
        } else {
            None
        };

        self.last_shaped = shaped.clone();
        self.last_display = if is_empty {
            String::new()
        } else {
            display_text
        };

        let scroll_x = self.scroll_x;
        let bounds_cell = self.text_bounds.clone();
        let is_dragging = self.dragging;
        let entity = cx.entity().clone();
        let focus_handle_for_ime = self.focus_handle.clone();
        let caret_left = (cursor_x_f32 - scroll_x).max(0.0);

        let text_canvas = canvas(
            move |bounds, _window, _cx| {
                *bounds_cell.borrow_mut() = bounds;
                bounds
            },
            move |bounds, _, window: &mut Window, cx: &mut App| {
                window.handle_input(
                    &focus_handle_for_ime,
                    ElementInputHandler::new(bounds, entity.clone()),
                    cx,
                );
                let y_offset = ((bounds.size.height - line_height) * 0.5).max(px(0.0));
                let text_top = bounds.top() + y_offset;

                // Selection highlight background
                if let Some((x0, x1)) = sel_rect_x {
                    let left = (x0 - scroll_x).max(0.0);
                    let right = (x1 - scroll_x).min(bounds.size.width.into());
                    if right > left {
                        let sel_bounds = Bounds::new(
                            point(bounds.left() + px(left), text_top),
                            size(px(right - left), line_height),
                        );
                        window.paint_quad(fill(sel_bounds, rgb_hsla(current_input_theme().sel_bg)));
                    }
                }

                // Paint the entire shaped line in one pass
                if let Some(ref sh) = shaped {
                    let _ = sh.paint(
                        point(bounds.left() - px(scroll_x), text_top),
                        line_height,
                        gpui::TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }

                // Register window-wide drag listeners while dragging so moving outside
                // the left/right edges smoothly selects to index 0 or len and mouse-up always ends drag
                if is_dragging {
                    let entity_move = entity.clone();
                    window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble {
                            entity_move.update(cx, |this, cx| {
                                if this.dragging {
                                    if ev.pressed_button == Some(MouseButton::Left) {
                                        let idx = this.index_for_mouse_x(ev.position.x);
                                        if this.cursor != idx {
                                            this.cursor = idx;
                                            cx.notify();
                                        }
                                    } else {
                                        this.dragging = false;
                                        if this.selection_anchor == Some(this.cursor) {
                                            this.selection_anchor = None;
                                        }
                                        cx.notify();
                                    }
                                }
                            });
                        }
                    });
                    let entity_up = entity.clone();
                    window.on_mouse_event(move |ev: &MouseUpEvent, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                            entity_up.update(cx, |this, cx| {
                                if this.dragging {
                                    this.dragging = false;
                                    if this.selection_anchor == Some(this.cursor) {
                                        this.selection_anchor = None;
                                    }
                                    cx.notify();
                                }
                            });
                        }
                    });
                }
            },
        )
        .size_full();

        let mut inner = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .child(text_canvas);

        let box_h = self.compact_height.unwrap_or(30.0);
        let box_px = if self.compact_height.is_some() { 4.0 } else { 8.0 };
        let caret_top = ((box_h - 14.0) * 0.5).max(1.0);

        let itheme = current_input_theme();
        let caret_rgba = (itheme.accent << 8) | 0xff;
        if show_caret {
            inner = inner.child(
                div()
                    .absolute()
                    .left(px(caret_left))
                    .top(px(caret_top))
                    .w(px(1.5))
                    .h(px(14.0))
                    .with_animation(
                        "text-input-caret-blink",
                        Animation::new(Duration::from_millis(1000)).repeat(),
                        move |el, delta| {
                            el.bg(if delta < 0.5 {
                                rgba(caret_rgba)
                            } else {
                                rgba(0x00000000)
                            })
                        },
                    ),
            );
        }

        div()
            .h(px(box_h))
            .w_full()
            .px(px(box_px))
            .rounded(px(if self.compact_height.is_some() { 4.0 } else { 5.0 }))
            .flex()
            .items_center()
            .overflow_hidden()
            .cursor_text()
            .border_1()
            .border_color(if focused { rgb(itheme.accent) } else { rgb(itheme.border) })
            .bg(rgb(itheme.bg))
            .text_xs()
            .track_focus(&self.focus_handle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    let was_focused = this.focus_handle.is_focused(window);
                    this.focus_handle.focus(window, cx);
                    if ev.click_count >= 2 {
                        this.was_focused = true;
                        this.select_all(cx);
                        return;
                    }
                    if !was_focused && this.select_all_on_focus && !this.value.is_empty() {
                        this.was_focused = true;
                        this.select_all(cx);
                        return;
                    }
                    this.was_focused = true;
                    let idx = this.index_for_mouse_x(ev.position.x);
                    if ev.modifiers.shift {
                        if this.selection_anchor.is_none() {
                            this.selection_anchor = Some(this.cursor);
                        }
                        this.cursor = idx;
                    } else {
                        this.cursor = idx;
                        this.selection_anchor = Some(idx);
                    }
                    this.dragging = true;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _window, cx| {
                if this.dragging {
                    if ev.pressed_button == Some(MouseButton::Left) {
                        let idx = this.index_for_mouse_x(ev.position.x);
                        if this.cursor != idx {
                            this.cursor = idx;
                            cx.notify();
                        }
                    } else {
                        this.dragging = false;
                        if this.selection_anchor == Some(this.cursor) {
                            this.selection_anchor = None;
                        }
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _window, cx| {
                    if this.dragging {
                        this.dragging = false;
                        if this.selection_anchor == Some(this.cursor) {
                            this.selection_anchor = None;
                        }
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .child(inner)
    }
}
