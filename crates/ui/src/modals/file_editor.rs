//! EditPlus 风格弹窗代码编辑器（支持行号、自动缩进、内置 JSON/XML/HTML/代码格式化与直接保存）。

use super::*;
use crate::icons::ICON_FILE;
use crate::toast::ToastLevel;
use crate::workspace::list_local_dir;
use gpui::Entity;
use gpui::prelude::FluentBuilder;
use airtermis_ui_kit::CodeEditor;

/// 根据文件扩展名识别语法展示标签。
pub(crate) fn detect_editor_lang(file_path: &str) -> &'static str {
    let ext = file_path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "json" | "jsonc" => "JSON",
        "xml" | "svg" | "plist" | "csproj" => "XML",
        "html" | "htm" | "vue" => "HTML",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "ini" | "cfg" | "conf" | "properties" => "Config",
        "rs" => "Rust",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" | "tsx" | "jsx" => "TypeScript",
        "css" | "scss" | "less" => "CSS",
        "py" => "Python",
        "sh" | "bash" | "zsh" => "Shell",
        "ps1" => "PowerShell",
        "sql" => "SQL",
        "md" | "markdown" => "Markdown",
        "go" => "Go",
        "java" => "Java",
        "c" | "cpp" | "h" | "hpp" => "C/C++",
        _ => "Plain Text",
    }
}

/// 内置纯 Rust 代码格式化器：支持 JSON 严格美化、XML/HTML 标签缩进、花括号代码缩进及通用空白规整。
pub(crate) fn format_editor_content(content: &str, file_path: &str) -> Result<String, String> {
    let lang = detect_editor_lang(file_path);
    match lang {
        "JSON" => {
            let val: serde_json::Value =
                serde_json::from_str(content).map_err(|e| format!("JSON 语法错误: {e}"))?;
            serde_json::to_string_pretty(&val).map_err(|e| format!("JSON 格式化失败: {e}"))
        }
        "XML" | "HTML" => Ok(format_xml_like(content)),
        "Rust" | "JavaScript" | "TypeScript" | "CSS" | "Go" | "Java" | "C/C++" | "Config" => {
            Ok(format_brace_like(content))
        }
        _ => {
            let mut out: Vec<String> = content
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .lines()
                .map(|l| l.trim_end_matches([' ', '\t']).to_string())
                .collect();
            while out.last().map(|l| l.is_empty()).unwrap_or(false) {
                out.pop();
            }
            Ok(out.join("\n"))
        }
    }
}

/// JSON 一键压缩。
pub(crate) fn minify_json_content(content: &str) -> Result<String, String> {
    let val: serde_json::Value =
        serde_json::from_str(content).map_err(|e| format!("JSON 语法错误: {e}"))?;
    serde_json::to_string(&val).map_err(|e| format!("JSON 压缩失败: {e}"))
}

fn format_xml_like(input: &str) -> String {
    let compact = input
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace("><", ">\n<");
    let mut indent: usize = 0;
    let mut out = Vec::new();
    for raw_line in compact.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let is_closing = line.starts_with("</");
        if is_closing {
            indent = indent.saturating_sub(1);
        }
        out.push(format!("{}{}", "  ".repeat(indent), line));
        let is_self_closing = line.ends_with("/>")
            || line.starts_with("<?")
            || line.starts_with("<!")
            || (line.starts_with('<') && line.contains("</"));
        if line.starts_with('<') && !is_closing && !is_self_closing {
            indent += 1;
        }
    }
    out.join("\n")
}

