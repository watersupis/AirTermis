//! SSH 端口转发隧道管理面板。

use super::*;

impl AirTermisWorkspace {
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
                                super::refresh_pill_button(
                                    "tun-refresh-btn",
                                    "tun-refresh-spin",
                                    t(locale, "Refresh"),
                                    theme,
                                    self.refreshing_tags.contains("tunnels"),
                                )
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.trigger_refresh_pulse("tunnels", cx);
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
}
