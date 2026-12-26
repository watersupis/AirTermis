use crate::context_menu::{ContextAction, ContextMenuItem};
use crate::icons::{
    ICON_ACTIVITY, ICON_BOX, ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CPU,
    ICON_DOCKER, ICON_LOGS, ICON_NETWORK, ICON_PAUSE, ICON_PLAY, ICON_REFRESH, ICON_SERVER,
    ICON_TRASH, icon,
};
use crate::scrollbar::{render_loading_overlay, render_v_scrollbar, wrap_v_scroll};
use crate::workspace::{
    HyperShellWorkspace, LogFilter, MonitorSample, MonitorTimeRange, OpsSubTab, PortSortField,
    ProcSortField,
};
use gpui::{
    Bounds, Context, Div, FontWeight, Hsla, InteractiveElement, MouseButton, MouseDownEvent,
    ParentElement, PathBuilder, Pixels, StatefulInteractiveElement, Styled, canvas, div, fill,
    point, px, relative, rgb, size,
};
use hypershell_core::{AppTheme, Locale, ThemeVariant, t};
use hypershell_plugins::{
    PluginSlot, docker_manager::ContainerRuntime, external_plugins_dir,
};

fn u32_to_hsla(color: u32, alpha: f32) -> Hsla {
    let mut h: Hsla = rgb(color).into();
    h.a = alpha;
    h
}

struct ChartSeries {
    label: &'static str,
    color: u32,
    values: Vec<f32>,
}

fn format_ts_hhmmss(ts: u64, days_mode: bool) -> String {
    use chrono::{Local, TimeZone};
    let Some(dt) = Local.timestamp_opt(ts as i64, 0).single() else {
        return String::new();
    };
    if days_mode {
        dt.format("%m-%d %H:%M").to_string()
    } else {
        dt.format("%H:%M:%S").to_string()
    }
}

fn render_line_chart_card(
    title: &str,
    unit_label: &str,
    live_summary: String,
    timestamps: Vec<u64>,
    series: Vec<ChartSeries>,
    fixed_max: Option<f32>,
    height_px: f32,
    days_mode: bool,
    theme: &AppTheme,
) -> Div {
    let is_dark = matches!(theme.variant, ThemeVariant::Dark);
    let max_val = if let Some(fm) = fixed_max {
        fm
    } else {
        let peak = series
            .iter()
            .flat_map(|s| s.values.iter().copied())
            .fold(0.0f32, f32::max);
        if peak <= 1.0 {
            1.0
        } else if peak <= 5.0 {
            (peak.ceil()).max(2.0)
        } else {
            (peak * 1.2).ceil()
        }
    };

    let y_ticks: Vec<String> = [1.0f32, 0.75, 0.5, 0.25, 0.0]
        .into_iter()
        .map(|f| {
            let v = max_val * f;
            if max_val >= 10.0 {
                format!("{:.0}", v)
            } else {
                format!("{:.1}", v)
            }
        })
        .collect();

    let (x_start, x_mid, x_end) = if timestamps.len() >= 2 {
        (
            format_ts_hhmmss(timestamps[0], days_mode),
            format_ts_hhmmss(timestamps[timestamps.len() / 2], days_mode),
            format_ts_hhmmss(*timestamps.last().unwrap(), days_mode),
        )
    } else if timestamps.len() == 1 {
        (
            format_ts_hhmmss(timestamps[0], days_mode),
            String::new(),
            String::new(),
        )
    } else {
        ("等待采集...".into(), String::new(), String::new())
    };

    let mut legend = div().flex().items_center().gap(px(12.0));
    for s in &series {
        legend = legend.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .child(div().w(px(8.0)).h(px(8.0)).rounded_full().bg(rgb(s.color)))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_secondary))
                        .child(s.label),
                ),
        );
    }

    let grid_color = u32_to_hsla(theme.border, if is_dark { 0.55 } else { 0.85 });
    let plot_series: Vec<(u32, Vec<f32>)> = series.into_iter().map(|s| (s.color, s.values)).collect();

    let chart_canvas = canvas(
        move |_bounds, _window, _cx| {},
        move |bounds: Bounds<Pixels>, _, window, _cx| {
            let left = f32::from(bounds.origin.x);
            let top = f32::from(bounds.origin.y) + 6.0;
            let width = f32::from(bounds.size.width).max(1.0);
            let height = (f32::from(bounds.size.height) - 12.0).max(1.0);

            for step in 0..=4 {
                let y = top + height * (step as f32 / 4.0);
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(y)), size(px(width), px(1.0))),
                    grid_color,
                ));
            }

            for (color_u32, vals) in &plot_series {
                if vals.is_empty() {
                    continue;
                }
                let stroke_hsla = u32_to_hsla(*color_u32, 0.95);
                let n = vals.len();
                if n == 1 {
                    let v = vals[0].clamp(0.0, max_val);
                    let y = top + height * (1.0 - v / max_val);
                    window.paint_quad(fill(
                        Bounds::new(point(px(left + width - 5.0), px(y - 2.5)), size(px(5.0), px(5.0))),
                        stroke_hsla,
                    ));
                    continue;
                }
                let mut builder = PathBuilder::stroke(px(1.8));
                for (i, &val) in vals.iter().enumerate() {
                    let x = left + width * (i as f32 / (n - 1) as f32);
                    let y = top + height * (1.0 - val.clamp(0.0, max_val) / max_val);
                    if i == 0 {
                        builder.move_to(point(px(x), px(y)));
                    } else {
                        builder.line_to(point(px(x), px(y)));
                    }
                }
                if let Ok(path) = builder.build() {
                    window.paint_path(path, stroke_hsla);
                }
                let last_v = vals[n - 1].clamp(0.0, max_val);
                let last_y = top + height * (1.0 - last_v / max_val);
                window.paint_quad(fill(
                    Bounds::new(
                        point(px(left + width - 3.0), px(last_y - 3.0)),
                        size(px(6.0), px(6.0)),
                    ),
                    stroke_hsla,
                ));
            }
        },
    )
    .size_full();

    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(8.0))
        .bg(rgb(theme.bg_surface))
        .border_1()
        .border_color(rgb(theme.border))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.accent))
                                .child(live_summary),
                        ),
                )
                .child(legend),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(theme.text_muted))
                .child(unit_label.to_string()),
        )
        .child(
            div()
                .h(px(height_px))
                .w_full()
                .flex()
                .flex_row()
                .gap(px(6.0))
                .child(
                    div()
                        .w(px(36.0))
                        .h_full()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .items_end()
                        .children(y_ticks.into_iter().map(|lbl| {
                            div()
                                .text_size(px(10.0))
                                .text_color(rgb(theme.text_muted))
                                .child(lbl)
                        })),
                )
                .child(div().flex_1().h_full().child(chart_canvas)),
        )
        .child(
            div()
                .pl(px(42.0))
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(10.0))
                .text_color(rgb(theme.text_muted))
                .child(x_start)
                .child(x_mid)
                .child(x_end),
        )
}

