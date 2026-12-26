//! 快捷指令中心（个人片段、多行粘贴拆分、公共指令库与 `--help` 智能生成）。

use super::*;

impl HyperShellWorkspace {
    pub(super) fn resolved_quick_snippets(&self) -> Vec<QuickCommandSnippet> {
        match &self.settings.quick_snippets {
            Some(list) => list.clone(),
            None => BUILTIN_QUICK_SNIPPETS
                .iter()
                .enumerate()
                .map(|(i, (title, cmd))| QuickCommandSnippet {
                    id: format!("builtin-snip-{i}"),
                    title: (*title).to_string(),
                    command: (*cmd).to_string(),
                    group: "常用运维".to_string(),
                    use_count: 0,
                    last_used_at: 0,
                    created_at: 0,
                })
                .collect(),
        }
    }

    pub(super) fn ensure_quick_snippets_mut(&mut self) -> &mut Vec<QuickCommandSnippet> {
        if self.settings.quick_snippets.is_none() {
            let defaults = self.resolved_quick_snippets();
            self.settings.quick_snippets = Some(defaults);
        }
        self.settings.quick_snippets.as_mut().unwrap()
    }

    pub(crate) fn record_quick_snippet_use(&mut self, snippet_id: &str) {
        let now = now_unix_secs();
        let list = self.ensure_quick_snippets_mut();
        if let Some(item) = list.iter_mut().find(|s| s.id == snippet_id) {
            item.use_count = item.use_count.saturating_add(1);
            item.last_used_at = now;
            self.persist_settings();
        }
    }

    pub(super) fn paste_multiline_into_quick_cmd(
        &mut self,
        at_index: Option<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Ok(mut cb) = arboard::Clipboard::new() else {
            return false;
        };
        let Ok(raw) = cb.get_text() else {
            return false;
        };
        let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
        let pasted_lines: Vec<String> = normalized
            .lines()
            .map(|l| l.trim_end().to_string())
            .filter(|l| !l.trim().is_empty())
            .collect();
        if pasted_lines.is_empty() {
            return false;
        }
        // Only intercept Ctrl+V on single line if clipboard actually has multiple lines
        if at_index.is_some() && pasted_lines.len() <= 1 {
            return false;
        }

        let make_inp = |idx: usize, val: String, cx: &mut Context<Self>| {
            let ph = format!("第 {} 行命令", idx + 1);
            cx.new(|cx| TextInput::new(ph, cx).with_value(val))
        };

        let only_single_empty = self.quick_cmd_lines.len() == 1
            && self.quick_cmd_lines[0].read(cx).value().trim().is_empty();
        if only_single_empty {
            self.quick_cmd_lines = pasted_lines
                .into_iter()
                .enumerate()
                .map(|(i, l)| make_inp(i, l, cx))
                .collect();
        } else if let Some(idx) = at_index {
            let cur_val = self
                .quick_cmd_lines
                .get(idx)
                .map(|inp| inp.read(cx).value().to_string())
                .unwrap_or_default();
            let mut it = pasted_lines.into_iter();
            if let Some(first) = it.next() {
                if let Some(target_inp) = self.quick_cmd_lines.get(idx) {
                    let combined = if cur_val.trim().is_empty() {
                        first
                    } else {
                        format!("{cur_val}{first}")
                    };
                    target_inp.update(cx, |i, cx| i.set_value(combined, cx));
                }
            }
            let mut insert_pos = idx + 1;
            for line in it {
                let inp = make_inp(insert_pos, line, cx);
                self.quick_cmd_lines.insert(insert_pos, inp);
                insert_pos += 1;
            }
        } else {
            let start = self.quick_cmd_lines.len();
            for (offset, line) in pasted_lines.into_iter().enumerate() {
                let inp = make_inp(start + offset, line, cx);
                self.quick_cmd_lines.push(inp);
            }
        }
        cx.notify();
        true
    }

    pub(super) fn generate_snippets_from_help(&mut self, cx: &mut Context<Self>) {
        if self.quick_cmd_help_loading {
            return;
        }
        let raw_cmd = self.quick_cmd_help_input.read(cx).value().trim().to_string();
        let cmd_name = raw_cmd.split_whitespace().next().unwrap_or("").to_string();
        if cmd_name.is_empty()
            || !cmd_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            self.push_toast(
                ToastLevel::Warning,
                "命令名称无效",
                "请输入合法的命令名（如 docker、git、nginx、ss）",
                cx,
            );
            return;
        }

