//! 顶部多终端实时命令广播条与右侧边栏分发器。

use super::*;

impl HyperShellWorkspace {
    pub(crate) fn send_command_to_active_or_broadcast(
        &mut self,
        cmd: &str,
        execute_enter: bool,
        cx: &mut Context<Self>,
    ) {
        let normalized = cmd.replace("\r\n", "\n").replace('\n', "\r");
        let payload = if execute_enter && !normalized.ends_with('\r') {
            format!("{normalized}\r")
        } else {
            normalized
        };

        if self.broadcast_enabled && self.has_capability(PluginCapability::CommandBroadcast) {
            let mut sent = 0usize;
            for tab in &self.tabs {
                if self.broadcast_target_tabs.contains(&tab.id) {
                    if let TabBody::Terminal { view, .. } = &tab.body {
                        view.read(cx).send_text(&payload);
                        sent += 1;
                    }
                }
            }
            self.status_message = if sent == 0 {
                "广播已开启，但没有选中任何终端：请在上方点选要广播的终端会话".into()
            } else {
                format!("已广播命令至 {sent} 个终端").into()
            };
            cx.notify();
            return;
        }

        if !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法发送指令",
                "请先聚焦在终端页签下，或开启「命令广播」后再发送",
                cx,
            );
            cx.notify();
            return;
        }

        if let Some(active_id) = self.active_tab_id {
            if let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) {
                if let TabBody::Terminal { view, .. } = &tab.body {
                    view.read(cx).send_text(&payload);
                    let first_line = cmd.lines().next().unwrap_or(cmd).trim();
                    self.status_message = format!("已发送命令: {first_line}").into();
                    cx.notify();
                    return;
                }
            }
        }

        cx.notify();
    }

    pub(crate) fn render_broadcast_bar(
        &self,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !self.broadcast_enabled || !self.has_capability(PluginCapability::CommandBroadcast) {
            return None;
        }

        let term_tabs: Vec<(usize, String)> = self
            .tabs
            .iter()
            .filter(|t| matches!(t.body, TabBody::Terminal { .. }))
            .map(|t| (t.id, t.title.to_string()))
            .collect();
        let all_ids: Vec<usize> = term_tabs.iter().map(|(id, _)| *id).collect();
        let total = term_tabs.len();
        let selected_count = term_tabs
            .iter()
            .filter(|(id, _)| self.broadcast_target_tabs.contains(id))
            .count();

        let mut chips = div()
            .id("bcast-chips-strip")
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0));

        if term_tabs.is_empty() {
            chips = chips.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无可广播的终端会话"),
            );
        } else {
            for (tid, title) in term_tabs {
                let is_sel = self.broadcast_target_tabs.contains(&tid);
                chips = chips.child(
                    div()
                        .id(("bcast-chip", tid))
                        .flex_shrink_0()
                        .px(px(9.0))
                        .py(px(3.0))
                        .rounded(px(99.0))
                        .bg(if is_sel {
                            rgb(theme.bg_active)
                        } else {
                            rgb(theme.bg_canvas)
                        })
                        .border_1()
                        .border_color(if is_sel {
                            rgb(theme.accent)
                        } else {
                            rgb(theme.border)
                        })
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .text_xs()
                        .text_color(if is_sel {
                            rgb(theme.accent)
                        } else {
                            rgb(theme.text_secondary)
                        })
                        .cursor_pointer()
                        .hover(move |s| s.border_color(rgb(theme.accent)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                if let Some(pos) =
                                    this.broadcast_target_tabs.iter().position(|&x| x == tid)
                                {
                                    this.broadcast_target_tabs.remove(pos);
                                } else {
                                    this.broadcast_target_tabs.push(tid);
                                }
                                this.sync_broadcast_router();
                                cx.notify();
                            }),
                        )
                        .child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgb(if is_sel {
                                    theme.success
                                } else {
                                    theme.text_muted
                                })),
                        )
                        .child(div().whitespace_nowrap().child(title)),
                );
            }
        }

        Some(
            div()
                .w_full()
                .flex_shrink_0()
                .px(px(12.0))
                .py(px(6.0))
                .bg(rgb(theme.bg_surface))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .id("bcast-live-badge")
                        .flex_shrink_0()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(5.0))
                        .bg(rgb(theme.bg_active))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .tooltip(text_tooltip(
                            "在当前聚焦终端中输入或粘贴命令，将实时同步到所有已选中的终端",
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .child(icon(ICON_BROADCAST, 12.5, theme.accent))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.accent))
                                .child("广播中"),
                        ),
                )
                .child(chips)
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            div()
                                .id("bcast-select-all")
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .text_size(px(10.5))
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        this.broadcast_target_tabs = all_ids.clone();
                                        this.sync_broadcast_router();
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_CHECK_ALL, 11.0, theme.text_secondary))
                                .child("全选"),
                        )
                        .child(
                            div()
                                .id("bcast-clear-all")
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .text_size(px(10.5))
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.broadcast_target_tabs.clear();
                                        this.sync_broadcast_router();
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_TRASH, 11.0, theme.text_secondary))
                                .child("清空"),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.text_muted))
                                .child(format!("{selected_count}/{total}")),
                        )
                        .child(
                            div()
                                .id("bcast-close-bar")
                                .w(px(22.0))
                                .h(px(22.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .tooltip(text_tooltip(
                                    "关闭广播模式",
                                    theme.bg_surface,
                                    theme.border,
                                    theme.text_primary,
                                ))
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.broadcast_enabled = false;
                                        this.sync_broadcast_router();
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_CLOSE, 12.0, theme.text_muted)),
                        ),
                ),
        )
    }

    pub(crate) fn render_right_sidebar(
        &self,
        theme: &AppTheme,
        _locale: Locale,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        match &self.right_sidebar {
            RightSidebarMode::None => None,
            RightSidebarMode::QuickCommands => Some(self.render_quick_commands_sidebar(theme, cx)),
            RightSidebarMode::HostMonitor(host_id) => {
                Some(self.render_right_monitor_sidebar(host_id.clone(), theme, cx))
            }
        }
    }
}
