//! SFTP 底部四页签统一管理抽屉（书签、操作日志、同步、传输管理）与居中悬浮传输进度卡片。

use super::*;

impl OxTermisWorkspace {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_sftp_body_and_drawer(
        &self,
        tab_id: usize,
        sftp_state: &SftpState,
        theme: &AppTheme,
        locale: Locale,
        active_host_id: Option<String>,
        can_undo: bool,
        log_badge_count: usize,
        transfer_badge_count: usize,
        top_toolbar: Div,
        left_pane: Option<gpui::Stateful<Div>>,
        right_pane: gpui::Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme_c = *theme;
        let folder_blue = 0x2b8ae2u32;
        let remote_only = sftp_state.remote_only;
        let _ = (locale, folder_blue, remote_only);

        // ── 4. Assemble Main Body + Resizable Split Divider ──
        let cur_ratio = self.sftp_split_ratio;
        let mut panes_row = div().flex_1().min_h_0().w_full().flex().flex_row();
        if let Some(left_pane) = left_pane {
            panes_row = panes_row
                .child(div().w(relative(cur_ratio)).min_w_0().h_full().flex().child(left_pane))
                .child(
                    div()
                        .id(("sftp-split-resizer", tab_id))
                        .w(px(4.0))
                        .h_full()
                        .flex_shrink_0()
                        .bg(rgb(theme_c.border))
                        .cursor_col_resize()
                        .hover(move |s| s.bg(rgb(theme_c.accent)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                                cx.stop_propagation();
                                let x: f32 = ev.position.x.into();
                                this.active_resize = Some(crate::workspace::ActiveResize::SftpSplit {
                                    start_x: x,
                                    start_ratio: cur_ratio,
                                    total_w: 960.0,
                                });
                                cx.notify();
                            }),
                        ),
                )
                .child(div().flex_1().min_w_0().h_full().flex().child(right_pane));
        } else {
            panes_row = panes_row.child(right_pane);
        }

