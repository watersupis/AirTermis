//! Docker / Podman 容器管理面板（状态筛选、启停重启与日志查看）。

use super::*;

impl AirTermisWorkspace {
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
                            .child(airtermis_ui_kit::refresh_icon(
                                "ctr-refresh-spin",
                                11.5,
                                theme.accent,
                                self.container_state.is_loading,
                            ))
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
}
