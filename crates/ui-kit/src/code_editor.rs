//! 多行代码编辑器组件（EditPlus 风格）：支持行号槽、IME 中文输入法、全选/复制/剪切、点击定位列、大文件虚拟滚动、自动缩进、撤销与滚动条。

use crate::scrollbar::render_v_scrollbar;
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Bounds, Context, ElementInputHandler, EntityInputHandler, FocusHandle, Focusable,
    FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, ScrollHandle, StatefulInteractiveElement, Styled,
    UTF16Selection, Window, canvas, div, point, px, rgb, rgba, size,
};
use airtermis_core::AppTheme;
use std::sync::{Arc, Mutex};

fn default_editor_mono_font() -> &'static str {
    if cfg!(windows) {
        "Consolas"
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "DejaVu Sans Mono"
    }
}

/// EditPlus 风格多行代码编辑器状态实体。
pub struct CodeEditor {
    lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
    all_selected: bool,
    ime_marked: Option<String>,
    editor_bounds: Arc<Mutex<Bounds<Pixels>>>,
    modified: bool,
    font_size: f32,
    show_line_numbers: bool,
    word_wrap: bool,
    theme: AppTheme,
    undo_stack: Vec<(Vec<String>, usize, usize)>,
    focus_handle: FocusHandle,
    scroll_handle: ScrollHandle,
}

impl CodeEditor {
    /// 创建多行代码编辑器并加载初始文本内容。
    ///
    /// # 参数
    /// - `initial` (`&str`)
    /// - `theme` (`AppTheme`)
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `Self`
    pub fn new(initial: &str, theme: AppTheme, cx: &mut Context<Self>) -> Self {
        let lines = split_lines(initial);
        Self {
            lines,
            cursor_row: 0,
            cursor_col: 0,
            all_selected: false,
            ime_marked: None,
            editor_bounds: Arc::new(Mutex::new(Bounds::default())),
            modified: false,
            font_size: 13.0,
            show_line_numbers: true,
            word_wrap: false,
            theme,
            undo_stack: Vec::new(),
            focus_handle: cx.focus_handle(),
            scroll_handle: ScrollHandle::new(),
        }
    }

    /// 更新编辑器渲染主题。
    ///
    /// # 参数
    /// - `theme` (`AppTheme`)
    pub fn set_theme(&mut self, theme: AppTheme) {
        self.theme = theme;
    }

    /// 获取焦点句柄。
    ///
    /// # 返回
    /// - `&FocusHandle`
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    /// 导出编辑器当前文本内容（使用指定的行尾符）。
    ///
    /// # 参数
    /// - `crlf` (`bool`)
    ///
    /// # 返回
    /// - `String`
    pub fn value_with_line_ending(&self, crlf: bool) -> String {
        let sep = if crlf { "\r\n" } else { "\n" };
        self.lines.join(sep)
    }

    /// 导出编辑器当前文本内容（LF 换行）。
    ///
    /// # 返回
    /// - `String`
    pub fn value(&self) -> String {
        self.lines.join("\n")
    }

