//! 插件管理面板：内置/外置插件启停、安装、卸载、打包与脚手架创建。

use super::*;

impl AirTermisWorkspace {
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
                          plugin: &airtermis_plugins::PluginDescriptor,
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

        // Section 1: 内置插件 (Collapsible, default collapsed)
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
                                super::refresh_pill_button(
                                    "plg-reload-all",
                                    "plg-reload-spin",
                                    t(locale, "Refresh"),
                                    theme,
                                    self.refreshing_tags.contains("plugins"),
                                )
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.trigger_refresh_pulse("plugins", cx);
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