fn format_brace_like(input: &str) -> String {
    let mut indent: usize = 0;
    let mut out = Vec::new();
    for raw_line in input.replace("\r\n", "\n").replace('\r', "\n").lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            out.push(String::new());
            continue;
        }
        let leading_closes = trimmed
            .chars()
            .take_while(|c| *c == '}' || *c == ']' || *c == ')')
            .count();
        indent = indent.saturating_sub(leading_closes);
        out.push(format!("{}{}", "  ".repeat(indent), trimmed));

        let mut net: isize = 0;
        let mut in_str: Option<char> = None;
        let mut prev_esc = false;
        for ch in trimmed.chars() {
            if let Some(q) = in_str {
                if !prev_esc && ch == q {
                    in_str = None;
                }
                prev_esc = !prev_esc && ch == '\\';
                continue;
            }
            if ch == '"' || ch == '\'' {
                in_str = Some(ch);
                prev_esc = false;
            } else if ch == '{' || ch == '[' {
                net += 1;
            } else if ch == '}' || ch == ']' {
                net -= 1;
            }
        }
        let adjusted = net + leading_closes as isize;
        if adjusted > 0 {
            indent += adjusted as usize;
        } else {
            indent = indent.saturating_sub((-adjusted) as usize);
        }
    }
    out.join("\n")
}

impl AirTermisWorkspace {
    /// 打开 EditPlus 风格独立弹窗文件编辑器。
    pub(crate) fn open_sftp_file_editor_modal(
        &mut self,
        tab_id: usize,
        file_path: String,
        is_local: bool,
        content: String,
        cx: &mut Context<Self>,
    ) {
        let crlf = content.contains("\r\n");
        let theme = airtermis_core::theme_by_id(self.settings.theme).clone();
        let editor = cx.new(|cx| CodeEditor::new(&content, theme, cx));
        self.modal = ActiveModal::SftpFileEditor {
            tab_id,
            file_path,
            is_local,
            crlf,
            editor,
            saving: false,
        };
        cx.notify();
    }

