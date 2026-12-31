//! SFTP 本地文件窗格：盘符/WSL 切换、可编辑地址栏、列宽调节、多选拖拽与内联重命名。

use super::*;

impl AirTermisWorkspace {
    pub(super) fn render_sftp_local_pane(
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
        let _ = (locale, active_host_id);
        // ── 2. Build Local Pane (shown when !remote_only) ──
        let local_can_back = sftp_state.local_history_idx > 0;
        let local_can_fwd = sftp_state.local_history_idx + 1 < sftp_state.local_history.len();
        let (l_sort_field, l_sort_asc) = sftp_state.local_sort;

        let mut local_entries: Vec<&LocalFileEntry> = sftp_state
            .local_entries
            .iter()
            .filter(|e| {
                (sftp_state.show_hidden || !e.name.starts_with('.'))
                    && matches_filter(&e.name, &filter_query, filter_cs, filter_re)
            })
            .collect();
        local_entries.sort_by(|a, b| {
            b.is_dir.cmp(&a.is_dir).then_with(|| {
                let ord = match l_sort_field {
                    SftpSortField::Name => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
                    SftpSortField::Size => a.size.cmp(&b.size),
                    SftpSortField::Modified => a.modified.cmp(&b.modified),
                };
                if l_sort_asc { ord } else { ord.reverse() }
            })
        });
        let local_dir_count = local_entries.iter().filter(|e| e.is_dir).count();
        let local_file_count = local_entries.len().saturating_sub(local_dir_count);
        let local_total_bytes: u64 = local_entries.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();

        let format_drive_label = |d: &str| -> String {
            let lower = d.to_ascii_lowercase();
            if let Some(rest) = lower
                .strip_prefix("\\\\wsl.localhost\\")
                .or_else(|| lower.strip_prefix("\\\\wsl$\\"))
            {
                let prefix_len = d.len() - rest.len();
                let distro = d[prefix_len..].split('\\').next().unwrap_or("WSL");
                format!("WSL: {distro}")
            } else {
                d.to_string()
            }
        };
        let local_dir_str = sftp_state.local_dir.to_string_lossy().to_string();
        let cur_drive = {
            let lower = local_dir_str.to_ascii_lowercase();
            if let Some(rest) = lower
                .strip_prefix("\\\\wsl.localhost\\")
                .or_else(|| lower.strip_prefix("\\\\wsl$\\"))
            {
                let prefix_len = local_dir_str.len() - rest.len();
                let distro = local_dir_str[prefix_len..]
                    .split('\\')
                    .next()
                    .unwrap_or("");
                format!("{}{}\\", &local_dir_str[..prefix_len], distro)
            } else {
                local_dir_str.chars().take(3).collect::<String>()
            }
        };
        let cur_drive_label = if cur_drive.is_empty() {
            "C:\\".to_string()
        } else {
            format_drive_label(&cur_drive)
        };
        let drives_list = sftp_state.drives.clone();

        let local_nav_bar = div()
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
                    .id(("sftp-l-back", tab_id))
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
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                if s.local_history_idx > 0 {
                                    s.local_history_idx -= 1;
                                    let target = s.local_history[s.local_history_idx].clone();
                                    s.local_dir = target.clone();
                                    s.selected_local = None;
                                    s.selected_local_set.clear();
                                    s.local_entries = list_local_dir(&target);
                                    let disp = target.display().to_string();
                                    let inp = s.local_path_input.clone();
                                    inp.update(cx, |i, cx| i.set_value(disp, cx));
                                }
                            }
                            cx.notify();
                        }),
                    )
                    .child(icon(
                        ICON_ARROW_LEFT,
                        13.0,
                        if local_can_back { theme_c.text_secondary } else { theme_c.border },
                    )),
            )
            .child(
                div()
                    .id(("sftp-l-fwd", tab_id))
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
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                if s.local_history_idx + 1 < s.local_history.len() {
                                    s.local_history_idx += 1;
                                    let target = s.local_history[s.local_history_idx].clone();
                                    s.local_dir = target.clone();
                                    s.selected_local = None;
                                    s.selected_local_set.clear();
                                    s.local_entries = list_local_dir(&target);
                                    let disp = target.display().to_string();
                                    let inp = s.local_path_input.clone();
                                    inp.update(cx, |i, cx| i.set_value(disp, cx));
                                }
                            }
                            cx.notify();
                        }),
                    )
                    .child(icon(
                        ICON_ARROW_RIGHT,
                        13.0,
                        if local_can_fwd { theme_c.text_secondary } else { theme_c.border },
                    )),
            )
            .child(
                div()
                    .id(("sftp-l-up", tab_id))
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
                            let parent = this
                                .sftp_state(tab_id)
                                .and_then(|s| s.local_dir.parent().map(|p| p.to_path_buf()));
                            if let Some(p) = parent {
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    sftp_nav_local(s, p, cx);
                                }
                                cx.notify();
                            }
                        }),
                    )
                    .child(icon(ICON_ARROW_UP, 13.0, theme_c.text_secondary)),
            )
            .child(
                div()
                    .id(("sftp-l-refresh", tab_id))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .bg(rgb(if sftp_state.local_loading {
                        theme_c.bg_active
                    } else {
                        theme_c.bg_surface
                    }))
                    .tooltip(text_tooltip(
                        if sftp_state.local_loading {
                            "正在刷新本地目录..."
                        } else {
                            "刷新本地目录"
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
                            let _ = this.close_sftp_transient_inputs(tab_id, cx);
                            let target_dir = if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.local_sort = (SftpSortField::Name, true);
                                s.selected_local = None;
                                s.selected_local_set.clear();
                                s.local_loading = true;
                                Some(s.local_dir.clone())
                            } else {
                                None
                            };
                            cx.notify();
                            if let Some(dir) = target_dir {
                                cx.spawn(async move |this, cx| {
                                    let (entries, drives) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let entries = list_local_dir(&dir);
                                            let drives = crate::workspace::detect_local_drives();
                                            (entries, drives)
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                            s.local_entries = entries;
                                            s.drives = drives;
                                            s.local_loading = false;
                                        }
                                        cx.notify();
                                    });
                                })
                                .detach();
                            }
                        }),
                    )
                    .child(airtermis_ui_kit::refresh_icon(
                        ("sftp-l-ref-spin", tab_id),
                        12.5,
                        if sftp_state.local_loading {
                            theme_c.accent
                        } else {
                            theme_c.text_secondary
                        },
                        sftp_state.local_loading,
                    )),
            )
            .children((!drives_list.is_empty()).then(|| {
                let drives_c = drives_list.clone();
                let cur_d = if cur_drive.is_empty() {
                    "C:\\".to_string()
                } else {
                    cur_drive.clone()
                };
                let is_open = self.open_dropdown_id == Some("sftp-drive-dropdown");
                let mut wrap = div().relative().child(
                    div()
                        .id(("sftp-drive-cycle", tab_id))
                        .px(px(7.0))
                        .h(px(26.0))
                        .rounded(px(5.0))
                        .bg(rgb(theme_c.bg_surface))
                        .border_1()
                        .border_color(rgb(if is_open { theme_c.accent } else { theme_c.border }))
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .text_size(px(11.0))
                        .text_color(rgb(theme_c.text_primary))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                cx.stop_propagation();
                                if this.open_dropdown_id == Some("sftp-drive-dropdown") {
                                    this.open_dropdown_id = None;
                                } else {
                                    this.open_dropdown_id = Some("sftp-drive-dropdown");
                                }
                                cx.notify();
                            }),
                        )
                        .child(cur_drive_label.clone())
                        .child(icon(ICON_CHEVRON_DOWN, 11.0, theme_c.text_muted)),
                );
                if is_open {
                    let has_wsl = drives_c.iter().any(|d| d.starts_with("\\\\wsl"));
                    let mut menu = div()
                        .absolute()
                        .top(px(28.0))
                        .left_0()
                        .w(px(if has_wsl { 168.0 } else { 76.0 }))
                        .rounded(px(4.0))
                        .overflow_hidden()
                        .bg(rgb(theme_c.bg_surface))
                        .border_1()
                        .border_color(rgb(theme_c.border))
                        .shadow_md()
                        .occlude()
                        .flex()
                        .flex_col()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
                    for (di, d) in drives_c.into_iter().enumerate() {
                        let sel = d.eq_ignore_ascii_case(&cur_d);
                        let d_label = format_drive_label(&d);
                        let d_pick = d.clone();
                        menu = menu.child(
                            div()
                                .id(("sftp-drive-opt", di))
                                .w_full()
                                .px(px(8.0))
                                .py(px(5.0))
                                .bg(rgb(if sel { theme_c.accent } else { theme_c.bg_surface }))
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(rgb(if sel { 0xffffff } else { theme_c.text_primary }))
                                .cursor_pointer()
                                .hover(move |s| if sel { s } else { s.bg(rgb(theme_c.bg_hover)) })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        this.open_dropdown_id = None;
                                        let p = PathBuf::from(&d_pick);
                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                            s.local_addr_editing = false;
                                            sftp_nav_local(s, p, cx);
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(d_label),
                        );
                    }
                    wrap = wrap.child(gpui::deferred(menu).with_priority(10));
                }
                wrap
            }))
            .child(if sftp_state.local_addr_editing {
                div()
                    .id(("sftp-l-addr-wrap", tab_id))
                    .flex_1()
                    .min_w_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _w, cx| {
                        if ev.keystroke.key == "enter" {
                            this.sftp_navigate_local_input(tab_id, cx);
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.local_addr_editing = false;
                            }
                            cx.notify();
                        } else if ev.keystroke.key == "escape" {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.local_addr_editing = false;
                                let disp = s.local_dir.display().to_string();
                                let inp = s.local_path_input.clone();
                                inp.update(cx, |i, cx| i.set_value(disp, cx));
                            }
                            cx.notify();
                        }
                    }))
                    .child(sftp_state.local_path_input.clone())
            } else {
                let mut segs: Vec<(String, PathBuf)> = Vec::new();
                let mut acc = PathBuf::new();
                for comp in sftp_state.local_dir.components() {
                    match comp {
                        std::path::Component::Prefix(p) => {
                            let s = p.as_os_str().to_string_lossy().into_owned();
                            acc.push(comp.as_os_str());
                            let mut target = acc.clone();
                            target.push(std::path::MAIN_SEPARATOR_STR);
                            segs.push((s, target));
                        }
                        std::path::Component::RootDir => {
                            acc.push(comp.as_os_str());
                            if segs.is_empty() {
                                segs.push(("/".to_string(), acc.clone()));
                            }
                        }
                        std::path::Component::Normal(part) => {
                            acc.push(part);
                            segs.push((part.to_string_lossy().into_owned(), acc.clone()));
                        }
                        _ => {}
                    }
                }
                if segs.is_empty() {
                    let disp = sftp_state.local_dir.display().to_string();
                    segs.push((disp, sftp_state.local_dir.clone()));
                }

                let l_max_x: f32 = sftp_state.local_bc_scroll.max_offset().x.into();
                let l_cur_x: f32 = (-f32::from(sftp_state.local_bc_scroll.offset().x))
                    .clamp(0.0, l_max_x.max(0.0));
                let l_can_left = l_max_x > 1.0 && l_cur_x > 1.0;
                let l_can_right = l_max_x > 1.0 && (l_max_x - l_cur_x) > 1.0;

                let mut bc = div()
                    .id(("sftp-l-addr-bc", tab_id))
                    .size_full()
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .overflow_x_scroll()
                    .track_scroll(&sftp_state.local_bc_scroll)
                    .on_scroll(cx.listener(move |this, ev: &gpui::ScrollEvent, _w, cx| {
                        let d = ev.delta.pixel_delta(px(36.0));
                        let dx: f32 = d.x.into();
                        let dy: f32 = d.y.into();
                        let delta = if dx.abs() > 0.1 { dx } else { dy };
                        if delta.abs() > 0.1 {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                let max_x: f32 = s.local_bc_scroll.max_offset().x.into();
                                if max_x > 0.5 {
                                    let cur_x: f32 = (-f32::from(s.local_bc_scroll.offset().x))
                                        .clamp(0.0, max_x);
                                    let next_x = (cur_x - delta).clamp(0.0, max_x);
                                    s.local_bc_scroll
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
                                s.local_addr_editing = true;
                                s.remote_addr_editing = false;
                                let disp = s.local_dir.display().to_string();
                                let inp = s.local_path_input.clone();
                                inp.update(cx, |i, cx| {
                                    i.set_value(disp, cx);
                                    i.select_all(cx);
                                    i.focus_handle().clone().focus(window, cx);
                                });
                            }
                            cx.notify();
                        }),
                    );

                let sep = std::path::MAIN_SEPARATOR_STR;
                let seg_count = segs.len();
                for (idx, (label, target_path)) in segs.into_iter().enumerate() {
                    if idx > 0 {
                        bc = bc.child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme_c.text_muted))
                                .flex_shrink_0()
                                .child(sep),
                        );
                    }
                    let is_last = idx + 1 == seg_count;
                    bc = bc.child(
                        div()
                            .id(("sftp-l-bc-seg", tab_id * 1000 + idx))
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
                                        sftp_nav_local(s, target_path.clone(), cx);
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(label),
                    );
                }
                div()
                    .id(("sftp-l-addr-shell", tab_id))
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
                    .children(l_can_left.then(|| {
                        div()
                            .id(("sftp-l-bc-left", tab_id))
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
                                        let max_x: f32 = s.local_bc_scroll.max_offset().x.into();
                                        let cur_x: f32 = (-f32::from(s.local_bc_scroll.offset().x))
                                            .clamp(0.0, max_x.max(0.0));
                                        let next_x = (cur_x - 140.0).max(0.0);
                                        s.local_bc_scroll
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
                            .children(l_can_left.then(|| {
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
                            .children(l_can_right.then(|| {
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
                    .children(l_can_right.then(|| {
                        div()
                            .id(("sftp-l-bc-right", tab_id))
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
                                        let max_x: f32 = s.local_bc_scroll.max_offset().x.into();
                                        let cur_x: f32 = (-f32::from(s.local_bc_scroll.offset().x))
                                            .clamp(0.0, max_x.max(0.0));
                                        let next_x = (cur_x + 140.0).min(max_x.max(0.0));
                                        s.local_bc_scroll
                                            .set_offset(gpui::point(px(-next_x), px(0.0)));
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_TRIANGLE_RIGHT, 8.5, theme_c.text_muted))
                    }))
            });

        let lw = sftp_state.local_col_widths;
        let local_header = div()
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
                    .id(("sftp-lh-name", tab_id))
                    .w(relative(lw[0]))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.local_sort = if s.local_sort.0 == SftpSortField::Name {
                                    (SftpSortField::Name, !s.local_sort.1)
                                } else {
                                    (SftpSortField::Name, true)
                                };
                            }
                            cx.notify();
                        }),
                    )
                    .child(format!("名称{}", sort_indicator(l_sort_field, l_sort_asc, SftpSortField::Name))),
            )
            .child(
                div()
                    .id(("sftp-lh-size", tab_id))
                    .w(relative(lw[1]))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .flex()
                    .justify_end()
                    .pr(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.local_sort = if s.local_sort.0 == SftpSortField::Size {
                                    (SftpSortField::Size, !s.local_sort.1)
                                } else {
                                    (SftpSortField::Size, false)
                                };
                            }
                            cx.notify();
                        }),
                    )
                    .child(format!("大小{}", sort_indicator(l_sort_field, l_sort_asc, SftpSortField::Size))),
            )
            .child(
                div()
                    .id(("sftp-lh-mtime", tab_id))
                    .w(relative(lw[2]))
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.local_sort = if s.local_sort.0 == SftpSortField::Modified {
                                    (SftpSortField::Modified, !s.local_sort.1)
                                } else {
                                    (SftpSortField::Modified, false)
                                };
                            }
                            cx.notify();
                        }),
                    )
                    .child(format!("修改时间{}", sort_indicator(l_sort_field, l_sort_asc, SftpSortField::Modified))),
            );

        let local_focused = !sftp_state.active_pane_is_remote;
        let mut local_rows = div()
            .id(("sftp-local-scroll", tab_id))
            .track_scroll(&sftp_state.local_scroll)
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
                        s.active_pane_is_remote = false;
                        s.selected_local = None;
                        s.selected_local_set.clear();
                        s.bookmark_outlined_local = None;
                    }
                    cx.notify();
                }),
            );

        let local_paths_order: Vec<PathBuf> = local_entries.iter().map(|e| e.path.clone()).collect();
        for (idx, entry) in local_entries.iter().enumerate() {
            let path = entry.path.clone();
            let path_sel = path.clone();
            let path_ctx = path.clone();
            let name_ctx = entry.name.clone();
            let is_dir = entry.is_dir;
            let fsize = entry.size;
            let is_selected = sftp_state.selected_local.as_ref() == Some(&path)
                || sftp_state.selected_local_set.contains(&path);
            let order_c = local_paths_order.clone();

            // Build drag payload (multi-selected files & folders if this row is in selection)
            let drag_items: Vec<(PathBuf, String, u64)> = if sftp_state.selected_local_set.contains(&path)
                && sftp_state.selected_local_set.len() > 1
            {
                sftp_state
                    .local_entries
                    .iter()
                    .filter(|e| sftp_state.selected_local_set.contains(&e.path))
                    .map(|e| (e.path.clone(), e.name.clone(), e.size))
                    .collect()
            } else {
                vec![(path.clone(), entry.name.clone(), fsize)]
            };
            let drag_payload = DragLocalFiles {
                items: drag_items,
                hover_hint: Arc::new(Mutex::new(None)),
                bg: theme_c.bg_surface,
                border: theme_c.accent,
                fg: theme_c.text_primary,
            };
            let is_bm_outlined = sftp_state.bookmark_outlined_local.as_ref() == Some(&path);
            let cur_local_dir_ctx = sftp_state.local_dir.clone();
            let has_clip_local = sftp_state.clipboard.is_some();
            let path_drop_l = path.clone();
            let path_click_l = path.clone();
            let path_str_cut = path.to_string_lossy().to_string();
            let is_cut_local = sftp_state.clipboard.as_ref().is_some_and(|c| {
                !c.is_remote && c.is_cut && c.items.iter().any(|(p, _)| p == &path_str_cut)
            });
            let is_bookmarked_local = self
                .sftp_bookmarks
                .iter()
                .any(|b| b.is_local && b.path == path_str_cut);

            let is_renaming_local = sftp_state
                .inline_rename_local
                .as_ref()
                .is_some_and(|(rp, _)| rp == &entry.path);

            let mut row = div()
                .id(("sftp-lrow", idx))
                .flex_shrink_0()
                .when(!is_renaming_local, |d| d.h(px(26.0)))
                .when(is_renaming_local, |d| d.min_h(px(26.0)).py(px(2.0)))
                .px(px(10.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .bg(rgb(if is_selected && local_focused {
                    theme_c.bg_active
                } else {
                    theme_c.bg_canvas
                }))
                .border_1()
                .border_color(rgb(if is_selected || is_bm_outlined {
                    theme_c.accent
                } else {
                    theme_c.bg_canvas
                }))
                .hover(move |s| {
                    if is_selected && local_focused {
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
                            s.active_pane_is_remote = false;
                        }
                        if ev.click_count >= 2 {
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.inline_rename_local = None;
                                s.last_local_click = None;
                            }
                            if is_dir {
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    sftp_nav_local(s, path.clone(), cx);
                                }
                                cx.notify();
                            } else {
                                this.sftp_open_local_file_editor(tab_id, path.clone(), cx);
                            }
                        } else {
                            let was_editing_this_row = this
                                .sftp_state(tab_id)
                                .and_then(|s| s.inline_rename_local.as_ref())
                                .is_some_and(|(rp, _)| rp == &path_sel);
                            let _ = this.close_sftp_transient_inputs(tab_id, cx);
                            if was_editing_this_row {
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    s.last_local_click = None;
                                }
                                cx.notify();
                                return;
                            }
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.bookmark_outlined_local = None;
                                s.pending_rename_local = None;
                                if ev.modifiers.control || ev.modifiers.platform {
                                    if !s.selected_local_set.remove(&path_sel) {
                                        s.selected_local_set.insert(path_sel.clone());
                                    }
                                    s.selected_local = Some(path_sel.clone());
                                    s.last_local_click = None;
                                } else if ev.modifiers.shift {
                                    if let Some(anchor) = s.selected_local.clone() {
                                        if let (Some(a), Some(b)) = (
                                            order_c.iter().position(|p| p == &anchor),
                                            order_c.iter().position(|p| p == &path_sel),
                                        ) {
                                            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                                            for p in &order_c[lo..=hi] {
                                                s.selected_local_set.insert(p.clone());
                                            }
                                        }
                                    }
                                    s.selected_local = Some(path_sel.clone());
                                    s.last_local_click = None;
                                } else if s.selected_local_set.contains(&path_sel)
                                    && s.selected_local_set.len() > 1
                                {
                                    s.selected_local = Some(path_sel.clone());
                                    s.last_local_click = None;
                                } else {
                                    let was_sole_selected = s.selected_local_set.len() == 1
                                        && s.selected_local_set.contains(&path_sel);
                                    let slow_second_click = was_sole_selected
                                        && s.last_local_click.as_ref().is_some_and(|(lp, t)| {
                                            lp == &path_sel
                                                && t.elapsed() >= std::time::Duration::from_millis(450)
                                        });
                                    s.selected_local_set.clear();
                                    s.selected_local_set.insert(path_sel.clone());
                                    s.selected_local = Some(path_sel.clone());
                                    if slow_second_click {
                                        let cur_name = path_sel
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default();
                                        s.last_local_click = None;
                                        s.pending_rename_local =
                                            Some((path_sel.clone(), cur_name));
                                    } else {
                                        s.last_local_click =
                                            Some((path_sel.clone(), std::time::Instant::now()));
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
                        if let Some((pending_p, cur_n)) = s.pending_rename_local.take() {
                            if pending_p == path_click_l {
                                trigger_rename = Some((pending_p.display().to_string(), cur_n));
                            }
                        } else if s.selected_local_set.contains(&path_click_l)
                            && s.selected_local_set.len() > 1
                        {
                            s.selected_local_set.clear();
                            s.selected_local_set.insert(path_click_l.clone());
                            s.selected_local = Some(path_click_l.clone());
                            cx.notify();
                        }
                    }
                    if let Some((old_p, cur_n)) = trigger_rename {
                        this.open_sftp_rename_modal(tab_id, false, old_p, cur_n, window, cx);
                    }
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                        cx.stop_propagation();
                        // Auto-select right-clicked row if not already part of multi-selection
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.active_pane_is_remote = false;
                            if !s.selected_local_set.contains(&path_ctx) {
                                s.selected_local_set.clear();
                                s.selected_local_set.insert(path_ctx.clone());
                            }
                            s.selected_local = Some(path_ctx.clone());
                        }
                        let (upload_batch, del_items) = if let Some(s) = this.sftp_state(tab_id) {
                            if s.selected_local_set.len() > 1 {
                                let ub: Vec<(PathBuf, String, u64)> = s
                                    .local_entries
                                    .iter()
                                    .filter(|e| s.selected_local_set.contains(&e.path))
                                    .map(|e| (e.path.clone(), e.name.clone(), e.size))
                                    .collect();
                                let di: Vec<(String, bool)> = s
                                    .local_entries
                                    .iter()
                                    .filter(|e| s.selected_local_set.contains(&e.path))
                                    .map(|e| (e.path.display().to_string(), e.is_dir))
                                    .collect();
                                (ub, di)
                            } else {
                                (
                                    vec![(path_ctx.clone(), name_ctx.clone(), fsize)],
                                    vec![(path_ctx.display().to_string(), is_dir)],
                                )
                            }
                        } else {
                            (
                                vec![(path_ctx.clone(), name_ctx.clone(), fsize)],
                                vec![(path_ctx.display().to_string(), is_dir)],
                            )
                        };
                        let rel_path = path_ctx
                            .strip_prefix(&cur_local_dir_ctx)
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|_| name_ctx.clone());

                        let mut items = vec![
                            ContextMenuItem {
                                label: "打开".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpOpenLocalItem(tab_id, path_ctx.clone(), is_dir),
                            },
                            ContextMenuItem {
                                label: "上传到远程  (F6)".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpUploadBatch(tab_id, upload_batch),
                            },
                            ContextMenuItem {
                                label: "复制  (Ctrl+C)".into(),
                                danger: false,
                                separator_before: true,
                                action: ContextAction::SftpCopySelected(tab_id, false),
                            },
                            ContextMenuItem {
                                label: "剪切  (Ctrl+X)".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpCopySelected(tab_id, true),
                            },
                            ContextMenuItem {
                                label: "粘贴  (Ctrl+V)".into(),
                                danger: false,
                                separator_before: false,
                                action: if has_clip_local {
                                    ContextAction::SftpPasteHere(tab_id)
                                } else {
                                    ContextAction::Noop
                                },
                            },
                            ContextMenuItem {
                                label: "重命名  (F2)".into(),
                                danger: false,
                                separator_before: true,
                                action: ContextAction::SftpRenamePrompt {
                                    tab_id,
                                    is_remote: false,
                                    old_path: path_ctx.display().to_string(),
                                    current_name: name_ctx.clone(),
                                },
                            },
                            ContextMenuItem {
                                label: "删除  (F8 / DEL)".into(),
                                danger: true,
                                separator_before: false,
                                action: ContextAction::SftpDeleteConfirm(tab_id, false, del_items),
                            },
                            ContextMenuItem {
                                label: "复制相对路径".into(),
                                danger: false,
                                separator_before: true,
                                action: ContextAction::CopyText(rel_path),
                            },
                            ContextMenuItem {
                                label: "复制路径".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::CopyText(path_ctx.display().to_string()),
                            },
                            ContextMenuItem {
                                label: "在资源管理器中显示".into(),
                                danger: false,
                                separator_before: false,
                                action: ContextAction::SftpRevealLocal(path_ctx.clone()),
                            },
                        ];
                        let term_dir = if is_dir {
                            path_ctx.clone()
                        } else {
                            path_ctx
                                .parent()
                                .map(PathBuf::from)
                                .unwrap_or_else(|| path_ctx.clone())
                        };
                        if let Some(sub_item) =
                            this.build_local_terminal_submenu_item(term_dir, false)
                        {
                            items.insert(1, sub_item);
                        }
                        items.push(ContextMenuItem {
                            label: if is_dir {
                                "收藏此文件夹".into()
                            } else {
                                "收藏此文件".into()
                            },
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpBookmarkLocalDir(path_ctx.clone(), is_dir),
                        });
                        this.show_context_menu(ev.position, items, cx);
                    }),
                );

            if !is_renaming_local {
                row = row.on_drag(drag_payload, |d, _, _, cx| cx.new(|_| d.clone()));
            }

            if is_dir {
                let target_l_dir = path_drop_l.clone();
                let target_l_dir_mv = path_drop_l.clone();
                let hint_l_mv = path_drop_l.display().to_string();
                let hint_l_dn = path_drop_l.display().to_string();
                row = row
                    .drag_over::<DragLocalFiles>(move |s, dragged: &DragLocalFiles, window, _| {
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
                                &hint_l_mv,
                            ));
                        }
                        s.bg(rgb(theme_c.bg_active))
                            .border_1()
                            .border_color(rgb(theme_c.accent))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DragLocalFiles, window, cx| {
                        let mv: Vec<(PathBuf, String)> = dragged
                            .items
                            .iter()
                            .map(|(p, n, _)| (p.clone(), n.clone()))
                            .collect();
                        if window.modifiers().control || window.modifiers().platform {
                            this.sftp_copy_local_items(tab_id, target_l_dir_mv.clone(), mv, cx);
                        } else {
                            this.sftp_move_local_items(tab_id, target_l_dir_mv.clone(), mv, cx);
                        }
                    }))
                    .drag_over::<DragRemoteFiles>(move |s, dragged: &DragRemoteFiles, _, _| {
                        if let Ok(mut g) = dragged.hover_hint.lock() {
                            *g = Some(format_drag_action_hint(
                                "下载",
                                &dragged.items[0].1,
                                dragged.items.len(),
                                &hint_l_dn,
                            ));
                        }
                        s.bg(rgb(theme_c.bg_active))
                            .border_1()
                            .border_color(rgb(theme_c.accent))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DragRemoteFiles, _w, cx| {
                        let items: Vec<PendingTransferItem> = dragged
                            .items
                            .iter()
                            .map(|(rpath, name, sz)| PendingTransferItem {
                                name: name.clone(),
                                src_path: rpath.clone(),
                                dst_path: target_l_dir.join(name).display().to_string(),
                                total_bytes: *sz,
                            })
                            .collect();
                        this.sftp_queue_transfers(
                            tab_id,
                            SftpTransferDirection::Download,
                            target_l_dir.display().to_string(),
                            items,
                            cx,
                        );
                    }));
            }

            if is_cut_local {
                row = row.opacity(0.55);
            }

            row = row
                .child(
                    div()
                        .w(relative(lw[0]))
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .overflow_hidden()
                        .child(icon(
                            if is_dir { ICON_FOLDER_SOLID } else { ICON_FILE },
                            14.0,
                            if is_cut_local {
                                theme_c.text_muted
                            } else if is_dir {
                                folder_blue
                            } else {
                                theme_c.text_muted
                            },
                        ))
                        .child(
                            if let Some((_, ren_inp)) = sftp_state
                                .inline_rename_local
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
                                                    tab_id, false, cx,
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
                                            .text_color(rgb(if is_cut_local {
                                                theme_c.text_muted
                                            } else {
                                                theme_c.text_primary
                                            }))
                                            .child(entry.name.clone()),
                                    )
                                    .children(is_bookmarked_local.then(|| {
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .child(icon(ICON_BOOKMARK, 11.5, theme_c.warning))
                                    }))
                            },
                        ),
                )
                .child(
                    div()
                        .w(relative(lw[1]))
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
                        .w(relative(lw[2]))
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(11.0))
                        .text_color(rgb(theme_c.text_muted))
                        .child(format_mtime(entry.modified)),
                );
            local_rows = local_rows.child(row);
        }

        let local_sel_count = sftp_state.selected_local_set.len();
        let local_sel_bytes: u64 = sftp_state
            .local_entries
            .iter()
            .filter(|e| !e.is_dir && sftp_state.selected_local_set.contains(&e.path))
            .map(|e| e.size)
            .sum();

        let local_dir_drop = sftp_state.local_dir.clone();
        let local_dir_label = local_dir_drop.display().to_string();
        let local_dir_ctx = local_dir_drop.clone();
        let local_dir_label_ctx = local_dir_label.clone();
        let has_clip_local = sftp_state.clipboard.is_some();
        let left_pane = div()
            .id(("sftp-local-dropzone", tab_id))
            .flex_1()
            .min_w_0()
            .h_full()
            .border_r_1()
            .border_color(rgb(theme_c.border))
            .flex()
            .flex_col()
            .bg(rgb(theme_c.bg_canvas))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, _w, cx| {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        if s.active_pane_is_remote {
                            s.active_pane_is_remote = false;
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
                        s.active_pane_is_remote = false;
                    }
                    let mut items = vec![
                        ContextMenuItem {
                            label: "刷新".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpRefreshPane {
                                tab_id,
                                is_remote: false,
                            },
                        },
                        ContextMenuItem {
                            label: "新建文件夹".into(),
                            danger: false,
                            separator_before: true,
                            action: ContextAction::SftpLocalMkdirOpen(tab_id),
                        },
                    ];
                    if has_clip_local {
                        items.push(ContextMenuItem {
                            label: "粘贴到此处".into(),
                            danger: false,
                            separator_before: false,
                            action: ContextAction::SftpPasteHere(tab_id),
                        });
                    }
                    let mut added_term_sub = false;
                    if let Some(sub_item) =
                        this.build_local_terminal_submenu_item(local_dir_ctx.clone(), true)
                    {
                        items.push(sub_item);
                        added_term_sub = true;
                    }
                    items.push(ContextMenuItem {
                        label: "复制路径".into(),
                        danger: false,
                        separator_before: !added_term_sub,
                        action: ContextAction::CopyText(local_dir_label_ctx.clone()),
                    });
                    items.push(ContextMenuItem {
                        label: "在文件资源管理器中打开".into(),
                        danger: false,
                        separator_before: false,
                        action: ContextAction::SftpRevealLocal(local_dir_ctx.clone()),
                    });
                    items.push(ContextMenuItem {
                        label: "收藏当前文件夹".into(),
                        danger: false,
                        separator_before: true,
                        action: ContextAction::SftpBookmarkLocalDir(local_dir_ctx.clone(), true),
                    });
                    this.show_context_menu(ev.position, items, cx);
                }),
            )
            .drag_over::<DragLocalFiles>(|s, dragged: &DragLocalFiles, _, _| {
                if let Ok(mut g) = dragged.hover_hint.lock() {
                    *g = None;
                }
                s
            })
            .drag_over::<DragRemoteFiles>({
                let hint_dn = local_dir_label.clone();
                move |s, dragged: &DragRemoteFiles, _, _| {
                    if let Ok(mut g) = dragged.hover_hint.lock() {
                        *g = Some(format_drag_action_hint(
                            "下载",
                            &dragged.items[0].1,
                            dragged.items.len(),
                            &hint_dn,
                        ));
                    }
                    s.border_2().border_color(rgb(theme_c.accent))
                }
            })
            .on_drop(cx.listener(move |this, dragged: &DragRemoteFiles, _w, cx| {
                let items: Vec<PendingTransferItem> = dragged
                    .items
                    .iter()
                    .map(|(rpath, name, sz)| PendingTransferItem {
                        name: name.clone(),
                        src_path: rpath.clone(),
                        dst_path: local_dir_drop.join(name).display().to_string(),
                        total_bytes: *sz,
                    })
                    .collect();
                this.sftp_queue_transfers(
                    tab_id,
                    SftpTransferDirection::Download,
                    local_dir_label.clone(),
                    items,
                    cx,
                );
            }))
            .child(
                div()
                    .h(px(2.0))
                    .w_full()
                    .flex_shrink_0()
                    .bg(if local_focused {
                        rgba((theme_c.accent << 8) | 0xff)
                    } else {
                        rgba(0x00000000)
                    }),
            )
            .child(local_nav_bar)
            .child(local_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(local_rows)
                    .children(render_v_scrollbar(&sftp_state.local_scroll, theme))
                    .children(sftp_state.local_loading.then(|| {
                        render_loading_overlay(
                            ("sftp-local-spinner", tab_id),
                            format!("正在加载 {} ...", sftp_state.local_dir.display()),
                            theme,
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
                        "{local_dir_count} 个文件夹, {local_file_count} 个文件 — {}",
                        format_size(local_total_bytes)
                    ))
                    .child(if local_sel_count > 0 {
                        format!("已选择: {local_sel_count} 个项目 — {}", format_size(local_sel_bytes))
                    } else {
                        String::new()
                    }),
            );


        left_pane
    }
}
