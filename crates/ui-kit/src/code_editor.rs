//! 多行代码编辑器组件（EditPlus 风格）：支持行号槽、多行编辑、自动缩进、撤销、剪贴板与滚动条。

use crate::scrollbar::render_v_scrollbar;
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Context, FocusHandle, Focusable, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled, Window,
    div, px, rgb, rgba,
};
use oxtermis_core::AppTheme;

/// EditPlus 风格多行代码编辑器状态实体。
pub struct CodeEditor {
    lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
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
                    self.undo(cx);
                    cx.stop_propagation();
                    return;
                }
                "c" | "C" => {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(self.lines[self.cursor_row].clone());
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
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(self.value());
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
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
        let line_h = (self.font_size * 1.55).round();
        let gutter_digits = self.lines.len().max(10).to_string().len();
        let gutter_w = (gutter_digits as f32 * 8.5 + 22.0).max(42.0);
        let active_bg = if theme.variant == oxtermis_core::ThemeVariant::Dark {
            rgba(0xffffff0d)
        } else {
            rgba(0x0284c712)
        };
        let gutter_bg = theme.bg_sidebar;
        let show_ln = self.show_line_numbers;
        let wrap = self.word_wrap;
        let font_sz = self.font_size;

        let mut rows = div().w_full().flex().flex_col();
        for (idx, line) in self.lines.iter().enumerate() {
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
                    .font_family("Consolas")
                    .text_size(px(font_sz))
                    .text_color(rgb(theme.text_primary));
                if !wrap {
                    r = r.whitespace_nowrap();
                }
                r.child(left)
                    .child(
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
                    .font_family("Consolas")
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

            let mut row = div()
                .id(("code-ln", idx))
                .w_full()
                .min_h(px(line_h))
                .flex()
                .items_stretch()
                .cursor_text()
                .when(is_cur, |d| d.bg(active_bg))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, window, cx| {
                        this.focus_handle.focus(window, cx);
                        this.cursor_row = idx.min(this.lines.len().saturating_sub(1));
                        this.cursor_col = this.lines[this.cursor_row].chars().count();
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
                        .font_family("Consolas")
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
                    cx.notify();
                }),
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
