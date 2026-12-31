//! 主机性能持续监控仪表盘（5 张实时折线图与时间窗口切换）。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn render_monitor_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let selected_id = self
            .monitor_state
            .selected_host_id
            .clone()
            .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));
        let selected_name = selected_id
            .as_deref()
            .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "选择主机".into());

        let dd_open = self.monitor_state.host_dropdown_open;
        let host_dropdown = div()
            .relative()
            .child(
                div()
                    .id("mon-host-dd-btn")
                    .w(px(190.0))
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(if dd_open { theme.accent } else { theme.border }))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            cx.stop_propagation();
                            this.open_dropdown_id = None;
                            this.monitor_state.host_dropdown_open =
                                !this.monitor_state.host_dropdown_open;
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
                            .child(icon(ICON_SERVER, 12.5, theme.accent))
                            .child(
                                div()
                                    .min_w_0()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(selected_name),
                            ),
                    )
                    .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
            )
            .children(dd_open.then(|| {
                let mut menu = div()
                    .absolute()
                    .top(px(32.0))
                    .left_0()
                    .w(px(190.0))
                    .max_h(px(260.0))
                    .p(px(4.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .shadow_lg()
                    .occlude()
                    .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| cx.stop_propagation())
                    .flex()
                    .flex_col()
                    .gap(px(2.0));
                for (idx, host) in self.ssh_hosts.iter().enumerate() {
                    let hid = host.id.clone();
                    let is_sel = selected_id.as_deref() == Some(host.id.as_str());
                    menu = menu.child(
                        div()
                            .id(("mon-host-opt", idx))
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(px(5.0))
                            .bg(rgb(if is_sel {
                                theme.bg_active
                            } else {
                                theme.bg_surface
                            }))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgb(if is_sel {
                                theme.accent
                            } else {
                                theme.text_primary
                            }))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    this.monitor_state.selected_host_id = Some(hid.clone());
                                    if !this.monitor_state.watched_host_ids.contains(&hid) {
                                        this.monitor_state.watched_host_ids.push(hid.clone());
                                    }
                                    this.monitor_state.host_dropdown_open = false;
                                    cx.stop_propagation();
                                    this.monitor_refresh_all(cx);
                                }),
                            )
                            .child(div().min_w_0().flex_1().whitespace_nowrap().overflow_hidden()
                                .text_ellipsis().child(host.name.clone()))
                            .child(if is_sel { "✓" } else { "" }),
                    );
                }
                gpui::deferred(menu).with_priority(10)
            }));

        let range = self.monitor_state.time_range;
        let now_ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let cutoff = now_ts.saturating_sub(range.window_secs());
        let days_mode = matches!(range, MonitorTimeRange::Days7);

        let samples: Vec<&MonitorSample> = selected_id
            .as_deref()
            .and_then(|id| self.monitor_state.history.get(id))
            .map(|v| v.iter().filter(|s| s.ts >= cutoff).collect())
            .unwrap_or_default();

        let latest_snap = selected_id
            .as_deref()
            .and_then(|id| self.monitor_state.latest_by_host.get(id));
        let latest_metrics = latest_snap.and_then(|s| s.metrics.as_ref());
        let latest_error = latest_snap.and_then(|s| s.error.as_deref());

        let timestamps: Vec<u64> = samples.iter().map(|s| s.ts).collect();
        let load_summary = latest_metrics
            .map(|m| {
                format!(
                    "1m: {:.2}  5m: {:.2}  15m: {:.2}  ·  运行: {}",
                    m.load1, m.load5, m.load15, airtermis_core::format_uptime(&m.uptime, locale)
                )
            })
            .unwrap_or_else(|| {
                latest_error
                    .map(|e| format!("采集异常: {e}"))
                    .unwrap_or_else(|| "等待数据...".into())
            });
        let cpu_summary = latest_metrics
            .map(|m| format!("{:.1}% ({} 核)", m.cpu_percent, m.cpu_cores))
            .unwrap_or_else(|| "—".into());
        let mem_summary = latest_metrics
            .map(|m| {
                let pct = if m.mem_total_mb > 0 {
                    m.mem_used_mb as f32 / m.mem_total_mb as f32 * 100.0
                } else {
                    0.0
                };
                format!("{:.1}% ({} / {} MB)", pct, m.mem_used_mb, m.mem_total_mb)
            })
            .unwrap_or_else(|| "—".into());
        let disk_summary = samples
            .last()
            .map(|s| {
                let pct = latest_metrics.map(|m| m.disk_percent).unwrap_or(0.0);
                format!(
                    "读 {:.1} KB/s · 写 {:.1} KB/s · 根分区 {:.0}%",
                    s.disk_read_kbs, s.disk_write_kbs, pct
                )
            })
            .unwrap_or_else(|| "—".into());
        let net_summary = samples
            .last()
            .map(|s| format!("上行 {:.1} KB/s · 下行 {:.1} KB/s", s.net_tx_kbs, s.net_rx_kbs))
            .unwrap_or_else(|| "—".into());

        let load_card = render_line_chart_card(
            "平均负载",
            "负载值",
            load_summary,
            timestamps.clone(),
            vec![
                ChartSeries {
                    label: "1分钟",
                    color: 0x0ea5e9,
                    values: samples.iter().map(|s| s.load1).collect(),
                },
                ChartSeries {
                    label: "5分钟",
                    color: 0x22c55e,
                    values: samples.iter().map(|s| s.load5).collect(),
                },
                ChartSeries {
                    label: "15分钟",
                    color: 0xa855f7,
                    values: samples.iter().map(|s| s.load15).collect(),
                },
            ],
            None,
            150.0,
            days_mode,
            theme,
        );

        let cpu_card = render_line_chart_card(
            "CPU",
            "单位: 百分比 (%)",
            cpu_summary,
            timestamps.clone(),
            vec![ChartSeries {
                label: "CPU 使用率",
                color: 0x0ea5e9,
                values: samples.iter().map(|s| s.cpu_pct).collect(),
            }],
            Some(100.0),
            145.0,
            days_mode,
            theme,
        );

        let mem_card = render_line_chart_card(
            "内存",
            "单位: 百分比 (%)",
            mem_summary,
            timestamps.clone(),
            vec![ChartSeries {
                label: "内存使用率",
                color: 0x22c55e,
                values: samples.iter().map(|s| s.mem_pct).collect(),
            }],
            Some(100.0),
            145.0,
            days_mode,
            theme,
        );

        let disk_card = render_line_chart_card(
            "磁盘 IO",
            "单位: KB/s",
            disk_summary,
            timestamps.clone(),
            vec![
                ChartSeries {
                    label: "读取",
                    color: 0xec4899,
                    values: samples.iter().map(|s| s.disk_read_kbs).collect(),
                },
                ChartSeries {
                    label: "写入",
                    color: 0x3b82f6,
                    values: samples.iter().map(|s| s.disk_write_kbs).collect(),
                },
            ],
            None,
            145.0,
            days_mode,
            theme,
        );

        let net_card = render_line_chart_card(
            "网络 IO",
            "单位: KB/s",
            net_summary,
            timestamps,
            vec![
                ChartSeries {
                    label: "上行",
                    color: 0xec4899,
                    values: samples.iter().map(|s| s.net_tx_kbs).collect(),
                },
                ChartSeries {
                    label: "下行",
                    color: 0x0ea5e9,
                    values: samples.iter().map(|s| s.net_rx_kbs).collect(),
                },
            ],
            None,
            145.0,
            days_mode,
            theme,
        );

        let range_bar = div()
            .p(px(2.0))
            .rounded(px(6.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .gap(px(2.0))
            .children(
                [
                    MonitorTimeRange::Live,
                    MonitorTimeRange::Hour1,
                    MonitorTimeRange::Today,
                    MonitorTimeRange::Days7,
                ]
                .into_iter()
                .enumerate()
                .map(|(idx, r)| {
                    let active = range == r;
                    div()
                        .id(("mon-range", idx))
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(4.0))
                        .text_xs()
                        .cursor_pointer()
                        .bg(rgb(if active { theme.accent } else { theme.bg_surface }))
                        .text_color(rgb(if active { 0xffffff } else { theme.text_secondary }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                this.monitor_state.time_range = r;
                                cx.notify();
                            }),
                        )
                        .child(r.label())
                }),
            );

        let cards = div()
            .id("monitor-cards-scroll")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .overflow_y_scroll()
            .child(load_card)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(div().flex_1().min_w_0().child(cpu_card))
                    .child(div().flex_1().min_w_0().child(mem_card)),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(div().flex_1().min_w_0().child(disk_card))
                    .child(div().flex_1().min_w_0().child(net_card)),
            );

        let paused = self.monitor_state.paused;

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .p(px(14.0))
            .gap(px(12.0))
            .bg(rgb(theme.bg_canvas))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if this.monitor_state.host_dropdown_open || this.open_dropdown_id.is_some() {
                        this.open_dropdown_id = None;
                        this.monitor_state.host_dropdown_open = false;
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(icon(ICON_ACTIVITY, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(t(locale, "Host Monitor")),
                            )
                            .child(host_dropdown)
                            .child(
                                div()
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .rounded(px(99.0))
                                    .bg(rgb(theme.bg_surface))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(10.5))
                                    .text_color(rgb(if paused { theme.warning } else { theme.success }))
                                    .child(if paused { "● 已暂停" } else { "● 持续监控中" }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(range_bar)
                            .child(
                                self.render_select_dropdown_width(
                                    "mon-interval", 112.0, self.monitor_state.interval_secs,
                                    vec![(2, "间隔 2 秒"), (5, "间隔 5 秒"), (10, "间隔 10 秒"), (30, "间隔 30 秒")],
                                    theme, cx, |this, secs, cx| {
                                        this.monitor_state.interval_secs = secs;
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                div()
                                    .id("mon-pause")
                                    .h(px(26.0))
                                    .px(px(10.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(if paused { theme.accent } else { theme.border }))
                                    .bg(rgb(if paused { theme.bg_active } else { theme.bg_surface }))
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.monitor_state.paused = !this.monitor_state.paused;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        if paused { ICON_PLAY } else { ICON_PAUSE },
                                        11.0,
                                        theme.text_secondary,
                                    ))
                                    .child(if paused { "继续" } else { "暂停" }),
                            )
                            .child(
                                div()
                                    .id("mon-refresh")
                                    .h(px(26.0))
                                    .px(px(10.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.accent))
                                    .bg(rgb(theme.bg_active))
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .text_xs()
                                    .text_color(rgb(theme.accent))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            cx.stop_propagation();
                                    this.open_dropdown_id = None;
                                    this.monitor_state.host_dropdown_open = false;
                                    this.monitor_refresh_all(cx);
                                        }),
                                    )
                                    .child(airtermis_ui_kit::refresh_icon(
                                        "mon-refresh-spin",
                                        11.5,
                                        theme.accent,
                                        self.monitor_state.is_refreshing,
                                    ))
                                    .child(if self.monitor_state.is_refreshing { "刷新中…" } else { t(locale, "Refresh") }),
                            ),
                    ),
            )
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted))
                .child(self.monitor_state.status.clone()))
            .child(wrap_v_scroll(
                cards,
                &self.scroll_handle("panel:monitor-cards"),
                true,
                theme,
            ))
    }
}