    /// 保存当前弹窗编辑器中的本地或远程文件。
    pub(crate) fn save_sftp_file_editor_modal(&mut self, cx: &mut Context<Self>) {
        let ActiveModal::SftpFileEditor {
            tab_id,
            file_path,
            is_local,
            crlf,
            editor,
            saving,
        } = &mut self.modal
        else {
            return;
        };
        if *saving {
            return;
        }
        let tab_id = *tab_id;
        let file_path = file_path.clone();
        let is_local = *is_local;
        let crlf = *crlf;
        let editor_ent = editor.clone();
        let new_content = editor_ent.read(cx).value_with_line_ending(crlf);

        if is_local {
            match std::fs::write(&file_path, new_content.as_bytes()) {
                Ok(()) => {
                    editor_ent.update(cx, |ed, cx| ed.mark_saved(cx));
                    if let Some(s) = self.sftp_state_mut(tab_id) {
                        s.local_entries = list_local_dir(&s.local_dir);
                        s.status = format!("已保存本地文件: {file_path}");
                    }
                    self.sftp_record_op(tab_id, "编辑本地文件", file_path.clone(), true);
                    self.push_toast(
                        ToastLevel::Success,
                        "保存成功",
                        format!("已保存 {file_path}"),
                        cx,
                    );
                }
                Err(e) => {
                    self.sftp_record_op(tab_id, "编辑本地文件", format!("{file_path}: {e}"), false);
                    self.push_toast(
                        ToastLevel::Error,
                        "保存本地文件失败",
                        format!("{file_path}: {e}"),
                        cx,
                    );
                }
            }
            cx.notify();
            return;
        }

        *saving = true;
        let Some(Some(host_id)) = self.sftp_state(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        cx.notify();

        let rpath_ret = file_path.clone();
        cx.spawn(async move |this, cx| {
            let bytes = new_content.into_bytes();
            let res = airtermis_ssh::spawn_sftp(async move {
                airtermis_ssh::sftp::sftp_write_file_async(&host, &file_path, &bytes).await
            })
            .await
            .and_then(|inner| inner);
            let _ = this.update(cx, |this, cx| {
                if let ActiveModal::SftpFileEditor { saving, .. } = &mut this.modal {
                    *saving = false;
                }
                match res {
                    Ok(()) => {
                        editor_ent.update(cx, |ed, cx| ed.mark_saved(cx));
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("已保存远程文件: {rpath_ret}");
                        }
                        this.sftp_record_op(tab_id, "编辑远程文件", rpath_ret.clone(), true);
                        this.push_toast(
                            ToastLevel::Success,
                            "远程文件已保存",
                            rpath_ret.clone(),
                            cx,
                        );
                    }
                    Err(e) => {
                        let emsg = format!("{e:#}");
                        this.sftp_record_op(
                            tab_id,
                            "编辑远程文件",
                            format!("{rpath_ret}: {emsg}"),
                            false,
                        );
                        this.push_toast(
                            ToastLevel::Error,
                            "保存远程文件失败",
                            format!("{rpath_ret}: {emsg}"),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 渲染 EditPlus 风格弹窗代码编辑器。
    pub(super) fn render_sftp_file_editor_modal(
        &self,
        file_path: &str,
        is_local: bool,
        crlf: bool,
        editor: &Entity<CodeEditor>,
        saving: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let lang = detect_editor_lang(file_path);
        let is_json = lang == "JSON";
        let (cur_line, cur_col, total_lines, byte_len, modified, show_ln, word_wrap, font_sz) = {
            let ed = editor.read(cx);
            let (l, c) = ed.cursor_pos();
            (
                l,
                c,
                ed.line_count(),
                ed.byte_len(),
                ed.is_modified(),
                ed.show_line_numbers(),
                ed.word_wrap(),
                ed.font_size(),
            )
        };
        let path_for_fmt = file_path.to_string();
        let ed_for_fmt = editor.clone();
        let ed_for_min = editor.clone();
        let ed_for_undo = editor.clone();
        let ed_for_trim = editor.clone();
        let ed_for_ln = editor.clone();
        let ed_for_wrap = editor.clone();
        let ed_for_dec = editor.clone();
        let ed_for_inc = editor.clone();

        let tb_btn = |id: &'static str, label: &'static str, active: bool| {
            div()
                .id(id)
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(5.0))
                .bg(rgb(if active {
                    theme.bg_active
                } else {
                    theme.bg_canvas
                }))
                .border_1()
                .border_color(rgb(if active { theme.accent } else { theme.border }))
                .text_size(px(11.0))
                .text_color(rgb(if active {
                    theme.accent
                } else {
                    theme.text_primary
                }))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .child(label)
        };

        editor.update(cx, |ed, _| ed.set_theme(theme.clone()));

        div()
            .w(px(940.0))
            .h(px(640.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, _w, cx| {
                let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
                if ctrl && ev.keystroke.key.eq_ignore_ascii_case("s") {
                    this.save_sftp_file_editor_modal(cx);
                    cx.stop_propagation();
                }
            }))
            // 顶部标题栏
            .child(
                div()
                    .h(px(38.0))
                    .px(px(14.0))
                    .bg(rgb(theme.bg_sidebar))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .min_w_0()
                            .flex_1()
                            .child(icon(ICON_FILE, 14.0, theme.accent))
                            .child(
                                div()
                                    .px(px(5.0))
                                    .py(px(1.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(theme.bg_active))
                                    .text_size(px(10.0))
                                    .text_color(rgb(theme.accent))
                                    .child(if is_local { "本地" } else { "远程" }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(file_path.to_string()),
                            )
                            .child(
                                div()
                                    .px(px(5.0))
                                    .py(px(1.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .text_size(px(10.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .child(lang),
                            )
                            .when(modified, |d| {
                                d.child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(rgb(0xf97316))
                                        .child("● 未保存"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("editor-close-btn")
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .tooltip(airtermis_ui_kit::text_tooltip(
                                "关闭编辑器",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            )
            // EditPlus 风格工具栏
            .child(
                div()
                    .px(px(12.0))
                    .py(px(7.0))
                    .bg(rgb(theme.bg_surface))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("editor-save-btn")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.save_sftp_file_editor_modal(cx);
                                        }),
                                    )
                                    .child(if saving { "保存中..." } else { "保存 (Ctrl+S)" }),
                            )
                            .child(
                                tb_btn("editor-format-btn", "格式化", false).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        let cur = ed_for_fmt.read(cx).value();
                                        match format_editor_content(&cur, &path_for_fmt) {
                                            Ok(formatted) => {
                                                ed_for_fmt
                                                    .update(cx, |ed, cx| ed.set_value(&formatted, cx));
                                                this.push_toast(
                                                    ToastLevel::Success,
                                                    "格式化完成",
                                                    format!("已按 {lang} 规则格式化"),
                                                    cx,
                                                );
                                            }
                                            Err(err) => {
                                                this.push_toast(
                                                    ToastLevel::Error,
                                                    "格式化失败",
                                                    err,
                                                    cx,
                                                );
                                            }
                                        }
                                        cx.notify();
                                    }),
                                ),
                            )
                            .when(is_json, |d| {
                                d.child(
                                    tb_btn("editor-minify-btn", "压缩 JSON", false).on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            let cur = ed_for_min.read(cx).value();
                                            match minify_json_content(&cur) {
                                                Ok(min) => {
                                                    ed_for_min
                                                        .update(cx, |ed, cx| ed.set_value(&min, cx));
                                                    this.push_toast(
                                                        ToastLevel::Success,
                                                        "已压缩 JSON",
                                                        "已移除多余空白与换行",
                                                        cx,
                                                    );
                                                }
                                                Err(err) => {
                                                    this.push_toast(
                                                        ToastLevel::Error,
                                                        "JSON 压缩失败",
                                                        err,
                                                        cx,
                                                    );
                                                }
                                            }
                                            cx.notify();
                                        }),
                                    ),
                                )
                            })
                            .child(
                                tb_btn("editor-undo-btn", "撤销", false).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |_this, _ev, _w, cx| {
                                        ed_for_undo.update(cx, |ed, cx| {
                                            ed.undo(cx);
                                        });
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                tb_btn("editor-trim-btn", "去行尾空格", false).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        ed_for_trim.update(cx, |ed, cx| {
                                            ed.trim_trailing_whitespace(cx);
                                        });
                                        this.push_toast(
                                            ToastLevel::Info,
                                            "已清理行尾空白",
                                            "已移除所有行尾多余空格与制表符",
                                            cx,
                                        );
                                        cx.notify();
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .child(
                                tb_btn("editor-ln-btn", "行号", show_ln).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |_this, _ev, _w, cx| {
                                        ed_for_ln.update(cx, |ed, cx| ed.toggle_line_numbers(cx));
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                tb_btn("editor-wrap-btn", "自动换行", word_wrap).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |_this, _ev, _w, cx| {
                                        ed_for_wrap.update(cx, |ed, cx| ed.toggle_word_wrap(cx));
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                tb_btn("editor-font-dec", "A-", false).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |_this, _ev, _w, cx| {
                                        ed_for_dec.update(cx, |ed, cx| ed.adjust_font_size(-1.0, cx));
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                div()
                                    .px(px(4.0))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!("{}px", font_sz as i32)),
                            )
                            .child(
                                tb_btn("editor-font-inc", "A+", false).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |_this, _ev, _w, cx| {
                                        ed_for_inc.update(cx, |ed, cx| ed.adjust_font_size(1.0, cx));
                                        cx.notify();
                                    }),
                                ),
                            ),
                    ),
            )
            // 编辑主体
            .child(div().flex_1().min_h_0().w_full().child(editor.clone()))
            // EditPlus 风格底部状态栏
            .child(
                div()
                    .h(px(26.0))
                    .px(px(12.0))
                    .bg(rgb(theme.bg_sidebar))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child(format!(
                        "行 {cur_line}, 列 {cur_col}   ·   共 {total_lines} 行   ·   {byte_len} 字节"
                    ))
                    .child(format!(
                        "UTF-8   ·   {}   ·   {lang}",
                        if crlf { "CRLF" } else { "LF" }
                    )),
            )
    }
}
