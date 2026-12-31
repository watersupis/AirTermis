//! 半透明悬浮滚动条组件（`wrap_v_scroll` / `render_v_scrollbar`）与区域加载遮罩（`render_loading_overlay`）。

use crate::icons::{ICON_REFRESH, icon};
use gpui::{
    Animation, AnimationExt, Div, ElementId, FontWeight, InteractiveElement, ParentElement,
    ScrollHandle, StatefulInteractiveElement, Styled, Transformation, div, percentage, px, rgb,
    rgba,
};
use airtermis_core::AppTheme;
use std::time::Duration;

/// Renders a sleek, translucent vertical overlay scrollbar bound to a GPUI `ScrollHandle`.
/// Returns `None` when the content fits inside the viewport without scrolling.
///
/// # 参数
/// - `handle` (`&ScrollHandle`)
/// - `theme` (`&AppTheme`)
///
/// # 返回
/// - `Option<Div>`
pub fn render_v_scrollbar(handle: &ScrollHandle, theme: &AppTheme) -> Option<Div> {
    let max_y: f32 = handle.max_offset().y.into();
    if max_y <= 1.0 {
        return None;
    }
    let viewport_h: f32 = handle.bounds().size.height.into();
    if viewport_h <= 10.0 {
        return None;
    }
    let cur_y: f32 = (-f32::from(handle.offset().y)).clamp(0.0, max_y);
    let pad = 4.0f32;
    let track_h = (viewport_h - pad * 2.0).max(24.0);
    let thumb_h = ((viewport_h / (viewport_h + max_y)) * track_h).clamp(28.0, track_h);
    let max_travel = (track_h - thumb_h).max(0.0);
    let thumb_top = pad + (cur_y / max_y) * max_travel;

    let is_dark = matches!(theme.variant, airtermis_core::ThemeVariant::Dark);
    let thumb_rest = rgba((theme.text_muted << 8) | if is_dark { 0x62 } else { 0x52 });
    let thumb_hover = rgba((theme.text_muted << 8) | if is_dark { 0xa8 } else { 0x99 });
    let track_hover = rgba(if is_dark { 0xffffff0d } else { 0x0000000a });

    Some(
        div()
            .absolute()
            .top(px(2.0))
            .bottom(px(2.0))
            .right(px(1.0))
            .w(px(9.0))
            .rounded_full()
            .hover(move |s| s.bg(track_hover))
            .child(
                div()
                    .absolute()
                    .top(px(thumb_top))
                    .right(px(2.0))
                    .w(px(4.5))
                    .h(px(thumb_h))
                    .rounded_full()
                    .bg(thumb_rest)
                    .hover(move |s| s.w(px(6.0)).right(px(1.5)).bg(thumb_hover)),
            ),
    )
}

/// Wraps a scrollable `Stateful<Div>` with `track_scroll(handle)` inside a `relative()`
/// container and overlays an automatic thin vertical scrollbar whenever content overflows.
/// Reserves a stable right gutter so overflow changes do not shift the content.
///
/// # 参数
/// - `scroll_el` (`gpui::Stateful<Div>`)
/// - `handle` (`&ScrollHandle`)
/// - `flex_fill` (`bool`)
/// - `theme` (`&AppTheme`)
///
/// # 返回
/// - `Div`
pub fn wrap_v_scroll(
    scroll_el: gpui::Stateful<Div>,
    handle: &ScrollHandle,
    flex_fill: bool,
    theme: &AppTheme,
) -> Div {
    let mut outer = div().relative().min_w_0().flex().flex_col();
    if flex_fill {
        // In a row, fill only the space left by siblings instead of requesting 100% width.
        outer = outer.flex_1().min_h_0();
    } else {
        outer = outer.w_full();
    }
    // Keep the gutter stable while scroll metrics update or the content changes.
    let inner = div()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .w_full()
        .pr(px(11.0))
        .flex()
        .flex_col()
        .child(scroll_el.track_scroll(handle));
    outer
        .child(inner)
        .children(render_v_scrollbar(handle, theme))
}

/// Renders a centered GPU-animated rotating loading overlay inside any `relative()` container.
///
/// # 参数
/// - `id` (`impl Into<ElementId>`)
/// - `label` (`impl Into<String>`)
/// - `theme` (`&AppTheme`)
///
/// # 返回
/// - `Div`
pub fn render_loading_overlay(
    id: impl Into<ElementId>,
    label: impl Into<String>,
    theme: &AppTheme,
) -> Div {
    let spinner = icon(ICON_REFRESH, 18.0, theme.accent).with_animation(
        id,
        Animation::new(Duration::from_millis(900)).repeat(),
        |svg_el, delta| svg_el.with_transformation(Transformation::rotate(percentage(delta))),
    );

    div()
        .absolute()
        .inset_0()
        .occlude()
        .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| {
            cx.stop_propagation();
        })
        .bg(rgba(
            if matches!(theme.variant, airtermis_core::ThemeVariant::Dark) {
                0x0b102099
            } else {
                0xf8fafcbb
            },
        ))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .px(px(16.0))
                .py(px(10.0))
                .rounded(px(8.0))
                .bg(rgb(theme.bg_surface))
                .border_1()
                .border_color(rgb(theme.border))
                .shadow_md()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(spinner)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme.text_primary))
                        .child(label.into()),
                ),
        )
}