        // Prefer currently focused SSH host if active tab is SSH; otherwise run locally
        let active_ssh_host = self.active_tab_id.and_then(|aid| {
            self.tabs.iter().find(|t| t.id == aid).and_then(|t| {
                if let TabBody::Terminal {
                    host_id: Some(hid), ..
                } = &t.body
                {
                    self.ssh_hosts.iter().find(|h| &h.id == hid).cloned()
                } else {
                    None
                }
            })
        });

        self.quick_cmd_help_loading = true;
        self.status_message = format!("正在解析 {cmd_name} --help...").into();
        cx.notify();

        let cmd_c = cmd_name.clone();
        cx.spawn(async move |this, cx| {
            let help_res: Result<String, String> = cx
                .background_executor()
                .spawn(async move {
                    if let Some(host) = active_ssh_host {
                        let shell_cmd = format!(
                            "LC_ALL=C {cmd_c} --help 2>&1 || LC_ALL=C {cmd_c} -h 2>&1"
                        );
                        match hypershell_ssh::exec_ssh_command(&host, &shell_cmd, 15) {
                            Ok(out) => {
                                let combined = if out.stdout.trim().is_empty() {
                                    out.stderr
                                } else {
                                    out.stdout
                                };
                                Ok(combined)
                            }
                            Err(e) => Err(format!("远程执行失败: {e:#}")),
                        }
                    } else {
                        #[cfg(windows)]
                        use std::os::windows::process::CommandExt;
                        let mut c = std::process::Command::new(&cmd_c);
                        c.arg("--help");
                        #[cfg(windows)]
                        c.creation_flags(0x0800_0000);
                        match c.output() {
                            Ok(out) => {
                                let s = String::from_utf8_lossy(&out.stdout).into_owned();
                                let e = String::from_utf8_lossy(&out.stderr).into_owned();
                                Ok(if s.trim().is_empty() { e } else { s })
                            }
                            Err(e) => Err(format!("本地执行 {cmd_c} --help 失败: {e}")),
                        }
                    }
                })
                .await;

            let _ = this.update(cx, |this, cx| {
                this.quick_cmd_help_loading = false;
                match help_res {
                    Ok(text) => {
                        let generated = parse_help_to_snippets(&cmd_name, &text);
                        if generated.is_empty() {
                            this.push_toast(
                                ToastLevel::Warning,
                                "未解析出可用指令",
                                format!("{cmd_name} --help 输出格式不标准或命令不存在"),
                                cx,
                            );
                        } else {
                            let count = generated.len();
                            let list = this.ensure_quick_snippets_mut();
                            for item in generated.into_iter().rev() {
                                if !list.iter().any(|e| e.command == item.command) {
                                    list.insert(0, item);
                                }
                            }
                            this.persist_settings();
                            this.quick_cmd_tab = QuickCommandsTab::Snippets;
                            this.quick_cmd_help_open = false;
                            this.quick_cmd_help_input
                                .update(cx, |i, cx| i.set_value("", cx));
                            this.push_toast(
                                ToastLevel::Success,
                                "指令集生成成功",
                                format!("已从 {cmd_name} --help 生成 {count} 条快捷指令"),
                                cx,
                            );
                        }
                    }
                    Err(err) => {
                        this.push_toast(ToastLevel::Error, "获取 --help 失败", err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn save_quick_snippet_form(&mut self, cx: &mut Context<Self>) {
        let title = self.quick_cmd_title_input.read(cx).value().trim().to_string();
        let group = self.quick_cmd_group_input.read(cx).value().trim().to_string();
        let mut lines: Vec<String> = self
            .quick_cmd_lines
            .iter()
            .map(|inp| inp.read(cx).value().trim_end().to_string())
            .collect();
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        let command = lines.join("\n");
        if title.is_empty() || command.trim().is_empty() {
            self.push_toast(
                ToastLevel::Warning,
                "信息不完整",
                "指令名称与命令内容不能为空",
                cx,
            );
            return;
        }
        let editing_id = self.quick_cmd_editing_id.clone();
        let now = now_unix_secs();
        let list = self.ensure_quick_snippets_mut();
        if let Some(eid) = editing_id {
            if let Some(item) = list.iter_mut().find(|s| s.id == eid) {
                item.title = title.clone();
                item.group = group;
                item.command = command;
            }
        } else {
            let id = format!("snip-{}", uuid::Uuid::new_v4());
            list.insert(
                0,
                QuickCommandSnippet {
                    id,
                    title: title.clone(),
                    command,
                    group,
                    use_count: 0,
                    last_used_at: 0,
                    created_at: now,
                },
            );
        }
        self.persist_settings();
        self.quick_cmd_form_open = false;
        self.quick_cmd_editing_id = None;
        self.quick_cmd_title_input
            .update(cx, |i, cx| i.set_value("", cx));
        self.quick_cmd_group_input
            .update(cx, |i, cx| i.set_value("", cx));
        self.quick_cmd_lines = vec![
            cx.new(|cx| TextInput::new("第 1 行命令（支持 Ctrl+V 粘贴多行自动拆分）", cx)),
        ];
        self.push_toast(ToastLevel::Success, "已保存快捷指令", title, cx);
        cx.notify();
    }

    pub(super) fn delete_quick_snippet(&mut self, id: &str, cx: &mut Context<Self>) {
        let list = self.ensure_quick_snippets_mut();
        let removed = list
            .iter()
            .position(|s| s.id == id)
            .map(|pos| list.remove(pos));
        if let Some(item) = removed {
            if self.quick_cmd_editing_id.as_deref() == Some(id) {
                self.quick_cmd_form_open = false;
                self.quick_cmd_editing_id = None;
            }
            self.persist_settings();
            self.push_toast(ToastLevel::Info, "已删除快捷指令", item.title, cx);
            cx.notify();
        }
    }

    pub(super) fn render_quick_commands_sidebar(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let filter = self
            .quick_cmd_filter
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let active_tab = self.quick_cmd_tab;

        let mut list = div()
            .id("quick-cmd-scroll")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .overflow_y_scroll();

        if active_tab == QuickCommandsTab::Snippets {
            let mut snippets = self.resolved_quick_snippets();
            if snippets.is_empty() {
                list = list.child(
                    div()
                        .py(px(16.0))
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child("暂无快捷指令，点击上方「+ 新增」或「--help」生成。"),
                );
            } else {
                // Sort: frequently used (>=2) first by use_count desc, then most recently used/created first
                snippets.sort_by(|a, b| {
                    let a_freq = if a.use_count >= 2 { a.use_count } else { 0 };
                    let b_freq = if b.use_count >= 2 { b.use_count } else { 0 };
                    b_freq
                        .cmp(&a_freq)
                        .then_with(|| {
                            b.last_used_at
                                .max(b.created_at)
                                .cmp(&a.last_used_at.max(a.created_at))
                        })
                        .then_with(|| b.use_count.cmp(&a.use_count))
                });

                // Group while preserving priority order of first occurrence
                let mut grouped: Vec<(String, Vec<QuickCommandSnippet>)> = Vec::new();
                for snip in snippets {
                    let gname = if snip.group.trim().is_empty() {
                        "默认分组".to_string()
                    } else {
                        snip.group.trim().to_string()
                    };
                    if !filter.is_empty()
                        && !snip.title.to_lowercase().contains(&filter)
                        && !snip.command.to_lowercase().contains(&filter)
                        && !gname.to_lowercase().contains(&filter)
                    {
                        continue;
                    }
                    if let Some((_, items)) = grouped.iter_mut().find(|(g, _)| g == &gname) {
                        items.push(snip);
                    } else {
                        grouped.push((gname, vec![snip]));
                    }
                }

                let mut global_idx = 0usize;
                for (g_idx, (gname, items)) in grouped.into_iter().enumerate() {
                    let is_open =
                        !filter.is_empty() || !self.quick_cmd_collapsed_groups.contains(&gname);
                    let gname_toggle = gname.clone();
                    let mut group_el = div().flex().flex_col().gap(px(4.0)).child(
                        div()
                            .id(("qsnip-grp", g_idx))
                            .px(px(6.0))
                            .py(px(4.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if this.quick_cmd_collapsed_groups.contains(&gname_toggle) {
                                        this.quick_cmd_collapsed_groups.remove(&gname_toggle);
                                    } else {
                                        this.quick_cmd_collapsed_groups.insert(gname_toggle.clone());
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(icon(
                                        if is_open {
                                            ICON_CHEVRON_DOWN
                                        } else {
                                            ICON_CHEVRON_RIGHT
                                        },
                                        11.0,
                                        theme.text_muted,
                                    ))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(theme.text_secondary))
                                            .child(gname),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!("{}", items.len())),
                            ),
                    );

                    if is_open {
                        for snip in items {
                            let idx = global_idx;
                            global_idx += 1;
                            let id_run = snip.id.clone();
                            let title_run = snip.title.clone();
                            let cmd_run = snip.command.clone();
                            let id_edit = snip.id.clone();
                            let title_edit = snip.title.clone();
                            let group_edit = snip.group.clone();
                            let cmd_edit = snip.command.clone();
                            let id_del = snip.id.clone();
                            let use_cnt = snip.use_count;
                            let theme_c = *theme;
                            let line_count = snip.command.lines().count().max(1);
                            let mut cmd_preview = div().flex().flex_col().gap(px(1.0));
                            for ln in snip.command.lines().take(4) {
                                cmd_preview = cmd_preview.child(
                                    div()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme_c.text_muted))
                                        .child(ln.to_string()),
                                );
                            }
                            if line_count > 4 {
                                cmd_preview = cmd_preview.child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme_c.text_muted))
                                        .child(format!("... 共 {line_count} 行")),
                                );
                            }
                            group_el = group_el.child(
                                div()
                                    .id(("qsnip", idx))
                                    .px(px(10.0))
                                    .py(px(7.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme_c.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme_c.border))
                                    .cursor_pointer()
                                    .hover(move |s| s.border_color(rgb(theme_c.accent)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.request_send_quick_command(
                                                Some(id_run.clone()),
                                                title_run.clone(),
                                                cmd_run.clone(),
                                                true,
                                                cx,
                                            );
                                        }),
                                    )
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(4.0))
                                                    .child(
                                                        div()
                                                            .min_w_0()
                                                            .whitespace_nowrap()
                                                            .overflow_hidden()
                                                            .text_ellipsis()
                                                            .text_xs()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(rgb(theme_c.text_primary))
                                                            .child(snip.title),
                                                    )
                                                    .children((line_count > 1).then(|| {
                                                        div()
                                                            .flex_shrink_0()
                                                            .px(px(4.0))
                                                            .py(px(0.5))
                                                            .rounded(px(3.0))
                                                            .bg(rgb(theme_c.bg_surface))
                                                            .border_1()
                                                            .border_color(rgb(theme_c.border))
                                                            .text_size(px(9.5))
                                                            .text_color(rgb(theme_c.accent))
                                                            .child(format!("{line_count}行"))
                                                    }))
                                                    .children((use_cnt > 0).then(|| {
                                                        div()
                                                            .flex_shrink_0()
                                                            .px(px(4.0))
                                                            .py(px(0.5))
                                                            .rounded(px(3.0))
                                                            .bg(rgb(theme_c.bg_surface))
                                                            .text_size(px(9.5))
                                                            .text_color(rgb(theme_c.text_muted))
                                                            .child(format!("{use_cnt}次"))
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(3.0))
                                                    .child(
                                                        div()
                                                            .id(("qsnip-edit", idx))
                                                            .w(px(20.0))
                                                            .h(px(20.0))
                                                            .rounded(px(4.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .cursor_pointer()
                                                            .tooltip(text_tooltip(
                                                                "编辑指令",
                                                                theme_c.bg_surface,
                                                                theme_c.border,
                                                                theme_c.text_primary,
                                                            ))
                                                            .hover(move |s| {
                                                                s.bg(rgb(theme_c.bg_hover))
                                                            })
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    move |this, _ev, window, cx| {
                                                                        cx.stop_propagation();
                                                                        this.quick_cmd_form_open =
                                                                            true;
                                                                        this.quick_cmd_editing_id =
                                                                            Some(id_edit.clone());
                                                                        let t_v =
                                                                            title_edit.clone();
                                                                        let g_v =
                                                                            group_edit.clone();
                                                                        this.quick_cmd_title_input
                                                                            .update(cx, |i, cx| {
                                                                                i.set_value(t_v, cx)
                                                                            });
                                                                        this.quick_cmd_group_input
                                                                            .update(cx, |i, cx| {
                                                                                i.set_value(g_v, cx)
                                                                            });
                                                                        let split_lines: Vec<String> =
                                                                            cmd_edit
                                                                                .lines()
                                                                                .map(|s| {
                                                                                    s.to_string()
                                                                                })
                                                                                .collect();
                                                                        this.quick_cmd_lines =
                                                                            if split_lines
                                                                                .is_empty()
                                                                            {
                                                                                vec![cx.new(|cx| {
                                                                                    TextInput::new(
                                                                                        "第 1 行命令",
                                                                                        cx,
                                                                                    )
                                                                                })]
                                                                            } else {
                                                                                split_lines
                                                                                    .into_iter()
                                                                                    .enumerate()
                                                                                    .map(|(li, val)| {
                                                                                        let ph = format!(
                                                                                            "第 {} 行命令",
                                                                                            li + 1
                                                                                        );
                                                                                        cx.new(|cx| {
                                                                                            TextInput::new(
                                                                                                ph,
                                                                                                cx,
                                                                                            )
                                                                                            .with_value(
                                                                                                val,
                                                                                            )
                                                                                        })
                                                                                    })
                                                                                    .collect()
                                                                            };
                                                                        this.quick_cmd_title_input
                                                                            .read(cx)
                                                                            .focus_handle()
                                                                            .clone()
                                                                            .focus(window, cx);
                                                                        cx.notify();
                                                                    },
                                                                ),
                                                            )
                                                            .child(icon(
                                                                ICON_EDIT,
                                                                11.5,
                                                                theme_c.text_muted,
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .id(("qsnip-del", idx))
                                                            .w(px(20.0))
                                                            .h(px(20.0))
                                                            .rounded(px(4.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .cursor_pointer()
                                                            .tooltip(text_tooltip(
                                                                "删除指令",
                                                                theme_c.bg_surface,
                                                                theme_c.border,
                                                                theme_c.text_primary,
                                                            ))
                                                            .hover(move |s| {
                                                                s.bg(rgb(theme_c.bg_hover))
                                                            })
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    move |this, _ev, _window, cx| {
                                                                        cx.stop_propagation();
                                                                        this.delete_quick_snippet(
                                                                            &id_del, cx,
                                                                        );
                                                                    },
                                                                ),
                                                            )
                                                            .child(icon(
                                                                ICON_TRASH,
                                                                11.5,
                                                                theme_c.danger,
                                                            )),
                                                    ),
                                            ),
                                    )
                                    .child(cmd_preview),
                            );
                        }
                    }
                    list = list.child(group_el);
                }
            }
        } else {
            let public_lib = load_public_command_library();
            let mut id_counter: usize = 0;
            for cat in public_lib.iter() {
                if let Some(el) =
                    self.render_public_cmd_group(cat, 0, &filter, &mut id_counter, theme, cx)
                {
                    list = list.child(el);
                }
            }
        }

        let can_send_directly = self.broadcast_enabled || self.is_active_tab_host_terminal();
        let is_dark = theme.variant == ThemeVariant::Dark;

        let mut lines_editor = div().flex().flex_col().gap(px(5.0));
        let total_lines = self.quick_cmd_lines.len();
        for (li, line_inp) in self.quick_cmd_lines.iter().enumerate() {
            lines_editor = lines_editor.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _w, cx| {
                        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
                        if ctrl && ev.keystroke.key.eq_ignore_ascii_case("v") {
                            if this.paste_multiline_into_quick_cmd(Some(li), cx) {
                                cx.stop_propagation();
                            }
                        }
                    }))
                    .child(
                        div()
                            .w(px(18.0))
                            .text_size(px(10.5))
                            .text_color(rgb(theme.text_muted))
                            .child(format!("{}.", li + 1)),
                    )
                    .child(div().flex_1().min_w_0().child(line_inp.clone()))
                    .children((total_lines > 1).then(|| {
                        div()
                            .id(("qcmd-line-del", li))
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if this.quick_cmd_lines.len() > 1 && li < this.quick_cmd_lines.len() {
                                        this.quick_cmd_lines.remove(li);
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(icon(ICON_CLOSE, 11.0, theme.text_muted))
                    })),
            );
        }

        div()
            .w(px(self.right_sidebar_width))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_sidebar))
            .child(
                div()
                    .h(px(38.0))
                    .px(px(14.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("快捷指令中心"),
                    )
                    .child(
                        div()
                            .id("close-right-qcmd")
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "关闭右侧边栏",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.right_sidebar = RightSidebarMode::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            )
            .child(
                div()
                    .px(px(14.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        div()
                            .id("qcmd-tab-snippets")
                            .py(px(8.0))
                            .border_b_2()
                            .border_color(if active_tab == QuickCommandsTab::Snippets {
                                rgb(theme.accent)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active_tab == QuickCommandsTab::Snippets {
                                rgb(theme.text_primary)
                            } else {
                                rgb(theme.text_muted)
                            })
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.quick_cmd_tab = QuickCommandsTab::Snippets;
                                    cx.notify();
                                }),
                            )
                            .child("快捷指令"),
                    )
                    .child(
                        div()
                            .id("qcmd-tab-library")
                            .py(px(8.0))
                            .border_b_2()
                            .border_color(if active_tab == QuickCommandsTab::Library {
                                rgb(theme.accent)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active_tab == QuickCommandsTab::Library {
                                rgb(theme.text_primary)
                            } else {
                                rgb(theme.text_muted)
                            })
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.quick_cmd_tab = QuickCommandsTab::Library;
                                    cx.notify();
                                }),
                            )
                            .child("公共指令库"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .child(div().flex_1().min_w_0().child(self.quick_cmd_filter.clone()))
                            .child(
                                div()
                                    .id("qcmd-help-gen-toggle")
                                    .h(px(30.0))
                                    .px(px(7.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(if self.quick_cmd_help_open {
                                        theme.bg_active
                                    } else {
                                        theme.bg_canvas
                                    }))
                                    .border_1()
                                    .border_color(rgb(if self.quick_cmd_help_open {
                                        theme.accent
                                    } else {
                                        theme.border
                                    }))
                                    .flex()
                                    .items_center()
                                    .text_size(px(11.0))
                                    .text_color(rgb(if self.quick_cmd_help_open {
                                        theme.accent
                                    } else {
                                        theme.text_secondary
                                    }))
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "自动运行 <命令> --help 解析并生成整套快捷指令",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.quick_cmd_help_open = !this.quick_cmd_help_open;
                                            if this.quick_cmd_help_open {
                                                this.quick_cmd_help_input
                                                    .read(cx)
                                                    .focus_handle()
                                                    .clone()
                                                    .focus(window, cx);
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child("--help"),
                            )
                            .child(
                                div()
                                    .id("qcmd-add-btn")
                                    .h(px(30.0))
                                    .px(px(9.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.quick_cmd_tab = QuickCommandsTab::Snippets;
                                            this.quick_cmd_form_open = true;
                                            this.quick_cmd_editing_id = None;
                                            this.quick_cmd_title_input
                                                .update(cx, |i, cx| i.set_value("", cx));
                                            this.quick_cmd_group_input
                                                .update(cx, |i, cx| i.set_value("", cx));
                                            this.quick_cmd_lines = vec![cx.new(|cx| {
                                                TextInput::new(
                                                    "第 1 行命令（支持 Ctrl+V 粘贴多行自动拆分）",
                                                    cx,
                                                )
                                            })];
                                            this.quick_cmd_title_input
                                                .read(cx)
                                                .focus_handle()
                                                .clone()
                                                .focus(window, cx);
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 12.0, 0xffffff))
                                    .child("新增"),
                            ),
                    )
                    .children(self.quick_cmd_help_open.then(|| {
                        div()
                            .p(px(9.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.accent))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("从 --help 自动生成命令集（优先在当前 SSH 主机解析）"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _w, cx| {
                                        if ev.keystroke.key == "enter" {
                                            this.generate_snippets_from_help(cx);
                                        }
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(self.quick_cmd_help_input.clone()),
                                    )
                                    .child(
                                        div()
                                            .id("qcmd-help-gen-run")
                                            .h(px(28.0))
                                            .px(px(10.0))
                                            .rounded(px(5.0))
                                            .bg(rgb(theme.accent))
                                            .flex()
                                            .items_center()
                                            .text_xs()
                                            .text_color(rgb(0xffffff))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _ev, _w, cx| {
                                                    this.generate_snippets_from_help(cx);
                                                }),
                                            )
                                            .child(if self.quick_cmd_help_loading {
                                                "解析中..."
                                            } else {
                                                "生成"
                                            }),
                                    ),
                            )
                    }))
                    .children(if self.quick_cmd_form_open {
                        let is_editing = self.quick_cmd_editing_id.is_some();
                        Some(
                            div()
                                .p(px(10.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.accent))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(theme.text_primary))
                                                .child(if is_editing {
                                                    "编辑快捷指令"
                                                } else {
                                                    "新增快捷指令"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .id("qcmd-paste-lines-btn")
                                                        .px(px(7.0))
                                                        .py(px(2.0))
                                                        .rounded(px(4.0))
                                                        .bg(rgb(theme.bg_surface))
                                                        .border_1()
                                                        .border_color(rgb(theme.border))
                                                        .text_size(px(10.5))
                                                        .text_color(rgb(theme.text_secondary))
                                                        .cursor_pointer()
                                                        .tooltip(text_tooltip(
                                                            "从剪贴板一键粘贴多行命令并自动拆分",
                                                            theme.bg_surface,
                                                            theme.border,
                                                            theme.text_primary,
                                                        ))
                                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _ev, _w, cx| {
                                                                if !this
                                                                    .paste_multiline_into_quick_cmd(
                                                                        None, cx,
                                                                    )
                                                                {
                                                                    this.push_toast(
                                                                        ToastLevel::Warning,
                                                                        "剪贴板为空",
                                                                        "请先复制多行命令再点击粘贴",
                                                                        cx,
                                                                    );
                                                                }
                                                            }),
                                                        )
                                                        .child("粘贴多行"),
                                                )
                                                .child(
                                                    div()
                                                        .id("qcmd-add-line-btn")
                                                        .px(px(7.0))
                                                        .py(px(2.0))
                                                        .rounded(px(4.0))
                                                        .bg(rgb(theme.bg_surface))
                                                        .border_1()
                                                        .border_color(rgb(theme.border))
                                                        .text_size(px(10.5))
                                                        .text_color(rgb(theme.accent))
                                                        .cursor_pointer()
                                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _ev, window, cx| {
                                                                let next_no =
                                                                    this.quick_cmd_lines.len() + 1;
                                                                let inp = cx.new(|cx| {
                                                                    TextInput::new(
                                                                        format!(
                                                                            "第 {next_no} 行命令"
                                                                        ),
                                                                        cx,
                                                                    )
                                                                });
                                                                inp.read(cx)
                                                                    .focus_handle()
                                                                    .clone()
                                                                    .focus(window, cx);
                                                                this.quick_cmd_lines.push(inp);
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .child("+ 加一行"),
                                                ),
                                        ),
                                )
                                .child(self.quick_cmd_title_input.clone())
                                .child(self.quick_cmd_group_input.clone())
                                .child(lines_editor)
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .id("qcmd-form-cancel")
                                                .px(px(10.0))
                                                .py(px(4.0))
                                                .rounded(px(5.0))
                                                .border_1()
                                                .border_color(rgb(theme.border))
                                                .text_xs()
                                                .text_color(rgb(theme.text_secondary))
                                                .cursor_pointer()
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, _w, cx| {
                                                        this.quick_cmd_form_open = false;
                                                        this.quick_cmd_editing_id = None;
                                                        cx.notify();
                                                    }),
                                                )
                                                .child("取消"),
                                        )
                                        .child(
                                            div()
                                                .id("qcmd-form-save")
                                                .px(px(12.0))
                                                .py(px(4.0))
                                                .rounded(px(5.0))
                                                .bg(rgb(theme.accent))
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(0xffffff))
                                                .cursor_pointer()
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, _w, cx| {
                                                        this.save_quick_snippet_form(cx);
                                                    }),
                                                )
                                                .child(if is_editing { "保存" } else { "添加" }),
                                        ),
                                ),
                        )
                    } else {
                        None
                    })
                    .child({
                        let qcmd_scroll = self.scroll_handle("sidebar:quick-cmd");
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .w_full()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(list.track_scroll(&qcmd_scroll))
                            .children(render_v_scrollbar(&qcmd_scroll, theme))
                            .children((!can_send_directly && !self.quick_cmd_form_open).then(|| {
                                let glass_bg = if is_dark {
                                    rgba(0x0f172ad8)
                                } else {
                                    rgba(0xf8fafcd8)
                                };
                                div()
                                    .absolute()
                                    .inset_0()
                                    .occlude()
                                    .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| {
                                        cx.stop_propagation();
                                    })
                                    .overflow_hidden()
                                    .rounded(px(8.0))
                                    .bg(glass_bg)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .p(px(12.0))
                                    .on_mouse_down(MouseButton::Left, |_ev, _w, cx| {
                                        cx.stop_propagation();
                                    })
                                    .child(
                                        div()
                                            .w_full()
                                            .max_w_full()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .p(px(14.0))
                                            .rounded(px(10.0))
                                            .bg(rgb(theme.bg_surface))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .shadow_md()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(icon(ICON_BROADCAST, 20.0, theme.accent))
                                            .child(
                                                div()
                                                    .w_full()
                                                    .text_center()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(theme.text_primary))
                                                    .child("请先聚焦终端"),
                                            )
                                            .child(
                                                div()
                                                    .w_full()
                                                    .text_center()
                                                    .text_size(px(11.0))
                                                    .text_color(rgb(theme.text_secondary))
                                                    .child("当前页签不是终端。请切换到本地或 SSH 终端页签，或开启「命令广播」后再点击发送快捷指令。"),
                                            ),
                                    )
                            }))
                    }),
            )
    }

    pub(super) fn public_cmd_item_matches(group_name: &str, item: &PublicCommandItem, filter: &str) -> bool {
        filter.is_empty()
            || group_name.to_lowercase().contains(filter)
            || item.label.to_lowercase().contains(filter)
            || item.command.to_lowercase().contains(filter)
            || item.search_en.to_lowercase().contains(filter)
    }

    pub(super) fn count_matching_public_cmds(group: &PublicCommandGroup, filter: &str) -> usize {
        let direct = group
            .items
            .iter()
            .filter(|i| Self::public_cmd_item_matches(&group.name, i, filter))
            .count();
        let nested: usize = group
            .children
            .iter()
            .map(|c| Self::count_matching_public_cmds(c, filter))
            .sum();
        direct + nested
    }

    pub(super) fn render_public_cmd_group(
        &self,
        group: &PublicCommandGroup,
        depth: usize,
        filter: &str,
        id_counter: &mut usize,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let total_matches = Self::count_matching_public_cmds(group, filter);
        if total_matches == 0 {
            return None;
        }
        let header_id = *id_counter;
        *id_counter += 1;

        let is_open = !filter.is_empty() || self.quick_cmd_expanded_cats.contains(&group.key);
        let group_key = group.key.clone();
        let indent = (depth as f32) * 12.0;

        let mut container = div().flex().flex_col().gap(px(2.0)).child(
            div()
                .id(("qcat", header_id))
                .ml(px(indent))
                .px(px(8.0))
                .py(px(if depth == 0 { 6.0 } else { 4.5 }))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _window, cx| {
                        if this.quick_cmd_expanded_cats.contains(&group_key) {
                            this.quick_cmd_expanded_cats.remove(&group_key);
                        } else {
                            this.quick_cmd_expanded_cats.insert(group_key.clone());
                        }
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(icon(
                            if is_open {
                                ICON_CHEVRON_DOWN
                            } else {
                                ICON_CHEVRON_RIGHT
                            },
                            11.0,
                            theme.text_muted,
                        ))
                        .child(
                            div()
                                .min_w_0()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_xs()
                                .font_weight(if depth == 0 {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(rgb(if depth == 0 {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                }))
                                .child(group.name.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_muted))
                        .child(format!("{total_matches}")),
                ),
        );

        if is_open {
            let matching_direct: Vec<&PublicCommandItem> = group
                .items
                .iter()
                .filter(|i| Self::public_cmd_item_matches(&group.name, i, filter))
                .collect();
            let display_limit = if filter.is_empty() { 60 } else { 120 };
            let item_indent = ((depth + 1) as f32) * 12.0;

            for item in matching_direct.iter().take(display_limit) {
                let row_id = *id_counter;
                *id_counter += 1;
                let cmd_owned = item.command.clone();
                let lbl_owned = item.label.clone();
                let lbl_confirm = item.label.clone();
                let cmd_disp = item.command.clone();
                container = container.child(
                    div()
                        .id(("qcmd", row_id))
                        .ml(px(item_indent))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                let enter = !cmd_owned.ends_with(' ');
                                this.request_send_quick_command(
                                    None,
                                    lbl_confirm.clone(),
                                    cmd_owned.clone(),
                                    enter,
                                    cx,
                                );
                            }),
                        )
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_xs()
                                .text_color(rgb(theme.text_primary))
                                .child(lbl_owned),
                        )
                        .child(
                            div()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(10.5))
                                .text_color(rgb(theme.text_muted))
                                .child(cmd_disp),
                        ),
                );
            }
            if matching_direct.len() > display_limit {
                container = container.child(
                    div()
                        .ml(px(item_indent))
                        .px(px(8.0))
                        .py(px(4.0))
                        .text_size(px(10.5))
                        .text_color(rgb(theme.text_muted))
                        .child(format!(
                            "... 共 {} 条，请输入关键字筛选更多",
                            matching_direct.len()
                        )),
                );
            }

            for child in &group.children {
                if let Some(child_el) = self.render_public_cmd_group(
                    child,
                    depth + 1,
                    filter,
                    id_counter,
                    theme,
                    cx,
                ) {
                    container = container.child(child_el);
                }
            }
        }

        Some(container)
    }
}
