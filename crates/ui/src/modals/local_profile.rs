//! 新建/编辑本地终端配置弹窗（可执行路径、参数、起始目录、图标与颜色标记）。

use super::*;

impl HyperShellWorkspace {
    pub(super) fn render_local_profile_modal(
        &self,
        form: &crate::workspace::LocalProfileFormState,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_edit = form.editing_id.is_some();
        let exe_for_browse = form.executable.clone();
        let dir_for_browse = form.starting_dir.clone();

        let icon_choices: &[(&str, &str)] = &[
            ("pwsh", ICON_POWERSHELL),
            ("cmd", ICON_CMD),
            ("wsl", ICON_WSL),
            ("shell", ICON_SERVER),
            ("terminal", ICON_TERMINAL),
        ];
        let mut icon_row = div().flex().items_center().gap(px(8.0));
        for (idx, (key, svg)) in icon_choices.iter().enumerate() {
            let active = form.icon == *key;
            let k_owned = (*key).to_string();
            icon_row = icon_row.child(
                div()
                    .id(("lp-icon", idx))
                    .w(px(34.0))
                    .h(px(30.0))
                    .rounded(px(6.0))
                    .bg(rgb(if active { theme.bg_active } else { theme.bg_canvas }))
                    .border_1()
                    .border_color(rgb(if active { theme.accent } else { theme.border }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let ActiveModal::LocalProfileForm(ref mut f) = this.modal {
                                f.icon = k_owned.clone();
                                cx.notify();
                            }
                        }),
                    )
                    .child(icon(svg, 14.0, if active { theme.accent } else { theme.text_secondary })),
            );
        }

