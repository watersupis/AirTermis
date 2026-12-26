//! 外观设置分页：15 套应用主题、7 套内置终端主题、20 色自定义终端主题编辑器与标签颜色标记管理。

use super::*;

impl HyperShellWorkspace {
    pub(super) fn render_settings_appearance(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        // 1. Compact App UI Theme pills (图 4)
        let mut dark_grid = div().flex().flex_wrap().gap(px(8.0));
        let mut light_grid = div().flex().flex_wrap().gap(px(8.0));
        for (idx, item) in all_themes().iter().enumerate() {
            let tid = item.id;
            let selected = self.settings.theme == item.id;
            let pill = div()
                .id(("ui-theme-pill", idx))
                .w(px(218.0))
                .h(px(36.0))
                .px(px(10.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(rgb(if selected { theme.accent } else { theme.border }))
                .bg(rgb(if selected { theme.bg_active } else { theme.bg_surface }))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _window, cx| {
                        this.set_theme(tid, cx);
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(24.0))
                                .h(px(16.0))
                                .rounded(px(4.0))
                                .bg(rgb(item.bg_canvas))
                                .border_1()
                                .border_color(rgb(item.border))
                                .flex()
                                .items_center()
                                .justify_end()
                                .pr(px(3.0))
                                .child(
                                    div()
                                        .w(px(6.0))
                                        .h(px(6.0))
                                        .rounded_full()
                                        .bg(rgb(item.accent)),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(rgb(theme.text_primary))
                                .child(item.label),
                        ),
                )
                .children(selected.then(|| {
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgb(theme.accent))
                }));
            match item.variant {
                ThemeVariant::Dark => dark_grid = dark_grid.child(pill),
                ThemeVariant::Light => light_grid = light_grid.child(pill),
            }
        }

        // 2. Independent Terminal Theme preview cards with real distinct 6 ANSI swatches (图 5 & 图 6)
        let mut term_grid = div().flex().flex_wrap().gap(px(8.0));
        for (idx, bt) in builtin_terminal_themes().iter().enumerate() {
            let tid = bt.id.to_string();
            let selected = self.settings.terminal_theme == bt.id;
            let p = bt.palette;
            let mut swatches = div().flex().gap(px(3.0));
            // Real 6 distinct ANSI colors: red, green, yellow, blue, magenta, cyan
            for color in &p.ansi[1..7] {
                swatches = swatches.child(
                    div()
                        .flex_1()
                        .h(px(7.0))
                        .rounded(px(4.0))
                        .bg(rgb(color.to_u32())),
                );
            }
            term_grid = term_grid.child(
                div()
                    .id(("term-theme-card", idx))
                    .w(px(218.0))
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(rgb(if selected { theme.accent } else { theme.border }))
                    .bg(rgb(if selected { theme.bg_active } else { theme.bg_surface }))
                    .flex()
                    .flex_col()
                    .gap(px(7.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            cx.stop_propagation();
                            this.set_terminal_theme(tid.clone(), cx);
                        }),
                    )
                    .child(swatches)
                    .child(
                        div()
                            .w_full()
                            .px(px(8.0))
                            .py(px(7.0))
                            .rounded(px(5.0))
                            .bg(rgb(p.background.to_u32()))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_size(px(10.0))
                                    .font_family("Consolas")
                                    .child(
                                        div()
                                            .text_color(rgb(p.ansi[2].to_u32()))
                                            .child("[user@host ~]$"),
                                    )
                                    .child(
                                        div()
                                            .text_color(rgb(p.foreground.to_u32()))
                                            .child("ls -la"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .text_size(px(10.0))
                                    .font_family("Consolas")
                                    .child(div().text_color(rgb(p.ansi[4].to_u32())).child("src/"))
                                    .child(div().text_color(rgb(p.ansi[2].to_u32())).child("run.sh"))
                                    .child(
                                        div()
                                            .text_color(rgb(p.foreground.to_u32()))
                                            .child("README.md"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(if selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(rgb(theme.text_primary))
                                    .child(bt.label),
                            )
                            .children(selected.then(|| {
                                div()
                                    .w(px(6.0))
                                    .h(px(6.0))
                                    .rounded_full()
                                    .bg(rgb(theme.accent))
                            })),
                    ),
            );
        }

        // User-created custom terminal themes
        for (cidx, ct) in self.settings.custom_terminal_themes.iter().enumerate() {
            let tid = ct.id.clone();
            let tid_del = ct.id.clone();
            let selected = self.settings.terminal_theme == ct.id;
            let p = ct.to_palette();
            let mut swatches = div().flex().gap(px(3.0));
            for color in &p.ansi[1..7] {
                swatches = swatches.child(
                    div()
                        .flex_1()
                        .h(px(7.0))
                        .rounded(px(4.0))
                        .bg(rgb(color.to_u32())),
                );
            }
            term_grid = term_grid.child(
                div()
                    .id(("custom-term-card", cidx))
                    .w(px(218.0))
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(rgb(if selected { theme.accent } else { theme.border }))
                    .bg(rgb(if selected { theme.bg_active } else { theme.bg_surface }))
                    .flex()
                    .flex_col()
                    .gap(px(7.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            cx.stop_propagation();
                            this.set_terminal_theme(tid.clone(), cx);
                        }),
                    )
                    .child(swatches)
                    .child(
                        div()
                            .w_full()
                            .px(px(8.0))
                            .py(px(7.0))
                            .rounded(px(5.0))
                            .bg(rgb(p.background.to_u32()))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .font_family("Consolas")
                                    .text_color(rgb(p.ansi[2].to_u32()))
                                    .child("[user@host ~]$ ls -la"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .font_family("Consolas")
                                    .text_color(rgb(p.foreground.to_u32()))
                                    .child("src/  run.sh  README.md"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(if selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(rgb(theme.text_primary))
                                    .child(ct.name.clone()),
                            )
                            .child(
                                div()
                                    .id(("del-custom-theme", cidx))
                                    .px(px(4.0))
                                    .rounded(px(4.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_muted))
                                    .hover(move |s| s.text_color(rgb(theme.danger)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            cx.stop_propagation();
                                            this.delete_custom_terminal_theme(&tid_del, cx);
                                        }),
                                    )
                                    .child("×"),
                            ),
                    ),
            );
        }

        // 3. Inline "+ 创建自定义主题" editor (图 7)
        let custom_section = if let Some(ref draft) = self.custom_theme_draft {
            let bg_val = parse_hex_color(draft.background.read(cx).value(), 0x07111f);
            let fg_val = parse_hex_color(draft.foreground.read(cx).value(), 0xe2e8f0);
            let green_val = parse_hex_color(draft.green.read(cx).value(), 0x34d399);
            let blue_val = parse_hex_color(draft.blue.read(cx).value(), 0x60a5fa);
            let yellow_val = parse_hex_color(draft.yellow.read(cx).value(), 0xfbbf24);
            let cur_base_label = builtin_terminal_themes()
                .iter()
                .find(|t| t.id == draft.base_id)
                .map(|t| t.label)
                .unwrap_or("Default");
            let next_base_id = {
                let all = builtin_terminal_themes();
                let pos = all.iter().position(|t| t.id == draft.base_id).unwrap_or(0);
                all[(pos + 1) % all.len()].id.to_string()
            };

            let color_field = |label: &'static str, ent: &gpui::Entity<crate::text_input::TextInput>, fallback: u32, cx: &Context<Self>| {
                let swatch_hex = parse_hex_color(ent.read(cx).value(), fallback);
                div()
                    .w(px(218.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .w(px(18.0))
                            .h(px(18.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .bg(rgb(swatch_hex)),
                    )
                    .child(
                        div()
                            .w(px(82.0))
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_secondary))
                            .child(label),
                    )
                    .child(div().flex_1().child(ent.clone()))
            };

            div()
                .id("custom-theme-editor")
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(rgb(theme.bg_surface))
                .border_1()
                .border_color(rgb(theme.border))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("创建自定义终端主题"),
                        )
                        .child(
                            div()
                                .id("cancel-custom-theme")
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.custom_theme_draft = None;
                                        cx.notify();
                                    }),
                                )
                                .child("取消"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().child(draft.name.clone()))
                        .child(
                            div()
                                .id("cycle-base-theme")
                                .h(px(28.0))
                                .px(px(10.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_xs()
                                .text_color(rgb(theme.text_primary))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        this.open_custom_theme_draft(&next_base_id, cx);
                                    }),
                                )
                                .child(format!("基于: {cur_base_label}"))
                                .child(icon(ICON_CHEVRON_DOWN, 11.0, theme.text_muted)),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(bg_val))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .font_family("Consolas")
                        .text_size(px(11.0))
                        .child(
                            div()
                                .flex()
                                .gap(px(4.0))
                                .child(div().text_color(rgb(green_val)).child("user@host:"))
                                .child(div().text_color(rgb(blue_val)).child("~/project$"))
                                .child(div().text_color(rgb(yellow_val)).child("echo"))
                                .child(div().text_color(rgb(fg_val)).child("\"hello\"")),
                        )
                        .child(div().text_color(rgb(green_val)).child("hello")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(color_field("Background", &draft.background, 0x07111f, cx))
                        .child(color_field("Foreground", &draft.foreground, 0xe2e8f0, cx))
                        .child(color_field("Cursor", &draft.cursor, 0x38bdf8, cx))
                        .child(color_field("Cursor Accent", &draft.cursor_accent, 0x07111f, cx))
                        .child(color_field("Selection", &draft.selection_bg, 0x1e3a5f, cx))
                        .child(color_field("Black", &draft.black, 0x0f172a, cx))
                        .child(color_field("Red", &draft.red, 0xf87171, cx))
                        .child(color_field("Green", &draft.green, 0x34d399, cx))
                        .child(color_field("Yellow", &draft.yellow, 0xfbbf24, cx))
                        .child(color_field("Blue", &draft.blue, 0x60a5fa, cx))
                        .child(color_field("Magenta", &draft.magenta, 0xc084fc, cx))
                        .child(color_field("Cyan", &draft.cyan, 0x22d3ee, cx))
                        .child(color_field("White", &draft.white, 0xe2e8f0, cx))
                        .child(color_field("Bright Black", &draft.bright_black, 0x475569, cx))
                        .child(color_field("Bright Red", &draft.bright_red, 0xfca5a5, cx))
                        .child(color_field("Bright Green", &draft.bright_green, 0x6ee7b7, cx))
                        .child(color_field("Bright Yellow", &draft.bright_yellow, 0xfde047, cx))
                        .child(color_field("Bright Blue", &draft.bright_blue, 0x93c5fd, cx))
                        .child(color_field("Bright Magenta", &draft.bright_magenta, 0xd8b4fe, cx))
                        .child(color_field("Bright Cyan", &draft.bright_cyan, 0x67e8f9, cx))
                        .child(color_field("Bright White", &draft.bright_white, 0xf8fafc, cx)),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("save-custom-theme")
                                .px(px(14.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.accent))
                                .text_xs()
                                .text_color(rgb(0xffffff))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.save_custom_theme_draft(cx);
                                    }),
                                )
                                .child("保存并应用"),
                        ),
                )
        } else {
            let cur_term = self.settings.terminal_theme.clone();
            div()
                .id("open-custom-theme-btn")
                .w_full()
                .py(px(8.0))
                .rounded(px(7.0))
                .border_1()
                .border_color(rgb(theme.border))
                .bg(rgb(theme.bg_surface))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(theme.text_secondary))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        this.open_custom_theme_draft(&cur_term, cx);
                    }),
                )
                .child("+ 创建自定义主题")
        };

        // 4. Tag color markers: ONLY show hosts & local profiles that have a color set (图 3 & 图 7)
        let mut color_rows = div().flex().flex_col().gap(px(6.0));
        let mut marked_count = 0usize;

        for (hidx, host) in self.ssh_hosts.iter().enumerate() {
            if host.color.trim().is_empty() {
                continue;
            }
            marked_count += 1;
            let hid_clear = host.id.clone();
            let mut dots = div().flex().items_center().gap(px(4.0));
            for (cidx, &hex) in HOST_COLORS.iter().enumerate() {
                let hid_c = host.id.clone();
                let is_sel = host.color.eq_ignore_ascii_case(hex);
                let col_u32 = parse_hex_color(hex, 0x3b82f6);
                dots = dots.child(
                    color_dot_ring(("app-hcol", hidx * 16 + cidx), col_u32, is_sel, theme)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if let Some(h) = this.ssh_hosts.iter_mut().find(|h| h.id == hid_c) {
                                    h.color = hex.to_string();
                                    let _ = this.storage.upsert_host(h);
                                }
                                cx.notify();
                            }),
                        ),
                );
            }
            dots = dots.child(
                color_clear_ring(("app-hcol-clr", hidx), false, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let Some(h) = this.ssh_hosts.iter_mut().find(|h| h.id == hid_clear) {
                            h.color.clear();
                            let _ = this.storage.upsert_host(h);
                        }
                        cx.notify();
                    }),
                ),
            );
            color_rows = color_rows.child(
                div()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child(format!("{}@{}", host.username, host.name)),
                    )
                    .child(dots),
            );
        }

        for (lidx, lp) in self.settings.custom_local_profiles.iter().enumerate() {
            if lp.color.trim().is_empty() {
                continue;
            }
            marked_count += 1;
            let lpid_clear = lp.id.clone();
            let mut dots = div().flex().items_center().gap(px(4.0));
            for (cidx, &hex) in HOST_COLORS.iter().enumerate() {
                let lpid_c = lp.id.clone();
                let is_sel = lp.color.eq_ignore_ascii_case(hex);
                let col_u32 = parse_hex_color(hex, 0x3b82f6);
                dots = dots.child(
                    color_dot_ring(("app-lcol", lidx * 16 + cidx), col_u32, is_sel, theme)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if let Some(p) = this
                                    .settings
                                    .custom_local_profiles
                                    .iter_mut()
                                    .find(|p| p.id == lpid_c)
                                {
                                    p.color = hex.to_string();
                                    this.persist_settings();
                                }
                                cx.notify();
                            }),
                        ),
                );
            }
            dots = dots.child(
                color_clear_ring(("app-lcol-clr", lidx), false, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let Some(p) = this
                            .settings
                            .custom_local_profiles
                            .iter_mut()
                            .find(|p| p.id == lpid_clear)
                        {
                            p.color.clear();
                            this.persist_settings();
                        }
                        cx.notify();
                    }),
                ),
            );
            color_rows = color_rows.child(
                div()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child(format!("{} (本地)", lp.name)),
                    )
                    .child(dots),
            );
        }

        if marked_count == 0 {
            color_rows = color_rows.child(
                div()
                    .px(px(10.0))
                    .py(px(10.0))
                    .rounded(px(7.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无已标记颜色的终端，可在左侧主机/本地配置或右键菜单中设置颜色标记。"),
            );
        }

        let is_dark = theme.variant == ThemeVariant::Dark;
        let pref_dark = self.settings.preferred_dark_theme;
        let pref_light = self.settings.preferred_light_theme;

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("外观模式"))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("mode-dark")
                            .flex_1()
                            .py(px(8.0))
                            .rounded(px(7.0))
                            .border_1()
                            .border_color(rgb(if is_dark { theme.accent } else { theme.border }))
                            .bg(rgb(if is_dark { theme.bg_active } else { theme.bg_surface }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.set_theme(pref_dark, cx);
                                }),
                            )
                            .child("深色"),
                    )
                    .child(
                        div()
                            .id("mode-light")
                            .flex_1()
                            .py(px(8.0))
                            .rounded(px(7.0))
                            .border_1()
                            .border_color(rgb(if !is_dark { theme.accent } else { theme.border }))
                            .bg(rgb(if !is_dark { theme.bg_active } else { theme.bg_surface }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.set_theme(pref_light, cx);
                                }),
                            )
                            .child("浅色"),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("标题栏右上角的明暗切换按钮会在下方你偏好的深色与浅色界面主题之间切换。"),
            )
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("深色"))
            .child(dark_grid)
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("浅色"))
            .child(light_grid)
            .child(div().h(px(1.0)).w_full().bg(rgb(theme.border)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_muted))
                            .child("终端主题"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(theme.text_muted))
                            .child("顶部色条为该主题的 ANSI 配色预览，点击立即作用于所有终端"),
                    ),
            )
            .child(term_grid)
            .child(custom_section)
            .child(div().h(px(1.0)).w_full().bg(rgb(theme.border)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("标签颜色标记"),
                    )
                    .child(
                        div()
                            .id("reset-all-host-colors")
                            .text_size(px(11.0))
                            .text_color(rgb(theme.accent))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    for h in &mut this.ssh_hosts {
                                        if !h.color.is_empty() {
                                            h.color.clear();
                                            let _ = this.storage.upsert_host(h);
                                        }
                                    }
                                    for lp in &mut this.settings.custom_local_profiles {
                                        lp.color.clear();
                                    }
                                    this.persist_settings();
                                    cx.notify();
                                }),
                            )
                            .child("全部重置"),
                    ),
            )
            .child(color_rows)
    }
}
