//! SFTP 远程文件窗格：文件类型列、可编辑地址栏、内联重命名、收藏标识与右键菜单。

use super::*;

impl AirTermisWorkspace {
    pub(super) fn render_sftp_remote_pane(
        &self,
        tab_id: usize,
        sftp_state: &SftpState,
        theme: &AppTheme,
        locale: Locale,
        active_host_id: &Option<String>,
        filter_query: &str,
        filter_cs: bool,
        filter_re: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme_c = *theme;
        let folder_blue = 0x2b8ae2u32;
        let remote_only = sftp_state.remote_only;
        let _ = (locale, active_host_id);
        // ── 3. Build Remote Pane ──
        let remote_can_back = sftp_state.remote_history_idx > 0;
        let remote_can_fwd = sftp_state.remote_history_idx + 1 < sftp_state.remote_history.len();
        let (r_sort_field, r_sort_asc) = sftp_state.remote_sort;

        let mut remote_entries: Vec<&RemoteFileEntry> = sftp_state
            .remote_entries
            .iter()
            .filter(|e| {
                (sftp_state.show_hidden || !e.name.starts_with('.'))
                    && matches_filter(&e.name, &filter_query, filter_cs, filter_re)
            })
            .collect();
        remote_entries.sort_by(|a, b| {
            b.is_dir.cmp(&a.is_dir).then_with(|| {
                let ord = match r_sort_field {
                    SftpSortField::Name => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
                    SftpSortField::Size => a.size.cmp(&b.size),
                    SftpSortField::Modified => a.modified.cmp(&b.modified),
                };
                if r_sort_asc { ord } else { ord.reverse() }
            })
        });
        let remote_dir_count = remote_entries.iter().filter(|e| e.is_dir).count();
        let remote_file_count = remote_entries.len().saturating_sub(remote_dir_count);
        let remote_total_bytes: u64 = remote_entries.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();

        let remote_nav_bar = div()
            .h(px(34.0))
            .px(px(8.0))
            .bg(rgb(theme_c.bg_sidebar))
            .border_b_1()
            .border_color(rgb(theme_c.border))
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .id(("sftp-r-back", tab_id))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "后退",
                        theme_c.bg_surface,
                        theme_c.border,
                        theme_c.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            let mut changed = false;
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                if s.remote_history_idx > 0 {
                                    s.remote_history_idx -= 1;
                                    let target = s.remote_history[s.remote_history_idx].clone();
                                    s.remote_dir = target.clone();
                                    s.selected_remote = None;
                                    s.selected_remote_set.clear();
                                    let inp = s.remote_path_input.clone();
                                    inp.update(cx, |i, cx| i.set_value(target, cx));
                                    changed = true;
                                }
                            }
                            if changed {
                                this.sftp_refresh_remote(tab_id, cx);
                            }
                        }),
                    )
                    .child(icon(
                        ICON_ARROW_LEFT,
                        13.0,
                        if remote_can_back { theme_c.text_secondary } else { theme_c.border },
                    )),
            )
            .child(
                div()
                    .id(("sftp-r-fwd", tab_id))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "前进",
                        theme_c.bg_surface,
                        theme_c.border,
                        theme_c.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            let mut changed = false;
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                if s.remote_history_idx + 1 < s.remote_history.len() {
                                    s.remote_history_idx += 1;
                                    let target = s.remote_history[s.remote_history_idx].clone();
                                    s.remote_dir = target.clone();
                                    s.selected_remote = None;
                                    s.selected_remote_set.clear();
                                    let inp = s.remote_path_input.clone();
                                    inp.update(cx, |i, cx| i.set_value(target, cx));
                                    changed = true;
                                }
                            }
                            if changed {
                                this.sftp_refresh_remote(tab_id, cx);
                            }
                        }),
                    )
                    .child(icon(
                        ICON_ARROW_RIGHT,
                        13.0,
                        if remote_can_fwd { theme_c.text_secondary } else { theme_c.border },
                    )),
            )
            .child(
                div()
                    .id(("sftp-r-up", tab_id))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "上一级目录",
                        theme_c.bg_surface,
                        theme_c.border,
                        theme_c.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            this.sftp_go_up(tab_id, cx);
                            if let Some(s) = this.sftp_state(tab_id) {
                                let d = s.remote_dir.clone();
                                let inp = s.remote_path_input.clone();
                                inp.update(cx, |i, cx| i.set_value(d, cx));
                            }
                        }),
                    )
                    .child(icon(ICON_ARROW_UP, 13.0, theme_c.text_secondary)),
            )
            .child(
                div()
                    .id(("sftp-r-refresh", tab_id))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .bg(rgb(if sftp_state.remote_loading {
                        theme_c.bg_active
                    } else {
                        theme_c.bg_surface
                    }))
                    .tooltip(text_tooltip(
                        if sftp_state.remote_loading {
                            "正在刷新远程目录..."
                        } else {
                            "刷新远程目录"
                        },
                        theme_c.bg_surface,
                        theme_c.border,
                        theme_c.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            cx.stop_propagation();
                            let (_, remote_dispatched) =
                                this.commit_any_sftp_inline_rename(tab_id, cx);
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_sort = (SftpSortField::Name, true);
                                s.selected_remote = None;
                                s.selected_remote_set.clear();
                            }
                            if !remote_dispatched {
                                this.sftp_refresh_remote(tab_id, cx);
                            }
                        }),
                    )
                    .child(airtermis_ui_kit::refresh_icon(
                        ("sftp-r-ref-spin", tab_id),
                        12.5,
                        if sftp_state.remote_loading {
                            theme_c.accent
                        } else {
                            theme_c.text_secondary
                        },
                        sftp_state.remote_loading,
                    )),
            )
            .child(
                div()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .bg(rgb(theme_c.bg_surface))
                    .border_1()
                    .border_color(rgb(theme_c.border))
                    .text_size(px(10.5))
                    .text_color(rgb(theme_c.text_muted))
                    .child("远程"),
            )
            .child(if sftp_state.remote_addr_editing {
                div()
                    .id(("sftp-r-addr-wrap", tab_id))
                    .flex_1()
                    .min_w_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _w, cx| {
                        if ev.keystroke.key == "enter" {
                            this.sftp_navigate_remote_input(tab_id, cx);
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_addr_editing = false;
                            }
                            cx.notify();
                        } else if ev.keystroke.key == "escape" {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_addr_editing = false;
                                let d = s.remote_dir.clone();
                                let inp = s.remote_path_input.clone();
                                inp.update(cx, |i, cx| i.set_value(d, cx));
                            }
                            cx.notify();
                        }
                    }))
                    .child(sftp_state.remote_path_input.clone())
            } else {
                let mut segs: Vec<(String, String)> = vec![("/".to_string(), "/".to_string())];
                let mut acc = String::new();
                for part in sftp_state.remote_dir.trim_matches('/').split('/') {
                    if part.is_empty() {
                        continue;
                    }
                    acc.push('/');
                    acc.push_str(part);
                    segs.push((part.to_string(), acc.clone()));
                }

                let r_max_x: f32 = sftp_state.remote_bc_scroll.max_offset().x.into();
                let r_cur_x: f32 = (-f32::from(sftp_state.remote_bc_scroll.offset().x))
                    .clamp(0.0, r_max_x.max(0.0));
                let r_can_left = r_max_x > 1.0 && r_cur_x > 1.0;
                let r_can_right = r_max_x > 1.0 && (r_max_x - r_cur_x) > 1.0;

                let mut bc = div()
                    .id(("sftp-r-addr-bc", tab_id))
                    .size_full()
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .overflow_x_scroll()
                    .track_scroll(&sftp_state.remote_bc_scroll)
                    .on_scroll(cx.listener(move |this, ev: &gpui::ScrollEvent, _w, cx| {
                        let d = ev.delta.pixel_delta(px(36.0));
                        let dx: f32 = d.x.into();
                        let dy: f32 = d.y.into();
                        let delta = if dx.abs() > 0.1 { dx } else { dy };
                        if delta.abs() > 0.1 {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                let max_x: f32 = s.remote_bc_scroll.max_offset().x.into();
                                if max_x > 0.5 {
                                    let cur_x: f32 = (-f32::from(s.remote_bc_scroll.offset().x))
                                        .clamp(0.0, max_x);
                                    let next_x = (cur_x - delta).clamp(0.0, max_x);
                                    s.remote_bc_scroll
                                        .set_offset(gpui::point(px(-next_x), px(0.0)));
                                    cx.notify();
                                }
                            }
                        }
                    }))
                    .cursor_text()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_addr_editing = true;
                                s.local_addr_editing = false;
                                let d = s.remote_dir.clone();
                                let inp = s.remote_path_input.clone();
                                inp.update(cx, |i, cx| {
                                    i.set_value(d, cx);
                                    i.select_all(cx);
                                    i.focus_handle().clone().focus(window, cx);
                                });
                            }
                            cx.notify();
                        }),
                    );

                let seg_count = segs.len();
                for (idx, (label, target_path)) in segs.into_iter().enumerate() {
                    if idx > 1 {
                        bc = bc.child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme_c.text_muted))
                                .flex_shrink_0()
                                .child("/"),
                        );
                    }
                    let is_last = idx + 1 == seg_count;
                    bc = bc.child(
                        div()
                            .id(("sftp-r-bc-seg", tab_id * 1000 + idx))
                            .px(px(4.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_xs()
                            .font_weight(if is_last { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                            .text_color(rgb(if is_last {
                                theme_c.text_primary
                            } else {
                                theme_c.text_secondary
                            }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        sftp_nav_remote(s, target_path.clone(), cx);
                                    }
                                    this.sftp_refresh_remote(tab_id, cx);
                                }),
                            )
                            .child(label),
                    );
                }
                div()
                    .id(("sftp-r-addr-shell", tab_id))
                    .flex_1()
                    .min_w_0()
                    .h(px(28.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme_c.bg_surface))
                    .border_1()
                    .border_color(rgb(theme_c.border))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .children(r_can_left.then(|| {
                        div()
                            .id(("sftp-r-bc-left", tab_id))
                            .flex_shrink_0()
                            .w(px(18.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        let max_x: f32 = s.remote_bc_scroll.max_offset().x.into();
                                        let cur_x: f32 = (-f32::from(s.remote_bc_scroll.offset().x))
                                            .clamp(0.0, max_x.max(0.0));
                                        let next_x = (cur_x - 140.0).max(0.0);
                                        s.remote_bc_scroll
                                            .set_offset(gpui::point(px(-next_x), px(0.0)));
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_TRIANGLE_LEFT, 8.5, theme_c.text_muted))
                    }))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .child(bc)
                            .children(r_can_left.then(|| {
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .flex()
                                    .child(
                                        div()
                                            .w(px(6.0))
                                            .h_full()
                                            .bg(rgba((theme_c.bg_surface << 8) | 0xb8)),
                                    )
                                    .child(
                                        div()
                                            .w(px(5.0))
                                            .h_full()
                                            .bg(rgba((theme_c.bg_surface << 8) | 0x45)),
                                    )
                            }))
                            .children(r_can_right.then(|| {
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .flex()
                                    .child(
                                        div()
                                            .w(px(5.0))
                                            .h_full()
                                            .bg(rgba((theme_c.bg_surface << 8) | 0x45)),
                                    )
                                    .child(
                                        div()
                                            .w(px(6.0))
                                            .h_full()
                                            .bg(rgba((theme_c.bg_surface << 8) | 0xb8)),
                                    )
                            })),
                    )
                    .children(r_can_right.then(|| {
                        div()
                            .id(("sftp-r-bc-right", tab_id))
                            .flex_shrink_0()
                            .w(px(18.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        let max_x: f32 = s.remote_bc_scroll.max_offset().x.into();
                                        let cur_x: f32 = (-f32::from(s.remote_bc_scroll.offset().x))
                                            .clamp(0.0, max_x.max(0.0));
                                        let next_x = (cur_x + 140.0).min(max_x.max(0.0));
                                        s.remote_bc_scroll
                                            .set_offset(gpui::point(px(-next_x), px(0.0)));
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_TRIANGLE_RIGHT, 8.5, theme_c.text_muted))
                    }))
            });

        // Percentage column widths (single-pane includes File Type column)
        let rw = sftp_state.remote_col_widths;
        let (w_name, w_type, w_size, w_mtime, w_perm) = if remote_only {
            (rw[0], rw[1], rw[2], rw[3], rw[4])
        } else {
            (rw[0] + rw[1], 0.0, rw[2], rw[3], rw[4])
        };

        let col_resize_handle = |col_idx: usize| {
            let cur_w = sftp_state.remote_col_widths;
            div()
                .id(("sftp-col-res", col_idx))
                .w(px(6.0))
                .h(px(16.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_col_resize()
                .tooltip(text_tooltip(
                    "按住拖动调整列宽",
                    theme_c.bg_surface,
                    theme_c.border,
                    theme_c.text_primary,
                ))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                        cx.stop_propagation();
                        let x: f32 = ev.position.x.into();
                        this.active_resize = Some(crate::workspace::ActiveResize::SftpCol {
                            tab_id,
                            is_remote: true,
                            col_idx,
                            start_x: x,
                            start_widths: cur_w,
                            pane_w: 520.0,
                        });
                        cx.notify();
                    }),
                )
                .child(div().w(px(1.0)).h(px(12.0)).bg(rgb(theme_c.border)))
        };

        let mut remote_header = div()
            .h(px(26.0))
            .px(px(10.0))
            .bg(rgb(theme_c.bg_sidebar))
            .border_b_1()
            .border_color(rgb(theme_c.border))
            .flex()
            .items_center()
            .text_size(px(11.0))
            .text_color(rgb(theme_c.text_muted))
            .child(
                div()
                    .id(("sftp-rh-name", tab_id))
                    .w(relative(w_name))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_sort = if s.remote_sort.0 == SftpSortField::Name {
                                    (SftpSortField::Name, !s.remote_sort.1)
                                } else {
                                    (SftpSortField::Name, true)
                                };
                            }
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(format!("名称{}", sort_indicator(r_sort_field, r_sort_asc, SftpSortField::Name))),
                    )
                    .child(col_resize_handle(0)),
            );

        if remote_only {
            remote_header = remote_header.child(
                div()
                    .w(relative(w_type))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .pl(px(4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child("文件类型"),
                    )
                    .child(col_resize_handle(1)),
            );
        }

        remote_header = remote_header
            .child(
                div()
                    .id(("sftp-rh-size", tab_id))
                    .w(relative(w_size))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(4.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_sort = if s.remote_sort.0 == SftpSortField::Size {
                                    (SftpSortField::Size, !s.remote_sort.1)
                                } else {
                                    (SftpSortField::Size, false)
                                };
                            }
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(format!("大小{}", sort_indicator(r_sort_field, r_sort_asc, SftpSortField::Size))),
                    )
                    .child(col_resize_handle(2)),
            )
            .child(
                div()
                    .id(("sftp-rh-mtime", tab_id))
                    .w(relative(w_mtime))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(4.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.remote_sort = if s.remote_sort.0 == SftpSortField::Modified {
                                    (SftpSortField::Modified, !s.remote_sort.1)
                                } else {
                                    (SftpSortField::Modified, false)
                                };
                            }
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(format!("修改时间{}", sort_indicator(r_sort_field, r_sort_asc, SftpSortField::Modified))),
                    )
                    .child(col_resize_handle(3)),
            )
            .child(
                div()
                    .w(relative(w_perm))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .flex()
                    .justify_end()
                    .child("权限"),
            );

        let remote_focused = sftp_state.active_pane_is_remote;
        let mut remote_rows = div()
            .id(("sftp-remote-scroll", tab_id))
            .track_scroll(&sftp_state.remote_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, _w, cx| {
                    let _ = this.close_sftp_transient_inputs(tab_id, cx);
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.active_pane_is_remote = true;
                        s.selected_remote = None;
                        s.selected_remote_set.clear();
                        s.bookmark_outlined_remote = None;
                    }
                    cx.notify();
                }),
            );

        let remote_paths_order: Vec<String> = remote_entries.iter().map(|e| e.path.clone()).collect();
        let cur_remote_dir = sftp_state.remote_dir.clone();
        let has_clipboard = sftp_state.clipboard.is_some();

        for (idx, entry) in remote_entries.iter().enumerate() {
            let rpath = entry.path.clone();
            let rpath_sel = rpath.clone();
            let rpath_ctx = rpath.clone();
            let rpath_drop = rpath.clone();
            let name_ctx = entry.name.clone();
            let is_dir = entry.is_dir;
            let fsize = entry.size;
            let entry_props = (*entry).clone();
            let is_selected = sftp_state.selected_remote.as_deref() == Some(rpath.as_str())
                || sftp_state.selected_remote_set.contains(&rpath);
            let order_c = remote_paths_order.clone();
            let cur_dir_c = cur_remote_dir.clone();

            let drag_items: Vec<(String, String, u64)> = if sftp_state.selected_remote_set.contains(&rpath)
                && sftp_state.selected_remote_set.len() > 1
            {
                sftp_state
                    .remote_entries
                    .iter()
                    .filter(|e| sftp_state.selected_remote_set.contains(&e.path))
                    .map(|e| (e.path.clone(), e.name.clone(), e.size))
                    .collect()
            } else {
                vec![(rpath.clone(), entry.name.clone(), fsize)]
            };
            let drag_payload = DragRemoteFiles {
                items: drag_items,
                hover_hint: Arc::new(Mutex::new(None)),
                bg: theme_c.bg_surface,
                border: theme_c.accent,
                fg: theme_c.text_primary,
            };
            let is_bm_outlined_r = sftp_state.bookmark_outlined_remote.as_deref() == Some(rpath.as_str());
            let rpath_click = rpath.clone();
            let is_cut_remote = sftp_state.clipboard.as_ref().is_some_and(|c| {
                c.is_remote && c.is_cut && c.items.iter().any(|(p, _)| p == &rpath)
            });
            let is_bookmarked_remote = sftp_state.host_id.as_deref().is_some_and(|hid| {
                self.sftp_bookmarks
                    .iter()
                    .any(|b| !b.is_local && b.host_id == hid && b.path == rpath)
            });

            let is_renaming_remote = sftp_state
                .inline_rename_remote
                .as_ref()
                .is_some_and(|(rp, _)| rp == &entry.path);

            let mut row = div()
                .id(("sftp-rrow", idx))
                .flex_shrink_0()
                .when(!is_renaming_remote, |d| d.h(px(26.0)))
                .when(is_renaming_remote, |d| d.min_h(px(26.0)).py(px(2.0)))
                .px(px(10.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .bg(rgb(if is_selected && remote_focused {
                    theme_c.bg_active
                } else {
                    theme_c.bg_canvas
                }))
                .border_1()
                .border_color(rgb(if is_selected || is_bm_outlined_r {
                    theme_c.accent
                } else {
                    theme_c.bg_canvas
                }))
                .hover(move |s| {
                    if is_selected && remote_focused {
                        s
                    } else {
                        s.bg(rgb(theme_c.bg_hover))
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                        cx.stop_propagation();
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.active_pane_is_remote = true;
                        }
                        if ev.click_count >= 2 {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.inline_rename_remote = None;
                                s.last_remote_click = None;
                            }
                            if is_dir {
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    sftp_nav_remote(s, rpath.clone(), cx);
                                }
                                this.sftp_refresh_remote(tab_id, cx);
                            } else {
                                this.sftp_preview_remote_file(tab_id, rpath.clone(), cx);
                            }
                        } else {
                            let was_editing_this_row = this
                                .sftp_state(tab_id)
                                .and_then(|s| s.inline_rename_remote.as_ref())
                                .is_some_and(|(rp, _)| rp == &rpath_sel);
                            let _ = this.close_sftp_transient_inputs(tab_id, cx);
                            if was_editing_this_row {
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    s.last_remote_click = None;
                                }
                                cx.notify();
                                return;
                            }
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.bookmark_outlined_remote = None;
                                s.pending_rename_remote = None;
                                if ev.modifiers.control || ev.modifiers.platform {
                                    if !s.selected_remote_set.remove(&rpath_sel) {
                                        s.selected_remote_set.insert(rpath_sel.clone());
                                    }
                                    s.selected_remote = Some(rpath_sel.clone());
                                    s.last_remote_click = None;
                                } else if ev.modifiers.shift {
                                    if let Some(anchor) = s.selected_remote.clone() {
                                        if let (Some(a), Some(b)) = (
                                            order_c.iter().position(|p| p == &anchor),
                                            order_c.iter().position(|p| p == &rpath_sel),
                                        ) {
                                            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                                            for p in &order_c[lo..=hi] {
                                                s.selected_remote_set.insert(p.clone());
                                            }
                                        }
                                    }
                                    s.selected_remote = Some(rpath_sel.clone());
                                    s.last_remote_click = None;
                                } else if s.selected_remote_set.contains(&rpath_sel)
                                    && s.selected_remote_set.len() > 1
                                {
                                    s.selected_remote = Some(rpath_sel.clone());
                                    s.last_remote_click = None;
                                } else {
                                    let was_sole_selected = s.selected_remote_set.len() == 1
                                        && s.selected_remote_set.contains(&rpath_sel);
                                    let slow_second_click = was_sole_selected
                                        && s.last_remote_click.as_ref().is_some_and(|(rp, t)| {
                                            rp == &rpath_sel
                                                && t.elapsed() >= std::time::Duration::from_millis(450)
                                        });
                                    s.selected_remote_set.clear();
                                    s.selected_remote_set.insert(rpath_sel.clone());
                                    s.selected_remote = Some(rpath_sel.clone());
                                    if slow_second_click {
                                        let cur_name = rpath_sel
                                            .rsplit('/')
                                            .next()
                                            .unwrap_or(&rpath_sel)
                                            .to_string();
                                        s.last_remote_click = None;
                                        s.pending_rename_remote =
                                            Some((rpath_sel.clone(), cur_name));
                                    } else {
                                        s.last_remote_click =
                                            Some((rpath_sel.clone(), std::time::Instant::now()));
                                    }
                                }
                            }
                            cx.notify();
                        }
                    }),
                )
                .on_click(cx.listener(move |this, _ev, window, cx| {
                    let mods = window.modifiers();
                    if mods.control || mods.platform || mods.shift {
                        return;
                    }
                    let mut trigger_rename: Option<(String, String)> = None;
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        if let Some((pending_p, cur_n)) = s.pending_rename_remote.take() {
                            if pending_p == rpath_click {
                                trigger_rename = Some((pending_p, cur_n));
                            }
                        } else if s.selected_remote_set.contains(&rpath_click)
                            && s.selected_remote_set.len() > 1
                        {
                            s.selected_remote_set.clear();
                            s.selected_remote_set.insert(rpath_click.clone());
                            s.selected_remote = Some(rpath_click.clone());
                            cx.notify();
                        }
                    }
                    if let Some((old_p, cur_n)) = trigger_rename {
                        this.open_sftp_rename_modal(tab_id, true, old_p, cur_n, window, cx);
                    }
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                        cx.stop_propagation();
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.active_pane_is_remote = true;
                            if !s.selected_remote_set.contains(&rpath_ctx) {
                                s.selected_remote_set.clear();
                                s.selected_remote_set.insert(rpath_ctx.clone());
                            }
                            s.selected_remote = Some(rpath_ctx.clone());
                        }
                        let term_dir = if is_dir { rpath_ctx.clone() } else { cur_dir_c.clone() };
                        let rel_path = rpath_ctx
                            .strip_prefix(cur_dir_c.trim_end_matches('/'))
                            .unwrap_or(&name_ctx)
                            .trim_start_matches('/')
                            .to_string();

                        // Gather all selected items for batch delete/compress
                        let (del_items, compress_names) = if let Some(s) = this.sftp_state(tab_id) {
                            if s.selected_remote_set.contains(&rpath_ctx) && s.selected_remote_set.len() > 1 {
                                let di: Vec<(String, bool)> = s
                                    .remote_entries
                                    .iter()
                                    .filter(|e| s.selected_remote_set.contains(&e.path))
                                    .map(|e| (e.path.clone(), e.is_dir))
                                    .collect();
                                let cn: Vec<String> = s
                                    .remote_entries
                                    .iter()
                                    .filter(|e| s.selected_remote_set.contains(&e.path))
                                    .map(|e| e.name.clone())
                                    .collect();
                                (di, cn)
                            } else {
                                (vec![(rpath_ctx.clone(), is_dir)], vec![name_ctx.clone()])
                            }
                        } else {
                            (vec![(rpath_ctx.clone(), is_dir)], vec![name_ctx.clone()])
                        };

                        let mut items = vec![
                            ContextMenuItem {
                                label: "打开".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpEnterOrPreview(tab_id, rpath_ctx.clone(), is_dir),
                            },
                        ];
                        if !this.sftp_only && this.is_plugin_enabled("ssh") {
                            items.push(ContextMenuItem {
                                label: "在此处打开终端".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpOpenTerminalAt(tab_id, term_dir),
                            });
                        }
                        items.push(ContextMenuItem {
                            label: "编辑".into(),
                            danger: false,
                            separator_before: false,
                            action: if is_dir {
                                ContextAction::Noop
                            } else {
                                ContextAction::SftpEditRemote(tab_id, rpath_ctx.clone())
                            },
                        });
                        if !is_dir {
                            items.push(ContextMenuItem {
                                label: "下载  (F5)".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpDownload(tab_id, rpath_ctx.clone(), name_ctx.clone()),
                            });
                        }
                        items.push(ContextMenuItem {
                            label: "复制  (Ctrl+C)".into(),
                            danger: false,
                            separator_before: true,
                            action: ContextAction::SftpCopySelected(tab_id, false),
                        });
                        items.push(ContextMenuItem {
                            label: "剪切  (Ctrl+X)".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpCopySelected(tab_id, true),
                        });
                        items.push(ContextMenuItem {
                            label: "粘贴  (Ctrl+V)".into(),
                            danger: false,
                            separator_before: false,
                            action: if has_clipboard {
                                ContextAction::SftpPasteHere(tab_id)
                            } else {
                                ContextAction::Noop
                            },
                        });
                        items.push(ContextMenuItem {
                            label: "重命名  (F2)".into(),
                            danger: false,
                            separator_before: true,
                            action: ContextAction::SftpRenamePrompt {
                                tab_id,
                                is_remote: true,
                                old_path: rpath_ctx.clone(),
                                current_name: name_ctx.clone(),
                            },
                        });
                        items.push(ContextMenuItem {
                            label: "删除  (F8 / DEL)".into(),
                            danger: true,
                            separator_before: false,
                            action: ContextAction::SftpDeleteConfirm(tab_id, true, del_items),
                        });

                        // Archive extract / compress
                        if !is_dir && is_archive_filename(&name_ctx) {
                            items.push(ContextMenuItem {
                                label: "解压到当前目录".into(),
                                danger: false,
                                separator_before: true,
                                action: ContextAction::SftpExtractRemote(tab_id, rpath_ctx.clone(), false),
                            });
                            items.push(ContextMenuItem {
                                label: "解压到同名子目录".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpExtractRemote(tab_id, rpath_ctx.clone(), true),
                            });
                        } else {
                            items.push(ContextMenuItem {
                                label: "压缩为 .tar.gz".into(),
                                danger: false,
                                separator_before: true,
                                action: ContextAction::SftpCompressRemote(tab_id, compress_names),
                            });
                        }

                        items.push(ContextMenuItem {
                            label: "复制相对路径".into(),
                            danger: false,
                            separator_before: true,
                            action: ContextAction::CopyText(rel_path),
                        });
                        items.push(ContextMenuItem {
                            label: "复制路径".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::CopyText(rpath_ctx.clone()),
                        });
                        items.push(ContextMenuItem {
                            label: if is_dir {
                                "收藏此文件夹".into()
                            } else {
                                "收藏此文件".into()
                            },
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpBookmarkDir(tab_id, rpath_ctx.clone(), is_dir),
                        });
                        items.push(ContextMenuItem {
                            label: "属性".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpRemotePropsPrompt(tab_id, entry_props.clone()),
                        });
                        this.show_context_menu(ev.position, items, cx);
                    }),
                );

            if !is_renaming_remote {
                row = row.on_drag(drag_payload, |d, _, _, cx| cx.new(|_| d.clone()));
            }

            // Allow dropping local or remote files directly onto a specific remote folder row (图 11)
            if is_dir {
                let target_folder = rpath_drop.clone();
                let target_folder_mv = rpath_drop.clone();
                let hint_r_up = rpath_drop.clone();
                let hint_r_mv = rpath_drop.clone();
                row = row
                    .drag_over::<DragLocalFiles>(move |s, dragged: &DragLocalFiles, _, _| {
                        if let Ok(mut g) = dragged.hover_hint.lock() {
                            *g = Some(format_drag_action_hint(
                                "上传",
                                &dragged.items[0].1,
                                dragged.items.len(),
                                &hint_r_up,
                            ));
                        }
                        s.bg(rgb(theme_c.bg_active))
                            .border_1()
                            .border_color(rgb(theme_c.accent))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DragLocalFiles, _w, cx| {
                        this.sftp_queue_local_paths_upload(
                            tab_id,
                            target_folder.clone(),
                            dragged.items.clone(),
                            cx,
                        );
                    }))
                    .drag_over::<DragRemoteFiles>(move |s, dragged: &DragRemoteFiles, window, _| {
                        let verb = if window.modifiers().control || window.modifiers().platform {
                            "复制"
                        } else {
                            "移动"
                        };
                        if let Ok(mut g) = dragged.hover_hint.lock() {
                            *g = Some(format_drag_action_hint(
                                verb,
                                &dragged.items[0].1,
                                dragged.items.len(),
                                &hint_r_mv,
                            ));
                        }
                        s.bg(rgb(theme_c.bg_active))
                            .border_1()
                            .border_color(rgb(theme_c.accent))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DragRemoteFiles, window, cx| {
                        let mv: Vec<(String, String)> = dragged
                            .items
                            .iter()
                            .map(|(p, n, _)| (p.clone(), n.clone()))
                            .collect();
                        if window.modifiers().control || window.modifiers().platform {
                            this.sftp_copy_remote_items(tab_id, target_folder_mv.clone(), mv, cx);
                        } else {
                            this.sftp_move_remote_items(tab_id, target_folder_mv.clone(), mv, cx);
                        }
                    }));
            }

            if is_cut_remote {
                row = row.opacity(0.55);
            }

            row = row.child(
                div()
                    .w(relative(w_name))
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .overflow_hidden()
                    .child(icon(
                        if is_dir { ICON_FOLDER_SOLID } else { ICON_FILE },
                        14.0,
                        if is_cut_remote {
                            theme_c.text_muted
                        } else if is_dir {
                            folder_blue
                        } else {
                            theme_c.text_muted
                        },
                    ))
                    .child(
                        if let Some((_, ren_inp)) = sftp_state
                            .inline_rename_remote
                            .as_ref()
                            .filter(|(rp, _)| rp == &entry.path)
                        {
                            let cur_text = ren_inp.read(cx).value().to_string();
                            let rename_w = estimate_inline_rename_width(if cur_text.len() > entry.name.len() {
                                &cur_text
                            } else {
                                &entry.name
                            });
                            div()
                                .w(px(rename_w))
                                .max_w_full()
                                .min_w_0()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_key_down(cx.listener(
                                    move |this, ev: &KeyDownEvent, _w, cx| match ev
                                        .keystroke
                                        .key
                                        .as_str()
                                    {
                                        "enter" => {
                                            cx.stop_propagation();
                                            let _ = this.commit_sftp_inline_rename(
                                                tab_id, true, cx,
                                            );
                                        }
                                        "escape" => {
                                            cx.stop_propagation();
                                            this.cancel_sftp_inline_rename(tab_id, cx);
                                        }
                                        _ => {}
                                    },
                                ))
                                .child(ren_inp.clone())
                        } else {
                            div()
                                .min_w_0()
                                .flex_1()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .child(
                                    div()
                                        .min_w_0()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .text_xs()
                                        .font_weight(if is_dir {
                                            FontWeight::MEDIUM
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(rgb(if is_cut_remote {
                                            theme_c.text_muted
                                        } else {
                                            theme_c.text_primary
                                        }))
                                        .child(entry.name.clone()),
                                )
                                .children(is_bookmarked_remote.then(|| {
                                    div()
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .child(icon(ICON_BOOKMARK, 11.5, theme_c.warning))
                                }))
                        },
                    ),
            );

            if remote_only {
                let ft = resolve_file_type_label(
                    &entry.name,
                    is_dir,
                    locale,
                    &self.settings.sftp.file_type_mappings,
                );
                row = row.child(
                    div()
                        .w(relative(w_type))
                        .min_w_0()
                        .pl(px(4.0))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(11.0))
                        .text_color(rgb(theme_c.text_muted))
                        .child(ft),
                );
            }

            row = row
                .child(
                    div()
                        .w(relative(w_size))
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .flex()
                        .justify_end()
                        .pr(px(8.0))
                        .text_size(px(11.0))
                        .text_color(rgb(theme_c.text_muted))
                        .child(if is_dir { "—".into() } else { format_size(fsize) }),
                )
                .child(
                    div()
                        .w(relative(w_mtime))
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .pl(px(4.0))
                        .text_size(px(11.0))
                        .text_color(rgb(theme_c.text_muted))
                        .child(format_mtime(entry.modified as u64)),
                )
                .child(
                    div()
                        .w(relative(w_perm))
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .flex()
                        .justify_end()
                        .text_size(px(11.0))
                        .text_color(rgb(theme_c.text_muted))
                        .child(format_perms(entry.permissions)),
                );

            remote_rows = remote_rows.child(row);
        }

        let remote_sel_count = sftp_state.selected_remote_set.len();
        let remote_sel_bytes: u64 = sftp_state
            .remote_entries
            .iter()
            .filter(|e| !e.is_dir && sftp_state.selected_remote_set.contains(&e.path))
            .map(|e| e.size)
            .sum();

        let drop_remote_dir = sftp_state.remote_dir.clone();
        let drop_remote_dir_ext = sftp_state.remote_dir.clone();
        let drop_hint_dir = sftp_state.remote_dir.clone();

        let remote_dir_ctx = sftp_state.remote_dir.clone();
        let is_sftp_only_remote = self.sftp_only;
        let has_clip_remote = sftp_state.clipboard.is_some();
        let right_pane = div()
            .id(("sftp-remote-dropzone", tab_id))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(theme_c.bg_canvas))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, _w, cx| {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        if !s.active_pane_is_remote {
                            s.active_pane_is_remote = true;
                            cx.notify();
                        }
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                    cx.stop_propagation();
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.active_pane_is_remote = true;
                    }
                    let mut items = vec![
                        ContextMenuItem {
                            label: "刷新".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpRefreshPane {
                                tab_id,
                                is_remote: true,
                            },
                        },
                        ContextMenuItem {
                            label: "新建文件夹".into(),
                            danger: false,
                            separator_before: true,
                            action: ContextAction::SftpRemoteMkdirOpen(tab_id),
                        },
                        ContextMenuItem {
                            label: "新建文件".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpRemoteNewFileOpen(tab_id),
                        },
                    ];
                    if has_clip_remote {
                        items.push(ContextMenuItem {
                            label: "粘贴到此处".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpPasteHere(tab_id),
                        });
                    }
                    let can_open_ssh_term = !is_sftp_only_remote && this.is_plugin_enabled("ssh");
                    if can_open_ssh_term {
                        items.push(ContextMenuItem {
                            label: "在此处打开终端".into(),
                            danger: false,
                            separator_before: true,
                            action: ContextAction::SftpOpenTerminalAt(
                                tab_id,
                                remote_dir_ctx.clone(),
                            ),
                        });
                    }
                    items.push(ContextMenuItem {
                        label: "复制路径".into(),
                        danger: false,
                        separator_before: !can_open_ssh_term,
                        action: ContextAction::CopyText(remote_dir_ctx.clone()),
                    });
                    items.push(ContextMenuItem {
                        label: "收藏当前文件夹".into(),
                        danger: false,
                        separator_before: true,
                        action: ContextAction::SftpBookmarkDir(
                            tab_id,
                            remote_dir_ctx.clone(),
                            true,
                        ),
                    });
                    this.show_context_menu(ev.position, items, cx);
                }),
            )
            .drag_over::<DragRemoteFiles>(|s, dragged: &DragRemoteFiles, _, _| {
                if let Ok(mut g) = dragged.hover_hint.lock() {
                    *g = None;
                }
                s
            })
            .drag_over::<DragLocalFiles>({
                let hint_up = drop_remote_dir.clone();
                move |s, dragged: &DragLocalFiles, _, _| {
                    if let Ok(mut g) = dragged.hover_hint.lock() {
                        *g = Some(format_drag_action_hint(
                            "上传",
                            &dragged.items[0].1,
                            dragged.items.len(),
                            &hint_up,
                        ));
                    }
                    s.border_2().border_color(rgb(theme_c.accent))
                }
            })
            .on_drop(cx.listener(move |this, dragged: &DragLocalFiles, _w, cx| {
                this.sftp_queue_local_paths_upload(
                    tab_id,
                    drop_remote_dir.clone(),
                    dragged.items.clone(),
                    cx,
                );
            }))
            .drag_over::<ExternalPaths>(move |s, _, _, _| {
                s.border_2().border_color(rgb(theme_c.accent))
            })
            .on_drop(cx.listener(move |this, paths: &ExternalPaths, _w, cx| {
                let items: Vec<PendingTransferItem> = paths
                    .paths()
                    .iter()
                    .filter(|p| p.is_file())
                    .map(|p| {
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "upload.bin".into());
                        let sz = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                        PendingTransferItem {
                            name: name.clone(),
                            src_path: p.display().to_string(),
                            dst_path: join_remote(&drop_remote_dir_ext, &name),
                            total_bytes: sz,
                        }
                    })
                    .collect();
                this.sftp_queue_transfers(
                    tab_id,
                    SftpTransferDirection::Upload,
                    drop_remote_dir_ext.clone(),
                    items,
                    cx,
                );
            }))
            .child(
                div()
                    .h(px(2.0))
                    .w_full()
                    .flex_shrink_0()
                    .bg(if remote_focused {
                        rgba((theme_c.accent << 8) | 0xff)
                    } else {
                        rgba(0x00000000)
                    }),
            )
            .child(remote_nav_bar)
            .child(remote_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(remote_rows)
                    .children(render_v_scrollbar(&sftp_state.remote_scroll, theme))
                    .children(sftp_state.remote_loading.then(|| {
                        render_loading_overlay(
                            ("sftp-remote-spinner", tab_id),
                            format!("正在加载 {} ...", sftp_state.remote_dir),
                            theme,
                        )
                    }))
                    .children(sftp_state.drag_hover_target.as_ref().map(|t| {
                        div()
                            .absolute()
                            .bottom(px(14.0))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .px(px(12.0))
                                    .py(px(5.0))
                                    .rounded(px(99.0))
                                    .bg(rgb(theme_c.bg_surface))
                                    .border_1()
                                    .border_color(rgb(theme_c.accent))
                                    .shadow_md()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme_c.accent))
                                    .child(format!("上传到远程文件夹 {t}")),
                            )
                    })),
            )
            .child(
                div()
                    .h(px(24.0))
                    .px(px(10.0))
                    .bg(rgb(theme_c.bg_sidebar))
                    .border_t_1()
                    .border_color(rgb(theme_c.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.0))
                    .text_color(rgb(theme_c.text_muted))
                    .child(format!(
                        "{remote_dir_count} 个文件夹, {remote_file_count} 个文件 — {}",
                        format_size(remote_total_bytes)
                    ))
                    .child(if remote_sel_count > 0 {
                        format!(
                            "已选择: {remote_sel_count} 个项目 — {}",
                            format_size(remote_sel_bytes)
                        )
                    } else {
                        format!("拖拽文件至此上传到 {drop_hint_dir}")
                    }),
            );


        right_pane
    }
}
