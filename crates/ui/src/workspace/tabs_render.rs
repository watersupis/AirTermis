//! 页签栏平移渲染、终端浮动工具栏与递归分屏容器渲染。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn build_tab_context_items(&self, tab_id: usize) -> Vec<ContextMenuItem> {
        let mut items = vec![
            ContextMenuItem {
                label: "关闭标签页   Ctrl+W".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseTab(tab_id),
            },
            ContextMenuItem {
                label: "关闭其他标签页".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseOtherTabs(tab_id),
            },
            ContextMenuItem {
                label: "关闭右侧标签页".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseTabsRight(tab_id),
            },
            ContextMenuItem {
                label: "向右拆分".into(),
                danger: false,
                separator_before: true,
                action: ContextAction::SplitTabRight(tab_id),
            },
            ContextMenuItem {
                label: "向下拆分".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::SplitTabDown(tab_id),
            },
        ];
        if self.panes.len() > 1 {
            items.insert(3, ContextMenuItem {
                label: "关闭其他窗格标签页".into(),
                danger: false,
                separator_before: false,
                action: ContextAction::CloseOtherPaneTabs(tab_id),
            });
            let cur_pane = self.pane_for_tab(tab_id);
            let mut first_move = true;
            for (idx, p) in self.panes.iter().enumerate() {
                if Some(p.id) != cur_pane {
                    items.push(ContextMenuItem {
                        label: format!("移动到窗格 {}", idx + 1),
                        danger: false,
                        separator_before: first_move,
                        action: ContextAction::MoveTabToPane(tab_id, p.id),
                    });
                    first_move = false;
                }
            }
        }
        if self
            .tabs
            .iter()
            .any(|t| t.id == tab_id && matches!(t.body, TabBody::Sftp(_)))
        {
            if self.sftp_only {
                items.push(ContextMenuItem {
                    label: "移回 AirTermis 主窗口".into(),
                    danger: false,
                    separator_before: true,
                    action: ContextAction::DockSftpTabToMain(tab_id),
                });
            } else {
                items.push(ContextMenuItem {
                    label: "拆出到独立 SFTP 窗口".into(),
                    danger: false,
                    separator_before: true,
                    action: ContextAction::DetachSftpTabToStandalone(tab_id),
                });
            }
        }
        items
    }

    pub(super) fn tab_scroll_for_pane(&self, pane_id: usize) -> gpui::ScrollHandle {
        if self.panes.len() == 1 {
            self.tab_bar_scroll.clone()
        } else {
            self.scroll_handle(&format!("pane-tabs:{pane_id}"))
        }
    }

    pub(super) fn render_tab_bar(
        &self,
        pane_id: usize,
        theme: &airtermis_core::AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(pane) = self.panes.iter().find(|pane| pane.id == pane_id) else {
            return div();
        };
        let tab_ids = &pane.tab_ids;
        let active_tab_id = pane.active_tab_id;
        let scroll = self.tab_scroll_for_pane(pane_id);
        let layout = (
            self.sidebar_open,
            self.sidebar_width.to_bits(),
            !matches!(self.right_sidebar, RightSidebarMode::None),
            self.right_sidebar_width.to_bits(),
            active_tab_id,
            tab_ids.clone(),
            self.tab_bar_viewport_width,
            self.panes.len(),
        );
        let changed = self.pane_tab_layouts.borrow().get(&pane_id) != Some(&layout);
        if changed {
            self.pane_tab_layouts.borrow_mut().insert(pane_id, layout);
            if let Some(index) = tab_ids.iter().position(|id| Some(*id) == active_tab_id) {
                scroll.scroll_to_item(index);
                cx.spawn(async move |this, cx| {
                    for delay in [16, 48, 96] {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(delay))
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            if let Some(pane) = this.panes.iter().find(|pane| pane.id == pane_id) {
                                if pane.active_tab_id == active_tab_id {
                                    if let Some(index) = pane
                                        .tab_ids
                                        .iter()
                                        .position(|id| Some(*id) == active_tab_id)
                                    {
                                        this.tab_scroll_for_pane(pane_id).scroll_to_item(index);
                                    }
                                }
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
        }
        // ── 3. Sleek Tab Bar (38px, VS Code-style horizontal pan with < >) ──
        let tab_max_x: f32 = scroll.max_offset().x.into();
        let tab_cur_x: f32 = (-f32::from(scroll.offset().x)).clamp(0.0, tab_max_x.max(0.0));
        let can_scroll_tabs_left = tab_max_x > 8.0 && tab_cur_x > 2.0;
        let can_scroll_tabs_right = tab_max_x > 8.0 && (tab_max_x - tab_cur_x) > 2.0;
        let is_light_theme = theme.variant == ThemeVariant::Light;
        let tabbar_track_bg = if is_light_theme {
            theme.bg_hover
        } else {
            theme.bg_sidebar
        };

        let mut tabs_strip = div()
            .id(("main-tabs-strip", pane_id))
            .size_full()
            .flex()
            .items_end()
            .gap(px(5.0))
            .pl(px(6.0))
            .pr(px(6.0))
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .on_scroll(cx.listener(move |this, ev: &gpui::ScrollEvent, _w, cx| {
                let d = ev.delta.pixel_delta(px(40.0));
                let dx: f32 = d.x.into();
                let dy: f32 = d.y.into();
                let delta = if dx.abs() > 0.1 { dx } else { dy };
                if delta.abs() > 0.1 {
                    let max_x: f32 = this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                    if max_x > 0.5 {
                        let cur_x: f32 = (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x))
                            .clamp(0.0, max_x);
                        let next_x = (cur_x - delta).clamp(0.0, max_x);
                        this.tab_scroll_for_pane(pane_id)
                            .set_offset(gpui::point(px(-next_x), px(0.0)));
                        cx.notify();
                    }
                }
            }));

        for tab in tab_ids
            .iter()
            .filter_map(|id| self.tabs.iter().find(|tab| tab.id == *id))
        {
            let tab_id = tab.id;
            let is_active = active_tab_id == Some(tab_id);
            let is_split = self.split_tab_id == Some(tab_id);
            let tab_accent = tab.accent_override.unwrap_or(theme.accent);
            let is_terminal_tab = matches!(tab.body, TabBody::Terminal { .. });
            let active_term_palette = self.active_terminal_palette();
            let active_page_bg = if is_terminal_tab {
                active_term_palette.background.to_u32()
            } else {
                theme.bg_canvas
            };
            let active_text_color = if is_terminal_tab {
                tab.accent_override
                    .unwrap_or_else(|| active_term_palette.foreground.to_u32())
            } else {
                tab.accent_override.unwrap_or(theme.text_primary)
            };
            let active_close_color = if is_terminal_tab {
                active_term_palette.foreground.to_u32()
            } else {
                theme.text_muted
            };
            let icon_color = if is_active {
                tab_accent
            } else {
                theme.text_muted
            };
            let inactive_tab_bg = if is_split {
                theme.bg_active
            } else if is_light_theme {
                theme.bg_sidebar
            } else {
                theme.bg_surface
            };
            let is_sftp_tab = matches!(tab.body, TabBody::Sftp(_));
            let drag_title = tab.title.clone();
            let drag_sftp_only = self.sftp_only;
            let drag_bg = theme.bg_surface;
            let drag_border = theme.accent;
            let drag_fg = theme.text_primary;
            let mut tab_el = div()
                .id(("tab", tab_id))
                .relative()
                .overflow_hidden()
                .flex_shrink_0()
                .h(if is_active { px(34.0) } else { px(33.0) })
                .mb(if is_active { px(0.0) } else { px(1.0) })
                .px(px(12.0))
                .rounded_t(px(6.0))
                .flex()
                .items_center()
                .gap(px(7.0))
                .cursor_pointer()
                .bg(if is_active {
                    rgb(active_page_bg)
                } else {
                    rgb(inactive_tab_bg)
                })
                .border_t_1()
                .border_l_1()
                .border_r_1()
                .border_color(if is_active {
                    rgb(theme.border)
                } else {
                    rgb(theme.border)
                })
                .hover(move |s| {
                    if is_active {
                        s
                    } else {
                        s.bg(rgb(theme.bg_active))
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev: &MouseDownEvent, window, cx| {
                        this.select_tab(tab_id, window, cx);
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                        cx.stop_propagation();
                        let items = this.build_tab_context_items(tab_id);
                        this.show_tab_context_menu(ev.position, tab_id, items, cx);
                    }),
                )
                .children(is_active.then(|| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(rgb(tab_accent))
                }))
                .child(icon(tab.icon_path, 13.0, icon_color))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_xs()
                        .font_weight(if is_active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_active {
                            rgb(active_text_color)
                        } else {
                            rgb(theme.text_secondary)
                        })
                        .child(tab.title.clone()),
                )
                .child(
                    div()
                        .id(("close-tab", tab_id))
                        .flex_shrink_0()
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.close_tab(tab_id, window, cx);
                            }),
                        )
                        .child(icon(
                            ICON_CLOSE,
                            11.0,
                            if is_active {
                                active_close_color
                            } else {
                                theme.text_muted
                            },
                        )),
                );
            if is_sftp_tab {
                tab_el = tab_el.on_drag(
                    DragSftpTab {
                        tab_id,
                        title: drag_title.to_string(),
                        sftp_only: drag_sftp_only,
                        hover_hint: std::sync::Arc::new(std::sync::Mutex::new(None)),
                        bg: drag_bg,
                        border: drag_border,
                        fg: drag_fg,
                    },
                    |drag, _offset, _w, cx| cx.new(|_| drag.clone()),
                );
            }
            tabs_strip = tabs_strip.child(tab_el);
        }

        tabs_strip = tabs_strip.child(
            div()
                .flex_shrink_0()
                .h(px(34.0))
                .flex()
                .items_center()
                .child(
                    div()
                        .id(("new-tab-btn", pane_id))
                        .w(px(24.0))
                        .h(px(24.0))
                        .rounded(px(5.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            if self.sftp_only {
                                "新建 SFTP 标签页 (选择主机)"
                            } else {
                                "新建标签页 (本地终端 / SSH 主机)"
                            },
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .hover(move |s| s.bg(rgb(theme.bg_active)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                cx.stop_propagation();
                                this.active_pane_id = pane_id;
                                this.active_tab_id = this
                                    .panes
                                    .iter()
                                    .find(|pane| pane.id == pane_id)
                                    .and_then(|pane| pane.active_tab_id);
                                let mut items = Vec::new();
                                if !this.sftp_only {
                                    for sh in &this.local_shells {
                                        if !this.settings.hidden_local_shells.contains(&sh.id) {
                                            items.push(ContextMenuItem {
                                                label: format!(">_  {}", sh.label),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenLocalShell(
                                                    sh.id.clone(),
                                                    false,
                                                ),
                                            });
                                        }
                                    }
                                }
                                for (i, host) in this.ssh_hosts.iter().enumerate() {
                                    items.push(ContextMenuItem {
                                        label: format!("●  {}", host.name),
                                        danger: false,
                                        separator_before: i == 0 && !items.is_empty(),
                                        action: if this.sftp_only {
                                            ContextAction::OpenSftpHost(host.id.clone())
                                        } else {
                                            ContextAction::OpenSshHost(host.id.clone())
                                        },
                                    });
                                }
                                this.show_context_menu(ev.position, items, cx);
                            }),
                        )
                        .child(icon(ICON_PLUS, 13.0, theme.text_secondary)),
                ),
        );

        let is_qcmd_open = matches!(self.right_sidebar, RightSidebarMode::QuickCommands);
        let mut tab_bar = div()
            .relative()
            .h(px(38.0))
            .w_full()
            .flex_shrink_0()
            .overflow_hidden()
            .flex()
            .items_end()
            .bg(rgb(tabbar_track_bg))
            .child(
                // Continuous 1px bottom line behind tabs; the active tab sits at bottom=0 and seamlessly covers it.
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(1.0))
                    .bg(rgb(theme.border)),
            )
            .children(can_scroll_tabs_left.then(|| {
                div()
                    .id(("tabbar-scroll-left", pane_id))
                    .flex_shrink_0()
                    .w(px(20.0))
                    .h(px(34.0))
                    .mb(px(1.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "向左平移页签",
                        theme.bg_surface,
                        theme.border,
                        theme.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme.bg_active)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            let max_x: f32 =
                                this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                            let cur_x: f32 =
                                (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x))
                                    .clamp(0.0, max_x.max(0.0));
                            let next_x = (cur_x - 200.0).max(0.0);
                            this.tab_scroll_for_pane(pane_id)
                                .set_offset(gpui::point(px(-next_x), px(0.0)));
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_TRIANGLE_LEFT, 9.5, theme.text_muted))
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(34.0))
                    .overflow_hidden()
                    .child(tabs_strip),
            )
            .children(can_scroll_tabs_right.then(|| {
                div()
                    .id(("tabbar-scroll-right", pane_id))
                    .flex_shrink_0()
                    .w(px(20.0))
                    .h(px(34.0))
                    .mb(px(1.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        "向右平移页签",
                        theme.bg_surface,
                        theme.border,
                        theme.text_primary,
                    ))
                    .hover(move |s| s.bg(rgb(theme.bg_active)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            let max_x: f32 =
                                this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                            let cur_x: f32 =
                                (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x))
                                    .clamp(0.0, max_x.max(0.0));
                            let next_x = (cur_x + 200.0).min(max_x.max(0.0));
                            this.tab_scroll_for_pane(pane_id)
                                .set_offset(gpui::point(px(-next_x), px(0.0)));
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_TRIANGLE_RIGHT, 9.5, theme.text_muted))
            }));

        if !self.sftp_only && self.split_root.top_right_pane() == pane_id {
            tab_bar = tab_bar.child(
                div()
                    .flex_shrink_0()
                    .h(px(34.0))
                    .mb(px(1.0))
                    .bg(rgb(tabbar_track_bg))
                    .border_l_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .pl(px(8.0))
                    .pr(px(10.0))
                    .child(
                        div()
                            .id(("tabbar-recordings", pane_id))
                            .w(px(26.0))
                            .h(px(26.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "浏览录制",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.modal = ActiveModal::Recordings(None);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_FOLDER, 14.0, theme.text_muted)),
                    )
                    .children(
                        self.slot_contributions(PluginSlot::TabBarAction)
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (plg, contrib))| {
                                let icon_path = Self::plugin_icon_asset(contrib.icon.as_deref());
                                let tip = contrib
                                    .tooltip
                                    .clone()
                                    .unwrap_or_else(|| contrib.label.clone());
                                let is_active_btn = match contrib.id.as_str() {
                                    "tabbar.broadcast" => self.broadcast_enabled,
                                    "tabbar.quick_commands" => is_qcmd_open,
                                    _ => false,
                                };
                                let pid = plg.id.clone();
                                let cid = contrib.id.clone();
                                div()
                                    .id((
                                        gpui::ElementId::from(("tabbar-plg-act", pane_id)),
                                        idx.to_string(),
                                    ))
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        tip,
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .bg(if is_active_btn {
                                        rgb(theme.bg_active)
                                    } else {
                                        rgb(tabbar_track_bg)
                                    })
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            match cid.as_str() {
                                                "tabbar.broadcast" => this.toggle_broadcast(cx),
                                                "tabbar.quick_commands" => {
                                                    this.toggle_quick_commands(cx);
                                                }
                                                _ => {
                                                    this.invoke_plugin_contribution(
                                                        &pid,
                                                        &cid,
                                                        this.selected_host_id.clone(),
                                                        cx,
                                                    );
                                                }
                                            }
                                        }),
                                    )
                                    .child(icon(
                                        icon_path,
                                        14.0,
                                        if is_active_btn {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    ))
                            }),
                    ),
            );
        }

        tab_bar
    }

    pub(super) fn render_terminal_toolbar(
        &self,
        tab_id: usize,
        theme: &airtermis_core::AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(tab) = self.tabs.iter().find(|tab| tab.id == tab_id) else {
            return div();
        };
        let TabBody::Terminal { view, host_id, .. } = &tab.body else {
            return div();
        };
        let is_logging = view.read(cx).is_logging_transcript();
        let is_recording = view.read(cx).is_recording();
        let ssh_host_id = host_id.clone();
        // Electron-style floating 6-button toolbar in top-right of terminal
        let mut float_bar = div()
            .absolute()
            .top(px(8.0))
            .right(px(12.0))
            .px(px(6.0))
            .py(px(4.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_sm()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .id(("term-float-transcript", tab_id))
                    .w(px(26.0))
                    .h(px(24.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(text_tooltip(
                        if is_logging {
                            "停止文本记录"
                        } else {
                            "开始文本记录"
                        },
                        theme.bg_surface,
                        theme.border,
                        theme.text_primary,
                    ))
                    .bg(if is_logging {
                        rgb(theme.bg_active)
                    } else {
                        rgb(theme.bg_surface)
                    })
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            this.select_tab(tab_id, window, cx);
                            this.toggle_active_transcript(cx);
                        }),
                    )
                    .child(icon(
                        ICON_TEXT_LOG,
                        13.0,
                        if is_logging {
                            theme.accent
                        } else {
                            theme.text_secondary
                        },
                    )),
            );

        if let Some(ref hid) = ssh_host_id {
            if self.has_capability(PluginCapability::SftpBrowser) {
                let hid_sftp = hid.clone();
                let view_for_sftp = view.clone();
                float_bar = float_bar.child(
                    div()
                        .id(("term-float-sftp", tab_id))
                        .w(px(26.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            "在当前目录打开 SFTP",
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.select_tab(tab_id, window, cx);
                                let detected_cwd = view_for_sftp.read(cx).detect_remote_cwd();
                                this.open_sftp_tab_at(Some(hid_sftp.clone()), detected_cwd, cx);
                            }),
                        )
                        .child(icon(ICON_FOLDER, 13.0, theme.text_secondary)),
                );
            }
        }

        float_bar = float_bar.child(
            div()
                .id(("term-float-record", tab_id))
                .w(px(26.0))
                .h(px(24.0))
                .rounded(px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tooltip(text_tooltip(
                    if is_recording {
                        "停止录制"
                    } else {
                        "录制"
                    },
                    theme.bg_surface,
                    theme.border,
                    theme.text_primary,
                ))
                .bg(if is_recording {
                    rgb(theme.bg_active)
                } else {
                    rgb(theme.bg_surface)
                })
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, window, cx| {
                        cx.stop_propagation();
                        this.select_tab(tab_id, window, cx);
                        this.toggle_active_recording(cx);
                    }),
                )
                .child(icon(
                    ICON_RECORD,
                    12.0,
                    if is_recording {
                        theme.danger
                    } else {
                        theme.text_secondary
                    },
                )),
        );

        if let Some(hid) = ssh_host_id {
            let hid_mon = hid.clone();
            let hid_proc = hid;
            let is_mon_open = matches!(
                &self.right_sidebar,
                RightSidebarMode::HostMonitor(id) if id == &hid_mon
            );
            if self.has_capability(PluginCapability::HostMonitor) {
                float_bar = float_bar.child(
                    div()
                        .id(("term-float-mon", tab_id))
                        .w(px(26.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            "主机性能监控 (打开右侧边栏)",
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .bg(if is_mon_open {
                            rgb(theme.bg_active)
                        } else {
                            rgb(theme.bg_surface)
                        })
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.select_tab(tab_id, window, cx);
                                if matches!(
                                    &this.right_sidebar,
                                    RightSidebarMode::HostMonitor(id) if id == &hid_mon
                                ) {
                                    this.right_sidebar = RightSidebarMode::None;
                                } else {
                                    if !this.monitor_state.watched_host_ids.contains(&hid_mon) {
                                        this.monitor_state.watched_host_ids.push(hid_mon.clone());
                                    }
                                    this.right_sidebar =
                                        RightSidebarMode::HostMonitor(hid_mon.clone());
                                    this.monitor_refresh_all(cx);
                                }
                                cx.notify();
                            }),
                        )
                        .child(icon(
                            ICON_ACTIVITY,
                            13.0,
                            if is_mon_open {
                                theme.accent
                            } else {
                                theme.text_secondary
                            },
                        )),
                );
            }
            for (c_idx, (plg, contrib)) in self
                .slot_contributions(PluginSlot::TerminalToolbar)
                .into_iter()
                .enumerate()
            {
                let pid = plg.id.clone();
                let cid = contrib.id.clone();
                let hid_slot = hid_proc.clone();
                let icon_path = AirTermisWorkspace::plugin_icon_asset(contrib.icon.as_deref());
                let tip = contrib
                    .tooltip
                    .clone()
                    .unwrap_or_else(|| contrib.label.clone());
                float_bar = float_bar.child(
                    div()
                        .id((
                            gpui::ElementId::from(("term-float-plg", tab_id)),
                            c_idx.to_string(),
                        ))
                        .w(px(26.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tooltip(text_tooltip(
                            tip,
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                cx.stop_propagation();
                                this.select_tab(tab_id, window, cx);
                                this.dispatch_host_plugin_contribution(
                                    &pid,
                                    &cid,
                                    Some(hid_slot.clone()),
                                    cx,
                                );
                            }),
                        )
                        .child(icon(icon_path, 13.0, theme.text_secondary)),
                );
            }
        }

        float_bar
    }

    pub(super) fn render_single_tab_body(
        &self,
        tab_idx: usize,
        theme: &airtermis_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        match &self.tabs[tab_idx].body {
            TabBody::Terminal { view, .. } => {
                div().relative().flex_1().min_h_0().w_full()
                    .child(view.clone())
                    .child(self.render_terminal_toolbar(self.tabs[tab_idx].id, theme, cx))
            }
            TabBody::Sftp(state) => {
                let tab_id = self.tabs[tab_idx].id;
                self.render_sftp_panel(tab_id, state, theme, locale, cx)
            }
            TabBody::Monitor => self.render_monitor_panel(theme, locale, cx),
            TabBody::Ops => self.render_ops_panel(theme, locale, cx),
            TabBody::Containers => self.render_containers_panel(theme, locale, cx),
            TabBody::Tunnels => self.render_tunnels_panel(theme, locale, cx),
            TabBody::Plugins => self.render_plugins_panel(theme, locale, cx),
            TabBody::Logs => self.render_logs_panel(theme, locale, cx),
        }
    }

    pub(super) fn render_pane_group(
        &self,
        pane_id: usize,
        theme: &airtermis_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(pane) = self.panes.iter().find(|p| p.id == pane_id) else {
            return div().flex_1().min_w_0().min_h_0();
        };
        let pane_header = self.render_tab_bar(pane_id, theme, cx);

        let body = pane
            .active_tab_id
            .and_then(|tid| self.tabs.iter().position(|t| t.id == tid))
            .map(|idx| self.render_single_tab_body(idx, theme, locale, cx))
            .unwrap_or_else(|| {
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("点击 + 打开新终端")
            });

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_canvas))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, window, cx| {
                    if this.active_pane_id != pane_id {
                        this.focus_pane(pane_id, window, cx);
                    }
                }),
            )
            .child(pane_header)
            .child(body)
    }

    pub(super) fn render_split_tree(
        &self,
        node: &SplitNode,
        theme: &airtermis_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        self.render_split_node(node, Vec::new(), theme, locale, cx)
    }

    pub(super) fn render_split_node(
        &self,
        node: &SplitNode,
        path: Vec<bool>,
        theme: &airtermis_core::AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        match node {
            SplitNode::Leaf(id) => self.render_pane_group(*id, theme, locale, cx),
            SplitNode::Split {
                vertical,
                ratio,
                first,
                second,
            } => {
                let mut first_path = path.clone();
                first_path.push(false);
                let mut second_path = path.clone();
                second_path.push(true);
                let first_el = self
                    .render_split_node(first, first_path, theme, locale, cx)
                    .flex_grow(*ratio);
                let second_el = self
                    .render_split_node(second, second_path, theme, locale, cx)
                    .flex_grow(1.0 - *ratio);
                let vertical = *vertical;
                let start_ratio = *ratio;
                let bounds_store = self.pane_split_bounds.clone();
                let bounds_path = path.clone();
                let mut divider = div()
                    .id(gpui::SharedString::from(format!("pane-divider:{path:?}")))
                    .flex_shrink_0()
                    .bg(rgb(theme.border))
                    .hover(move |style| style.bg(rgb(theme.accent)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                            cx.stop_propagation();
                            let Some(bounds) = this.pane_split_bounds.borrow().get(&path).copied()
                            else {
                                return;
                            };
                            this.active_resize = Some(ActiveResize::PaneSplit {
                                path: path.clone(),
                                vertical,
                                start_ratio,
                                start_position: if vertical {
                                    ev.position.y.into()
                                } else {
                                    ev.position.x.into()
                                },
                                extent: if vertical {
                                    bounds.size.height.into()
                                } else {
                                    bounds.size.width.into()
                                },
                            });
                            cx.notify();
                        }),
                    );
                let mut container = div().relative().flex_1().min_w_0().min_h_0().flex();
                if vertical {
                    divider = divider.h(px(4.0)).w_full().cursor_row_resize();
                    container = container.flex_col();
                } else {
                    divider = divider.w(px(4.0)).h_full().cursor_col_resize();
                    container = container.flex_row();
                }
                container
                    .child(
                        gpui::canvas(
                            move |bounds, _w, _cx| {
                                bounds_store
                                    .borrow_mut()
                                    .insert(bounds_path.clone(), bounds);
                            },
                            |_bounds, _, _w, _cx| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(first_el)
                    .child(divider)
                    .child(second_el)
            }
        }
    }
}
