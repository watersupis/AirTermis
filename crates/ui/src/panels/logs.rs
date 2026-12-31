//! 全局系统日志与 MCP 调用审计明细面板（含 SFTP 历史撤销入口）。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn render_logs_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let filtered: Vec<_> = self
            .logs
            .iter()
            .filter(|log| match self.log_filter {
                LogFilter::All => true,
                LogFilter::Mcp => log.source == "mcp",
                LogFilter::Ssh => log.source == "ssh" || log.source == "sftp",
                LogFilter::Error => log.level == "ERROR" || log.level == "WARN",
            })
            .collect();

        let mut rows = div()
            .id("logs-table-scroll")
            .flex_1()
            .min_h_0()
            .p(px(10.0))
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .overflow_y_scroll();

        for log in filtered {
            let level_color = match log.level.as_str() {
                "ERROR" => theme.danger,
                "WARN" => theme.warning,
                _ => theme.success,
            };
            let sftp_undo_info: Option<(u64, bool)> = if log.source == "sftp" {
                log.detail
                    .as_deref()
                    .and_then(|d| d.strip_prefix("sftp_op:"))
                    .and_then(|id_str| id_str.parse::<u64>().ok())
                    .and_then(|op_id| {
                        self.global_sftp_logs
                            .iter()
                            .find(|r| r.id == op_id && r.undo_action.is_some())
                            .map(|r| (op_id, r.undone))
                    })
            } else {
                None
            };

            let mut row = div()
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .text_xs()
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .child(
                    div()
                        .w(px(130.0))
                        .flex_shrink_0()
                        .text_color(rgb(theme.text_muted))
                        .child(log.timestamp.clone()),
                )
                .child(
                    div()
                        .w(px(46.0))
                        .flex_shrink_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(level_color))
                        .child(log.level.clone()),
                )
                .child(
                    div()
                        .px(px(5.0))
                        .py(px(1.0))
                        .flex_shrink_0()
                        .rounded(px(3.0))
                        .bg(rgb(theme.bg_active))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.accent))
                        .child(log.source.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(rgb(theme.text_primary))
                        .child(log.message.clone()),
                );

            if let Some(ref detail_txt) = log.detail {
                if !detail_txt.trim().is_empty() && !detail_txt.starts_with("sftp_op:") {
                    let detail_owned = detail_txt.clone();
                    let title_owned = format!("日志明细 · {} ({})", log.source, log.timestamp);
                    let msg_owned = log.message.clone();
                    let accent = theme.accent;
                    let border = theme.border;
                    let bg_canvas = theme.bg_canvas;
                    let bg_active = theme.bg_active;
                    row = row.child(
                        div()
                            .id(("log-detail-btn", log.id as usize))
                            .px(px(8.0))
                            .py(px(2.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .bg(rgb(bg_canvas))
                            .border_1()
                            .border_color(rgb(border))
                            .text_size(px(10.5))
                            .text_color(rgb(accent))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(bg_active)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    let mut modal_rows = vec![("摘要".to_string(), msg_owned.clone())];
                                    for line in detail_owned.lines() {
                                        if let Some((k, v)) = line.split_once(": ") {
                                            modal_rows.push((k.trim().to_string(), v.trim().to_string()));
                                        } else if !line.trim().is_empty() {
                                            modal_rows.push((String::new(), line.to_string()));
                                        }
                                    }
                                    this.modal = crate::workspace::ActiveModal::OpsDetail {
                                        title: title_owned.clone(),
                                        rows: modal_rows,
                                    };
                                    cx.notify();
                                }),
                            )
                            .child("明细"),
                    );
                }
            }

            if let Some((op_id, undone)) = sftp_undo_info {
                if undone {
                    row = row.child(
                        div()
                            .px(px(7.0))
                            .py(px(2.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_canvas))
                            .text_size(px(10.5))
                            .text_color(rgb(theme.text_muted))
                            .child("已撤销"),
                    );
                } else {
                    let accent = theme.accent;
                    let border = theme.border;
                    let bg_canvas = theme.bg_canvas;
                    let bg_active = theme.bg_active;
                    row = row.child(
                        div()
                            .id(("log-sftp-undo", op_id as usize))
                            .px(px(8.0))
                            .py(px(2.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .bg(rgb(bg_canvas))
                            .border_1()
                            .border_color(rgb(border))
                            .text_size(px(10.5))
                            .text_color(rgb(accent))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(bg_active)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.undo_global_sftp_log(op_id, cx);
                                }),
                            )
                            .child("撤销"),
                    );
                }
            }

            rows = rows.child(row);
        }

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .p(px(14.0))
            .gap(px(10.0))
            .bg(rgb(theme.bg_canvas))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(icon(ICON_LOGS, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(t(locale, "System Logs")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                pill_button("log-all", "All", theme, self.log_filter == LogFilter::All)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.log_filter = LogFilter::All;
                                            cx.notify();
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("log-mcp", "MCP", theme, self.log_filter == LogFilter::Mcp)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.log_filter = LogFilter::Mcp;
                                            cx.notify();
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("log-ssh", "SSH/SFTP", theme, self.log_filter == LogFilter::Ssh)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.log_filter = LogFilter::Ssh;
                                            cx.notify();
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("log-err", "Errors", theme, self.log_filter == LogFilter::Error)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.log_filter = LogFilter::Error;
                                            cx.notify();
                                        }),
                                    ),
                            )
                            .child(
                                super::refresh_pill_button(
                                    "log-refresh",
                                    "log-refresh-spin",
                                    t(locale, "Refresh"),
                                    theme,
                                    self.refreshing_tags.contains("logs"),
                                )
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.trigger_refresh_pulse("logs", cx);
                                        this.refresh_logs(cx);
                                    }),
                                ),
                            )
                            .child(
                                pill_button("log-clear", t(locale, "Clear"), theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.clear_logs(cx);
                                        }),
                                    ),
                            ),
                    ),
            )
            .child(wrap_v_scroll(
                rows,
                &self.scroll_handle("panel:sys-logs"),
                true,
                theme,
            ))
    }
}