#[allow(dead_code)]
fn progress_bar(percent: f32, theme: &AppTheme) -> Div {
    let clamped = percent.clamp(0.0, 100.0);
    let fill_color = if clamped >= 85.0 {
        theme.danger
    } else if clamped >= 60.0 {
        theme.warning
    } else {
        theme.success
    };
    div()
        .h(px(6.0))
        .w_full()
        .rounded(px(99.0))
        .bg(rgb(theme.bg_hover))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(clamped / 100.0))
                .rounded(px(99.0))
                .bg(rgb(fill_color)),
        )
}

fn pill_button(
    id: impl Into<gpui::ElementId>,
    label: &str,
    theme: &AppTheme,
    active: bool,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(4.0))
        .rounded(px(5.0))
        .border_1()
        .border_color(rgb(if active { theme.accent } else { theme.border }))
        .bg(rgb(if active { theme.bg_active } else { theme.bg_surface }))
        .text_xs()
        .text_color(rgb(if active {
            theme.accent
        } else {
            theme.text_primary
        }))
        .cursor_pointer()
        .child(label.to_string())
}

impl HyperShellWorkspace {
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
                    m.load1, m.load5, m.load15, hypershell_core::format_uptime(&m.uptime, locale)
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
                                    .child(icon(ICON_REFRESH, 11.5, theme.accent))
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

    pub(crate) fn render_ops_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = self.ops_state.filter_input.read(cx).value().to_ascii_lowercase();

