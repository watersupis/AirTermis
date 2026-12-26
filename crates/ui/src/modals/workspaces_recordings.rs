//! 工作区布局预设管理与终端会话录制回放弹窗。

use super::*;
use crate::icons::{ICON_PLAY, ICON_TRASH};
use crate::right_sidebar::{SavedWorkspacePreset, list_saved_recordings, save_workspace_presets};
use crate::text_input::TextInput;
use crate::workspace::TabBody;
use gpui::Entity;
use std::fs;

impl HyperShellWorkspace {
    pub(crate) fn render_workspaces_modal(
        &self,
        name_input: &Entity<TextInput>,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let layout_options: &[(&str, &str)] = &[
            ("1col", "1 列"),
            ("2col", "2 列"),
            ("3col", "3 列"),
            ("main_right", "主栏 + 右侧"),
            ("main_bottom", "主栏 + 底部"),
            ("tabs", "标签切换"),
        ];

        let render_layout_diagram = |key: &str, block_color: u32| -> Div {
            let blk = || div().rounded(px(2.0)).bg(rgb(block_color));
            let box_div = div()
                .w(px(44.0))
                .h(px(26.0))
                .p(px(2.0))
                .flex()
                .gap(px(2.0));
            match key {
                "1col" => box_div.child(blk().flex_1().h_full()),
                "2col" => box_div
                    .child(blk().flex_1().h_full())
                    .child(blk().flex_1().h_full()),
                "3col" => box_div
                    .child(blk().flex_1().h_full())
                    .child(blk().flex_1().h_full())
                    .child(blk().flex_1().h_full()),
                "main_right" => box_div
                    .child(blk().w(px(24.0)).h_full())
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(blk().flex_1().w_full())
                            .child(blk().flex_1().w_full()),
                    ),
                "main_bottom" => box_div
                    .flex_col()
                    .child(blk().h(px(13.0)).w_full())
                    .child(
                        div()
                            .flex_1()
                            .w_full()
                            .flex()
                            .gap(px(2.0))
                            .child(blk().flex_1().h_full())
                            .child(blk().flex_1().h_full()),
                    ),
                _ => box_div
                    .flex_col()
                    .child(
                        div()
                            .h(px(5.0))
                            .w_full()
                            .flex()
                            .gap(px(2.0))
                            .child(blk().w(px(12.0)).h_full())
                            .child(blk().w(px(12.0)).h_full()),
                    )
                    .child(blk().flex_1().w_full()),
            }
        };

