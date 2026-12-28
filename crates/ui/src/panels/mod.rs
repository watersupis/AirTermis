//! 全页签功能面板入口与公共图表/进度条/徽章渲染组件。

mod containers;
mod logs;
mod monitor;
mod ops;
mod plugins;
mod tunnels;

use crate::context_menu::{ContextAction, ContextMenuItem};
use crate::icons::{
    ICON_ACTIVITY, ICON_BOX, ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CPU,
    ICON_DOCKER, ICON_LOGS, ICON_NETWORK, ICON_PAUSE, ICON_PLAY, ICON_SERVER,
    ICON_TRASH, icon,
};
use crate::scrollbar::{render_loading_overlay, render_v_scrollbar, wrap_v_scroll};
use crate::workspace::{
    OxTermisWorkspace, LogFilter, MonitorSample, MonitorTimeRange, OpsSubTab, PortSortField,
    ProcSortField,
};
use gpui::{
    Bounds, Context, Div, FontWeight, Hsla, InteractiveElement, MouseButton, MouseDownEvent,
    ParentElement, PathBuilder, Pixels, StatefulInteractiveElement, Styled, canvas, div, fill,
    point, px, relative, rgb, size,
};
use oxtermis_core::{AppTheme, Locale, ThemeVariant, t};
use oxtermis_plugins::{
    PluginSlot, docker_manager::ContainerRuntime, external_plugins_dir,
};

pub(super) fn u32_to_hsla(color: u32, alpha: f32) -> Hsla {
    let mut h: Hsla = rgb(color).into();
    h.a = alpha;
    h
}

pub(super) struct ChartSeries {
    pub(super) label: &'static str,
    pub(super) color: u32,
    pub(super) values: Vec<f32>,
}

pub(super) fn format_ts_hhmmss(ts: u64, days_mode: bool) -> String {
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

pub(super) fn render_line_chart_card(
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
pub(super) fn progress_bar(percent: f32, theme: &AppTheme) -> Div {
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

pub(super) fn pill_button(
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

/// 渲染带旋转指示图标的统一“刷新”胶囊按钮。
pub(super) fn refresh_pill_button(
    id: impl Into<gpui::ElementId>,
    anim_id: &'static str,
    label: &str,
    theme: &AppTheme,
    spinning: bool,
) -> gpui::Stateful<Div> {
    let color = if spinning {
        theme.accent
    } else {
        theme.text_primary
    };
    let hover_bg = theme.bg_hover;
    div()
        .id(id)
        .px(px(10.0))
        .py(px(4.0))
        .rounded(px(5.0))
        .border_1()
        .border_color(rgb(if spinning { theme.accent } else { theme.border }))
        .bg(rgb(if spinning {
            theme.bg_active
        } else {
            theme.bg_surface
        }))
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_xs()
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(hover_bg)))
        .child(oxtermis_ui_kit::refresh_icon(anim_id, 12.0, color, spinning))
        .child(if spinning {
            "刷新中…".to_string()
        } else {
            label.to_string()
        })
}


pub(super) trait DivWhenExt: Sized {
    fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self;
}

impl DivWhenExt for Div {
    fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }
}
