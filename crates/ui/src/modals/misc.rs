//! 通用弹窗：Ctrl+K 全局快速搜索、主机属性详情、连接历史、快捷指令发送确认、进程/端口详情与插件重启提示。

use super::*;

impl HyperShellWorkspace {
    pub(super) fn render_plugin_restart_modal(
        &self,
        force_mandatory: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.text_primary))
                    .child(if force_mandatory {
                        "需要立即重启 HyperShell"
                    } else {
                        "插件变更需要重启生效"
                    }),
            );

        if !force_mandatory {
            header = header.child(
                div()
                    .id("plugin-restart-close-x")
                    .w(px(24.0))
                    .h(px(24.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
            );
        }

        let mut footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.0));

        if !force_mandatory {
            footer = footer.child(
                div()
                    .id("plugin-restart-later")
                    .px(px(14.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_secondary))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child("稍后重启"),
            );
        }

        footer = footer.child(
            div()
                .id("plugin-restart-now")
                .px(px(16.0))
                .py(px(7.0))
                .rounded(px(6.0))
                .bg(rgb(theme.accent))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(0xffffff))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, _cx| {
                        this.restart_application();
                    }),
                )
                .child("立即重启软件"),
        );

        div()
            .w(px(440.0))
            .p(px(20.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .on_mouse_down(MouseButton::Left, |_ev, _window, cx| {
                cx.stop_propagation();
            })
            .child(header)
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_secondary))
                    .child(if force_mandatory {
                        "检测到您已对插件执行了安装、更新、卸载或启停操作。关闭插件管理前必须重启软件，以确保所有插件权限、接口与界面状态完全生效。"
                    } else {
                        "插件状态已更新，需要重启软件后完全生效。若您还需要继续操作其他插件，可点击右上角关闭或「稍后重启」，关闭插件管理页签时会再次提示重启。"
                    }),
            )
            .child(footer)
    }

    pub(super) fn render_quick_cmd_confirm_modal(
        &self,
        snippet_id: Option<&str>,
        title: &str,
        command: &str,
        execute_enter: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_broadcast = self.broadcast_enabled;
        let target_desc = if is_broadcast {
            let names: Vec<String> = self
                .tabs
                .iter()
                .filter(|t| self.broadcast_target_tabs.contains(&t.id))
                .map(|t| t.title.to_string())
                .collect();
            if names.is_empty() {
                "广播模式：当前未选择任何目标终端".to_string()
            } else {
                format!("广播模式：将同步发送至 {} 个终端（{}）", names.len(), names.join("、"))
            }
        } else {
            let active_name = self
                .active_tab_id
                .and_then(|aid| self.tabs.iter().find(|t| t.id == aid))
                .map(|t| t.title.to_string())
                .unwrap_or_else(|| "当前终端".to_string());
            format!("目标终端：{active_name}")
        };

        let mut cmd_box = div()
            .id("qcmd-confirm-preview")
            .max_h(px(180.0))
            .p(px(10.0))
            .rounded(px(6.0))
            .bg(rgb(theme.bg_canvas))
            .border_1()
            .border_color(rgb(theme.border))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(3.0));
        for line in command.lines() {
            cmd_box = cmd_box.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_primary))
                    .child(line.to_string()),
            );
        }

        let sid_fill = snippet_id.map(|s| s.to_string());
        let cmd_fill = command.to_string();
        let sid_exec = snippet_id.map(|s| s.to_string());
        let cmd_exec = command.to_string();

        div()
            .w(px(460.0))
            .p(px(18.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .on_mouse_down(MouseButton::Left, |_ev, _w, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(format!("确认发送指令：{}", title)),
                    )
                    .child(
                        div()
                            .id("qcmd-confirm-close")
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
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
            .child(
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_broadcast {
                        theme.bg_active
                    } else {
                        theme.bg_canvas
                    }))
                    .border_1()
                    .border_color(rgb(if is_broadcast {
                        theme.accent
                    } else {
                        theme.border
                    }))
                    .text_xs()
                    .text_color(rgb(if is_broadcast {
                        theme.accent
                    } else {
                        theme.text_secondary
                    }))
                    .child(target_desc),
            )
            .child(wrap_v_scroll(
                cmd_box,
                &self.scroll_handle("modal:qcmd-confirm"),
                false,
                theme,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("qcmd-confirm-cancel")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_secondary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("取消"),
                    )
                    .child(
                        div()
                            .id("qcmd-confirm-fill")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    if let Some(ref sid) = sid_fill {
                                        this.record_quick_snippet_use(sid);
                                    }
                                    this.send_command_to_active_or_broadcast(&cmd_fill, false, cx);
                                }),
                            )
                            .child("仅填入"),
                    )
                    .child(
                        div()
                            .id("qcmd-confirm-send")
                            .px(px(14.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    if let Some(ref sid) = sid_exec {
                                        this.record_quick_snippet_use(sid);
                                    }
                                    this.send_command_to_active_or_broadcast(
                                        &cmd_exec,
                                        execute_enter,
                                        cx,
                                    );
                                }),
                            )
                            .child("确认发送"),
                    ),
            )
    }

    pub(super) fn render_quick_search_modal(
        &self,
        input: &gpui::Entity<crate::text_input::TextInput>,
        selected_idx: usize,
        theme: &AppTheme,
        _locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = input.read(cx).value().trim().to_ascii_lowercase();
        let mut results = div()
            .id("qs-results-scroll")
            .max_h(px(320.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .py(px(4.0));

        let mut flat_idx: usize = 0;

        for tab in self.tabs.iter().filter(|tab| {
            matches!(tab.kind, SessionKind::Local | SessionKind::Ssh)
                && (query.is_empty() || tab.title.to_ascii_lowercase().contains(&query))
        }) {
            let is_sel = flat_idx == selected_idx;
            let tab_id = tab.id;
            let title = tab.title.clone();
            let row_idx = flat_idx;
            flat_idx += 1;
            results = results.child(
                div()
                    .id(("qs-item", row_idx))
                    .mx(px(6.0))
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_sel { theme.bg_active } else { theme.bg_surface }))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .hover(move |st| st.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.select_tab(tab_id, window, cx);
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_TERMINAL, 14.0, theme.text_secondary))
                    .child(div().text_xs().text_color(rgb(theme.text_primary)).child(title))
                    .child(
                        div()
                            .ml_auto()
                            .text_size(px(10.0))
                            .text_color(rgb(theme.text_muted))
                            .child("已打开"),
                    ),
            );
        }

        for host in &self.ssh_hosts {
            if !query.is_empty()
                && !host.name.to_ascii_lowercase().contains(&query)
                && !host.hostname.to_ascii_lowercase().contains(&query)
                && !host.group_name.to_ascii_lowercase().contains(&query)
                && !host.username.to_ascii_lowercase().contains(&query)
            {
                continue;
            }
            let is_sel = flat_idx == selected_idx;
            let h = host.clone();
            let row_idx = flat_idx;
            flat_idx += 1;
            results = results.child(
                div()
                    .id(("qs-item", row_idx))
                    .mx(px(6.0))
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_sel {
                        theme.bg_active
                    } else {
                        theme.bg_surface
                    }))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .hover(move |st| st.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.modal = ActiveModal::None;
                            this.open_ssh_tab(h.clone(), window, cx);
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .w(px(3.0))
                                    .h(px(26.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(rgb(if is_sel {
                                        theme.accent
                                    } else {
                                        theme.bg_surface
                                    })),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(host.name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .px(px(7.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_secondary))
                            .child("SSH"),
                    ),
            );
        }

        {
            for shell in &self.local_shells {
                if !query.is_empty() && !shell.label.to_ascii_lowercase().contains(&query) {
                    continue;
                }
                let is_sel = flat_idx == selected_idx;
                let s = shell.clone();
                let row_idx = flat_idx;
                flat_idx += 1;
                results = results.child(
                    div()
                        .id(("qs-item", row_idx))
                        .mx(px(6.0))
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(if is_sel {
                            theme.bg_active
                        } else {
                            theme.bg_surface
                        }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .hover(move |st| st.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                this.modal = ActiveModal::None;
                                this.open_local_tab(s.clone(), false, window, cx);
                            }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w(px(3.0))
                                        .h(px(22.0))
                                        .rounded_full()
                                        .flex_shrink_0()
                                        .bg(rgb(if is_sel {
                                            theme.accent
                                        } else {
                                            theme.bg_surface
                                        })),
                                )
                                .child(icon(ICON_TERMINAL, 14.0, theme.text_secondary))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme.text_primary))
                                        .child(shell.label.clone()),
                                ),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_size(px(10.0))
                                .text_color(rgb(theme.text_muted))
                                .child("LOCAL"),
                        ),
                );
            }
        }

        if flat_idx == 0 {
            results = results.child(
                div()
                    .py(px(24.0))
                    .flex()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("未找到匹配的终端或主机"),
            );
        }

        div()
            .w(px(480.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(12.0))
                    .py(px(10.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(icon(crate::icons::ICON_SEARCH, 15.0, theme.accent))
                    .child(div().flex_1().child(input.clone()))
                    .child(
                        div()
                            .id("qs-esc-btn")
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_size(px(10.0))
                            .text_color(rgb(theme.text_muted))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("ESC"),
                    ),
            )
            .child(wrap_v_scroll(
                results,
                &self.scroll_handle("modal:quick-search"),
                false,
                theme,
            ))
            .child(
                div()
                    .px(px(14.0))
                    .py(px(8.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .bg(rgb(theme.bg_canvas))
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("↑↓ navigate")
                    .child("Enter connect")
                    .child("Esc close"),
            )
    }

    pub(super) fn render_host_properties_modal(
        &self,
        host_id: &str,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let host = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned();
        let history = self
            .storage
            .list_connection_history(Some(host_id), 50)
            .unwrap_or_default();
        let conn_count = history.len();
        let last_connected = history
            .first()
            .map(|e| e.connected_at.clone())
            .unwrap_or_else(|| "暂无连接记录".into());

        let prop_row = |label: &str, val: String, mono: bool| {
            let mut val_div = div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.text_primary));
            if mono {
                val_div = val_div.font_family("Consolas");
            }
            div()
                .py(px(5.0))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(132.0))
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child(label.to_string()),
                )
                .child(val_div.child(val))
        };

        let mut card = div()
            .w(px(540.0))
            .max_h(px(680.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(4.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("主机属性"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child({
                                let hid_refresh = host_id.to_string();
                                let loading = self.host_props_loading.contains(host_id);
                                div()
                                    .id("refresh-host-props")
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.refresh_host_properties(hid_refresh.clone(), cx);
                                        }),
                                    )
                                    .child(if loading { "采集中..." } else { "重新采集" })
                            })
                            .child(
                                div()
                                    .id("close-host-props")
                                    .p(px(4.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                            ),
                    ),
            );

        if let Some(h) = host {
            let auth_desc = match (
                h.identity_file.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                h.password.as_deref().filter(|s| !s.is_empty()),
            ) {
                (Some(key), Some(_)) => format!("私钥 ({key}) + 密码已配置"),
                (Some(key), None) => format!("私钥 ({key})"),
                (None, Some(_)) => "密码已配置".into(),
                (None, None) => "未配置凭据".into(),
            };
            let color_hex = h.color.clone();
            let color_val = parse_hex_color(&h.color, theme.success);
            let h_edit = h.clone();
            let h_ssh = h.clone();
            let h_sftp_id = h.id.clone();

            let mut scroll_content = div()
                .id("host-props-scroll")
                .track_scroll(&self.host_props_scroll)
                .flex_1()
                .min_h_0()
                .pr(px(12.0))
                .flex()
                .flex_col()
                .overflow_y_scroll();

            scroll_content = scroll_content
                .child(prop_row("主机名", h.name.clone(), false))
                .child(prop_row("用户名", h.username.clone(), true))
                .child(prop_row("分组", h.group_name.clone(), false))
                .child(prop_row("认证方式", auth_desc, false))
                .child(
                    div()
                        .py(px(5.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(132.0))
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child("颜色标记"),
                        )
                        .child(if h.color.trim().is_empty() {
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child("未设置")
                        } else {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .w(px(12.0))
                                        .h(px(12.0))
                                        .rounded_full()
                                        .bg(rgb(color_val)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_family("Consolas")
                                        .text_color(rgb(theme.text_primary))
                                        .child(color_hex),
                                )
                        }),
                )
                .child(prop_row("累计连接次数", format!("{conn_count} 次"), false))
                .child(prop_row("最近连接时间", last_connected, true));

            let sys_loading = self.host_props_loading.contains(host_id);
            let sys_err = self.host_props_error.get(host_id);
            let sys_props = self.host_props_cache.get(host_id);

            scroll_content = scroll_content.child(
                div()
                    .pt(px(8.0))
                    .pb(px(2.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.accent))
                    .child("系统信息"),
            );

            if let Some(p) = sys_props {
                scroll_content = scroll_content
                    .child(prop_row("操作系统", p.os_name.clone(), false))
                    .child(prop_row("主机名", p.hostname.clone(), true))
                    .child(prop_row("内核版本", p.kernel.clone(), true))
                    .child(prop_row("系统架构", p.arch.clone(), true))
                    .child(prop_row("处理器", p.cpu.clone(), false))
                    .child(prop_row("内存", p.memory.clone(), true))
                    .child(prop_row("运行时间", hypershell_core::format_uptime(&p.uptime, self.settings.locale), true))
                    .child(
                        div()
                            .pt(px(8.0))
                            .pb(px(2.0))
                            .border_b_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.accent))
                            .child("SSH 协商算法"),
                    )
                    .child(prop_row(
                        "密钥交换算法",
                        p.kex_algorithm.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "主机密钥算法",
                        p.host_key_algorithm.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "加密算法 (C→S)",
                        p.cipher_c2s.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "消息认证码 (C→S)",
                        p.mac_c2s.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "加密算法 (S→C)",
                        p.cipher_s2c.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "消息认证码 (S→C)",
                        p.mac_s2c.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(
                        div()
                            .pt(px(6.0))
                            .text_size(px(11.0))
                            .font_family("Consolas")
                            .text_color(rgb(theme.text_muted))
                            .child(format!("采集时间: {}", p.collected_at)),
                    );
            } else if sys_loading {
                scroll_content = scroll_content.child(
                    div()
                        .py(px(6.0))
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child("正在通过 SSH 采集系统信息..."),
                );
            } else if let Some(err) = sys_err {
                scroll_content = scroll_content.child(
                    div()
                        .py(px(6.0))
                        .text_xs()
                        .text_color(rgb(theme.danger))
                        .child(format!("采集失败: {err}")),
                );
            } else {
                scroll_content = scroll_content.child(
                    div()
                        .py(px(6.0))
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child("暂无已缓存的系统信息。连接 SSH 后将自动采集保存，或点击右上角「重新采集」。"),
                );
            }

            card = card.child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(scroll_content)
                    .children(render_v_scrollbar(&self.host_props_scroll, theme)),
            );

            card = card
                .child(
                    div()
                        .pt(px(10.0))
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("props-edit-host")
                                .px(px(11.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .text_color(rgb(theme.text_primary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, window, cx| {
                                        this.open_host_form(Some(&h_edit), window, cx);
                                    }),
                                )
                                .child("编辑主机"),
                        )
                        .children(
                            self.slot_contributions(PluginSlot::HostPropertiesAction)
                                .into_iter()
                                .enumerate()
                                .map(|(idx, (plg, contrib))| {
                                    let pid = plg.id.clone();
                                    let cid = contrib.id.clone();
                                    let hid = h_sftp_id.clone();
                                    let label = contrib.label.clone();
                                    div()
                                        .id(("props-plg-action", idx))
                                        .px(px(11.0))
                                        .py(px(5.0))
                                        .rounded(px(6.0))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .text_xs()
                                        .text_color(rgb(theme.text_primary))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _window, cx| {
                                                this.dispatch_host_properties_contribution(
                                                    &pid,
                                                    &cid,
                                                    hid.clone(),
                                                    cx,
                                                );
                                            }),
                                        )
                                        .child(label)
                                }),
                        )
                        .child(
                            div()
                                .id("props-connect-ssh")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.accent))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(0xffffff))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, window, cx| {
                                        this.modal = ActiveModal::None;
                                        this.open_ssh_tab(h_ssh.clone(), window, cx);
                                    }),
                                )
                                .child("连接 SSH"),
                        ),
                );
        } else {
            card = card.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("未找到该主机配置"),
            );
        }

        card
    }

    pub(super) fn render_ops_detail_modal(
        &self,
        title: &str,
        rows: &[(String, String)],
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut list = div()
            .id("ops-detail-scroll")
            .max_h(px(420.0))
            .flex()
            .flex_col()
            .overflow_y_scroll();

        for (idx, (label, val)) in rows.iter().enumerate() {
            let copy_val = val.clone();
            list = list.child(
                div()
                    .py(px(7.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div()
                            .w(px(108.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child(label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .font_family("Consolas")
                            .text_color(rgb(theme.text_primary))
                            .child(val.clone()),
                    )
                    .child(
                        div()
                            .id(("ops-detail-copy", idx))
                            .w(px(22.0))
                            .h(px(22.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        let _ = cb.set_text(copy_val.clone());
                                        this.status_message = format!("已复制: {copy_val}").into();
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(icon(ICON_COPY, 12.0, theme.text_muted)),
                    ),
            );
        }

        div()
            .w(px(560.0))
            .max_h(px(560.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(4.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(title.to_string()),
                    )
                    .child(
                        div()
                            .id("ops-detail-close")
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_muted)),
                    ),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("modal:ops-detail"),
                false,
                theme,
            ))
    }

    pub(super) fn render_connection_history_modal(
        &self,
        host_id: Option<&str>,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let host_obj = host_id.and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id).cloned());
        let title_str = match &host_obj {
            Some(h) => format!("连接历史 · {}", h.name),
            None => "连接历史".into(),
        };
        let entries = self
            .storage
            .list_connection_history(host_id, 50)
            .unwrap_or_default();
        let host_id_clear = host_id.map(str::to_string);

        let mut list = div()
            .id("conn-history-scroll")
            .max_h(px(300.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(4.0));

        if entries.is_empty() {
            list = list.child(
                div()
                    .py(px(16.0))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无连接历史记录"),
            );
        } else {
            for (idx, item) in entries.into_iter().enumerate() {
                list = list.child(
                    div()
                        .id(("hist-row", idx))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(rgb(theme.bg_canvas))
                        .border_1()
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
                                .child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_active))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.accent))
                                        .child(item.kind.to_uppercase()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.text_primary))
                                        .child(item.target),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(item.connected_at),
                        ),
                );
            }
        }

        let mut footer = div()
            .pt(px(8.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .id("hist-clear-btn")
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(rgb(theme.danger))
                    .text_xs()
                    .text_color(rgb(theme.danger))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            let _ = this
                                .storage
                                .clear_connection_history(host_id_clear.as_deref());
                            this.status_message = "已清空连接历史".into();
                            cx.notify();
                        }),
                    )
                    .child("清空历史"),
            );

        let mut right_btns = div().flex().items_center().gap(px(8.0));
        if let Some(h) = host_obj {
            right_btns = right_btns.child(
                div()
                    .id("hist-reconnect-btn")
                    .px(px(12.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.accent))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0xffffff))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.modal = ActiveModal::None;
                            this.open_ssh_tab(h.clone(), window, cx);
                        }),
                    )
                    .child("重新连接"),
            );
        }
        right_btns = right_btns.child(
            div()
                .id("hist-close-btn")
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(rgb(theme.border))
                .text_xs()
                .text_color(rgb(theme.text_secondary))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.modal = ActiveModal::None;
                        cx.notify();
                    }),
                )
                .child("关闭"),
        );
        footer = footer.child(right_btns);

        div()
            .w(px(500.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(title_str),
                    )
                    .child(
                        div()
                            .id("close-conn-history")
                            .p(px(4.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                    ),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("modal:conn-history"),
                false,
                theme,
            ))
            .child(footer)
    }
}
