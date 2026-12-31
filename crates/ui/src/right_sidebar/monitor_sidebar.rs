//! 右侧折叠式主机实时监控侧栏。

use super::*;

impl AirTermisWorkspace {
    pub(super) fn render_right_monitor_sidebar(
        &self,
        host_id: String,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let host_name = self
            .ssh_hosts
            .iter()
            .find(|h| h.id == host_id)
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "当前主机".into());
        let snap = self
            .monitor_state
            .snapshots
            .iter()
            .find(|s| s.host_name == host_name);

        let cpu = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.cpu_percent)
            .unwrap_or(0.0);
        let mem_used = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.mem_used_mb)
            .unwrap_or(0);
        let mem_total = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.mem_total_mb)
            .unwrap_or(0);
        let mem_pct = if mem_total > 0 {
            (mem_used as f32 / mem_total as f32) * 100.0
        } else {
            0.0
        };
        let disk_pct = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.disk_percent)
            .unwrap_or(0.0);
        let load = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.load_avg.clone())
            .unwrap_or_else(|| "—".into());
        let uptime = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| airtermis_core::format_uptime(&m.uptime, self.settings.locale))
            .unwrap_or_else(|| "—".into());
        let avail_gb = mem_total.saturating_sub(mem_used) as f32 / 1024.0;
        let sub_tab = self.right_monitor_tab;

        let make_bar = |pct: f32, color: u32| {
            let fill_w = (pct.clamp(0.0, 100.0) / 100.0 * 124.0).max(2.0);
            div()
                .h(px(4.0))
                .w(px(124.0))
                .rounded_full()
                .bg(rgb(theme.bg_hover))
                .child(div().h_full().w(px(fill_w)).rounded_full().bg(rgb(color)))
        };

        let mut body = div()
            .id("rmon-body-scroll")
            .flex_1()
            .min_h_0()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .overflow_y_scroll();

        // Segmented sub-tabs: 概览 | 磁盘 | 网络
        let mut seg = div()
            .p(px(3.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_canvas))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .gap(px(2.0));
        for (idx, (tab_val, label)) in [
            (RightMonitorTab::Overview, "概览"),
            (RightMonitorTab::Disk, "磁盘"),
            (RightMonitorTab::Network, "网络"),
        ]
        .iter()
        .enumerate()
        {
            let active = sub_tab == *tab_val;
            let tv = *tab_val;
            seg = seg.child(
                div()
                    .id(("rmon-sub", idx))
                    .flex_1()
                    .py(px(5.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .bg(if active {
                        rgb(theme.bg_surface)
                    } else {
                        rgb(theme.bg_canvas)
                    })
                    .text_color(if active {
                        rgb(theme.text_primary)
                    } else {
                        rgb(theme.text_muted)
                    })
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            this.right_monitor_tab = tv;
                            cx.notify();
                        }),
                    )
                    .child(*label),
            );
        }
        body = body.child(seg);

        // Host title + updated status
        body = body.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded_full()
                                .bg(rgb(theme.success)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child(host_name.clone()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(theme.text_muted))
                        .child(if self.monitor_state.is_refreshing {
                            "刷新中...".to_string()
                        } else {
                            self.monitor_state.status.clone()
                        }),
                ),
        );

        match sub_tab {
            RightMonitorTab::Overview => {
                // 2x2 Metric Cards
                let row1 = div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(theme.success))
                                            .child("处理器"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme.success))
                                            .child(format!("{cpu:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!("负载 {load}")),
                            )
                            .child(make_bar(cpu, theme.success)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(theme.accent))
                                            .child("内存"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme.accent))
                                            .child(format!("{mem_pct:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!(
                                        "{:.1} MB / {:.1} GB",
                                        mem_used as f32,
                                        mem_total as f32 / 1024.0
                                    )),
                            )
                            .child(make_bar(mem_pct, theme.accent)),
                    );

                let row2 = div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(theme.warning))
                                            .child("磁盘"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme.warning))
                                            .child(format!("{disk_pct:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child("已用空间"),
                            )
                            .child(make_bar(disk_pct, theme.warning)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0xdb2777))
                                            .child("网络"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xdb2777))
                                            .child("在线"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child("SSH 实时采集"),
                            )
                            .child(make_bar(35.0, 0xdb2777)),
                    );

                let kv_card = div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_muted)).child("可用内存"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(format!("{avail_gb:.1} GB")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_muted)).child("系统负载"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(load.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_muted)).child("运行时长"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(uptime.clone()),
                            ),
                    );

                let disk_card = div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("▼ 磁盘分区"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_secondary)).child("/"))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child(format!("{disk_pct:.0}%")),
                            ),
                    )
                    .child(
                        div()
                            .h(px(5.0))
                            .w_full()
                            .rounded_full()
                            .bg(rgb(theme.bg_hover))
                            .child(
                                div()
                                    .h_full()
                                    .w(px((disk_pct.clamp(0.0, 100.0) / 100.0 * 280.0).max(4.0)))
                                    .rounded_full()
                                    .bg(rgb(theme.success)),
                            ),
                    );

                body = body.child(row1).child(row2).child(kv_card).child(disk_card);
            }
            RightMonitorTab::Disk => {
                body = body.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("根分区 (/) 使用率"),
                        )
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.warning))
                                .child(format!("{disk_pct:.1}%")),
                        )
                        .child(make_bar(disk_pct, theme.warning)),
                );
            }
            RightMonitorTab::Network => {
                body = body.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("网络与连接状态"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .child(format!("主机: {host_name}")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child(format!("系统负载: {load}")),
                        ),
                );
            }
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
                    .px(px(12.0))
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
                            .child("主机性能监控"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                self.render_select_dropdown_width(
                                    "rmon-interval", 72.0, self.monitor_state.interval_secs,
                                    vec![(2, "2 秒"), (5, "5 秒"), (10, "10 秒"), (30, "30 秒")],
                                    theme, cx, |this, secs, cx| {
                                        this.monitor_state.interval_secs = secs;
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                div()
                                    .id("rmon-refresh")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .bg(rgb(if self.monitor_state.is_refreshing {
                                        theme.bg_active
                                    } else {
                                        theme.bg_sidebar
                                    }))
                                    .tooltip(text_tooltip(
                                        if self.monitor_state.is_refreshing {
                                            "正在刷新监控..."
                                        } else {
                                            "立即刷新"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.monitor_refresh_all(cx);
                                        }),
                                    )
                                    .child(airtermis_ui_kit::refresh_icon(
                                        "rmon-refresh-spin",
                                        12.0,
                                        if self.monitor_state.is_refreshing {
                                            theme.accent
                                        } else {
                                            theme.text_secondary
                                        },
                                        self.monitor_state.is_refreshing,
                                    )),
                            )
                            .child(
                                div()
                                    .id("rmon-pause")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        if self.monitor_state.paused {
                                            "恢复自动刷新"
                                        } else {
                                            "暂停自动刷新"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.monitor_state.paused = !this.monitor_state.paused;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        if self.monitor_state.paused {
                                            ICON_PLAY
                                        } else {
                                            ICON_PAUSE
                                        },
                                        12.0,
                                        theme.text_secondary,
                                    )),
                            )
                            .child(
                                div()
                                    .id("rmon-close")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "关闭性能监控侧边栏",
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
                    ),
            )
            .child(wrap_v_scroll(
                body,
                &self.scroll_handle("sidebar:right-monitor"),
                true,
                theme,
            ))
    }
}