        let mut color_row = div().flex().items_center().gap(px(6.0));
        for (idx, hex) in HOST_COLORS.iter().enumerate() {
            let selected = form.color.eq_ignore_ascii_case(hex);
            let hex_owned = (*hex).to_string();
            let c = parse_hex_color(hex, theme.accent);
            color_row = color_row.child(
                color_dot_ring(("lp-color", idx), c, selected, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let ActiveModal::LocalProfileForm(ref mut f) = this.modal {
                            f.color = hex_owned.clone();
                            cx.notify();
                        }
                    }),
                ),
            );
        }
        let none_sel = form.color.is_empty();
        color_row = color_row.child(
            color_clear_ring("lp-color-none", none_sel, theme).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    if let ActiveModal::LocalProfileForm(ref mut f) = this.modal {
                        f.color.clear();
                        cx.notify();
                    }
                }),
            ),
        );

        let mut env_body = div().flex().flex_col().gap(px(6.0));
        if form.env_expanded {
            env_body = env_body.child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("打开此本地终端时应用这些环境变量。"),
            );
            if form.env_vars.is_empty() {
                env_body = env_body.child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_muted))
                        .child("尚未配置变量。"),
                );
            } else {
                for (idx, (k_ent, v_ent)) in form.env_vars.iter().enumerate() {
                    env_body = env_body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_1().child(k_ent.clone()))
                            .child(div().flex_1().child(v_ent.clone()))
                            .child(
                                div()
                                    .id(("lp-env-del", idx))
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if let ActiveModal::LocalProfileForm(ref mut f) =
                                                this.modal
                                            {
                                                if idx < f.env_vars.len() {
                                                    f.env_vars.remove(idx);
                                                    cx.notify();
                                                }
                                            }
                                        }),
                                    )
                                    .child(icon(ICON_CLOSE, 11.0, theme.text_muted)),
                            ),
                    );
                }
            }
            env_body = env_body.child(
                div().flex().child(
                    div()
                        .id("lp-env-add")
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(5.0))
                        .bg(rgb(theme.bg_canvas))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .text_xs()
                        .text_color(rgb(theme.text_primary))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _ev, _w, cx| {
                                let k = cx.new(|cx| crate::text_input::TextInput::new("KEY", cx));
                                let v = cx.new(|cx| crate::text_input::TextInput::new("VALUE", cx));
                                if let ActiveModal::LocalProfileForm(ref mut f) = this.modal {
                                    f.env_vars.push((k, v));
                                    cx.notify();
                                }
                            }),
                        )
                        .child("添加变量"),
                ),
            );
        }

        let edit_id_del = form.editing_id.clone();

        div()
            .w(px(520.0))
            .max_h(px(660.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(20.0))
                    .py(px(14.0))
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
                            .child(if is_edit { "编辑本地配置" } else { "新建本地配置" }),
                    )
                    .child(
                        div()
                            .id("close-lp-modal")
                            .p(px(4.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                    ),
            )
            .child(wrap_v_scroll(
                div()
                    .id("lp-form-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(20.0))
                    .py(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("名称"),
                            )
                            .child(form.name.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("可执行文件"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(div().flex_1().child(form.executable.clone()))
                                    .child(
                                        div()
                                            .id("lp-browse-exe")
                                            .w(px(32.0))
                                            .h(px(30.0))
                                            .rounded(px(6.0))
                                            .bg(rgb(theme.bg_canvas))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |_this, _ev, _w, cx| {
                                                    let rx = cx.prompt_for_paths(PathPromptOptions {
                                                        files: true,
                                                        directories: false,
                                                        multiple: false,
                                                        prompt: Some("选择 Shell 可执行文件".into()),
                                                    });
                                                    let ent = exe_for_browse.clone();
                                                    cx.spawn(async move |_this, cx| {
                                                        if let Ok(Ok(Some(paths))) = rx.await {
                                                            if let Some(p) = paths.first() {
                                                                let s = p.display().to_string();
                                                                let _ = ent.update(cx, |i, cx| {
                                                                    i.set_value(s, cx);
                                                                });
                                                            }
                                                        }
                                                    })
                                                    .detach();
                                                }),
                                            )
                                            .child(icon(ICON_UPLOAD, 13.0, theme.text_secondary)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("参数"),
                            )
                            .child(form.args.clone())
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("留空以加载 Shell 自身默认配置。"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("起始目录"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(div().flex_1().child(form.starting_dir.clone()))
                                    .child(
                                        div()
                                            .id("lp-browse-dir")
                                            .w(px(32.0))
                                            .h(px(30.0))
                                            .rounded(px(6.0))
                                            .bg(rgb(theme.bg_canvas))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |_this, _ev, _w, cx| {
                                                    let rx = cx.prompt_for_paths(PathPromptOptions {
                                                        files: false,
                                                        directories: true,
                                                        multiple: false,
                                                        prompt: Some("选择起始目录".into()),
                                                    });
                                                    let ent = dir_for_browse.clone();
                                                    cx.spawn(async move |_this, cx| {
                                                        if let Ok(Ok(Some(paths))) = rx.await {
                                                            if let Some(p) = paths.first() {
                                                                let s = p.display().to_string();
                                                                let _ = ent.update(cx, |i, cx| {
                                                                    i.set_value(s, cx);
                                                                });
                                                            }
                                                        }
                                                    })
                                                    .detach();
                                                }),
                                            )
                                            .child(icon(ICON_UPLOAD, 13.0, theme.text_secondary)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("图标"),
                            )
                            .child(icon_row),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("颜色"),
                            )
                            .child(color_row),
                    )
                    .child(div().h(px(1.0)).bg(rgb(theme.border)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("lp-env-toggle")
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            if let ActiveModal::LocalProfileForm(ref mut f) =
                                                this.modal
                                            {
                                                f.env_expanded = !f.env_expanded;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child(icon(
                                        if form.env_expanded {
                                            ICON_CHEVRON_DOWN
                                        } else {
                                            ICON_CHEVRON_RIGHT
                                        },
                                        12.0,
                                        theme.text_muted,
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme.text_muted))
                                            .child("环境变量"),
                                    ),
                            )
                            .child(env_body),
                    ),
                &self.scroll_handle("modal:local-term-editor"),
                true,
                theme,
            ))
            .child(
                div()
                    .px(px(20.0))
                    .py(px(12.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("save-lp-btn")
                                    .px(px(14.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_active))
                                    .border_1()
                                    .border_color(rgb(theme.accent))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.accent))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.save_local_profile_form(cx);
                                        }),
                                    )
                                    .child(if is_edit { "保存配置" } else { "添加配置" }),
                            )
                            .child(
                                div()
                                    .id("cancel-lp-btn")
                                    .px(px(12.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t(locale, "Cancel")),
                            ),
                    )
                    .child(if is_edit && form.is_custom {
                        let del_id = edit_id_del.unwrap_or_default();
                        div()
                            .id("delete-lp-btn")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(theme.danger))
                            .text_xs()
                            .text_color(rgb(theme.danger))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.delete_local_profile(&del_id, cx);
                                }),
                            )
                            .child(t(locale, "Delete"))
                    } else {
                        div().id("delete-lp-placeholder")
                    }),
            )
    }
}