        let ops_host_name = self
            .ops_state
            .host_id
            .as_deref()
            .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "选择主机".into());
        let ops_dd_open = self.ops_state.host_dropdown_open;
        let host_dropdown = div()
            .relative()
            .child(
                div()
                    .id("ops-host-dd-btn")
                    .w(px(190.0))
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(if ops_dd_open { theme.accent } else { theme.border }))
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
                            this.ops_state.host_dropdown_open = !this.ops_state.host_dropdown_open;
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
                                    .child(ops_host_name),
                            ),
                    )
                    .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
            )
            .children(ops_dd_open.then(|| {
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
                    let is_sel = self.ops_state.host_id.as_deref() == Some(host.id.as_str());
                    menu = menu.child(
                        div()
                            .id(("ops-host-opt", idx))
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
                                    this.ops_state.host_id = Some(hid.clone());
                                    this.ops_state.host_dropdown_open = false;
                                    cx.stop_propagation();
                                    this.ops_refresh(cx);
                                }),
                            )
                            .child(div().min_w_0().flex_1().whitespace_nowrap().overflow_hidden()
                                .text_ellipsis().child(host.name.clone()))
                            .child(if is_sel { "✓" } else { "" }),
                    );
                }
                gpui::deferred(menu).with_priority(10)
            }));

        let sub_tabs = div()
            .w_full()
            .p(px(3.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .gap(px(4.0))
            .children(
                self.slot_contributions(PluginSlot::OpsTab)
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (plg, contrib))| {
                        let mapped_tab = match contrib.id.as_str() {
                            "ops.processes" => Some(OpsSubTab::Processes),
                            "ops.ports" => Some(OpsSubTab::Ports),
                            _ => None,
                        };
                        let label = contrib.label.clone();
                        if let Some(sub) = mapped_tab {
                            let active = self.ops_state.sub_tab == sub;
                            div()
                                .id(("ops-plg-tab", idx))
                                .flex_1()
                                .py(px(5.0))
                                .px(px(10.0))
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
                                .cursor_pointer()
                                .bg(rgb(if active {
                                    theme.accent
                                } else {
                                    theme.bg_surface
                                }))
                                .text_color(rgb(if active {
                                    0xffffff
                                } else {
                                    theme.text_secondary
                                }))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        this.ops_state.sub_tab = sub;
                                        cx.stop_propagation();
                                    this.ops_refresh(cx);
                                    }),
                                )
                                .child(label)
                        } else {
                            let pid = plg.id.clone();
                            let cid = contrib.id.clone();
                            div()
                                .id(("ops-plg-tab", idx))
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .cursor_pointer()
                                .bg(rgb(theme.bg_surface))
                                .text_color(rgb(theme.text_secondary))
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        this.invoke_plugin_contribution(
                                            &pid,
                                            &cid,
                                            this.ops_state.host_id.clone(),
                                            cx,
                                        );
                                    }),
                                )
                                .child(label)
                        }
                    }),
            );

        let mut content = div()
            .id("ops-table-scroll")
            .track_scroll(&self.ops_state.list_scroll)
            .flex_1()
            .min_h_0()
            .p(px(10.0))
            .pr(px(14.0))
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .overflow_y_scroll();

        match self.ops_state.sub_tab {
            OpsSubTab::Processes => {
                let (sort_field, sort_asc) = self.ops_state.proc_sort;
                let ind = |f: ProcSortField| -> &'static str {
                    if sort_field != f {
                        ""
                    } else if sort_asc {
                        " ▲"
                    } else {
                        " ▼"
                    }
                };
                let hdr_cell = |id: &'static str, width: f32, label: String, f: ProcSortField, cx: &mut Context<Self>| {
                    div()
                        .id(id)
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .cursor_pointer()
                        .hover(move |s| s.text_color(rgb(theme.text_primary)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                if this.ops_state.proc_sort.0 == f {
                                    this.ops_state.proc_sort.1 = !this.ops_state.proc_sort.1;
                                } else {
                                    this.ops_state.proc_sort = (f, false);
                                }
                                cx.notify();
                            }),
                        )
                        .child(label)
                };

                // Table header (fixed percentage widths: 0.10, 0.12, 0.10, 0.10, 0.14, 0.44)
                content = content.child(
                    div()
                        .w_full()
                        .px(px(8.0))
                        .py(px(6.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text_muted))
                        .child(hdr_cell("proc-hdr-pid", 0.10, format!("PID{}", ind(ProcSortField::Pid)), ProcSortField::Pid, cx))
                        .child(hdr_cell("proc-hdr-user", 0.12, format!("用户{}", ind(ProcSortField::User)), ProcSortField::User, cx))
                        .child(hdr_cell("proc-hdr-cpu", 0.10, format!("CPU %{}", ind(ProcSortField::Cpu)), ProcSortField::Cpu, cx))
                        .child(hdr_cell("proc-hdr-mem", 0.10, format!("内存 %{}", ind(ProcSortField::Mem)), ProcSortField::Mem, cx))
                        .child(hdr_cell("proc-hdr-elapsed", 0.14, format!("运行时长{}", ind(ProcSortField::Elapsed)), ProcSortField::Elapsed, cx))
                        .child(hdr_cell("proc-hdr-cmd", 0.44, format!("命令{}", ind(ProcSortField::Command)), ProcSortField::Command, cx)),
                );

                let mut rows: Vec<_> = self
                    .ops_state
                    .processes
                    .iter()
                    .filter(|p| {
                        query.is_empty()
                            || p.pid.to_string().contains(&query)
                            || p.user.to_ascii_lowercase().contains(&query)
                            || p.command.to_ascii_lowercase().contains(&query)
                    })
                    .cloned()
                    .collect();

                rows.sort_by(|a, b| {
                    let ord = match sort_field {
                        ProcSortField::Pid => a.pid.cmp(&b.pid),
                        ProcSortField::User => a.user.to_ascii_lowercase().cmp(&b.user.to_ascii_lowercase()),
                        ProcSortField::Cpu => {
                            let av = a.cpu.to_string().parse::<f64>().unwrap_or(0.0);
                            let bv = b.cpu.to_string().parse::<f64>().unwrap_or(0.0);
                            av.partial_cmp(&bv).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        ProcSortField::Mem => {
                            let av = a.mem.to_string().parse::<f64>().unwrap_or(0.0);
                            let bv = b.mem.to_string().parse::<f64>().unwrap_or(0.0);
                            av.partial_cmp(&bv).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        ProcSortField::Elapsed => a.elapsed.cmp(&b.elapsed),
                        ProcSortField::Command => a.command.to_ascii_lowercase().cmp(&b.command.to_ascii_lowercase()),
                    };
                    if sort_asc { ord } else { ord.reverse() }
                });

                let cell = |width: f32, color: u32, text: String, expanded: bool| {
                    let mut d = div()
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .text_color(rgb(color));
                    if !expanded {
                        d = d.whitespace_nowrap().overflow_hidden().text_ellipsis();
                    }
                    d.child(text)
                };

                for (idx, p) in rows.iter().enumerate() {
                    let pid = p.pid;
                    let selected = self.ops_state.selected_pid == Some(pid);
                    content = content.child(
                        div()
                            .id(("proc-row", idx))
                            .w_full()
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(rgb(if selected {
                                theme.accent
                            } else {
                                theme.bg_surface
                            }))
                            .bg(if selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_surface)
                            })
                            .flex()
                            .items_start()
                            .text_xs()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.ops_state.selected_pid = Some(pid);
                                    this.ops_inspect_pid(pid, cx);
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    this.show_context_menu(
                                        ev.position,
                                        vec![
                                            ContextMenuItem {
                                                label: "查看目录 / 详情".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpsInspectPid(pid),
                                            },
                                            ContextMenuItem {
                                                label: format!("复制 PID ({pid})"),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(pid.to_string()),
                                            },
                                            ContextMenuItem {
                                                label: "终止进程 (TERM)".into(),
                                                danger: true,
                                                separator_before: true,
                                                action: ContextAction::OpsKillPid(pid, false),
                                            },
                                            ContextMenuItem {
                                                label: "强制结束进程 (KILL)".into(),
                                                danger: true,
                                                separator_before: false,
                                                action: ContextAction::OpsKillPid(pid, true),
                                            },
                                        ],
                                        cx,
                                    );
                                }),
                            )
                            .child(cell(0.10, theme.accent, p.pid.to_string(), selected))
                            .child(cell(0.12, theme.text_secondary, p.user.clone(), selected))
                            .child(cell(0.10, theme.text_primary, format!("{}%", p.cpu), selected))
                            .child(cell(0.10, theme.text_primary, format!("{}%", p.mem), selected))
                            .child(cell(0.14, theme.text_muted, p.elapsed.clone(), selected))
                            .child(cell(0.44, theme.text_primary, p.command.clone(), selected)),
                    );
                }
            }
            OpsSubTab::Ports => {
                let (sort_field, sort_asc) = self.ops_state.port_sort;
                let ind = |f: PortSortField| -> &'static str {
                    if sort_field != f {
                        ""
                    } else if sort_asc {
                        " ▲"
                    } else {
                        " ▼"
                    }
                };
                let hdr_cell = |id: &'static str, width: f32, label: String, f: PortSortField, cx: &mut Context<Self>| {
                    div()
                        .id(id)
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .cursor_pointer()
                        .hover(move |s| s.text_color(rgb(theme.text_primary)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                if this.ops_state.port_sort.0 == f {
                                    this.ops_state.port_sort.1 = !this.ops_state.port_sort.1;
                                } else {
                                    this.ops_state.port_sort = (f, true);
                                }
                                cx.notify();
                            }),
                        )
                        .child(label)
                };

                // Table header (fixed percentage widths: 0.08, 0.24, 0.10, 0.18, 0.24, 0.16)
                content = content.child(
                    div()
                        .w_full()
                        .px(px(8.0))
                        .py(px(6.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text_muted))
                        .child(hdr_cell("port-hdr-proto", 0.08, format!("协议{}", ind(PortSortField::Proto)), PortSortField::Proto, cx))
                        .child(hdr_cell("port-hdr-addr", 0.24, format!("监听地址{}", ind(PortSortField::LocalAddr)), PortSortField::LocalAddr, cx))
                        .child(hdr_cell("port-hdr-port", 0.10, format!("端口{}", ind(PortSortField::Port)), PortSortField::Port, cx))
                        .child(hdr_cell("port-hdr-prog", 0.18, format!("占用程序{}", ind(PortSortField::Program)), PortSortField::Program, cx))
                        .child(hdr_cell("port-hdr-pid", 0.24, format!("PID{}", ind(PortSortField::Pid)), PortSortField::Pid, cx))
                        .child(hdr_cell("port-hdr-state", 0.16, format!("状态{}", ind(PortSortField::State)), PortSortField::State, cx)),
                );

                let mut rows: Vec<_> = self
                    .ops_state
                    .ports
                    .iter()
                    .filter(|port| {
                        query.is_empty()
                            || port.port.contains(&query)
                            || port.local_addr.to_ascii_lowercase().contains(&query)
                            || port.program.to_ascii_lowercase().contains(&query)
                            || port.pid.contains(&query)
                    })
                    .cloned()
                    .collect();

                rows.sort_by(|a, b| {
                    let ord = match sort_field {
                        PortSortField::Proto => a.proto.cmp(&b.proto),
                        PortSortField::LocalAddr => a.local_addr.cmp(&b.local_addr),
                        PortSortField::Port => a
                            .port
                            .parse::<u32>()
                            .unwrap_or(0)
                            .cmp(&b.port.parse::<u32>().unwrap_or(0)),
                        PortSortField::Program => a.program.to_ascii_lowercase().cmp(&b.program.to_ascii_lowercase()),
                        PortSortField::Pid => a.pid.cmp(&b.pid),
                        PortSortField::State => a.state.cmp(&b.state),
                    };
                    if sort_asc { ord } else { ord.reverse() }
                });

                let cell = |width: f32, color: u32, text: String, expanded: bool| {
                    let mut d = div()
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .text_color(rgb(color));
                    if !expanded {
                        d = d.whitespace_nowrap().overflow_hidden().text_ellipsis();
                    }
                    d.child(text)
                };

                for (idx, port) in rows.iter().enumerate() {
                    let pid_num = port
                        .pid
                        .split(|c: char| !c.is_ascii_digit())
                        .find(|s| !s.is_empty())
                        .and_then(|s| s.parse::<u32>().ok());
                    let port_key = format!("{}:{}:{}:{}", port.proto, port.local_addr, port.port, idx);
                    let selected = self.ops_state.selected_port_key.as_deref() == Some(port_key.as_str());
                    let port_key_click = port_key.clone();
                    let proto_ctx = port.proto.clone();
                    let addr_ctx = port.local_addr.clone();
                    let port_str_ctx = port.port.clone();
                    let prog_ctx = port.program.clone();
                    let pid_str_ctx = port.pid.clone();
                    let state_ctx = port.state.clone();
                    content = content.child(
                        div()
                            .id(("port-row", idx))
                            .w_full()
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(rgb(if selected {
                                theme.accent
                            } else {
                                theme.bg_surface
                            }))
                            .bg(if selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_surface)
                            })
                            .flex()
                            .items_start()
                            .text_xs()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.ops_state.selected_port_key = Some(port_key_click.clone());
                                    if let Some(pid) = pid_num {
                                        this.ops_state.selected_pid = Some(pid);
                                        this.ops_inspect_pid(pid, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    let mut items = vec![ContextMenuItem {
                                        label: "查看占用程序与目录".into(),
                                        danger: false,
                                        separator_before: false,
                                        action: ContextAction::OpsInspectPort {
                                            pid: pid_num,
                                            proto: proto_ctx.clone(),
                                            local_addr: addr_ctx.clone(),
                                            port: port_str_ctx.clone(),
                                            program: prog_ctx.clone(),
                                            pid_str: pid_str_ctx.clone(),
                                            state: state_ctx.clone(),
                                        },
                                    }];
                                    if let Some(pid) = pid_num {
                                        items.push(ContextMenuItem {
                                            label: "在进程列表中定位".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::OpsJumpToPid(pid),
                                        });
                                    }
                                    items.push(ContextMenuItem {
                                        label: format!("复制端口 ({port_str_ctx})"),
                                        danger: false,
                                        separator_before: true,
                                        action: ContextAction::CopyText(port_str_ctx.clone()),
                                    });
                                    if let Some(pid) = pid_num {
                                        items.push(ContextMenuItem {
                                            label: "终止占用进程 (TERM)".into(),
                                            danger: true,
                                            separator_before: true,
                                            action: ContextAction::OpsKillPid(pid, false),
                                        });
                                        items.push(ContextMenuItem {
                                            label: "强制结束占用进程 (KILL)".into(),
                                            danger: true,
                                            separator_before: false,
                                            action: ContextAction::OpsKillPid(pid, true),
                                        });
                                    }
                                    this.show_context_menu(ev.position, items, cx);
                                }),
                            )
                            .child(cell(0.08, theme.accent, port.proto.clone(), selected))
                            .child(cell(0.24, theme.text_secondary, port.local_addr.clone(), selected))
                            .child(cell(0.10, theme.text_primary, port.port.clone(), selected))
                            .child(cell(0.18, theme.text_primary, port.program.clone(), selected))
                            .child(cell(0.24, theme.text_muted, port.pid.clone(), selected))
                            .child(cell(0.16, theme.success, port.state.clone(), selected)),
                    );
                }
            }
        }



        let mut panel = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .p(px(14.0))
            .gap(px(8.0))
            .bg(rgb(theme.bg_canvas))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                if this.ops_state.host_dropdown_open || this.open_dropdown_id.is_some() {
                    this.ops_state.host_dropdown_open = false;
                    this.open_dropdown_id = None;
                    cx.notify();
                }
            }))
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
                            .child(icon(ICON_CPU, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("进程与端口管理"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("右键条目可查看占用程序与所在目录"),
                    ),
            )
            .child(sub_tabs)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(host_dropdown)
                    .child(
                        div()
                            .id("ops-refresh")
                            .h(px(28.0))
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
                                cx.listener(|this, _ev, _window, cx| {
                                    cx.stop_propagation();
                                    this.open_dropdown_id = None;
                                    this.ops_state.host_dropdown_open = false;
                                    this.ops_refresh(cx);
                                }),
                            )
                            .child(icon(ICON_REFRESH, 11.5, theme.accent))
                            .child(if self.ops_state.is_loading { "刷新中…" } else { t(locale, "Refresh") }),
                    )
                    .child(
                        self.render_select_dropdown(
                            "ops-auto-refresh", self.ops_state.auto_refresh_secs,
                            vec![(0, "自动刷新: 关闭"), (2, "自动刷新: 2 秒"), (5, "自动刷新: 5 秒"), (10, "自动刷新: 10 秒")],
                            theme, cx, |this, secs, cx| {
                                this.ops_state.auto_refresh_secs = secs;
                                cx.notify();
                            },
                        ),
                    )
                    .child(div().w(px(260.0)).child(self.ops_state.filter_input.clone()))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(self.ops_state.status.clone()),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(content)
                    .children(render_v_scrollbar(&self.ops_state.list_scroll, theme))
                    .children(self.ops_state.is_loading.then(|| {
                        render_loading_overlay("ops-table-spinner", "正在获取远程数据...", theme)
                    })),
            );

        // Electron-style bottom selected PID detail + action bar
        if let Some(pid) = self.ops_state.selected_pid {
            panel = panel.child(
                div()
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_xs()
                            .text_color(rgb(theme.accent))
                            .child(
                                self.ops_state
                                    .selected_pid_detail
                                    .clone()
                                    .unwrap_or_else(|| format!("已选 PID: {pid}")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                pill_button("ops-detail-sel", "查看目录 / 详情", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.ops_open_pid_detail_modal(pid, cx);
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("ops-term-sel", "终止 (TERM)", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.ops_kill_pid(pid, false, cx);
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("ops-kill-sel")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.danger))
                                    .text_xs()
                                    .text_color(rgb(theme.danger))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.ops_kill_pid(pid, true, cx);
                                        }),
                                    )
                                    .child("强制结束 (KILL)"),
                            ),
                    ),
            );
        }

        panel
    }

    pub(crate) fn render_containers_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = self
            .container_state
            .filter_input
            .read(cx)
            .value()
            .to_ascii_lowercase();
        let active_rt = self.container_state.runtime;

        let ctr_host_name = self
            .container_state
            .host_id
            .as_deref()
            .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "选择主机".into());
        let ctr_dd_open = self.container_state.host_dropdown_open;
        let host_dropdown = div()
            .relative()
            .child(
                div()
                    .id("ctr-host-dd-btn")
                    .w(px(190.0))
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(if ctr_dd_open { theme.accent } else { theme.border }))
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
                            this.container_state.host_dropdown_open =
                                !this.container_state.host_dropdown_open;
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
                                    .child(ctr_host_name),
                            ),
                    )
                    .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
            )
            .children(ctr_dd_open.then(|| {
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
                    let is_sel = self.container_state.host_id.as_deref() == Some(host.id.as_str());
                    menu = menu.child(
                        div()
                            .id(("ctr-host-opt", idx))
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
                                    this.container_state.host_id = Some(hid.clone());
                                    this.container_state.host_dropdown_open = false;
                                    cx.stop_propagation();
                                    this.containers_refresh(cx);
                                }),
                            )
                            .child(div().min_w_0().flex_1().whitespace_nowrap().overflow_hidden()
                                .text_ellipsis().child(host.name.clone()))
                            .child(if is_sel { "✓" } else { "" }),
                    );
                }
                gpui::deferred(menu).with_priority(10)
            }));

        let rt_tabs = div()
            .p(px(3.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .gap(px(4.0))
            .children(
                [ContainerRuntime::Docker, ContainerRuntime::Podman]
                    .into_iter()
                    .enumerate()
                    .map(|(idx, rt)| {
                        let active = active_rt == rt;
                        div()
                            .id(("ctr-rt", idx))
                            .px(px(14.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .text_xs()
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .cursor_pointer()
                            .bg(rgb(if active {
                                theme.accent
                            } else {
                                theme.bg_surface
                            }))
                            .text_color(rgb(if active {
                                0xffffff
                            } else {
                                theme.text_secondary
                            }))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.container_state.runtime = rt;
                                    cx.stop_propagation();
                                    this.containers_refresh(cx);
                                }),
                            )
                            .child(rt.label())
                    }),
            );

        let mut list = div()
            .id("containers-list-scroll")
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

        let visible: Vec<_> = self
            .container_state
            .containers
            .iter()
            .filter(|c| {
                query.is_empty()
                    || c.name.to_ascii_lowercase().contains(&query)
                    || c.image.to_ascii_lowercase().contains(&query)
                    || c.status.to_ascii_lowercase().contains(&query)
            })
            .collect();

        if visible.is_empty() {
            list = list.child(
                div()
                    .py(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child(format!(
                        "暂无 {} 容器数据，请选择主机后点击刷新",
                        active_rt.label()
                    )),
            );
        } else {
            for (idx, c) in visible.into_iter().enumerate() {
                let cid_start = c.id.clone();
                let cid_stop = c.id.clone();
                let cid_restart = c.id.clone();
                let cid_logs = c.id.clone();
                let cname_logs = c.name.clone();
                let running = c.state.eq_ignore_ascii_case("running");
                list = list.child(
                    div()
                        .id(("ctr-row", idx))
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .text_xs()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(icon(
                                    ICON_BOX,
                                    13.0,
                                    if running {
                                        theme.success
                                    } else {
                                        theme.text_muted
                                    },
                                ))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme.text_primary))
                                        .whitespace_nowrap()
                                        .child(c.name.clone()),
                                )
                                .child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.accent))
                                        .child(c.runtime.label()),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .text_color(rgb(theme.text_secondary))
                                        .child(c.image.clone()),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_color(rgb(if running {
                                            theme.success
                                        } else {
                                            theme.text_muted
                                        }))
                                        .child(c.status.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    pill_button(("ctr-start", idx), t(locale, "Start"), theme, false)
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                this.ops_docker_action(cid_start.clone(), "start", cx);
                                            }),
                                        ),
                                )
                                .child(
                                    pill_button(("ctr-stop", idx), t(locale, "Stop"), theme, false)
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                this.ops_docker_action(cid_stop.clone(), "stop", cx);
                                            }),
                                        ),
                                )
                                .child(
                                    pill_button(
                                        ("ctr-restart", idx),
                                        t(locale, "Restart"),
                                        theme,
                                        false,
                                    )
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            this.ops_docker_action(
                                                cid_restart.clone(),
                                                "restart",
                                                cx,
                                            );
                                        }),
                                    ),
                                )
                                .child(
                                    pill_button(("ctr-logs", idx), "日志", theme, false)
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                this.container_open_logs(
                                                    cid_logs.clone(),
                                                    cname_logs.clone(),
                                                    cx,
                                                );
                                            }),
                                        ),
                                ),
                        ),
                );
            }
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
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                if this.container_state.host_dropdown_open || this.open_dropdown_id.is_some() {
                    this.container_state.host_dropdown_open = false;
                    this.open_dropdown_id = None;
                    cx.notify();
                }
            }))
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
                            .child(icon(ICON_DOCKER, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("容器管理"),
                            ),
                    )
                    .child(host_dropdown),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(rt_tabs)
                    .child(
                        div()
                            .id("ctr-refresh")
                            .h(px(28.0))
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
                                    this.container_state.host_dropdown_open = false;
                                    this.containers_refresh(cx);
                                }),
                            )
                            .child(icon(ICON_REFRESH, 11.5, theme.accent))
                            .child(if self.container_state.is_loading { "刷新中…" } else { t(locale, "Refresh") }),
                    )
                    .child(div().w(px(240.0)).child(self.container_state.filter_input.clone()))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(self.container_state.status.clone()),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(wrap_v_scroll(
                        list,
                        &self.scroll_handle("panel:containers"),
                        true,
                        theme,
                    ))
                    .children(self.container_state.is_loading.then(|| {
                        render_loading_overlay(
                            "ctr-table-spinner",
                            format!("正在获取 {} 容器列表...", active_rt.label()),
                            theme,
                        )
                    })),
            )
    }

    pub(crate) fn render_tunnels_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut list = div()
            .id("tunnels-list-scroll")
            .flex_1()
            .min_h_0()
            .p(px(10.0))
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .overflow_y_scroll();

        if self.tunnels.is_empty() {
            list = list.child(
                div()
                    .py(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无已保存的 SSH 端口转发隧道，点击右上角「+ 新增隧道」创建。"),
            );
        } else {
            for (idx, tun) in self.tunnels.iter().enumerate() {
                let active = self.active_tunnels.contains_key(&tun.id);
                let tun_toggle = tun.clone();
                let tun_del = tun.id.clone();
                list = list.child(
                    div()
                        .id(("tun-row", idx))
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(icon(
                                    ICON_NETWORK,
                                    14.0,
                                    if active {
                                        theme.success
                                    } else {
                                        theme.text_muted
                                    },
                                ))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme.text_primary))
                                        .child(tun.name.clone()),
                                )
                                .child(div().text_color(rgb(theme.text_secondary)).child(format!(
                                    "{}:{} → {}:{}",
                                    tun.local_host, tun.local_port, tun.remote_host, tun.remote_port
                                ))),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    pill_button(
                                        ("tun-toggle", idx),
                                        if active {
                                            t(locale, "Stop")
                                        } else {
                                            t(locale, "Start")
                                        },
                                        theme,
                                        active,
                                    )
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.toggle_tunnel(tun_toggle.clone(), cx);
                                        }),
                                    ),
                                )
                                .child(
                                    div()
                                        .id(("tun-del", idx))
                                        .p(px(4.0))
                                        .rounded(px(4.0))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _window, cx| {
                                                let _ = this.storage.delete_tunnel(&tun_del);
                                                this.tunnels =
                                                    this.storage.list_tunnels().unwrap_or_default();
                                                cx.notify();
                                            }),
                                        )
                                        .child(icon(ICON_TRASH, 13.0, theme.danger)),
                                ),
                        ),
                );
            }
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
                            .child(icon(ICON_NETWORK, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("SSH 端口转发隧道"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                pill_button("tun-refresh-btn", t(locale, "Refresh"), theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.tunnels =
                                                this.storage.list_tunnels().unwrap_or_default();
                                            cx.notify();
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("add-tunnel-btn", "+ 新增隧道", theme, true)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.create_sample_tunnel(cx);
                                        }),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child(format!(
                        "基于 russh direct-tcpip 本地端口转发 · 已保存 {} 条 · 运行中 {} 条",
                        self.tunnels.len(),
                        self.active_tunnels.len()
                    )),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("panel:tunnels"),
                true,
                theme,
            ))
    }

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
                                pill_button("log-refresh", t(locale, "Refresh"), theme, true)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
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

    pub(crate) fn render_plugins_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let builtin_list: Vec<_> = self.plugins.iter().filter(|p| p.builtin).collect();
        let external_list: Vec<_> = self.plugins.iter().filter(|p| !p.builtin).collect();

        let render_row = |prefix: &'static str,
                          idx: usize,
                          plugin: &hypershell_plugins::PluginDescriptor,
                          enabled: bool,
                          cx: &mut Context<Self>| {
            let pid = plugin.id.clone();
            let pid_uninst = plugin.id.clone();
            let run_plugin = plugin.clone();
            let pack_plugin = plugin.clone();
            let has_cmd = plugin.command.is_some();
            let is_external = !plugin.builtin;
            let is_user_external = !plugin.builtin && plugin.root_dir.is_some();
            let mut perm_badges = div().flex().items_center().flex_wrap().gap(px(4.0));
            for perm in &plugin.permissions {
                perm_badges = perm_badges.child(
                    div()
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(4.0))
                        .bg(rgb(theme.bg_canvas))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_secondary))
                        .child(perm.label_zh()),
                );
            }
            div()
                .id((prefix, idx))
                .px(px(14.0))
                .py(px(10.0))
                .rounded(px(8.0))
                .bg(rgb(theme.bg_surface))
                .border_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme.text_primary))
                                        .child(plugin.name.clone()),
                                )
                                .child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(plugin.id.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.accent))
                                        .child(format!("v{}", plugin.version)),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(plugin.description.clone()),
                        )
                        .when(!plugin.permissions.is_empty(), |d| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(
                                        div()
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.text_muted))
                                            .child("权限:"),
                                    )
                                    .child(perm_badges),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .when(has_cmd && enabled, |d| {
                            d.child(
                                pill_button((prefix, idx + 1000), "运行", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.run_plugin_async(run_plugin.clone(), cx);
                                        }),
                                    ),
                            )
                        })
                        .when(is_user_external, |d| {
                            d.child(
                                pill_button((prefix, idx + 3000), "打包", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.pack_plugin_async(pack_plugin.clone(), cx);
                                        }),
                                    ),
                            )
                        })
                        .when(is_external, |d| {
                            d.child(
                                pill_button((prefix, idx + 4000), "卸载", theme, false)
                                    .text_color(rgb(theme.danger))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.uninstall_plugin_by_id(pid_uninst.clone(), cx);
                                        }),
                                    ),
                            )
                        })
                        .child(
                            div()
                                .id((prefix, idx + 2000))
                                .w(px(36.0))
                                .h(px(20.0))
                                .p(px(2.0))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .bg(rgb(if enabled { theme.accent } else { theme.border }))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        this.toggle_plugin(&pid, cx);
                                    }),
                                )
                                .child(
                                    div()
                                        .w(px(16.0))
                                        .h(px(16.0))
                                        .rounded_full()
                                        .bg(rgb(0xffffff))
                                        .ml(px(if enabled { 16.0 } else { 0.0 })),
                                ),
                        ),
                )
        };

        let mut scroll_body = div()
            .id("plugins-panel-scroll")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .overflow_y_scroll();

        // Section 1: 内置插件 (Collapsible, default expanded)
        let mut builtin_sec = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .id("toggle-builtin-plugins")
                .px(px(4.0))
                .py(px(4.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.plugins_builtin_expanded = !this.plugins_builtin_expanded;
                        cx.notify();
                    }),
                )
                .child(icon(
                    if self.plugins_builtin_expanded {
                        ICON_CHEVRON_DOWN
                    } else {
                        ICON_CHEVRON_RIGHT
                    },
                    13.0,
                    theme.text_muted,
                ))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text_secondary))
                        .child(format!("内置插件（{}）", builtin_list.len())),
                ),
        );
        if self.plugins_builtin_expanded {
            for (idx, p) in builtin_list.iter().enumerate() {
                let en = self.is_plugin_enabled(&p.id);
                builtin_sec = builtin_sec.child(render_row("bi-plg", idx, p, en, cx));
            }
        }
        scroll_body = scroll_body.child(builtin_sec);

        // Section 2: 外置插件 (Collapsible, default expanded)
        let mut external_sec = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .id("toggle-external-plugins")
                .px(px(4.0))
                .py(px(4.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.plugins_external_expanded = !this.plugins_external_expanded;
                        cx.notify();
                    }),
                )
                .child(icon(
                    if self.plugins_external_expanded {
                        ICON_CHEVRON_DOWN
                    } else {
                        ICON_CHEVRON_RIGHT
                    },
                    13.0,
                    theme.text_muted,
                ))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text_secondary))
                        .child(format!("外置插件（{}）", external_list.len())),
                ),
        );
        if self.plugins_external_expanded {
            for (idx, p) in external_list.iter().enumerate() {
                let en = self.is_plugin_enabled(&p.id);
                external_sec = external_sec.child(render_row("ex-plg", idx, p, en, cx));
            }
        }
        scroll_body = scroll_body.child(external_sec);

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .p(px(16.0))
            .gap(px(12.0))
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
                            .child(icon(ICON_BOX, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("插件管理"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                pill_button("plg-install-pkg", "安装 / 更新插件（多选）", theme, true)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.install_plugin_from_dialog(cx);
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("plg-create-tpl", "+ 新建外置插件模板", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.create_plugin_template(cx);
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("plg-reload-all", t(locale, "Refresh"), theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.reload_plugins(cx);
                                        }),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child(format!(
                                "外置插件目录（org.* 命名规范）：{}",
                                external_plugins_dir().display()
                            )),
                    )
                    .child(
                        pill_button("plg-open-dir", "打开目录", theme, false).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _ev, _window, cx| {
                                this.open_plugins_folder(cx);
                            }),
                        ),
                    ),
            )
            .when(self.plugin_status.is_some(), |d| {
                let status = self.plugin_status.clone().unwrap_or_default();
                d.child(
                    div()
                        .px(px(12.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .bg(rgb(theme.bg_active))
                        .border_1()
                        .border_color(rgb(theme.accent))
                        .text_xs()
                        .text_color(rgb(theme.text_primary))
                        .child(status),
                )
            })
            .child(wrap_v_scroll(
                scroll_body,
                &self.scroll_handle("panel:plugins"),
                true,
                theme,
            ))
    }
}

trait DivWhenExt: Sized {
    fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self;
}

impl DivWhenExt for Div {
    fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }
}
