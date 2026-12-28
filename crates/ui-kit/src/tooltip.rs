//! 轻量级悬浮文字提示组件（`text_tooltip`）。

use gpui::{AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px, rgb};

/// 公开结构体 `SimpleTooltip`。
pub struct SimpleTooltip {
    text: SharedString,
    bg: u32,
    border: u32,
    fg: u32,
}

impl Render for SimpleTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // 向下/向右偏移，避免鼠标小手光标遮挡前几个字
        div().pt(px(22.0)).pl(px(12.0)).child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(5.0))
                .bg(rgb(self.bg))
                .border_1()
                .border_color(rgb(self.border))
                .shadow_md()
                .text_xs()
                .text_color(rgb(self.fg))
                .whitespace_nowrap()
                .child(self.text.clone()),
        )
    }
}

/// Build a GPUI tooltip closure styled for the current theme.
///
/// # 参数
/// - `label` (`impl Into<SharedString>`)
/// - `bg` (`u32`)
/// - `border` (`u32`)
/// - `fg` (`u32`)
///
/// # 返回
/// - `impl Fn(&mut Window, &mut App) -> AnyView + 'static`
pub fn text_tooltip(
    label: impl Into<SharedString>,
    bg: u32,
    border: u32,
    fg: u32,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = label.into();
    move |_window: &mut Window, cx: &mut App| {
        let t = text.clone();
        cx.new(|_| SimpleTooltip {
            text: t,
            bg,
            border,
            fg,
        })
        .into()
    }
}