        let mut rows = div()
            .id("ws-modal-scroll")
            .max_h(px(420.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .overflow_y_scroll();

        if self.saved_workspaces.is_empty() {
            rows = rows.child(
                div()
                    .py(px(24.0))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无已保存的工作区。点击右上角「+ 新建工作区」保存当前终端组合与布局。"),
            );
        } else {
            for (idx, preset) in self.saved_workspaces.iter().enumerate() {
                let p_open = preset.clone();
                let pid_toggle = preset.id.clone();
                let pid_del = preset.id.clone();
                let is_expanded = self.expanded_workspace_ids.contains(&preset.id);

                // Collect terminal labels + subtitles
                let mut term_items: Vec<(String, String, u32)> = Vec::new();
                for sid in &preset.local_shell_ids {
                    if let Some(sh) = self.local_shells.iter().find(|s| &s.id == sid) {
                        term_items.push((sh.label.clone(), sh.program.clone(), theme.accent));
                    } else {
                        term_items.push((sid.clone(), "本地终端".into(), theme.accent));
                    }
                }
                for hid in &preset.host_ids {
                    if let Some(h) = self.ssh_hosts.iter().find(|x| &x.id == hid) {
                        let c = crate::workspace::parse_hex_color(&h.color, theme.success);
                        term_items.push((
                            h.name.clone(),
                            format!("{}@{}:{}", h.username, h.hostname, h.port),
                            c,
                        ));
                    }
                }

                let summary_str = if term_items.is_empty() {
                    "空工作区".to_string()
                } else {
                    term_items
                        .iter()
                        .map(|(n, _, _)| n.as_str())
                        .collect::<Vec<_>>()
                        .join(" · ")
                };
                let term_count = term_items.len();

                let mut card = div()
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(("ws-card-hdr", idx))
                            .px(px(12.0))
                            .py(px(10.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if this.expanded_workspace_ids.contains(&pid_toggle) {
                                        this.expanded_workspace_ids.remove(&pid_toggle);
                                    } else {
                                        this.expanded_workspace_ids.insert(pid_toggle.clone());
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(icon(
                                        if is_expanded {
                                            ICON_CHEVRON_DOWN
                                        } else {
                                            ICON_CHEVRON_RIGHT
                                        },
                                        13.0,
                                        theme.text_muted,
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .min_w_0().whitespace_nowrap().overflow_hidden().text_ellipsis()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(theme.text_primary))
                                                    .child(preset.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .min_w_0().whitespace_nowrap().overflow_hidden().text_ellipsis()
                                                    .text_size(px(11.0))
                                                    .text_color(rgb(theme.text_muted))
                                                    .child(summary_str),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .px(px(7.0))
                                            .py(px(2.0))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme.bg_surface))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .text_size(px(11.0))
                                            .text_color(rgb(theme.text_secondary))
                                            .child(format!("{term_count} 个会话")),
                                    )
                                    .child(
                                        div()
                                            .id(("ws-open", idx))
                                            .px(px(10.0))
                                            .h(px(28.0))
                                            .flex().items_center().gap(px(5.0))
                                            .rounded(px(5.0))
                                            .bg(rgb(theme.bg_active))
                                            .border_1().border_color(rgb(theme.border))
                                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme.accent))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, window, cx| {
                                                    cx.stop_propagation();
                                                    this.launch_workspace_preset(&p_open, window, cx);
                                                }),
                                            )
                                            .child(icon(ICON_PLAY, 11.0, theme.accent))
                                            .child("打开"),
                                    )
                                    .child(
                                        div()
                                            .id(("ws-del", idx))
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .rounded(px(5.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _window, cx| {
                                                    cx.stop_propagation();
                                                    this.saved_workspaces
                                                        .retain(|w| w.id != pid_del);
                                                    save_workspace_presets(&this.saved_workspaces);
                                                    cx.notify();
                                                }),
                                            )
                                            .child(icon(ICON_TRASH, 12.0, theme.danger)),
                                    ),
                            ),
                    );

                if is_expanded {
                    let mut layout_row = div().flex().items_center().gap(px(6.0));
                    for (l_idx, (l_key, l_label)) in layout_options.iter().enumerate() {
                        let selected = preset.layout == *l_key;
                        let pid_lay = preset.id.clone();
                        let l_key_owned = (*l_key).to_string();
                        layout_row = layout_row.child(
                            div()
                                .id(("ws-layout", idx * 16 + l_idx))
                                .flex_1()
                                .py(px(6.0))
                                .px(px(4.0))
                                .rounded(px(6.0))
                                .bg(rgb(if selected {
                                    theme.bg_active
                                } else {
                                    theme.bg_surface
                                }))
                                .border_1()
                                .border_color(rgb(if selected {
                                    theme.accent
                                } else {
                                    theme.border
                                }))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        if let Some(w) = this
                                            .saved_workspaces
                                            .iter_mut()
                                            .find(|w| w.id == pid_lay)
                                        {
                                            w.layout = l_key_owned.clone();
                                            save_workspace_presets(&this.saved_workspaces);
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(render_layout_diagram(
                                    l_key,
                                    if selected {
                                        theme.accent
                                    } else {
                                        theme.text_muted
                                    },
                                ))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(if selected {
                                            theme.accent
                                        } else {
                                            theme.text_secondary
                                        }))
                                        .child(*l_label),
                                ),
                        );
                    }