        let mut root = div()
            .id(("sftp-root", tab_id))
            .relative()
            .track_focus(&sftp_state.focus_handle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, _w, cx| {
                    let mut changed = this.close_sftp_transient_inputs(tab_id, cx);
                    if this.open_dropdown_id.is_some() {
                        this.open_dropdown_id = None;
                        changed = true;
                    }
                    if changed {
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                let key = ev.keystroke.key.to_ascii_lowercase();
                let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
                if ctrl && key == "f" {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.search_open = !s.search_open;
                        if s.search_open {
                            s.filter_input.read(cx).focus_handle().clone().focus(window, cx);
                        }
                    }
                    cx.notify();
                } else if ctrl && key == "h" {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.show_hidden = !s.show_hidden;
                    }
                    cx.notify();
                } else if ctrl && key == "c" {
                    this.sftp_copy_selected(tab_id, false, cx);
                } else if ctrl && key == "x" {
                    this.sftp_copy_selected(tab_id, true, cx);
                } else if ctrl && key == "v" {
                    this.sftp_paste(tab_id, cx);
                } else if key == "f5" {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        s.local_entries = list_local_dir(&s.local_dir);
                    }
                    this.sftp_refresh_remote(tab_id, cx);
                } else if key == "f2" {
                    if let Some(s) = this.sftp_state(tab_id) {
                        if let Some(rpath) = s.selected_remote.clone() {
                            let name = rpath.rsplit('/').next().unwrap_or(&rpath).to_string();
                            this.open_sftp_rename_modal(tab_id, true, rpath, name, window, cx);
                        } else if let Some(lpath) = s.selected_local.clone() {
                            let name = lpath
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            this.open_sftp_rename_modal(
                                tab_id,
                                false,
                                lpath.display().to_string(),
                                name,
                                window,
                                cx,
                            );
                        }
                    }
                } else if key == "delete" || key == "f8" {
                    if let Some(s) = this.sftp_state(tab_id) {
                        if !s.selected_remote_set.is_empty() {
                            let items: Vec<(String, bool)> = s
                                .remote_entries
                                .iter()
                                .filter(|e| s.selected_remote_set.contains(&e.path))
                                .map(|e| (e.path.clone(), e.is_dir))
                                .collect();
                            this.sftp_open_delete_confirm(tab_id, true, items, cx);
                        } else if !s.selected_local_set.is_empty() {
                            let items: Vec<(String, bool)> = s
                                .selected_local_set
                                .iter()
                                .map(|p| (p.display().to_string(), p.is_dir()))
                                .collect();
                            this.sftp_open_delete_confirm(tab_id, false, items, cx);
                        }
                    }
                }
            }))
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .bg(rgb(theme_c.bg_canvas))
            .child(top_toolbar)
            .child(panes_row);

        // Unified Dynamic Management Drawer (书签 | 操作日志 | 同步 | 传输)
        if !sftp_state.open_drawer_tabs.is_empty() {
            let active_drawer = sftp_state
                .bottom_drawer
                .filter(|t| sftp_state.open_drawer_tabs.contains(t))
                .unwrap_or(sftp_state.open_drawer_tabs[0]);

            let drawer_body: Div = match active_drawer {
                SftpDrawerTab::Bookmarks => {
                    let host_bms: Vec<SftpBookmark> = active_host_id
                        .as_deref()
                        .map(|hid| {
                            self.sftp_bookmarks
                                .iter()
                                .filter(|b| !b.is_local && b.host_id == hid)
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default();
                    let local_bms: Vec<SftpBookmark> = self
                        .sftp_bookmarks
                        .iter()
                        .filter(|b| b.is_local)
                        .cloned()
                        .collect();
                    let show_local = sftp_state.bookmark_filter_local;

                    let left_nav = div()
                        .w(px(124.0))
                        .flex_shrink_0()
                        .h_full()
                        .py(px(6.0))
                        .px(px(6.0))
                        .border_r_1()
                        .border_color(rgb(theme_c.border))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .id(("sftp-bm-nav-local", tab_id))
                                .px(px(8.0))
                                .py(px(5.0))
                                .rounded(px(5.0))
                                .bg(rgb(if show_local { theme_c.accent } else { theme_c.bg_surface }))
                                .text_xs()
                                .font_weight(if show_local { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                                .text_color(rgb(if show_local { 0xffffff } else { theme_c.text_primary }))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                            s.bookmark_filter_local = true;
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(format!("本地 ({})", local_bms.len())),
                        )
                        .child(
                            div()
                                .id(("sftp-bm-nav-remote", tab_id))
                                .px(px(8.0))
                                .py(px(5.0))
                                .rounded(px(5.0))
                                .bg(rgb(if !show_local { theme_c.accent } else { theme_c.bg_surface }))
                                .text_xs()
                                .font_weight(if !show_local { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                                .text_color(rgb(if !show_local { 0xffffff } else { theme_c.text_primary }))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                            s.bookmark_filter_local = false;
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(format!("远程 ({})", host_bms.len())),
                        );

                    let active_list = if show_local { local_bms } else { host_bms };
                    let mut list_box = div()
                        .id(("sftp-bm-scroll", tab_id))
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p(px(8.0));

                    if active_list.is_empty() {
                        list_box = list_box.child(
                            div()
                                .py(px(12.0))
                                .text_size(px(11.0))
                                .text_color(rgb(theme_c.text_muted))
                                .child(if show_local { "暂无本地收藏书签" } else { "暂无远程收藏书签" }),
                        );
                    } else {
                        let mut pills = div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.0));
                        for (bi, bm) in active_list.into_iter().enumerate() {
                            let p = bm.path.clone();
                            let p_del = bm.path.clone();
                            let disp_path = format_bookmark_path(&bm.path, 36);
                            let is_local_bm = bm.is_local;
                            let is_dir_bm = bm.is_dir;
                            let hid_del = active_host_id.clone();
                            pills = pills.child(
                                div()
                                    .px(px(8.0))
                                    .py(px(4.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme_c.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme_c.border))
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .text_xs()
                                    .child(
                                        div()
                                            .id(("sftp-bm-item-go", bi))
                                            .flex()
                                            .items_center()
                                            .gap(px(5.0))
                                            .cursor_pointer()
                                            .tooltip(text_tooltip(
                                                p.clone(),
                                                theme_c.bg_surface,
                                                theme_c.border,
                                                theme_c.text_primary,
                                            ))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _w, cx| {
                                                    if is_local_bm {
                                                        let pb = PathBuf::from(&p);
                                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                                            s.active_pane_is_remote = false;
                                                            if is_dir_bm && pb.is_dir() {
                                                                s.bookmark_outlined_local = None;
                                                                sftp_nav_local(s, pb, cx);
                                                            } else if let Some(parent) = pb.parent() {
                                                                sftp_nav_local(s, parent.to_path_buf(), cx);
                                                                s.selected_local = None;
                                                                s.selected_local_set.clear();
                                                                s.bookmark_outlined_local = Some(pb);
                                                            }
                                                        }
                                                        cx.notify();
                                                    } else {
                                                        if is_dir_bm {
                                                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                                                s.active_pane_is_remote = true;
                                                                s.bookmark_outlined_remote = None;
                                                                sftp_nav_remote(s, p.clone(), cx);
                                                            }
                                                            this.sftp_refresh_remote(tab_id, cx);
                                                        } else {
                                                            let parent = match p.rfind('/') {
                                                                Some(0) | None => "/".to_string(),
                                                                Some(pos) => p[..pos].to_string(),
                                                            };
                                                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                                                s.active_pane_is_remote = true;
                                                                sftp_nav_remote(s, parent, cx);
                                                                s.selected_remote = None;
                                                                s.selected_remote_set.clear();
                                                                s.bookmark_outlined_remote = Some(p.clone());
                                                            }
                                                            this.sftp_refresh_remote(tab_id, cx);
                                                        }
                                                    }
                                                }),
                                            )
                                            .child(icon(
                                                if is_dir_bm { ICON_FOLDER_SOLID } else { ICON_FILE },
                                                13.0,
                                                if is_dir_bm { folder_blue } else { theme_c.accent },
                                            ))
                                            .child(
                                                div()
                                                    .whitespace_nowrap()
                                                    .text_color(rgb(theme_c.text_primary))
                                                    .child(disp_path),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(("sftp-bm-item-del", bi))
                                            .text_color(rgb(theme_c.text_muted))
                                            .cursor_pointer()
                                            .hover(move |s| s.text_color(rgb(theme_c.danger)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _w, cx| {
                                                    if is_local_bm {
                                                        this.sftp_bookmarks
                                                            .retain(|b| !(b.is_local && b.path == p_del));
                                                    } else if let Some(ref hid) = hid_del {
                                                        this.sftp_bookmarks.retain(|b| {
                                                            !(!b.is_local && b.host_id == *hid && b.path == p_del)
                                                        });
                                                    }
                                                    save_sftp_bookmarks(&this.sftp_bookmarks);
                                                    cx.notify();
                                                }),
                                            )
                                            .child("×"),
                                    ),
                            );
                        }
                        list_box = list_box.child(pills);
                    }

                    let right_col = div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(wrap_v_scroll(
                            list_box,
                            &self.scroll_handle(&format!("sftp:bm:{tab_id}")),
                            true,
                            theme,
                        ))
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(4.0))
                                .border_t_1()
                                .border_color(rgb(theme_c.border))
                                .text_size(px(10.5))
                                .text_color(rgb(theme_c.text_muted))
                                .child("提示：选中相应的文件或文件夹后，右键点击「收藏」即可在此展示。"),
                        );

                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_row()
                        .child(left_nav)
                        .child(right_col)
                }
                SftpDrawerTab::OpLog => {
                    let mut rows = div()
                        .id(("sftp-oplog-scroll", tab_id))
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col();
                    if sftp_state.op_logs.is_empty() {
                        rows = rows.child(
                            div()
                                .px(px(10.0))
                                .py(px(8.0))
                                .text_size(px(11.0))
                                .text_color(rgb(theme_c.text_muted))
                                .child("暂无操作日志"),
                        );
                    } else {
                        for entry in &sftp_state.op_logs {
                            rows = rows.child(
                                div()
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .border_b_1()
                                    .border_color(rgb(theme_c.border))
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(11.0))
                                    .child(
                                        div()
                                            .w(px(68.0))
                                            .flex_shrink_0()
                                            .text_color(rgb(theme_c.text_muted))
                                            .child(entry.timestamp.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(88.0))
                                            .flex_shrink_0()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme_c.text_primary))
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .child(entry.action.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_color(rgb(theme_c.text_secondary))
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .child(entry.command.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(52.0))
                                            .flex_shrink_0()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(if entry.success {
                                                theme_c.success
                                            } else {
                                                theme_c.danger
                                            }))
                                            .child(if entry.success { "成功" } else { "失败" }),
                                    )
                                    .child(
                                        div()
                                            .w(px(56.0))
                                            .flex_shrink_0()
                                            .text_color(rgb(if entry.undoable {
                                                theme_c.accent
                                            } else {
                                                theme_c.text_muted
                                            }))
                                            .child(if entry.undoable { "可撤销" } else { "—" }),
                                    ),
                            );
                        }
                    }
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(5.0))
                                .border_b_1()
                                .border_color(rgb(theme_c.border))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme_c.text_muted))
                                        .child(format!("可撤销步骤: {}", sftp_state.undo_stack.len())),
                                )
                                .child(if can_undo {
                                    div()
                                        .id(("sftp-oplog-undo", tab_id))
                                        .px(px(8.0))
                                        .py(px(3.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme_c.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme_c.border))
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
                                                this.sftp_undo_last(tab_id, cx);
                                            }),
                                        )
                                        .child(icon(ICON_UNDO, 12.0, theme_c.accent))
                                        .child("撤销上一操作")
                                } else {
                                    div()
                                        .id(("sftp-oplog-undo", tab_id))
                                        .px(px(8.0))
                                        .py(px(3.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme_c.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme_c.border))
                                        .opacity(0.42)
                                        .flex()
                                        .items_center()
                                        .gap(px(4.0))
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme_c.text_muted))
                                        .cursor_default()
                                        .child(icon(ICON_UNDO, 12.0, theme_c.text_muted))
                                        .child("撤销上一操作")
                                }),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(4.0))
                                .bg(rgb(theme_c.bg_sidebar))
                                .border_b_1()
                                .border_color(rgb(theme_c.border))
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme_c.text_muted))
                                .child(div().w(px(68.0)).flex_shrink_0().child("时间"))
                                .child(div().w(px(88.0)).flex_shrink_0().child("操作"))
                                .child(div().flex_1().min_w_0().child("命令"))
                                .child(div().w(px(52.0)).flex_shrink_0().child("结果"))
                                .child(div().w(px(56.0)).flex_shrink_0().child("可撤销")),
                        )
                        .child(wrap_v_scroll(
                            rows,
                            &self.scroll_handle(&format!("sftp:oplog:{tab_id}")),
                            true,
                            theme,
                        ))
                }
                SftpDrawerTab::Sync => {
                    let sync_dir_val = sftp_state.sync_direction;
                    let sync_dir_options: [(u8, &'static str); 3] = [
                        (0, "本地 → 远程"),
                        (1, "远程 → 本地"),
                        (2, "双向同步"),
                    ];
                    let sync_dir_label = sync_dir_options
                        .iter()
                        .find(|(k, _)| *k == sync_dir_val)
                        .map(|(_, l)| *l)
                        .unwrap_or("本地 → 远程");
                    let is_sync_dd_open = self.open_dropdown_id == Some("sftp-sync-dir-dropdown");
                    let mut sync_dd_wrap = div().relative().w(px(160.0)).child(
                        div()
                            .id(("sftp-sync-dir-btn", tab_id))
                            .h(px(28.0))
                            .px(px(8.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme_c.bg_canvas))
                            .border_1()
                            .border_color(rgb(if is_sync_dd_open {
                                theme_c.accent
                            } else {
                                theme_c.border
                            }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgb(theme_c.text_primary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    if this.open_dropdown_id == Some("sftp-sync-dir-dropdown") {
                                        this.open_dropdown_id = None;
                                    } else {
                                        this.open_dropdown_id = Some("sftp-sync-dir-dropdown");
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(sync_dir_label)
                            .child(icon(ICON_CHEVRON_DOWN, 11.0, theme_c.text_muted)),
                    );
                    if is_sync_dd_open {
                        let mut menu = div()
                            .absolute()
                            .bottom(px(30.0))
                            .left_0()
                            .w(px(160.0))
                            .rounded(px(5.0))
                            .overflow_hidden()
                            .bg(rgb(theme_c.bg_surface))
                            .border_1()
                            .border_color(rgb(theme_c.border))
                            .shadow_md()
                            .occlude()
                            .flex()
                            .flex_col()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
                        for (val, lbl) in sync_dir_options {
                            let sel = val == sync_dir_val;
                            menu = menu.child(
                                div()
                                    .id(("sftp-sync-dir-opt", val as usize))
                                    .w_full()
                                    .px(px(10.0))
                                    .py(px(6.0))
                                    .bg(rgb(if sel { theme_c.accent } else { theme_c.bg_surface }))
                                    .text_xs()
                                    .text_color(rgb(if sel { 0xffffff } else { theme_c.text_primary }))
                                    .cursor_pointer()
                                    .hover(move |s| if sel { s } else { s.bg(rgb(theme_c.bg_hover)) })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            cx.stop_propagation();
                                            this.open_dropdown_id = None;
                                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                                s.sync_direction = val;
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(lbl),
                            );
                        }
                        sync_dd_wrap = sync_dd_wrap.child(gpui::deferred(menu).with_priority(10));
                    }

                    div()
                        .flex_1()
                        .min_h_0()
                        .p(px(12.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w(px(64.0))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_muted))
                                        .child("本地"),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme_c.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme_c.border))
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_primary))
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .child(sftp_state.local_dir.display().to_string()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w(px(64.0))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_muted))
                                        .child("远程"),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme_c.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme_c.border))
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_primary))
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .child(sftp_state.remote_dir.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w(px(64.0))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_muted))
                                        .child("同步方向"),
                                )
                                .child(sync_dd_wrap)
                                .child(
                                    div()
                                        .w(px(52.0))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_muted))
                                        .child("排除项"),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                        .child(sftp_state.sync_exclude_input.clone()),
                                )
                                .child(
                                    div()
                                        .id(("sftp-sync-start-btn", tab_id))
                                        .px(px(14.0))
                                        .h(px(28.0))
                                        .rounded(px(5.0))
                                        .bg(rgb(theme_c.accent))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xffffff))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                this.sftp_start_sync(tab_id, cx);
                                            }),
                                        )
                                        .child("开始同步"),
                                ),
                        )
                }
                SftpDrawerTab::Transfers => {
                    let mut all_records: Vec<SftpTransferRecord> = Vec::new();
                    if let Some(ref batch) = sftp_state.active_transfer {
                        for it in &batch.items {
                            if matches!(it.status, TransferItemStatus::Pending | TransferItemStatus::Running) {
                                all_records.push(SftpTransferRecord {
                                    direction: batch.direction,
                                    name: it.name.clone(),
                                    done_bytes: it.done_bytes,
                                    total_bytes: it.total_bytes,
                                    status: it.status.clone(),
                                });
                            }
                        }
                    }
                    all_records.extend(sftp_state.transfer_history.iter().cloned());

                    let cnt_all = all_records.len();
                    let cnt_running = all_records
                        .iter()
                        .filter(|r| matches!(r.status, TransferItemStatus::Pending | TransferItemStatus::Running))
                        .count();
                    let cnt_done = all_records
                        .iter()
                        .filter(|r| matches!(r.status, TransferItemStatus::Done))
                        .count();
                    let cnt_failed = all_records
                        .iter()
                        .filter(|r| matches!(r.status, TransferItemStatus::Failed(_)))
                        .count();

                    let cur_filter = sftp_state.transfer_filter;
                    let filtered: Vec<&SftpTransferRecord> = all_records
                        .iter()
                        .filter(|r| match cur_filter {
                            1 => matches!(r.status, TransferItemStatus::Pending | TransferItemStatus::Running),
                            2 => matches!(r.status, TransferItemStatus::Done),
                            3 => matches!(r.status, TransferItemStatus::Failed(_)),
                            _ => true,
                        })
                        .collect();

                    let nav_items: [(u8, &'static str, usize); 4] = [
                        (0, "全部", cnt_all),
                        (1, "正在进行", cnt_running),
                        (2, "已完成", cnt_done),
                        (3, "失败", cnt_failed),
                    ];
                    let mut left_nav = div()
                        .w(px(128.0))
                        .flex_shrink_0()
                        .h_full()
                        .bg(rgb(theme_c.bg_sidebar))
                        .border_r_1()
                        .border_color(rgb(theme_c.border))
                        .p(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(3.0));
                    for (fid, label, cnt) in nav_items {
                        let on = cur_filter == fid;
                        left_nav = left_nav.child(
                            div()
                                .id(("sftp-tr-cat", fid as usize))
                                .px(px(8.0))
                                .py(px(5.0))
                                .rounded(px(4.0))
                                .bg(rgb(if on { theme_c.bg_active } else { theme_c.bg_sidebar }))
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                                .text_color(rgb(if on { theme_c.accent } else { theme_c.text_secondary }))
                                .cursor_pointer()
                                .hover(move |s| if on { s } else { s.bg(rgb(theme_c.bg_hover)) })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                            s.transfer_filter = fid;
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(label)
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(if on { theme_c.accent } else { theme_c.text_muted }))
                                        .child(cnt.to_string()),
                                ),
                        );
                    }

                    let mut right_list = div()
                        .id(("sftp-tr-list", tab_id))
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p(px(8.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0));

                    if let Some(ref batch) = sftp_state.active_transfer {
                        if batch.minimized {
                            right_list = right_list.child(
                                div()
                                    .mb(px(4.0))
                                    .flex()
                                    .justify_end()
                                    .child(
                                        div()
                                            .id(("sftp-tr-restore", tab_id))
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme_c.accent))
                                            .text_size(px(11.0))
                                            .text_color(rgb(0xffffff))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _w, cx| {
                                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                                        if let Some(ref mut b) = s.active_transfer {
                                                            b.minimized = false;
                                                        }
                                                    }
                                                    cx.notify();
                                                }),
                                            )
                                            .child("显示传输进度浮窗"),
                                    ),
                            );
                        }
                    }

                    if filtered.is_empty() {
                        right_list = right_list.child(
                            div()
                                .py(px(12.0))
                                .text_xs()
                                .text_color(rgb(theme_c.text_muted))
                                .child("暂无符合条件的传输记录"),
                        );
                    } else {
                        for rec in filtered {
                            let dot_col = match &rec.status {
                                TransferItemStatus::Done => theme_c.success,
                                TransferItemStatus::Pending | TransferItemStatus::Running => theme_c.accent,
                                TransferItemStatus::Failed(_) => theme_c.danger,
                                TransferItemStatus::Skipped => theme_c.text_muted,
                            };
                            let dir_tag = rec.direction.short_tag();
                            let status_txt = match &rec.status {
                                TransferItemStatus::Pending => "等待中",
                                TransferItemStatus::Running => "传输中",
                                TransferItemStatus::Done => "已完成",
                                TransferItemStatus::Skipped => "已跳过",
                                TransferItemStatus::Failed(_) => "失败",
                            };
                            right_list = right_list.child(
                                div()
                                    .px(px(8.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme_c.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme_c.border))
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_xs()
                                    .child(div().w(px(7.0)).h(px(7.0)).rounded_full().flex_shrink_0().bg(rgb(dot_col)))
                                    .child(
                                        div()
                                            .px(px(4.0))
                                            .py(px(1.0))
                                            .rounded(px(3.0))
                                            .bg(rgb(theme_c.bg_sidebar))
                                            .border_1()
                                            .border_color(rgb(theme_c.border))
                                            .text_size(px(9.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(theme_c.accent))
                                            .flex_shrink_0()
                                            .child(dir_tag),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_color(rgb(theme_c.text_primary))
                                            .child(rec.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .text_size(px(10.5))
                                            .text_color(rgb(theme_c.text_muted))
                                            .child(format!(
                                                "{} / {}",
                                                format_size(rec.done_bytes),
                                                format_size(rec.total_bytes)
                                            )),
                                    )
                                    .child(
                                        div()
                                            .w(px(44.0))
                                            .flex_shrink_0()
                                            .text_size(px(10.5))
                                            .text_color(rgb(dot_col))
                                            .child(status_txt),
                                    ),
                            );
                        }
                    }

                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_row()
                        .child(left_nav)
                        .child(wrap_v_scroll(
                            right_list,
                            &self.scroll_handle(&format!("sftp:tr-list:{tab_id}")),
                            true,
                            theme,
                        ))
                }
            };

            let mut tab_bar_items = div().h_full().flex().items_center().gap(px(4.0));
            for (ti, &dtab) in sftp_state.open_drawer_tabs.iter().enumerate() {
                let on = active_drawer == dtab;
                let label = match dtab {
                    SftpDrawerTab::Bookmarks => "书签管理".to_string(),
                    SftpDrawerTab::OpLog => format!("操作日志 ({log_badge_count})"),
                    SftpDrawerTab::Sync => "同步管理".to_string(),
                    SftpDrawerTab::Transfers => format!("传输管理 ({transfer_badge_count})"),
                };
                tab_bar_items = tab_bar_items.child(
                    div()
                        .id(("sftp-dr-tab", tab_id * 16 + ti))
                        .px(px(8.0))
                        .h_full()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .border_b_2()
                        .border_color(rgb(if on { theme_c.accent } else { theme_c.bg_sidebar }))
                        .text_size(px(11.0))
                        .font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                        .text_color(rgb(if on { theme_c.accent } else { theme_c.text_secondary }))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    s.bottom_drawer = Some(dtab);
                                }
                                cx.notify();
                            }),
                        )
                        .child(label)
                        .child(
                            div()
                                .id(("sftp-dr-tab-x", tab_id * 16 + ti))
                                .w(px(14.0))
                                .h(px(14.0))
                                .rounded(px(3.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.0))
                                .text_color(rgb(theme_c.text_muted))
                                .hover(move |s| s.bg(rgb(theme_c.bg_hover)).text_color(rgb(theme_c.text_primary)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        cx.stop_propagation();
                                        if let Some(s) = this.sftp_state_mut(tab_id) {
                                            s.open_drawer_tabs.retain(|t| *t != dtab);
                                            if s.bottom_drawer == Some(dtab) {
                                                s.bottom_drawer = s.open_drawer_tabs.last().copied();
                                            }
                                            if s.open_drawer_tabs.is_empty() {
                                                s.bottom_drawer = None;
                                            }
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child("×"),
                        ),
                );
            }

            let cur_dh = self.sftp_drawer_height;
            root = root
                .child(
                    div()
                        .id(("sftp-drawer-resizer", tab_id))
                        .h(px(4.0))
                        .w_full()
                        .flex_shrink_0()
                        .bg(rgb(theme_c.border))
                        .cursor_row_resize()
                        .hover(move |s| s.bg(rgb(theme_c.accent)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                                cx.stop_propagation();
                                let y: f32 = ev.position.y.into();
                                this.active_resize = Some(crate::workspace::ActiveResize::SftpDrawer {
                                    start_y: y,
                                    start_h: cur_dh,
                                });
                                cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .h(px(cur_dh))
                        .flex_shrink_0()
                        .w_full()
                        .bg(rgb(theme_c.bg_surface))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .h(px(28.0))
                                .px(px(10.0))
                                .bg(rgb(theme_c.bg_sidebar))
                                .border_b_1()
                                .border_color(rgb(theme_c.border))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(tab_bar_items)
                                .child(
                                    div()
                                        .id(("sftp-drawer-close", tab_id))
                                        .w(px(20.0))
                                        .h(px(20.0))
                                        .rounded(px(4.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                                        .tooltip(text_tooltip(
                                            "关闭底部面板",
                                            theme_c.bg_surface,
                                            theme_c.border,
                                            theme_c.text_primary,
                                        ))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                                    s.open_drawer_tabs.clear();
                                                    s.bottom_drawer = None;
                                                }
                                                cx.notify();
                                            }),
                                        )
                                        .child(icon(ICON_CLOSE, 11.0, theme_c.text_muted)),
                                ),
                        )
                        .child(drawer_body),
                );
        }

        // Optional remote text preview/edit drawer
        if let Some((ref fname, ref content)) = sftp_state.preview_file {
            let is_editing = sftp_state.preview_editing;
            let is_local_preview = sftp_state.preview_is_local;
            let content_for_edit = content.clone();
            let edit_input = sftp_state.preview_edit_input.clone();
            root = root.child(
                div()
                    .h(px(210.0))
                    .flex_shrink_0()
                    .w_full()
                    .bg(rgb(theme_c.bg_surface))
                    .border_t_1()
                    .border_color(rgb(theme_c.border))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(28.0))
                            .px(px(10.0))
                            .bg(rgb(theme_c.bg_sidebar))
                            .border_b_1()
                            .border_color(rgb(theme_c.border))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme_c.accent))
                                    .child(format!(
                                        "{}: {fname}",
                                        if is_local_preview {
                                            "本地文件编辑"
                                        } else if is_editing {
                                            "远程文件编辑"
                                        } else {
                                            "文件预览"
                                        }
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(if is_editing {
                                        div()
                                            .id(("sftp-preview-save", tab_id))
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme_c.accent))
                                            .text_size(px(11.0))
                                            .text_color(rgb(0xffffff))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _w, cx| {
                                                    this.sftp_save_preview_file(tab_id, cx);
                                                }),
                                            )
                                            .child(if is_local_preview {
                                                "保存到本地"
                                            } else {
                                                "保存到远程"
                                            })
                                    } else {
                                        div()
                                            .id(("sftp-preview-edit", tab_id))
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(px(4.0))
                                            .border_1()
                                            .border_color(rgb(theme_c.border))
                                            .text_size(px(11.0))
                                            .text_color(rgb(theme_c.text_secondary))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _w, cx| {
                                                    let c = content_for_edit.clone();
                                                    edit_input.update(cx, |inp, cx| inp.set_value(c, cx));
                                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                                        s.preview_editing = true;
                                                    }
                                                    cx.notify();
                                                }),
                                            )
                                            .child("编辑模式")
                                    })
                                    .child(
                                        div()
                                            .id(("sftp-preview-close", tab_id))
                                            .w(px(20.0))
                                            .h(px(20.0))
                                            .rounded(px(4.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _w, cx| {
                                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                                        s.preview_file = None;
                                                        s.preview_editing = false;
                                                    }
                                                    cx.notify();
                                                }),
                                            )
                                            .child(icon(ICON_CLOSE, 11.0, theme_c.text_muted)),
                                    ),
                            ),
                    )
                    .child(if is_editing {
                        div()
                            .flex_1()
                            .min_h_0()
                            .p(px(8.0))
                            .child(sftp_state.preview_edit_input.clone())
                    } else {
                        wrap_v_scroll(
                            div()
                                .id(("sftp-preview-body", tab_id))
                                .flex_1()
                                .min_h_0()
                                .p(px(10.0))
                                .overflow_y_scroll()
                                .text_size(px(11.0))
                                .text_color(rgb(theme_c.text_secondary))
                                .child(content.clone()),
                            &self.scroll_handle(&format!("sftp:preview:{tab_id}")),
                            true,
                            theme,
                        )
                    }),
            );
        }

        // ── 5. Floating Transfer Progress Panel (图 14) ──
        if let Some(ref batch) = sftp_state.active_transfer {
            if !batch.minimized {
                let total_items = batch.items.len().max(1);
                let done_items = batch
                    .items
                    .iter()
                    .filter(|i| matches!(i.status, TransferItemStatus::Done | TransferItemStatus::Skipped))
                    .count();
                let total_bytes: u64 = batch.items.iter().map(|i| i.total_bytes).sum();
                let done_bytes: u64 = batch.items.iter().map(|i| i.done_bytes.min(i.total_bytes)).sum();
                let overall_pct: f32 = if total_bytes > 0 {
                    (done_bytes as f32 / total_bytes as f32).clamp(0.0, 1.0)
                } else {
                    (done_items as f32 / total_items as f32).clamp(0.0, 1.0)
                };
                let is_paused = batch.paused.load(Ordering::Relaxed);
                let verb = match batch.direction {
                    SftpTransferDirection::Upload => "上传到",
                    SftpTransferDirection::Download => "下载到",
                    SftpTransferDirection::LocalCopy | SftpTransferDirection::RemoteCopy => "复制到",
                    SftpTransferDirection::LocalMove | SftpTransferDirection::RemoteMove => "移动到",
                };

                let mut detail_list = div()
                    .id(("sftp-tr-details", tab_id))
                    .max_h(px(220.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(8.0));
                for item in &batch.items {
                    let ipct = if item.total_bytes > 0 {
                        (item.done_bytes as f32 / item.total_bytes as f32).clamp(0.0, 1.0)
                    } else if matches!(item.status, TransferItemStatus::Done) {
                        1.0
                    } else {
                        0.0
                    };
                    let (badge_txt, badge_col) = match &item.status {
                        TransferItemStatus::Pending => ("等待中", theme_c.text_muted),
                        TransferItemStatus::Running => ("处理中", theme_c.accent),
                        TransferItemStatus::Done => ("已完成", theme_c.success),
                        TransferItemStatus::Skipped => ("已跳过", theme_c.text_muted),
                        TransferItemStatus::Failed(_) => ("失败", theme_c.danger),
                    };
                    detail_list = detail_list.child(
                        div()
                            .p(px(10.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme_c.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme_c.border))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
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
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme_c.text_primary))
                                            .child(item.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.5))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme_c.bg_surface))
                                            .text_size(px(10.0))
                                            .text_color(rgb(badge_col))
                                            .child(badge_txt),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme_c.text_muted))
                                    .child(format!(
                                        "{} / {}",
                                        format_size(item.done_bytes),
                                        format_size(item.total_bytes)
                                    ))
                                    .child(format!("{}%", (ipct * 100.0).round() as u32)),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(4.0))
                                    .rounded_full()
                                    .bg(rgb(theme_c.border))
                                    .overflow_hidden()
                                    .child(div().h_full().w(relative(ipct)).bg(rgb(badge_col))),
                            ),
                    );
                }

                let sha_missing_banner: Option<String> = if self.settings.sftp.verify_upload_sha256
                    && matches!(
                        batch.direction,
                        SftpTransferDirection::Upload | SftpTransferDirection::Download
                    ) {
                    sftp_state.host_id.as_ref().and_then(|hid| {
                        self.sftp_missing_sha_hosts.get(hid).map(|install_cmd| {
                            let hname = self
                                .ssh_hosts
                                .iter()
                                .find(|h| h.id == *hid)
                                .map(|h| h.name.as_str())
                                .unwrap_or("远程主机");
                            format!(
                                "当前已开启传输 SHA-256 验证，{hname} 中未发现 SHA-256 工具，建议安装：{install_cmd}"
                            )
                        })
                    })
                } else {
                    None
                };

                root = root.child(
                    div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| {
                            cx.stop_propagation();
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(420.0))
                                .p(px(14.0))
                                .rounded(px(10.0))
                                .bg(rgb(theme_c.bg_surface))
                                .border_1()
                                .border_color(rgb(theme_c.border))
                                .shadow_lg()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .children(sha_missing_banner.map(|msg| {
                                    div()
                                        .px(px(8.0))
                                        .py(px(5.0))
                                        .rounded(px(5.0))
                                        .bg(rgba((theme_c.danger << 8) | 0x16))
                                        .border_1()
                                        .border_color(rgba((theme_c.danger << 8) | 0x55))
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme_c.danger))
                                        .child(msg)
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_start()
                                        .justify_between()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(theme_c.text_primary))
                                                        .child(format!(
                                                            "已完成 {}%",
                                                            (overall_pct * 100.0).round() as u32
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(rgb(theme_c.text_muted))
                                                        .child(format!(
                                                            "正在将 {} 个项目从 {} {verb} {} · 已完成 {done_items}/{total_items}",
                                                            total_items,
                                                            truncate_ellipsis(&batch.src_summary, 22),
                                                            truncate_ellipsis(&batch.dst_summary, 18),
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .id(("sftp-tr-pause", tab_id))
                                                        .w(px(24.0))
                                                        .h(px(24.0))
                                                        .rounded(px(5.0))
                                                        .border_1()
                                                        .border_color(rgb(theme_c.border))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .tooltip(text_tooltip(
                                                            if is_paused {
                                                                "继续传输"
                                                            } else {
                                                                "暂停传输"
                                                            },
                                                            theme_c.bg_surface,
                                                            theme_c.border,
                                                            theme_c.text_primary,
                                                        ))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, _ev, _w, cx| {
                                                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                                                    if let Some(ref b) = s.active_transfer {
                                                                        let cur = b.paused.load(Ordering::Relaxed);
                                                                        b.paused.store(!cur, Ordering::Relaxed);
                                                                    }
                                                                }
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .child(icon(
                                                            if is_paused { ICON_PLAY } else { ICON_PAUSE },
                                                            12.0,
                                                            theme_c.text_secondary,
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .id(("sftp-tr-cancel", tab_id))
                                                        .w(px(24.0))
                                                        .h(px(24.0))
                                                        .rounded(px(5.0))
                                                        .border_1()
                                                        .border_color(rgb(theme_c.border))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .tooltip(text_tooltip(
                                                            "取消本次传输",
                                                            theme_c.bg_surface,
                                                            theme_c.border,
                                                            theme_c.text_primary,
                                                        ))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, _ev, _w, cx| {
                                                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                                                    if let Some(ref b) = s.active_transfer {
                                                                        b.cancelled.store(true, Ordering::Relaxed);
                                                                    }
                                                                    s.active_transfer = None;
                                                                }
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .child(icon(ICON_CLOSE, 12.0, theme_c.text_secondary)),
                                                )
                                                .child(
                                                    div()
                                                        .id(("sftp-tr-min", tab_id))
                                                        .w(px(24.0))
                                                        .h(px(24.0))
                                                        .rounded(px(5.0))
                                                        .border_1()
                                                        .border_color(rgb(theme_c.border))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .tooltip(text_tooltip(
                                                            "最小化传输窗口",
                                                            theme_c.bg_surface,
                                                            theme_c.border,
                                                            theme_c.text_primary,
                                                        ))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, _ev, _w, cx| {
                                                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                                                    if let Some(ref mut b) = s.active_transfer {
                                                                        b.minimized = true;
                                                                    }
                                                                }
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .child(icon(ICON_MINIMIZE, 12.0, theme_c.text_secondary)),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(6.0))
                                        .rounded_full()
                                        .bg(rgb(theme_c.border))
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .h_full()
                                                .w(relative(overall_pct))
                                                .bg(rgb(theme_c.accent)),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(("sftp-tr-toggle-det", tab_id))
                                        .text_xs()
                                        .text_color(rgb(theme_c.text_secondary))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                                    if let Some(ref mut b) = s.active_transfer {
                                                        b.details_expanded = !b.details_expanded;
                                                    }
                                                }
                                                cx.notify();
                                            }),
                                        )
                                        .child(if batch.details_expanded {
                                            "▾ 详细信息"
                                        } else {
                                            "▸ 详细信息"
                                        }),
                                )
                                .children(batch.details_expanded.then(|| {
                                    wrap_v_scroll(
                                        detail_list,
                                        &self.scroll_handle(&format!("sftp:tr-details:{tab_id}")),
                                        false,
                                        theme,
                                    )
                                })),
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
            .child(root)
    }
}
