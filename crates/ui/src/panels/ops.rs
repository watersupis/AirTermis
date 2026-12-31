//! 远程进程与监听端口管理面板（排序、筛选、详情与信号终止）。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn render_ops_panel(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = self.ops_state.filter_input.read(cx).value().to_ascii_lowercase();

        let ops_host_name = self
            .ops_state
            .host_id
            .as_deref()
            .and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id))
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "选择主机".into());
        let ops_dd_open = self.ops_state.host_dropdown_open;
        let host_dropdown = div()
            .relative()
            .child(
                div()
                    .id("ops-host-dd-btn")
                    .w(px(190.0))
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(if ops_dd_open { theme.accent } else { theme.border }))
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
                            this.ops_state.host_dropdown_open = !this.ops_state.host_dropdown_open;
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
                                    .child(ops_host_name),
                            ),
                    )
                    .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
            )
            .children(ops_dd_open.then(|| {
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
                    let is_sel = self.ops_state.host_id.as_deref() == Some(host.id.as_str());
                    menu = menu.child(
                        div()
                            .id(("ops-host-opt", idx))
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
                                    this.ops_state.host_id = Some(hid.clone());
                                    this.ops_state.host_dropdown_open = false;
                                    cx.stop_propagation();
                                    this.ops_refresh(cx);
                                }),
                            )
                            .child(div().min_w_0().flex_1().whitespace_nowrap().overflow_hidden()
                                .text_ellipsis().child(host.name.clone()))
                            .child(if is_sel { "✓" } else { "" }),
                    );
                }
                gpui::deferred(menu).with_priority(10)
            }));

        let sub_tabs = div()
            .w_full()
            .p(px(3.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .gap(px(4.0))
            .children(
                self.slot_contributions(PluginSlot::OpsTab)
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (plg, contrib))| {
                        let mapped_tab = match contrib.id.as_str() {
                            "ops.processes" => Some(OpsSubTab::Processes),
                            "ops.ports" => Some(OpsSubTab::Ports),
                            _ => None,
                        };
                        let label = contrib.label.clone();
                        if let Some(sub) = mapped_tab {
                            let active = self.ops_state.sub_tab == sub;
                            div()
                                .id(("ops-plg-tab", idx))
                                .flex_1()
                                .py(px(5.0))
                                .px(px(10.0))
                                .rounded(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .font_weight(if active {
                                    FontWeight::MEDIUM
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
                                        this.ops_state.sub_tab = sub;
                                        cx.stop_propagation();
                                    this.ops_refresh(cx);
                                    }),
                                )
                                .child(label)
                        } else {
                            let pid = plg.id.clone();
                            let cid = contrib.id.clone();
                            div()
                                .id(("ops-plg-tab", idx))
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .cursor_pointer()
                                .bg(rgb(theme.bg_surface))
                                .text_color(rgb(theme.text_secondary))
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        this.invoke_plugin_contribution(
                                            &pid,
                                            &cid,
                                            this.ops_state.host_id.clone(),
                                            cx,
                                        );
                                    }),
                                )
                                .child(label)
                        }
                    }),
            );

        let mut content = div()
            .id("ops-table-scroll")
            .track_scroll(&self.ops_state.list_scroll)
            .flex_1()
            .min_h_0()
            .p(px(10.0))
            .pr(px(14.0))
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .overflow_y_scroll();

        match self.ops_state.sub_tab {
            OpsSubTab::Processes => {
                let (sort_field, sort_asc) = self.ops_state.proc_sort;
                let ind = |f: ProcSortField| -> &'static str {
                    if sort_field != f {
                        ""
                    } else if sort_asc {
                        " ▲"
                    } else {
                        " ▼"
                    }
                };
                let hdr_cell = |id: &'static str, width: f32, label: String, f: ProcSortField, cx: &mut Context<Self>| {
                    div()
                        .id(id)
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .cursor_pointer()
                        .hover(move |s| s.text_color(rgb(theme.text_primary)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                if this.ops_state.proc_sort.0 == f {
                                    this.ops_state.proc_sort.1 = !this.ops_state.proc_sort.1;
                                } else {
                                    this.ops_state.proc_sort = (f, false);
                                }
                                cx.notify();
                            }),
                        )
                        .child(label)
                };

                // Table header (fixed percentage widths: 0.10, 0.12, 0.10, 0.10, 0.14, 0.44)
                content = content.child(
                    div()
                        .w_full()
                        .px(px(8.0))
                        .py(px(6.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text_muted))
                        .child(hdr_cell("proc-hdr-pid", 0.10, format!("PID{}", ind(ProcSortField::Pid)), ProcSortField::Pid, cx))
                        .child(hdr_cell("proc-hdr-user", 0.12, format!("用户{}", ind(ProcSortField::User)), ProcSortField::User, cx))
                        .child(hdr_cell("proc-hdr-cpu", 0.10, format!("CPU %{}", ind(ProcSortField::Cpu)), ProcSortField::Cpu, cx))
                        .child(hdr_cell("proc-hdr-mem", 0.10, format!("内存 %{}", ind(ProcSortField::Mem)), ProcSortField::Mem, cx))
                        .child(hdr_cell("proc-hdr-elapsed", 0.14, format!("运行时长{}", ind(ProcSortField::Elapsed)), ProcSortField::Elapsed, cx))
                        .child(hdr_cell("proc-hdr-cmd", 0.44, format!("命令{}", ind(ProcSortField::Command)), ProcSortField::Command, cx)),
                );

                let mut rows: Vec<_> = self
                    .ops_state
                    .processes
                    .iter()
                    .filter(|p| {
                        query.is_empty()
                            || p.pid.to_string().contains(&query)
                            || p.user.to_ascii_lowercase().contains(&query)
                            || p.command.to_ascii_lowercase().contains(&query)
                    })
                    .cloned()
                    .collect();

                rows.sort_by(|a, b| {
                    let ord = match sort_field {
                        ProcSortField::Pid => a.pid.cmp(&b.pid),
                        ProcSortField::User => a.user.to_ascii_lowercase().cmp(&b.user.to_ascii_lowercase()),
                        ProcSortField::Cpu => {
                            let av = a.cpu.to_string().parse::<f64>().unwrap_or(0.0);
                            let bv = b.cpu.to_string().parse::<f64>().unwrap_or(0.0);
                            av.partial_cmp(&bv).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        ProcSortField::Mem => {
                            let av = a.mem.to_string().parse::<f64>().unwrap_or(0.0);
                            let bv = b.mem.to_string().parse::<f64>().unwrap_or(0.0);
                            av.partial_cmp(&bv).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        ProcSortField::Elapsed => a.elapsed.cmp(&b.elapsed),
                        ProcSortField::Command => a.command.to_ascii_lowercase().cmp(&b.command.to_ascii_lowercase()),
                    };
                    if sort_asc { ord } else { ord.reverse() }
                });

                let cell = |width: f32, color: u32, text: String, expanded: bool| {
                    let mut d = div()
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .text_color(rgb(color));
                    if !expanded {
                        d = d.whitespace_nowrap().overflow_hidden().text_ellipsis();
                    }
                    d.child(text)
                };

                for (idx, p) in rows.iter().enumerate() {
                    let pid = p.pid;
                    let selected = self.ops_state.selected_pid == Some(pid);
                    content = content.child(
                        div()
                            .id(("proc-row", idx))
                            .w_full()
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(rgb(if selected {
                                theme.accent
                            } else {
                                theme.bg_surface
                            }))
                            .bg(if selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_surface)
                            })
                            .flex()
                            .items_start()
                            .text_xs()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.ops_state.selected_pid = Some(pid);
                                    this.ops_inspect_pid(pid, cx);
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    this.show_context_menu(
                                        ev.position,
                                        vec![
                                            ContextMenuItem {
                                                label: "查看目录 / 详情".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpsInspectPid(pid),
                                            },
                                            ContextMenuItem {
                                                label: format!("复制 PID ({pid})"),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(pid.to_string()),
                                            },
                                            ContextMenuItem {
                                                label: "终止进程 (TERM)".into(),
                                                danger: true,
                                                separator_before: true,
                                                action: ContextAction::OpsKillPid(pid, false),
                                            },
                                            ContextMenuItem {
                                                label: "强制结束进程 (KILL)".into(),
                                                danger: true,
                                                separator_before: false,
                                                action: ContextAction::OpsKillPid(pid, true),
                                            },
                                        ],
                                        cx,
                                    );
                                }),
                            )
                            .child(cell(0.10, theme.accent, p.pid.to_string(), selected))
                            .child(cell(0.12, theme.text_secondary, p.user.clone(), selected))
                            .child(cell(0.10, theme.text_primary, format!("{}%", p.cpu), selected))
                            .child(cell(0.10, theme.text_primary, format!("{}%", p.mem), selected))
                            .child(cell(0.14, theme.text_muted, p.elapsed.clone(), selected))
                            .child(cell(0.44, theme.text_primary, p.command.clone(), selected)),
                    );
                }
            }
            OpsSubTab::Ports => {
                let (sort_field, sort_asc) = self.ops_state.port_sort;
                let ind = |f: PortSortField| -> &'static str {
                    if sort_field != f {
                        ""
                    } else if sort_asc {
                        " ▲"
                    } else {
                        " ▼"
                    }
                };
                let hdr_cell = |id: &'static str, width: f32, label: String, f: PortSortField, cx: &mut Context<Self>| {
                    div()
                        .id(id)
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .cursor_pointer()
                        .hover(move |s| s.text_color(rgb(theme.text_primary)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                if this.ops_state.port_sort.0 == f {
                                    this.ops_state.port_sort.1 = !this.ops_state.port_sort.1;
                                } else {
                                    this.ops_state.port_sort = (f, true);
                                }
                                cx.notify();
                            }),
                        )
                        .child(label)
                };

                // Table header (fixed percentage widths: 0.08, 0.24, 0.10, 0.18, 0.24, 0.16)
                content = content.child(
                    div()
                        .w_full()
                        .px(px(8.0))
                        .py(px(6.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme.text_muted))
                        .child(hdr_cell("port-hdr-proto", 0.08, format!("协议{}", ind(PortSortField::Proto)), PortSortField::Proto, cx))
                        .child(hdr_cell("port-hdr-addr", 0.24, format!("监听地址{}", ind(PortSortField::LocalAddr)), PortSortField::LocalAddr, cx))
                        .child(hdr_cell("port-hdr-port", 0.10, format!("端口{}", ind(PortSortField::Port)), PortSortField::Port, cx))
                        .child(hdr_cell("port-hdr-prog", 0.18, format!("占用程序{}", ind(PortSortField::Program)), PortSortField::Program, cx))
                        .child(hdr_cell("port-hdr-pid", 0.24, format!("PID{}", ind(PortSortField::Pid)), PortSortField::Pid, cx))
                        .child(hdr_cell("port-hdr-state", 0.16, format!("状态{}", ind(PortSortField::State)), PortSortField::State, cx)),
                );

                let mut rows: Vec<_> = self
                    .ops_state
                    .ports
                    .iter()
                    .filter(|port| {
                        query.is_empty()
                            || port.port.contains(&query)
                            || port.local_addr.to_ascii_lowercase().contains(&query)
                            || port.program.to_ascii_lowercase().contains(&query)
                            || port.pid.contains(&query)
                    })
                    .cloned()
                    .collect();

                rows.sort_by(|a, b| {
                    let ord = match sort_field {
                        PortSortField::Proto => a.proto.cmp(&b.proto),
                        PortSortField::LocalAddr => a.local_addr.cmp(&b.local_addr),
                        PortSortField::Port => a
                            .port
                            .parse::<u32>()
                            .unwrap_or(0)
                            .cmp(&b.port.parse::<u32>().unwrap_or(0)),
                        PortSortField::Program => a.program.to_ascii_lowercase().cmp(&b.program.to_ascii_lowercase()),
                        PortSortField::Pid => a.pid.cmp(&b.pid),
                        PortSortField::State => a.state.cmp(&b.state),
                    };
                    if sort_asc { ord } else { ord.reverse() }
                });

                let cell = |width: f32, color: u32, text: String, expanded: bool| {
                    let mut d = div()
                        .w(relative(width))
                        .min_w_0()
                        .pr(px(6.0))
                        .text_color(rgb(color));
                    if !expanded {
                        d = d.whitespace_nowrap().overflow_hidden().text_ellipsis();
                    }
                    d.child(text)
                };

                for (idx, port) in rows.iter().enumerate() {
                    let pid_num = port
                        .pid
                        .split(|c: char| !c.is_ascii_digit())
                        .find(|s| !s.is_empty())
                        .and_then(|s| s.parse::<u32>().ok());
                    let port_key = format!("{}:{}:{}:{}", port.proto, port.local_addr, port.port, idx);
                    let selected = self.ops_state.selected_port_key.as_deref() == Some(port_key.as_str());
                    let port_key_click = port_key.clone();
                    let proto_ctx = port.proto.clone();
                    let addr_ctx = port.local_addr.clone();
                    let port_str_ctx = port.port.clone();
                    let prog_ctx = port.program.clone();
                    let pid_str_ctx = port.pid.clone();
                    let state_ctx = port.state.clone();
                    content = content.child(
                        div()
                            .id(("port-row", idx))
                            .w_full()
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(rgb(if selected {
                                theme.accent
                            } else {
                                theme.bg_surface
                            }))
                            .bg(if selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_surface)
                            })
                            .flex()
                            .items_start()
                            .text_xs()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.ops_state.selected_port_key = Some(port_key_click.clone());
                                    if let Some(pid) = pid_num {
                                        this.ops_state.selected_pid = Some(pid);
                                        this.ops_inspect_pid(pid, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    let mut items = vec![ContextMenuItem {
                                        label: "查看占用程序与目录".into(),
                                        danger: false,
                                        separator_before: false,
                                        action: ContextAction::OpsInspectPort {
                                            pid: pid_num,
                                            proto: proto_ctx.clone(),
                                            local_addr: addr_ctx.clone(),
                                            port: port_str_ctx.clone(),
                                            program: prog_ctx.clone(),
                                            pid_str: pid_str_ctx.clone(),
                                            state: state_ctx.clone(),
                                        },
                                    }];
                                    if let Some(pid) = pid_num {
                                        items.push(ContextMenuItem {
                                            label: "在进程列表中定位".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::OpsJumpToPid(pid),
                                        });
                                    }
                                    items.push(ContextMenuItem {
                                        label: format!("复制端口 ({port_str_ctx})"),
                                        danger: false,
                                        separator_before: true,
                                        action: ContextAction::CopyText(port_str_ctx.clone()),
                                    });
                                    if let Some(pid) = pid_num {
                                        items.push(ContextMenuItem {
                                            label: "终止占用进程 (TERM)".into(),
                                            danger: true,
                                            separator_before: true,
                                            action: ContextAction::OpsKillPid(pid, false),
                                        });
                                        items.push(ContextMenuItem {
                                            label: "强制结束占用进程 (KILL)".into(),
                                            danger: true,
                                            separator_before: false,
                                            action: ContextAction::OpsKillPid(pid, true),
                                        });
                                    }
                                    this.show_context_menu(ev.position, items, cx);
                                }),
                            )
                            .child(cell(0.08, theme.accent, port.proto.clone(), selected))
                            .child(cell(0.24, theme.text_secondary, port.local_addr.clone(), selected))
                            .child(cell(0.10, theme.text_primary, port.port.clone(), selected))
                            .child(cell(0.18, theme.text_primary, port.program.clone(), selected))
                            .child(cell(0.24, theme.text_muted, port.pid.clone(), selected))
                            .child(cell(0.16, theme.success, port.state.clone(), selected)),
                    );
                }
            }
        }



        let mut panel = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .p(px(14.0))
            .gap(px(8.0))
            .bg(rgb(theme.bg_canvas))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                if this.ops_state.host_dropdown_open || this.open_dropdown_id.is_some() {
                    this.ops_state.host_dropdown_open = false;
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
                            .child(icon(ICON_CPU, 16.0, theme.accent))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("进程与端口管理"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("右键条目可查看占用程序与所在目录"),
                    ),
            )
            .child(sub_tabs)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(host_dropdown)
                    .child(
                        div()
                            .id("ops-refresh")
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
                                cx.listener(|this, _ev, _window, cx| {
                                    cx.stop_propagation();
                                    this.open_dropdown_id = None;
                                    this.ops_state.host_dropdown_open = false;
                                    this.ops_refresh(cx);
                                }),
                            )
                            .child(airtermis_ui_kit::refresh_icon(
                                "ops-refresh-spin",
                                11.5,
                                theme.accent,
                                self.ops_state.is_loading,
                            ))
                            .child(if self.ops_state.is_loading { "刷新中…" } else { t(locale, "Refresh") }),
                    )
                    .child(
                        self.render_select_dropdown(
                            "ops-auto-refresh", self.ops_state.auto_refresh_secs,
                            vec![(0, "自动刷新: 关闭"), (2, "自动刷新: 2 秒"), (5, "自动刷新: 5 秒"), (10, "自动刷新: 10 秒")],
                            theme, cx, |this, secs, cx| {
                                this.ops_state.auto_refresh_secs = secs;
                                cx.notify();
                            },
                        ),
                    )
                    .child(div().w(px(260.0)).child(self.ops_state.filter_input.clone()))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(self.ops_state.status.clone()),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(content)
                    .children(render_v_scrollbar(&self.ops_state.list_scroll, theme))
                    .children(self.ops_state.is_loading.then(|| {
                        render_loading_overlay("ops-table-spinner", "正在获取远程数据...", theme)
                    })),
            );

        // Electron-style bottom selected PID detail + action bar
        if let Some(pid) = self.ops_state.selected_pid {
            panel = panel.child(
                div()
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_xs()
                            .text_color(rgb(theme.accent))
                            .child(
                                self.ops_state
                                    .selected_pid_detail
                                    .clone()
                                    .unwrap_or_else(|| format!("已选 PID: {pid}")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                pill_button("ops-detail-sel", "查看目录 / 详情", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.ops_open_pid_detail_modal(pid, cx);
                                        }),
                                    ),
                            )
                            .child(
                                pill_button("ops-term-sel", "终止 (TERM)", theme, false)
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.ops_kill_pid(pid, false, cx);
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("ops-kill-sel")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.danger))
                                    .text_xs()
                                    .text_color(rgb(theme.danger))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.ops_kill_pid(pid, true, cx);
                                        }),
                                    )
                                    .child("强制结束 (KILL)"),
                            ),
                    ),
            );
        }

        panel
    }
}