                    let mut term_grid = div().flex().flex_col().gap(px(6.0));
                    for chunk in term_items.chunks(2) {
                        let mut grid_row = div().flex().items_center().gap(px(6.0));
                        for (t_name, t_sub, t_color) in chunk {
                            grid_row = grid_row.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(10.0))
                                    .py(px(7.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_surface))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .flex_shrink_0()
                                            .bg(rgb(*t_color)),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(theme.text_primary))
                                                    .child(t_name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .text_color(rgb(theme.text_muted))
                                                    .child(t_sub.clone()),
                                            ),
                                    ),
                            );
                        }
                        if chunk.len() == 1 {
                            grid_row = grid_row.child(div().flex_1());
                        }
                        term_grid = term_grid.child(grid_row);
                    }

                    card = card.child(
                        div()
                            .px(px(12.0))
                            .pb(px(12.0))
                            .pt(px(8.0))
                            .border_t_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(layout_row)
                            .child(term_grid),
                    );
                }

                rows = rows.child(card);
            }
        }

        let name_inp = name_input.clone();
        let name_inp_focus = name_input.clone();
        let show_create_bar = self.ws_create_form_open || self.saved_workspaces.is_empty();
        let mut modal = div()
            .w(px(660.0))
            .p(px(20.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("工作区"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_muted))
                                    .child("保存常用终端组合与布局，一次打开。"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("ws-toggle-create")
                                    .px(px(10.0))
                                    .h(px(28.0)).flex().items_center().gap(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_surface))
                                    .border_1().border_color(rgb(theme.border))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, window, cx| {
                                            if this.saved_workspaces.is_empty() {
                                                this.ws_create_form_open = true;
                                            } else {
                                                this.ws_create_form_open = !this.ws_create_form_open;
                                            }
                                            if this.ws_create_form_open {
                                                name_inp_focus.read(cx).focus_handle().clone().focus(window, cx);
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 12.0, theme.accent))
                                    .child("新建工作区"),
                            )
                            .child(
                                div()
                                    .id("ws-modal-close")
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(6.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.modal = crate::workspace::ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_CLOSE, 14.0, theme.text_secondary)),
                            ),
                    ),
            );

        if show_create_bar {
            let mut pick_chips = div().flex().flex_wrap().gap(px(6.0));
            for (idx, sh) in self.local_shells.iter().enumerate() {
                let sid = sh.id.clone();
                let active = self.ws_selected_shells.contains(&sid);
                pick_chips = pick_chips.child(
                    div()
                        .id(("ws-pick-shell", idx))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(99.0))
                        .bg(rgb(if active { theme.accent } else { theme.bg_surface }))
                        .border_1()
                        .border_color(rgb(if active { theme.accent } else { theme.border }))
                        .text_size(px(11.0))
                        .text_color(rgb(if active { 0xffffff } else { theme.text_secondary }))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if !this.ws_selected_shells.remove(&sid) {
                                    this.ws_selected_shells.insert(sid.clone());
                                }
                                cx.notify();
                            }),
                        )
                        .child(sh.label.clone()),
                );
            }
            for (idx, h) in self.ssh_hosts.iter().enumerate() {
                let hid = h.id.clone();
                let active = self.ws_selected_hosts.contains(&hid);
                pick_chips = pick_chips.child(
                    div()
                        .id(("ws-pick-host", idx))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(99.0))
                        .bg(rgb(if active { theme.accent } else { theme.bg_surface }))
                        .border_1()
                        .border_color(rgb(if active { theme.accent } else { theme.border }))
                        .text_size(px(11.0))
                        .text_color(rgb(if active { 0xffffff } else { theme.text_secondary }))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if !this.ws_selected_hosts.remove(&hid) {
                                    this.ws_selected_hosts.insert(hid.clone());
                                }
                                cx.notify();
                            }),
                        )
                        .child(h.name.clone()),
                );
            }

            modal = modal.child(
                div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().flex_1().child(name_input.clone()))
                            .child(
                                div()
                                    .id("ws-save-btn")
                                    .px(px(12.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            let raw = name_inp.read(cx).value().trim().to_string();
                                            let name = if raw.is_empty() {
                                                format!("工作区 {}", this.saved_workspaces.len() + 1)
                                            } else {
                                                raw
                                            };
                                            let mut host_ids: Vec<String> =
                                                this.ws_selected_hosts.iter().cloned().collect();
                                            let mut local_shell_ids: Vec<String> =
                                                this.ws_selected_shells.iter().cloned().collect();
                                            if host_ids.is_empty() && local_shell_ids.is_empty() {
                                                for tab in &this.tabs {
                                                    if let TabBody::Terminal { host_id, .. } = &tab.body {
                                                        if let Some(hid) = host_id {
                                                            host_ids.push(hid.clone());
                                                        } else if let Some(sh) = this
                                                            .local_shells
                                                            .iter()
                                                            .find(|s| s.label == tab.title.as_ref())
                                                        {
                                                            local_shell_ids.push(sh.id.clone());
                                                        }
                                                    }
                                                }
                                            }
                                            if host_ids.is_empty() && local_shell_ids.is_empty() {
                                                this.push_toast(
                                                    crate::toast::ToastLevel::Warning,
                                                    "请选择终端",
                                                    "当前无活动终端，请先在下方点选要加入工作区的终端或主机",
                                                    cx,
                                                );
                                                return;
                                            }
                                            let new_id = uuid::Uuid::new_v4().to_string();
                                            let total = host_ids.len() + local_shell_ids.len();
                                            let layout = if total >= 3 {
                                                "3col"
                                            } else if total == 2 {
                                                "2col"
                                            } else {
                                                "1col"
                                            }
                                            .to_string();
                                            this.saved_workspaces.push(SavedWorkspacePreset {
                                                id: new_id.clone(),
                                                name: name.clone(),
                                                host_ids,
                                                local_shell_ids,
                                                layout,
                                            });
                                            this.expanded_workspace_ids.insert(new_id);
                                            this.ws_selected_hosts.clear();
                                            this.ws_selected_shells.clear();
                                            this.ws_create_form_open = false;
                                            save_workspace_presets(&this.saved_workspaces);
                                            name_inp.update(cx, |i, cx| i.set_value("", cx));
                                            this.status_message = format!("已保存工作区: {name}").into();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "工作区已创建",
                                                format!("已保存工作区「{name}」"),
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child(if self.ws_selected_hosts.is_empty() && self.ws_selected_shells.is_empty() {
                                        "保存当前会话"
                                    } else {
                                        "创建工作区"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child("或点击勾选要包含的本地终端 / SSH 主机："),
                            )
                            .child(pick_chips),
                    ),
            );
        }

        modal.child(wrap_v_scroll(
            rows,
            &self.scroll_handle("modal:workspaces"),
            false,
            theme,
        ))
    }

    pub(crate) fn render_recordings_modal(
        &self,
        preview: &Option<(String, String)>,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let items = list_saved_recordings();
        let mut rows = div()
            .id("rec-modal-scroll")
            .max_h(px(260.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .overflow_y_scroll();

        if items.is_empty() {
            rows = rows.child(
                div()
                    .py(px(20.0))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无录制或文本记录。在终端右上角点击「开始文本记录」或「录制」后将保存在此处。"),
            );
        } else {
            for (idx, item) in items.iter().enumerate() {
                let path_read = item.path.clone();
                let name_read = item.name.clone();
                let path_del = item.path.clone();
                rows = rows.child(
                    div()
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .bg(rgb(theme.bg_canvas))
                        .border_1()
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
                                        .px(px(6.0))
                                        .py(px(2.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_active))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.accent))
                                        .child(item.kind),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.text_primary))
                                        .child(item.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(theme.text_muted))
                                        .child(format!("{} B", item.size_bytes)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .id(("rec-view", idx))
                                        .px(px(8.0))
                                        .py(px(3.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_surface))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .text_xs()
                                        .text_color(rgb(theme.text_secondary))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _window, cx| {
                                                let text = fs::read_to_string(&path_read)
                                                    .unwrap_or_else(|e| format!("读取失败: {e}"));
                                                let snippet: String =
                                                    text.chars().take(4000).collect();
                                                this.modal = crate::workspace::ActiveModal::Recordings(
                                                    Some((name_read.clone(), snippet)),
                                                );
                                                cx.notify();
                                            }),
                                        )
                                        .child("查看"),
                                )
                                .child(
                                    div()
                                        .id(("rec-del", idx))
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .rounded(px(4.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _window, cx| {
                                                let _ = fs::remove_file(&path_del);
                                                this.modal =
                                                    crate::workspace::ActiveModal::Recordings(None);
                                                cx.notify();
                                            }),
                                        )
                                        .child(icon(ICON_TRASH, 12.0, theme.danger)),
                                ),
                        ),
                );
            }
        }

        let mut modal = div()
            .w(px(600.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("浏览录制与文本记录"),
                    )
                    .child(
                        div()
                            .id("rec-modal-close")
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = crate::workspace::ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            )
            .child(wrap_v_scroll(
                rows,
                &self.scroll_handle("modal:recordings"),
                false,
                theme,
            ));

        if let Some((fname, content)) = preview {
            modal = modal.child(wrap_v_scroll(
                div()
                    .id("rec-preview-scroll")
                    .max_h(px(200.0))
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.accent))
                            .child(format!("预览: {fname}")),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_secondary))
                            .child(content.clone()),
                    ),
                &self.scroll_handle("modal:rec-preview"),
                false,
                theme,
            ));
        }

        modal
    }
}