    /// 替换全部内容（记录撤销快照并标记为已修改）。
    ///
    /// # 参数
    /// - `text` (`&str`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn set_value(&mut self, text: &str, cx: &mut Context<Self>) {
        self.push_undo();
        self.all_selected = false;
        self.ime_marked = None;
        self.lines = split_lines(text);
        self.cursor_row = self.cursor_row.min(self.lines.len().saturating_sub(1));
        self.cursor_col = self
            .cursor_col
            .min(self.lines[self.cursor_row].chars().count());
        self.modified = true;
        cx.notify();
    }

    /// 返回当前光标位置（1-based 行、列）。
    ///
    /// # 返回
    /// - `(usize, usize)`
    pub fn cursor_pos(&self) -> (usize, usize) {
        (self.cursor_row + 1, self.cursor_col + 1)
    }

    /// 返回总行数。
    ///
    /// # 返回
    /// - `usize`
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// 返回当前文本总字节数。
    ///
    /// # 返回
    /// - `usize`
    pub fn byte_len(&self) -> usize {
        self.lines.iter().map(|l| l.len()).sum::<usize>() + self.lines.len().saturating_sub(1)
    }

    /// 是否存在未保存的修改。
    ///
    /// # 返回
    /// - `bool`
    pub fn is_modified(&self) -> bool {
        self.modified
    }

    /// 标记当前内容已保存。
    ///
    /// # 参数
    /// - `cx` (`&mut Context<Self>`)
    pub fn mark_saved(&mut self, cx: &mut Context<Self>) {
        self.modified = false;
        cx.notify();
    }

    /// 获取当前字号。
    ///
    /// # 返回
    /// - `f32`
    pub fn font_size(&self) -> f32 {
        self.font_size
    }

    /// 调整字号（限制在 10..=24）。
    ///
    /// # 参数
    /// - `delta` (`f32`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn adjust_font_size(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.font_size = (self.font_size + delta).clamp(10.0, 24.0);
        cx.notify();
    }

    /// 是否显示行号。
    ///
    /// # 返回
    /// - `bool`
    pub fn show_line_numbers(&self) -> bool {
        self.show_line_numbers
    }

    /// 切换行号显示。
    ///
    /// # 参数
    /// - `cx` (`&mut Context<Self>`)
    pub fn toggle_line_numbers(&mut self, cx: &mut Context<Self>) {
        self.show_line_numbers = !self.show_line_numbers;
        cx.notify();
    }

    /// 是否启用自动换行。
    ///
    /// # 返回
    /// - `bool`
    pub fn word_wrap(&self) -> bool {
        self.word_wrap
    }

    /// 切换自动换行。
    ///
    /// # 参数
    /// - `cx` (`&mut Context<Self>`)
    pub fn toggle_word_wrap(&mut self, cx: &mut Context<Self>) {
        self.word_wrap = !self.word_wrap;
        cx.notify();
    }

    /// 撤销上一步编辑。
    ///
    /// # 参数
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `bool`
    pub fn undo(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some((prev_lines, r, c)) = self.undo_stack.pop() {
            self.lines = prev_lines;
            self.cursor_row = r.min(self.lines.len().saturating_sub(1));
            self.cursor_col = c.min(self.lines[self.cursor_row].chars().count());
            self.modified = true;
            cx.notify();
            true
        } else {
            false
        }
    }

    /// 清除所有行的行尾空白字符。
    ///
    /// # 参数
    /// - `cx` (`&mut Context<Self>`)
    pub fn trim_trailing_whitespace(&mut self, cx: &mut Context<Self>) {
        self.push_undo();
        for line in &mut self.lines {
            let trimmed = line.trim_end_matches([' ', '\t']).to_string();
            *line = trimmed;
        }
        self.cursor_col = self
            .cursor_col
            .min(self.lines[self.cursor_row].chars().count());
        self.modified = true;
        cx.notify();
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= 40 {
            self.undo_stack.remove(0);
        }
        self.undo_stack
            .push((self.lines.clone(), self.cursor_row, self.cursor_col));
    }

    fn insert_text(&mut self, raw: &str) {
        let clean = raw.replace("\r\n", "\n").replace('\r', "\n").replace('\0', "");
        if clean.is_empty() {
            return;
        }
        self.push_undo();
        if self.all_selected {
            self.all_selected = false;
            self.lines = split_lines(&clean);
            self.cursor_row = self.lines.len().saturating_sub(1);
            self.cursor_col = self.lines[self.cursor_row].chars().count();
            self.modified = true;
            return;
        }
        let line = &self.lines[self.cursor_row];
        let byte_idx = char_to_byte(line, self.cursor_col);
        let prefix = line[..byte_idx].to_string();
        let suffix = line[byte_idx..].to_string();

        let parts: Vec<&str> = clean.split('\n').collect();
        if parts.len() == 1 {
            self.lines[self.cursor_row] = format!("{prefix}{}{suffix}", parts[0]);
            self.cursor_col += parts[0].chars().count();
        } else {
            self.lines[self.cursor_row] = format!("{prefix}{}", parts[0]);
            let last_idx = parts.len() - 1;
            for (i, mid) in parts[1..last_idx].iter().enumerate() {
                self.lines.insert(self.cursor_row + 1 + i, (*mid).to_string());
            }
            let tail = format!("{}{suffix}", parts[last_idx]);
            self.lines.insert(self.cursor_row + last_idx, tail);
            self.cursor_row += last_idx;
            self.cursor_col = parts[last_idx].chars().count();
        }
        self.modified = true;
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control || ks.modifiers.platform;

        if ctrl {
            match ks.key.as_str() {
                "z" | "Z" => {
                    self.all_selected = false;
                    self.undo(cx);
                    cx.stop_propagation();
                    return;
                }
                "c" | "C" => {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let text = if self.all_selected {
                            self.value()
                        } else {
                            self.lines[self.cursor_row].clone()
                        };
                        let _ = cb.set_text(text);
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" | "X" => {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        if self.all_selected {
                            let _ = cb.set_text(self.value());
                            self.push_undo();
                            self.lines = vec![String::new()];
                            self.cursor_row = 0;
                            self.cursor_col = 0;
                            self.all_selected = false;
                            self.modified = true;
                        } else {
                            let _ = cb.set_text(self.lines[self.cursor_row].clone());
                            self.push_undo();
                            if self.lines.len() > 1 {
                                self.lines.remove(self.cursor_row);
                                self.cursor_row =
                                    self.cursor_row.min(self.lines.len().saturating_sub(1));
                            } else {
                                self.lines[0].clear();
                            }
                            self.cursor_col = self
                                .cursor_col
                                .min(self.lines[self.cursor_row].chars().count());
                            self.modified = true;
                        }
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "v" | "V" => {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        if let Ok(text) = cb.get_text() {
                            self.insert_text(&text);
                            cx.notify();
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                "a" | "A" => {
                    self.all_selected = true;
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
        }

        if self.all_selected && matches!(ks.key.as_str(), "backspace" | "delete") {
            self.push_undo();
            self.all_selected = false;
            self.lines = vec![String::new()];
            self.cursor_row = 0;
            self.cursor_col = 0;
            self.modified = true;
            cx.stop_propagation();
            cx.notify();
            return;
        }

        if matches!(
            ks.key.as_str(),
            "left" | "right" | "up" | "down" | "home" | "end" | "pageup" | "pagedown"
        ) {
            self.all_selected = false;
        }

        match ks.key.as_str() {
            "enter" => {
                self.push_undo();
                let line = &self.lines[self.cursor_row];
                let byte_idx = char_to_byte(line, self.cursor_col);
                let indent: String = line
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .collect();
                let left = line[..byte_idx].to_string();
                let right = line[byte_idx..].to_string();
                self.lines[self.cursor_row] = left;
                self.cursor_row += 1;
                self.cursor_col = indent.chars().count();
                self.lines
                    .insert(self.cursor_row, format!("{indent}{right}"));
                self.modified = true;
                cx.stop_propagation();
                cx.notify();
            }
            "tab" => {
                self.insert_text("  ");
                cx.stop_propagation();
                cx.notify();
            }
            "backspace" => {
                if self.cursor_col > 0 {
                    self.push_undo();
                    let line = &mut self.lines[self.cursor_row];
                    let start = char_to_byte(line, self.cursor_col - 1);
                    let end = char_to_byte(line, self.cursor_col);
                    line.replace_range(start..end, "");
                    self.cursor_col -= 1;
                    self.modified = true;
                } else if self.cursor_row > 0 {
                    self.push_undo();
                    let cur = self.lines.remove(self.cursor_row);
                    self.cursor_row -= 1;
                    self.cursor_col = self.lines[self.cursor_row].chars().count();
                    self.lines[self.cursor_row].push_str(&cur);
                    self.modified = true;
                }
                cx.stop_propagation();
                cx.notify();
            }
            "delete" => {
                let len = self.lines[self.cursor_row].chars().count();
                if self.cursor_col < len {
                    self.push_undo();
                    let line = &mut self.lines[self.cursor_row];
                    let start = char_to_byte(line, self.cursor_col);
                    let end = char_to_byte(line, self.cursor_col + 1);
                    line.replace_range(start..end, "");
                    self.modified = true;
                } else if self.cursor_row + 1 < self.lines.len() {
                    self.push_undo();
                    let next = self.lines.remove(self.cursor_row + 1);
                    self.lines[self.cursor_row].push_str(&next);
                    self.modified = true;
                }
                cx.stop_propagation();
                cx.notify();
            }
            "left" => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                } else if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.cursor_col = self.lines[self.cursor_row].chars().count();
                }
                cx.stop_propagation();
                cx.notify();
            }
            "right" => {
                let len = self.lines[self.cursor_row].chars().count();
                if self.cursor_col < len {
                    self.cursor_col += 1;
                } else if self.cursor_row + 1 < self.lines.len() {
                    self.cursor_row += 1;
                    self.cursor_col = 0;
                }
                cx.stop_propagation();
                cx.notify();
            }
            "up" => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.cursor_col = self
                        .cursor_col
                        .min(self.lines[self.cursor_row].chars().count());
                }
                cx.stop_propagation();
                cx.notify();
            }
            "down" => {
                if self.cursor_row + 1 < self.lines.len() {
                    self.cursor_row += 1;
                    self.cursor_col = self
                        .cursor_col
                        .min(self.lines[self.cursor_row].chars().count());
                }
                cx.stop_propagation();
                cx.notify();
            }
            "home" => {
                self.cursor_col = 0;
                cx.stop_propagation();
                cx.notify();
            }
            "end" => {
                self.cursor_col = self.lines[self.cursor_row].chars().count();
                cx.stop_propagation();
                cx.notify();
            }
            "pageup" => {
                self.cursor_row = self.cursor_row.saturating_sub(20);
                self.cursor_col = self
                    .cursor_col
                    .min(self.lines[self.cursor_row].chars().count());
                cx.stop_propagation();
                cx.notify();
            }
            "pagedown" => {
                self.cursor_row = (self.cursor_row + 20).min(self.lines.len().saturating_sub(1));
                self.cursor_col = self
                    .cursor_col
                    .min(self.lines[self.cursor_row].chars().count());
                cx.stop_propagation();
                cx.notify();
            }
            "escape" => {}
            _ => {
                if let Some(ref key_char) = ks.key_char {
                    if !key_char.is_empty() && !key_char.chars().all(|c| c.is_control()) {
                        self.insert_text(key_char);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }
            }
        }
    }

    /// 按当前主题渲染 EditPlus 风格行号槽与多行编辑区。
    ///
    /// # 参数
    /// - `theme` (`&AppTheme`)
    /// - `window` (`&mut Window`)
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `gpui::Stateful<gpui::Div>`
    pub fn render_themed(
        &self,
        theme: &AppTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let focused = self.focus_handle.is_focused(window);
        let mono_font = default_editor_mono_font();
        let line_h = (self.font_size * 1.55).round().max(16.0);
        let total_lines = self.lines.len();
        let gutter_digits = total_lines.max(10).to_string().len();
        let gutter_w = (gutter_digits as f32 * 8.5 + 22.0).max(42.0);
        let active_bg = if theme.variant == airtermis_core::ThemeVariant::Dark {
            rgba(0xffffff0d)
        } else {
            rgba(0x0284c712)
        };
        let sel_bg = if theme.variant == airtermis_core::ThemeVariant::Dark {
            rgba(0x38bdf826)
        } else {
            rgba(0x0284c722)
        };
        let gutter_bg = theme.bg_sidebar;
        let show_ln = self.show_line_numbers;
        let wrap = self.word_wrap;
        let font_sz = self.font_size;
        let all_sel = self.all_selected;
        let ime_preview = self.ime_marked.clone();

        // 大文件（> 400 行且未开启自动换行）启用视口行虚拟化，避免上万行 DOM 造成按键延迟
        let (vis_start, vis_end) = if !wrap && total_lines > 400 {
            let scroll_y = (-f32::from(self.scroll_handle.offset().y)).max(0.0);
            let vp_h = {
                let h = f32::from(self.scroll_handle.bounds().size.height);
                if h > 40.0 { h } else { 900.0 }
            };
            let first = ((scroll_y / line_h).floor() as usize).saturating_sub(40);
            let count = ((vp_h / line_h).ceil() as usize) + 80;
            (first.min(total_lines), (first + count).min(total_lines))
        } else {
            (0, total_lines)
        };

        let mut rows = div().w_full().flex().flex_col();
        if vis_start > 0 {
            rows = rows.child(div().w_full().h(px(vis_start as f32 * line_h)));
        }

        for idx in vis_start..vis_end {
            let line = &self.lines[idx];
            let is_cur = idx == self.cursor_row;
            let row_content = if is_cur && focused {
                let byte_idx = char_to_byte(line, self.cursor_col);
                let left = line[..byte_idx].to_string();
                let right = line[byte_idx..].to_string();
                let mut r = div()
                    .flex_1()
                    .min_w_0()
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .font_family(mono_font)
                    .text_size(px(font_sz))
                    .text_color(rgb(theme.text_primary));
                if !wrap {
                    r = r.whitespace_nowrap();
                }
                r = r.child(left);
                if let Some(ref preedit) = ime_preview {
                    r = r.child(
                        div()
                            .border_b_1()
                            .border_color(rgb(theme.accent))
                            .text_color(rgb(theme.accent))
                            .child(preedit.clone()),
                    );
                }
                r.child(
                    div()
                        .w(px(1.5))
                        .h(px(font_sz + 3.0))
                        .bg(rgb(theme.accent)),
                )
                .child(right)
            } else {
                let mut r = div()
                    .flex_1()
                    .min_w_0()
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .font_family(mono_font)
                    .text_size(px(font_sz))
                    .text_color(rgb(theme.text_primary));
                if !wrap {
                    r = r.whitespace_nowrap();
                }
                r.child(if line.is_empty() {
                    " ".to_string()
                } else {
                    line.clone()
                })
            };

            let bounds_for_click = self.editor_bounds.clone();
            let text_left_offset = if show_ln { gutter_w + 10.0 } else { 10.0 };
            let est_char_w = (font_sz * 0.56).max(6.0);
            let mut row = div()
                .id(("code-ln", idx))
                .w_full()
                .min_h(px(line_h))
                .flex()
                .items_stretch()
                .cursor_text()
                .when(all_sel, |d| d.bg(sel_bg))
                .when(!all_sel && is_cur, |d| d.bg(active_bg))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.focus_handle.focus(window, cx);
                        this.all_selected = false;
                        this.cursor_row = idx.min(this.lines.len().saturating_sub(1));
                        let line_ref = &this.lines[this.cursor_row];
                        let line_chars = line_ref.chars().count();
                        let left_origin = bounds_for_click
                            .lock()
                            .ok()
                            .map(|b| f32::from(b.left()))
                            .unwrap_or(0.0);
                        let rel_x = (f32::from(ev.position.x) - left_origin - text_left_offset).max(0.0);
                        let mut target_cols = (rel_x / est_char_w).round() as usize;
                        let mut col_idx = 0usize;
                        for ch in line_ref.chars() {
                            let w = if ch.is_ascii() { 1usize } else { 2usize };
                            if target_cols < w / 2 + 1 && target_cols == 0 {
                                break;
                            }
                            if target_cols < w {
                                break;
                            }
                            target_cols -= w;
                            col_idx += 1;
                        }
                        this.cursor_col = col_idx.min(line_chars);
                        cx.notify();
                    }),
                );

            if show_ln {
                row = row.child(
                    div()
                        .w(px(gutter_w))
                        .flex_shrink_0()
                        .px(px(8.0))
                        .bg(rgb(gutter_bg))
                        .border_r_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .justify_end()
                        .font_family(mono_font)
                        .text_size(px((font_sz - 1.5).max(10.0)))
                        .text_color(rgb(if is_cur {
                            theme.accent
                        } else {
                            theme.text_muted
                        }))
                        .when(is_cur, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .child(format!("{}", idx + 1)),
                );
            }
            row = row.child(row_content);
            rows = rows.child(row);
        }

        if vis_end < total_lines {
            rows = rows.child(div().w_full().h(px((total_lines - vis_end) as f32 * line_h)));
        }

        let focus_ime = self.focus_handle.clone();
        let entity_ime = cx.entity().clone();
        let bounds_sink = self.editor_bounds.clone();

        div()
            .id("code-editor-root")
            .size_full()
            .relative()
            .bg(rgb(theme.bg_canvas))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, window, cx| {
                    this.focus_handle.focus(window, cx);
                    this.all_selected = false;
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    move |bounds, _window, _cx| {
                        if let Ok(mut g) = bounds_sink.lock() {
                            *g = bounds;
                        }
                        bounds
                    },
                    move |bounds, _, window: &mut Window, cx: &mut App| {
                        window.handle_input(
                            &focus_ime,
                            ElementInputHandler::new(bounds, entity_ime.clone()),
                            cx,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .id("code-editor-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll_handle)
                    .child(rows),
            )
            .children(render_v_scrollbar(&self.scroll_handle, theme))
    }
}

impl EntityInputHandler for CodeEditor {
    fn text_for_range(
        &mut self,
        range_utf16: std::ops::Range<usize>,
        adjusted_range: &mut Option<std::ops::Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let marked = self.ime_marked.as_deref().unwrap_or("");
        let u16_len = marked.encode_utf16().count();
        let s = range_utf16.start.min(u16_len);
        let e = range_utf16.end.min(u16_len);
        adjusted_range.replace(s..e);
        Some(marked.to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let u16_len = self
            .ime_marked
            .as_deref()
            .map(|s| s.encode_utf16().count())
            .unwrap_or(0);
        Some(UTF16Selection {
            range: u16_len..u16_len,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<std::ops::Range<usize>> {
        self.ime_marked
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| 0..s.encode_utf16().count())
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.ime_marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _range_utf16: Option<std::ops::Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked = None;
        if !text.is_empty() {
            self.insert_text(text);
        }
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range_utf16: Option<std::ops::Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<std::ops::Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked = if new_text.is_empty() {
            None
        } else {
            Some(new_text.to_string())
        };
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: std::ops::Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let line_h = (self.font_size * 1.55).round().max(16.0);
        let gutter_digits = self.lines.len().max(10).to_string().len();
        let gutter_w = if self.show_line_numbers {
            (gutter_digits as f32 * 8.5 + 22.0).max(42.0)
        } else {
            0.0
        };
        let scroll_y = f32::from(self.scroll_handle.offset().y);
        let x = element_bounds.left()
            + px(gutter_w + 10.0 + (self.cursor_col as f32 * self.font_size * 0.56));
        let y = element_bounds.top() + px(self.cursor_row as f32 * line_h + scroll_y);
        Some(Bounds::new(point(x, y), size(px(2.0), px(line_h))))
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(0)
    }
}

impl Focusable for CodeEditor {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CodeEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        self.render_themed(&theme, window, cx)
    }
}

fn split_lines(text: &str) -> Vec<String> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<String> = normalized.split('\n').map(|s| s.to_string()).collect();
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(s.len())
}
