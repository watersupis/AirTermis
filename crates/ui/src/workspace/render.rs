//! 主窗口无边框标题栏、活动栏、左侧边栏、欢迎页快速连接与底部状态栏渲染。

use super::*;

impl Render for AirTermisWorkspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tab_bar_viewport_width = f32::from(window.viewport_size().width).to_bits();
        let theme = theme_by_id(self.settings.theme);
        let locale = self.settings.locale;
        let is_maximized = window.is_maximized();

        let active_tab_idx = self
            .active_tab_id
            .and_then(|id| self.tabs.iter().position(|t| t.id == id));
        let split_tab_idx = self
            .split_tab_id
            .and_then(|id| self.tabs.iter().position(|t| t.id == id));

        let active_kind_badge = match active_tab_idx.map(|i| self.tabs[i].kind) {
            Some(SessionKind::Local) => "LOCAL",
            Some(SessionKind::Ssh) => "SSH",
            Some(SessionKind::Sftp) => "SFTP",
            Some(SessionKind::Monitor) => "MONITOR",
            Some(SessionKind::Ops) => "PROC",
            Some(SessionKind::Containers) => "CTR",
            Some(SessionKind::Tunnels) => "TUN",
            Some(SessionKind::Plugins) => "PLUGINS",
            Some(SessionKind::Logs) => "LOGS",
            None => "IDLE",
        };
        let active_title_label = active_tab_idx
            .map(|i| self.tabs[i].title.clone())
            .unwrap_or_else(|| self.status_message.clone());

        // ── 0. Custom Seamless Frameless Title Bar (34px) ──
        let title_bar = div()
            .h(px(34.0))
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(theme.bg_titlebar))
            .border_b_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .w(px(196.0))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .window_control_area(WindowControlArea::Drag)
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .child(div().text_color(rgb(0x0ea5e9)).child("Air"))
                    .child(div().text_color(rgb(theme.text_primary)).child("Termis"))
                    .child(div().text_color(rgb(theme.accent)).child(if self.sftp_only {
                        " SFTP"
                    } else {
                        ">_"
                    })),
            )
            .child(
                div()
                    .h_full()
                    .flex()
                    .items_center()
                    .children(self.update_available_version.clone().map(|ver| {
                        let tip = format!("发现新版本 {ver}，点击查看更新");
                        div()
                            .id("tb-update-btn")
                            .h(px(22.0))
                            .px(px(7.0))
                            .mr(px(2.0))
                            .rounded(px(99.0))
                            .bg(rgb(theme.bg_active))
                            .border_1()
                            .border_color(rgb(theme.accent))
                            .flex()
                            .items_center()
                            .gap(px(4.0))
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
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::Settings(SettingsSection::About);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_DOWNLOAD, 11.5, theme.accent))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.accent))
                                    .child(ver),
                            )
                    }))
                    .child(
                        div()
                            .id("tb-github")
                            .w(px(32.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "GitHub 仓库 (watersupis/AirTermis)",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, _cx| {
                                    this.open_external_url("https://github.com/watersupis/AirTermis");
                                }),
                            )
                            .child(icon(ICON_GITHUB, 14.0, theme.text_secondary)),
                    )
                    .child(
                        div()
                            .id("tb-locale")
                            .px(px(7.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(3.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                match locale {
                                    Locale::ZhCn => "切换语言 (当前: 简体中文)",
                                    Locale::En => "Switch Language (Current: English)",
                                },
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.toggle_locale(cx);
                                }),
                            )
                            .child(icon(ICON_GLOBE, 13.5, theme.text_secondary))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_secondary))
                                    .child(match locale {
                                        Locale::ZhCn => "中",
                                        Locale::En => "EN",
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("tb-dark-light")
                            .w(px(34.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "切换深色/浅色主题",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.toggle_dark_light(cx);
                                }),
                            )
                            .child(icon(
                                match theme.variant {
                                    ThemeVariant::Dark => ICON_SUN,
                                    ThemeVariant::Light => ICON_MOON,
                                },
                                14.0,
                                theme.text_secondary,
                            )),
                    )
                    .child(
                        div()
                            .id("win-min")
                            .w(px(38.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "最小化",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .window_control_area(WindowControlArea::Min)
                            .child(icon(ICON_MINIMIZE, 13.0, theme.text_secondary)),
                    )
                    .child(
                        div()
                            .id("win-max")
                            .w(px(38.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "最大化 / 还原",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .window_control_area(WindowControlArea::Max)
                            .child(icon(
                                if is_maximized { ICON_RESTORE } else { ICON_MAXIMIZE },
                                12.0,
                                theme.text_secondary,
                            )),
                    )
                    .child(
                        div()
                            .id("win-close")
                            .w(px(40.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "关闭窗口",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(|s| s.bg(rgb(0xe81123)))
                            .window_control_area(WindowControlArea::Close)
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            );

        // ── 1. Left Activity Bar (42px, exact Electron order + tooltips) ──
        let activity_bar = div()
            .w(px(42.0))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .py(px(8.0))
            .bg(rgb(theme.bg_sidebar))
            .border_r_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .id("act-sidebar")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "展开/收起主侧边栏",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .bg(if self.sidebar_open {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.sidebar_open = !this.sidebar_open;
                                    cx.notify();
                                }),
                            )
                            .child(icon(
                                ICON_SERVER,
                                16.0,
                                if self.sidebar_open {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                },
                            )),
                    )
                    .child(
                        div()
                            .id("act-search")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "快捷连接 (Ctrl+K)",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, window, cx| {
                                    let input = cx.new(|cx| TextInput::new("Search terminals, hosts, groups...", cx));
                                    input.read(cx).focus_handle().clone().focus(window, cx);
                                    this.modal = ActiveModal::QuickSearch {
                                        input,
                                        selected_idx: 0,
                                    };
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_SEARCH, 15.0, theme.text_secondary)),
                    )
                    .child(
                        div()
                            .id("act-workspaces")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "工作区",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, window, cx| {
                                    let input = cx.new(|cx| TextInput::new("输入工作区名称...", cx));
                                    input.read(cx).focus_handle().clone().focus(window, cx);
                                    this.modal = ActiveModal::Workspaces(input);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_GRID, 15.0, theme.text_secondary)),
                    )
                    .child(if self.has_capability(PluginCapability::HostMonitor) {
                        div()
                            .id("act-monitor")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "主机性能监控",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.open_singleton_tab(
                                        SessionKind::Monitor,
                                        "主机性能监控",
                                        ICON_ACTIVITY,
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(ICON_ACTIVITY, 15.0, theme.text_secondary))
                    } else {
                        div().id("act-monitor-hidden")
                    })
                    .children(
                        self.slot_contributions(PluginSlot::ActivityBar)
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (plg, contrib))| {
                                let pid = plg.id.clone();
                                let cid = contrib.id.clone();
                                let tip = contrib
                                    .tooltip
                                    .clone()
                                    .unwrap_or_else(|| contrib.label.clone());
                                let icon_path =
                                    AirTermisWorkspace::plugin_icon_asset(contrib.icon.as_deref());
                                let active_kind = self
                                    .active_tab_id
                                    .and_then(|aid| self.tabs.iter().find(|t| t.id == aid))
                                    .map(|t| t.kind);
                                let is_active = match cid.as_str() {
                                    "activity.process_manager" => active_kind == Some(SessionKind::Ops),
                                    "activity.containers" => active_kind == Some(SessionKind::Containers),
                                    "activity.tunnels" => active_kind == Some(SessionKind::Tunnels),
                                    _ => false,
                                };
                                div()
                                    .id(("act-plg-slot", idx))
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded(px(6.0))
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
                                    .bg(if is_active {
                                        rgb(theme.bg_active)
                                    } else {
                                        rgb(theme.bg_surface)
                                    })
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            match cid.as_str() {
                                                "activity.process_manager" => {
                                                    if this.ops_state.host_id.is_none() {
                                                        this.ops_state.host_id = this
                                                            .selected_host_id
                                                            .clone()
                                                            .or_else(|| {
                                                                this.ssh_hosts.first().map(|h| h.id.clone())
                                                            });
                                                    }
                                                    this.open_singleton_tab(
                                                        SessionKind::Ops,
                                                        "进程与端口",
                                                        ICON_CPU,
                                                        cx,
                                                    );
                                                    this.ops_refresh(cx);
                                                }
                                                "activity.containers" => {
                                                    if this.container_state.host_id.is_none() {
                                                        this.container_state.host_id = this
                                                            .selected_host_id
                                                            .clone()
                                                            .or_else(|| {
                                                                this.ssh_hosts.first().map(|h| h.id.clone())
                                                            });
                                                    }
                                                    this.open_singleton_tab(
                                                        SessionKind::Containers,
                                                        "容器管理",
                                                        ICON_DOCKER,
                                                        cx,
                                                    );
                                                    this.containers_refresh(cx);
                                                }
                                                "activity.tunnels" => {
                                                    this.tunnels = this
                                                        .storage
                                                        .list_tunnels()
                                                        .unwrap_or_default();
                                                    this.open_singleton_tab(
                                                        SessionKind::Tunnels,
                                                        "SSH 隧道",
                                                        ICON_NETWORK,
                                                        cx,
                                                    );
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
                                        15.0,
                                        if is_active {
                                            theme.accent
                                        } else {
                                            theme.text_secondary
                                        },
                                    ))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .id("act-plugins")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "插件管理",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.open_singleton_tab(
                                        SessionKind::Plugins,
                                        "插件管理",
                                        ICON_PUZZLE,
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(ICON_PUZZLE, 15.0, theme.text_secondary)),
                    )
                    .children(self.has_capability(PluginCapability::SystemLogs).then(|| {
                        div()
                            .id("act-logs")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "系统日志",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.open_singleton_tab(
                                        SessionKind::Logs,
                                        "系统日志",
                                        ICON_LOGS,
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(ICON_LOGS, 15.0, theme.text_secondary))
                    }))
                    .child(
                        div()
                            .id("act-settings")
                            .w(px(30.0))
                            .h(px(30.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "设置",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::Settings(SettingsSection::General);
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_SETTINGS, 15.0, theme.text_secondary)),
                    ),
            );

        // ── 2. Collapsible Primary Sidebar (resizable) ──
        let default_shell_for_new = self.local_shells.first().cloned();
        let sidebar_el = if self.sidebar_open {
            let mut sidebar = div()
                .w(px(self.sidebar_width))
                .flex_shrink_0()
                .h_full()
                .flex()
                .flex_col()
                .bg(rgb(theme.bg_sidebar));

            sidebar = sidebar.child(
                div()
                    .h(px(38.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(airtermis_logo_badge(20.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(div().text_color(rgb(0x0ea5e9)).child("Air"))
                                    .child(div().text_color(rgb(theme.text_primary)).child("Termis"))
                                    .child(div().text_color(rgb(theme.accent)).child(if self.sftp_only {
                                        " SFTP"
                                    } else {
                                        ">_"
                                    })),
                            ),
                    ),
            );

            let mut body = div()
                .id("sidebar-body-scroll")
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .p(px(10.0))
                .gap(px(12.0))
                .overflow_y_scroll();

            // Section 1: Local Shells
            let mut local_section = div().flex().flex_col().gap(px(4.0)).child(
                div()
                    .px(px(4.0))
                    .py(px(2.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("toggle-local-section")
                            .flex_1()
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.local_expanded = !this.local_expanded;
                                    cx.notify();
                                }),
                            )
                            .child(icon(
                                if self.local_expanded {
                                    ICON_CHEVRON_DOWN
                                } else {
                                    ICON_CHEVRON_RIGHT
                                },
                                12.0,
                                theme.text_muted,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_secondary))
                                    .child(t(locale, "Local")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .id("btn-new-local")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .tooltip(text_tooltip(
                                        "新建本地终端",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, window, cx| {
                                            let _ = &default_shell_for_new;
                                            this.open_local_profile_form(None, window, cx);
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 12.5, theme.text_muted)),
                            )
                            .child({
                                let rescanning = self.refreshing_tags.contains("local-rescan");
                                let icon_color = if rescanning {
                                    theme.accent
                                } else {
                                    theme.text_muted
                                };
                                div()
                                    .id("btn-rescan-local")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .bg(rgb(if rescanning {
                                        theme.bg_active
                                    } else {
                                        theme.bg_sidebar
                                    }))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .tooltip(text_tooltip(
                                        if rescanning {
                                            "正在重新扫描本地终端…"
                                        } else {
                                            "重新扫描本地终端"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.trigger_refresh_pulse("local-rescan", cx);
                                            this.rescan_local_shells(cx);
                                        }),
                                    )
                                    .child(airtermis_ui_kit::refresh_icon(
                                        "local-rescan-spin",
                                        12.0,
                                        icon_color,
                                        rescanning,
                                    ))
                            })
                            .child(
                                div()
                                    .id("btn-show-hidden-local")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .bg(rgb(if self.show_hidden_shells {
                                        theme.bg_active
                                    } else {
                                        theme.bg_sidebar
                                    }))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .tooltip(text_tooltip(
                                        if self.show_hidden_shells {
                                            "隐藏已隐藏的本地终端"
                                        } else {
                                            "显示已隐藏的本地终端"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.show_hidden_shells = !this.show_hidden_shells;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        if self.show_hidden_shells {
                                            ICON_EYE
                                        } else {
                                            ICON_EYE_OFF
                                        },
                                        12.5,
                                        if self.show_hidden_shells {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    )),
                            ),
                    ),
            );

            if self.local_expanded {

                for (idx, profile) in self.local_shells.iter().enumerate() {
                    let is_hidden = self.settings.hidden_local_shells.contains(&profile.id);
                    if is_hidden && !self.show_hidden_shells {
                        continue;
                    }
                    let profile_clone = profile.clone();
                    let shell_id_sel = profile.id.clone();
                    let shell_id_ctx = profile.id.clone();
                    let is_selected = self.selected_local_shell_id.as_deref() == Some(profile.id.as_str());
                    let display_label = truncate_ellipsis(&profile.label, 24);
                    local_section = local_section.child(
                        div()
                            .id(("local-shell", idx))
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(if is_selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                profile.label.clone(),
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| {
                                if is_selected {
                                    s
                                } else {
                                    s.bg(rgb(theme.bg_hover))
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                    this.selected_local_shell_id = Some(shell_id_sel.clone());
                                    if ev.click_count >= 2 {
                                        this.open_local_tab(profile_clone.clone(), false, window, cx);
                                    } else {
                                        cx.notify();
                                    }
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
                                                label: "连接".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenLocalShell(
                                                    shell_id_ctx.clone(),
                                                    false,
                                                ),
                                            },
                                            ContextMenuItem {
                                                label: "编辑配置".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::EditLocalShell(
                                                    shell_id_ctx.clone(),
                                                ),
                                            },
                                            ContextMenuItem {
                                                label: if is_hidden {
                                                    "取消隐藏本地终端配置".into()
                                                } else {
                                                    "隐藏本地终端配置".into()
                                                },
                                                danger: false,
                                                separator_before: true,
                                                action: ContextAction::ToggleHideLocalShell(
                                                    shell_id_ctx.clone(),
                                                ),
                                            },
                                        ],
                                        cx,
                                    );
                                }),
                            )
                            .child(icon(
                                shell_icon(&profile.id),
                                14.0,
                                self.local_shell_color(&profile.id).unwrap_or(theme.text_muted),
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .text_xs()
                                    .text_color(rgb(if is_hidden {
                                        theme.text_muted
                                    } else {
                                        self.local_shell_color(&profile.id)
                                            .unwrap_or(theme.text_primary)
                                    }))
                                    .child(display_label),
                            ),
                    );
                }
            }
            if !self.sftp_only && self.has_capability(PluginCapability::LocalTerminal) {
                body = body.child(local_section);
            }

            // Section 2: SSH Hosts
            let mut ssh_section = div().flex().flex_col().gap(px(4.0)).child(
                div()
                    .px(px(4.0))
                    .py(px(2.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("toggle-ssh-section")
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.ssh_expanded = !this.ssh_expanded;
                                    cx.notify();
                                }),
                            )
                            .child(icon(
                                if self.ssh_expanded {
                                    ICON_CHEVRON_DOWN
                                } else {
                                    ICON_CHEVRON_RIGHT
                                },
                                12.0,
                                theme.text_muted,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_secondary))
                                    .child(t(locale, "Hosts")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .id("search-ssh-hosts")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .tooltip(text_tooltip(
                                        "搜索主机",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.host_search_open = !this.host_search_open;
                                            if this.host_search_open {
                                                this.host_search_input
                                                    .read(cx)
                                                    .focus_handle()
                                                    .clone()
                                                    .focus(window, cx);
                                            } else {
                                                this.host_search_input
                                                    .update(cx, |i, cx| i.set_value("", cx));
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        ICON_SEARCH,
                                        12.0,
                                        if self.host_search_open {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    )),
                            )
                            .children(self.has_capability(PluginCapability::SftpBrowser).then(|| {
                                div()
                                    .id("open-selected-host-sftp-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "打开选中主机的 SFTP",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            if let Some(target_id) = this.selected_host_id.clone() {
                                                this.open_sftp_tab(Some(target_id), cx);
                                            } else {
                                                this.push_toast(
                                                    ToastLevel::Warning,
                                                    "请先选择主机",
                                                    "请先在左侧主机列表中单击选中一台主机，再打开 SFTP",
                                                    cx,
                                                );
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child(icon(ICON_FOLDER, 12.5, theme.text_muted))
                            }))
                            .child(
                                div()
                                    .id("toggle-host-addr-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        if self.show_host_addresses {
                                            "隐藏主机地址"
                                        } else {
                                            "显示主机地址"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.show_host_addresses = !this.show_host_addresses;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        if self.show_host_addresses {
                                            ICON_EYE
                                        } else {
                                            ICON_EYE_OFF
                                        },
                                        12.5,
                                        if self.show_host_addresses {
                                            theme.accent
                                        } else {
                                            theme.text_muted
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .id("add-ssh-host-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "新增主机",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.open_host_form(None, window, cx);
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 13.0, theme.text_muted)),
                            )
                            .child(
                                div()
                                    .id("more-ssh-hosts-btn")
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "更多操作 (导出/导入)",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, ev: &MouseDownEvent, _window, cx| {
                                            cx.stop_propagation();
                                            this.show_context_menu(
                                                ev.position,
                                                vec![
                                                    ContextMenuItem {
                                                        label: "Export as JSON".into(),
                                                        danger: false,
                                                        separator_before: false,
                                                        action: ContextAction::ExportHostsJson,
                                                    },
                                                    ContextMenuItem {
                                                        label: "Export as CSV".into(),
                                                        danger: false,
                                                        separator_before: false,
                                                        action: ContextAction::ExportHostsCsv,
                                                    },
                                                    ContextMenuItem {
                                                        label: "Export as SSH Config".into(),
                                                        danger: false,
                                                        separator_before: false,
                                                        action: ContextAction::ExportHostsSshConfig,
                                                    },
                                                    ContextMenuItem {
                                                        label: "Import SSH hosts...".into(),
                                                        danger: false,
                                                        separator_before: true,
                                                        action: ContextAction::ImportSshHosts,
                                                    },
                                                ],
                                                cx,
                                            );
                                        }),
                                    )
                                    .child(icon(ICON_MORE_HORIZONTAL, 13.0, theme.text_muted)),
                            ),
                    ),
            );

            if self.ssh_expanded {
                if self.host_search_open {
                    ssh_section = ssh_section.child(
                        div()
                            .px(px(4.0))
                            .pb(px(4.0))
                            .child(self.host_search_input.clone()),
                    );
                }

                let host_query = self.host_search_input.read(cx).value().to_ascii_lowercase();
                let filtered_hosts: Vec<&SshHostEntry> = self
                    .ssh_hosts
                    .iter()
                    .filter(|h| {
                        host_query.is_empty()
                            || h.name.to_ascii_lowercase().contains(&host_query)
                            || h.hostname.to_ascii_lowercase().contains(&host_query)
                    })
                    .collect();

                ssh_section = ssh_section.child(
                    div()
                        .px(px(6.0))
                        .pt(px(2.0))
                        .pb(px(2.0))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_muted))
                        .child(format!(
                            "{} · {}",
                            t(locale, "UNGROUPED"),
                            filtered_hosts.len()
                        )),
                );

                for (idx, host) in filtered_hosts.into_iter().enumerate() {
                    let host_for_open = host.clone();
                    let host_id_sel = host.id.clone();
                    let host_id_ctx = host.id.clone();
                    let host_name_ctx = host.name.clone();
                    let host_for_edit_port = host.port;
                    let host_for_edit_user = host.username.clone();
                    let host_for_edit_hostname = host.hostname.clone();
                    let ssh_addr_ctx = format!("{}@{}:{}", host.username, host.hostname, host.port);
                    let ssh_addr_display = ssh_addr_ctx.clone();
                    let is_host_selected = self.selected_host_id.as_deref() == Some(host.id.as_str());
                    let display_host_name = truncate_ellipsis(&host.name, 22);
                    let host_tip = host.name.clone();
                    let custom_bar_color = {
                        let raw = host.color.trim();
                        if raw.is_empty() {
                            None
                        } else {
                            Some(parse_hex_color(raw, theme.accent))
                        }
                    };
                    let reach_color = match self.host_reachability.get(&host.id).copied().flatten() {
                        Some(true) => theme.success,
                        Some(false) => theme.danger,
                        None => theme.text_muted,
                    };
                    ssh_section = ssh_section.child(
                        div()
                            .id(("ssh-host", idx))
                            .px(px(6.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(if is_host_selected {
                                rgb(theme.bg_active)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                host_tip,
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| {
                                if is_host_selected {
                                    s
                                } else {
                                    s.bg(rgb(theme.bg_hover))
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                    this.selected_host_id = Some(host_id_sel.clone());
                                    if ev.click_count >= 2 {
                                        if this.sftp_only {
                                            this.open_sftp_tab(Some(host_for_open.id.clone()), cx);
                                        } else {
                                            this.open_ssh_tab(host_for_open.clone(), window, cx);
                                        }
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &MouseDownEvent, _window, cx| {
                                    cx.stop_propagation();
                                    let hid = host_id_ctx.clone();
                                    let hid_menu = hid.clone();
                                    this.selected_host_id = Some(hid.clone());
                                    let ssh_cmd = format!("ssh -p {} {}@{}", host_for_edit_port, host_for_edit_user, host_for_edit_hostname);
                                    let last_conn_label = this
                                        .storage
                                        .list_connection_history(Some(&hid), 1)
                                        .ok()
                                        .and_then(|v| v.into_iter().next())
                                        .map(|e| format!("上次连接: {}", e.connected_at.replace('-', "/")))
                                        .unwrap_or_else(|| "上次连接: 无".into());
                                    let mut menu_items = if this.sftp_only {
                                        vec![
                                            ContextMenuItem {
                                                label: "打开 SFTP".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenSftpHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "编辑主机".into(),
                                                danger: false,
                                                separator_before: true,
                                                action: ContextAction::EditHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机名".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(host_name_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制地址".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(ssh_addr_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::DuplicateHost(hid.clone()),
                                            },
                                        ]
                                    } else {
                                        let mut items = vec![
                                            ContextMenuItem {
                                                label: "连接".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::OpenSshHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "编辑主机".into(),
                                                danger: false,
                                                separator_before: true,
                                                action: ContextAction::EditHost(hid.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机名".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(host_name_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制地址".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(ssh_addr_ctx.clone()),
                                            },
                                            ContextMenuItem {
                                                label: "复制 SSH 命令".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::CopyText(ssh_cmd),
                                            },
                                            ContextMenuItem {
                                                label: "复制主机".into(),
                                                danger: false,
                                                separator_before: false,
                                                action: ContextAction::DuplicateHost(hid.clone()),
                                            },
                                        ];
                                        let mut plugin_sep = true;
                                        if this.has_capability(PluginCapability::SftpBrowser) {
                                            items.push(ContextMenuItem {
                                                label: "SFTP 文件管理".into(),
                                                danger: false,
                                                separator_before: plugin_sep,
                                                action: ContextAction::OpenSftpHost(hid.clone()),
                                            });
                                            plugin_sep = false;
                                        }
                                        for (plg, contrib) in
                                            this.slot_contributions(PluginSlot::HostContextMenu)
                                        {
                                            items.push(ContextMenuItem {
                                                label: contrib.label,
                                                danger: false,
                                                separator_before: plugin_sep,
                                                action: ContextAction::RunPluginContribution {
                                                    plugin_id: plg.id,
                                                    contribution_id: contrib.id,
                                                    host_id: Some(hid.clone()),
                                                },
                                            });
                                            plugin_sep = false;
                                        }
                                        items
                                    };
                                    menu_items.extend([
                                        ContextMenuItem {
                                            label: last_conn_label,
                                            danger: false,
                                            separator_before: true,
                                            action: ContextAction::Noop,
                                        },
                                        ContextMenuItem {
                                            label: "连接历史".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::ShowHostHistory(hid.clone()),
                                        },
                                        ContextMenuItem {
                                            label: "删除".into(),
                                            danger: true,
                                            separator_before: true,
                                            action: ContextAction::DeleteHost(hid.clone()),
                                        },
                                        ContextMenuItem {
                                            label: "重命名".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::EditHost(hid.clone()),
                                        },
                                        ContextMenuItem {
                                            label: "属性".into(),
                                            danger: false,
                                            separator_before: false,
                                            action: ContextAction::ShowHostInfo(hid),
                                        },
                                    ]);
                                    this.show_host_context_menu(
                                        ev.position,
                                        hid_menu,
                                        menu_items,
                                        cx,
                                    );
                                }),
                            )
                            .children(custom_bar_color.map(|bar_col| {
                                div()
                                    .w(px(3.0))
                                    .h(px(16.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(rgb(bar_col))
                            }))
                            .child(
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(rgb(reach_color)),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .w_full()
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(theme.text_primary))
                                            .child(display_host_name),
                                    )
                                    .children(self.show_host_addresses.then(|| {
                                        div()
                                            .w_full()
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.text_muted))
                                            .child(ssh_addr_display)
                                    })),
                            ),
                    );
                }
            }
            if self.sftp_only || self.has_capability(PluginCapability::SshClient) {
                body = body.child(ssh_section);
            }

            let left_scroll = self.scroll_handle("sidebar:left");
            sidebar = sidebar.child(crate::scrollbar::wrap_v_scroll(body, &left_scroll, true, theme));

            // Electron-style Session Recovery banner right above footer
            if !self.sftp_only && !self.recoverable_sessions.is_empty() && self.tabs.is_empty() {
                let count = self.recoverable_sessions.len();
                sidebar = sidebar.child(
                    div()
                        .px(px(12.0))
                        .py(px(10.0))
                        .border_t_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .child(format!("恢复上次会话中的 {count} 个会话？")),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .id("btn-recover-sessions")
                                        .px(px(12.0))
                                        .py(px(4.0))
                                        .rounded(px(5.0))
                                        .bg(rgb(theme.bg_active))
                                        .border_1()
                                        .border_color(rgb(theme.accent))
                                        .text_xs()
                                        .text_color(rgb(theme.accent))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, window, cx| {
                                                this.restore_saved_sessions(window, cx);
                                            }),
                                        )
                                        .child("恢复"),
                                )
                                .child(
                                    div()
                                        .id("btn-dismiss-sessions")
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .rounded(px(5.0))
                                        .text_xs()
                                        .text_color(rgb(theme.text_muted))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _window, cx| {
                                                this.dismiss_saved_sessions(cx);
                                            }),
                                        )
                                        .child("忽略"),
                                ),
                        ),
                );
            }

            sidebar = sidebar.child(
                div()
                    .h(px(28.0))
                    .px(px(12.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_end()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child(format!("AirTermis>_ v{}", env!("CARGO_PKG_VERSION"))),
            );

            Some(sidebar)
        } else {
            None
        };

        let tab_bar = self.render_tab_bar(self.active_pane_id, &theme, cx);

        // ── 4. Main Content Area (Terminal / SFTP / Monitor / Ops / Logs) ──
        let main_area = match active_tab_idx {
            Some(idx) => match &self.tabs[idx].body {
                TabBody::Terminal { view, .. } => {
                    let primary = view.clone();
                    let mut pane = if let Some(s_idx) = split_tab_idx {
                        if let TabBody::Terminal { view: ref sec, .. } = self.tabs[s_idx].body {
                            if self.split_vertical {
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .child(div().flex_1().min_h_0().w_full().child(primary))
                                    .child(div().h(px(1.0)).w_full().bg(rgb(theme.border)))
                                    .child(div().flex_1().min_h_0().w_full().child(sec.clone()))
                            } else {
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .child(div().flex_1().h_full().child(primary))
                                    .child(div().w(px(1.0)).h_full().bg(rgb(theme.border)))
                                    .child(div().flex_1().h_full().child(sec.clone()))
                            }
                        } else {
                            div().relative().flex_1().min_h_0().w_full().child(primary)
                        }
                    } else {
                        div().relative().flex_1().min_h_0().w_full().child(primary)
                    };

                    pane = pane.child(self.render_terminal_toolbar(self.tabs[idx].id, &theme, cx));
                    pane
                }
                TabBody::Sftp(state) => {
                    let tab_id = self.tabs[idx].id;
                    self.render_sftp_panel(tab_id, state, theme, locale, cx)
                }
                TabBody::Monitor => self.render_monitor_panel(theme, locale, cx),
                TabBody::Ops => self.render_ops_panel(theme, locale, cx),
            TabBody::Containers => self.render_containers_panel(theme, locale, cx),
            TabBody::Tunnels => self.render_tunnels_panel(theme, locale, cx),
                TabBody::Plugins => self.render_plugins_panel(theme, locale, cx),
                TabBody::Logs => self.render_logs_panel(theme, locale, cx),
            },
            None => {
                // 1:1 Electron AirTermis Welcome Screen
                let mut shell_chips = div()
                    .max_w(px(540.0))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0));
                for (idx, shell) in self.local_shells.iter().enumerate() {
                    let s_clone = shell.clone();
                    shell_chips = shell_chips.child(
                        div()
                            .id(("welcome-shell-chip", idx))
                            .px(px(14.0))
                            .py(px(7.0))
                            .rounded(px(99.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)).border_color(rgb(theme.accent)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, window, cx| {
                                    this.open_local_tab(s_clone.clone(), false, window, cx);
                                }),
                            )
                            .child(icon(shell_icon(&shell.id), 14.0, theme.text_secondary))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(shell.label.clone()),
                            ),
                    );
                }

                for (idx, host) in self.ssh_hosts.iter().enumerate() {
                    let h_clone = host.clone();
                    let dot_col = match self.host_reachability.get(&host.id).copied().flatten() {
                        Some(true) => theme.success,
                        Some(false) => theme.danger,
                        None => theme.text_muted,
                    };
                    shell_chips = shell_chips.child(
                        div()
                            .id(("welcome-host-chip", idx))
                            .px(px(14.0))
                            .py(px(7.0))
                            .rounded(px(99.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)).border_color(rgb(theme.accent)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, window, cx| {
                                    this.open_ssh_tab(h_clone.clone(), window, cx);
                                }),
                            )
                            .child(
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .rounded_full()
                                    .bg(rgb(dot_col)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(host.name.clone()),
                            ),
                    );
                }

                if self.welcome_quick_connect {
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(18.0))
                        .bg(rgb(theme.bg_surface))
                        .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                            if ev.keystroke.key == "enter" {
                                this.submit_welcome_quick_connect(window, cx);
                            } else if ev.keystroke.key == "escape" {
                                this.welcome_quick_connect = false;
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .text_size(px(36.0))
                                .font_weight(FontWeight::BOLD)
                                .child(airtermis_logo_badge(38.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .child(div().text_color(rgb(0x0ea5e9)).child("Air"))
                                        .child(div().text_color(rgb(theme.text_primary)).child("Termis"))
                                        .child(div().text_color(rgb(theme.accent)).child(">_")),
                                ),
                        )
                        .child(
                            div()
                                .w(px(360.0))
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(self.welcome_qc_host.clone())
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(div().w(px(92.0)).child(self.welcome_qc_port.clone()))
                                        .child(div().flex_1().child(self.welcome_qc_user.clone())),
                                )
                                .child(self.welcome_qc_pass.clone())
                                .child(
                                    div()
                                        .pt(px(4.0))
                                        .flex()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .id("welcome-qc-cancel")
                                                .flex_1()
                                                .h(px(36.0))
                                                .rounded(px(8.0))
                                                .bg(rgb(theme.bg_canvas))
                                                .border_1()
                                                .border_color(rgb(theme.border))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_sm()
                                                .text_color(rgb(theme.text_primary))
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, _w, cx| {
                                                        this.welcome_quick_connect = false;
                                                        cx.notify();
                                                    }),
                                                )
                                                .child(if locale == Locale::ZhCn {
                                                    "取消"
                                                } else {
                                                    "Cancel"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .id("welcome-qc-submit")
                                                .flex_1()
                                                .h(px(36.0))
                                                .rounded(px(8.0))
                                                .bg(rgb(theme.bg_active))
                                                .border_1()
                                                .border_color(rgb(theme.accent))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(theme.accent))
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, window, cx| {
                                                        this.submit_welcome_quick_connect(window, cx);
                                                    }),
                                                )
                                                .child(if locale == Locale::ZhCn {
                                                    "连接"
                                                } else {
                                                    "Connect"
                                                }),
                                        ),
                                ),
                        )
                } else {
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(18.0))
                        .bg(rgb(theme.bg_surface))
                        .child(
                            div()
                                .id("welcome-logo-trigger")
                                .px(px(20.0))
                                .py(px(10.0))
                                .rounded(px(12.0))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.0))
                                .cursor_pointer()
                                .hover(move |s| {
                                    s.mt(px(-3.0))
                                        .mb(px(3.0))
                                        .bg(gpui::rgba((theme.bg_hover << 8) | 0x88))
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, window, cx| {
                                        this.welcome_quick_connect = true;
                                        this.welcome_qc_host
                                            .read(cx)
                                            .focus_handle()
                                            .clone()
                                            .focus(window, cx);
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(12.0))
                                        .text_size(px(40.0))
                                        .font_weight(FontWeight::BOLD)
                                        .child(airtermis_logo_badge(42.0))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .child(div().text_color(rgb(0x0ea5e9)).child("Air"))
                                                .child(
                                                    div()
                                                        .text_color(rgb(theme.text_primary))
                                                        .child("Termis"),
                                                )
                                                .child(div().text_color(rgb(theme.accent)).child(">_|")),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.text_muted))
                                        .child(if locale == Locale::ZhCn {
                                            "点击快速连接"
                                        } else {
                                            "Click to connect"
                                        }),
                                ),
                        )
                        .child(shell_chips)
                        .child(
                            div()
                                .id("welcome-ctrl-k-hint")
                                .pt(px(8.0))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, window, cx| {
                                        let input = cx.new(|cx| {
                                            TextInput::new("搜索终端、主机或分组...", cx)
                                        });
                                        input.read(cx).focus_handle().clone().focus(window, cx);
                                        this.modal = ActiveModal::QuickSearch {
                                            input,
                                            selected_idx: 0,
                                        };
                                        cx.notify();
                                    }),
                                )
                                .child(if locale == Locale::ZhCn {
                                    "或按"
                                } else {
                                    "or press"
                                })
                                .child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(2.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_secondary))
                                        .child("Ctrl+K"),
                                )
                                .child(if locale == Locale::ZhCn {
                                    "搜索终端与主机"
                                } else {
                                    "to search terminals and hosts"
                                }),
                        )
                }
            }
        };

        // ── 5. Bottom Status Bar (24px) ──
        let active_latency_ms = active_tab_idx.and_then(|idx| {
            if let TabBody::Terminal {
                host_id: Some(ref hid),
                ..
            } = self.tabs[idx].body
            {
                self.host_latency_ms.get(hid).copied()
            } else {
                None
            }
        });
        let active_uptime_str = active_tab_idx.and_then(|idx| {
            if matches!(self.tabs[idx].body, TabBody::Terminal { .. }) {
                self.tab_opened_at.get(&self.tabs[idx].id).map(|started| {
                    let secs = started.elapsed().as_secs();
                    let h = secs / 3600;
                    let m = (secs % 3600) / 60;
                    let s = secs % 60;
                    format!("{h:02}:{m:02}:{s:02}")
                })
            } else {
                None
            }
        });

        let status_left = if active_tab_idx.is_none() {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().text_color(rgb(theme.text_muted)).child("无活动会话"))
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgb(theme.success)),
                )
                .child(
                    div()
                        .text_color(rgb(theme.text_secondary))
                        .child(active_title_label),
                )
                .child(
                    div()
                        .px(px(5.0))
                        .py(px(0.5))
                        .rounded(px(3.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .text_size(px(10.0))
                        .text_color(rgb(theme.text_secondary))
                        .child(active_kind_badge),
                )
                .children(active_latency_ms.map(|ms| {
                    let lat_col = if ms < 100 {
                        theme.success
                    } else if ms < 250 {
                        theme.warning
                    } else {
                        theme.danger
                    };
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .text_color(rgb(lat_col))
                        .child(icon(ICON_ACTIVITY, 11.0, lat_col))
                        .child(format!("{ms}ms"))
                }))
                .children(active_uptime_str.map(|up| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.0))
                        .text_color(rgb(theme.text_muted))
                        .child(icon(ICON_CLOCK, 11.0, theme.text_muted))
                        .child(up)
                }))
        };

        let status_bar = div()
            .h(px(24.0))
            .w_full()
            .flex_shrink_0()
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(theme.bg_sidebar))
            .border_t_1()
            .border_color(rgb(theme.border))
            .text_size(px(11.0))
            .text_color(rgb(theme.text_muted))
            .child(status_left)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_color(if self.mcp_handle.is_some() {
                                rgb(theme.success)
                            } else {
                                rgb(theme.text_muted)
                            })
                            .child(if self.mcp_handle.is_some() {
                                format!("● MCP :{}", self.settings.mcp.port)
                            } else {
                                "○ MCP".into()
                            }),
                    )
                    .child(format!(
                        "{} {}",
                        self.tabs.len(),
                        t(locale, "sessions")
                    )),
            );

        let mut middle_row = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row();

        if !self.sftp_only {
            middle_row = middle_row.child(activity_bar);
        }

        if let Some(sb) = sidebar_el {
            let cur_sw = self.sidebar_width;
            middle_row = middle_row.child(sb).child(
                div()
                    .id("resize-left-sidebar")
                    .w(px(4.0))
                    .h_full()
                    .flex_shrink_0()
                    .bg(rgb(theme.border))
                    .cursor_col_resize()
                    .hover(move |s| s.bg(rgb(theme.accent)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                            cx.stop_propagation();
                            let x: f32 = ev.position.x.into();
                            this.active_resize = Some(ActiveResize::LeftSidebar {
                                start_x: x,
                                start_w: cur_sw,
                            });
                            cx.notify();
                        }),
                    ),
            );
        }

        let mut center_col = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col();

        for (_plg, contrib) in self.slot_contributions(PluginSlot::WorkspaceHeader) {
            if contrib.id == "header.broadcast_bar" {
                if let Some(bcast) = self.render_broadcast_bar(theme, cx) {
                    center_col = center_col.child(bcast);
                }
            }
        }

        if self.panes.len() > 1 {
            center_col = center_col.child(self.render_split_tree(&self.split_root, &theme, locale, cx));
        } else {
            center_col = center_col.child(tab_bar).child(main_area);
        }
        middle_row = middle_row.child(center_col);

        if let Some(right_sb) = self.render_right_sidebar(theme, locale, cx) {
            let cur_rw = self.right_sidebar_width;
            middle_row = middle_row
                .child(
                    div()
                        .id("resize-right-sidebar")
                        .w(px(4.0))
                        .h_full()
                        .flex_shrink_0()
                        .bg(rgb(theme.border))
                        .cursor_col_resize()
                        .hover(move |s| s.bg(rgb(theme.accent)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _w, cx| {
                                cx.stop_propagation();
                                let x: f32 = ev.position.x.into();
                                this.active_resize = Some(ActiveResize::RightSidebar {
                                    start_x: x,
                                    start_w: cur_rw,
                                });
                                cx.notify();
                            }),
                        ),
                )
                .child(right_sb);
        }

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_canvas))
            .text_color(rgb(theme.text_primary))
            .on_key_down(cx.listener(Self::on_global_key_down))
            .drag_over::<crate::sftp_panel::DragLocalFiles>(|s, dragged, _, _| {
                if let Ok(mut g) = dragged.hover_hint.lock() {
                    *g = None;
                }
                s
            })
            .drag_over::<crate::sftp_panel::DragRemoteFiles>(|s, dragged, _, _| {
                if let Ok(mut g) = dragged.hover_hint.lock() {
                    *g = None;
                }
                s
            })
            .on_drag_move::<DragSftpTab>(cx.listener(
                |this, ev: &gpui::DragMoveEvent<DragSftpTab>, window, cx| {
                    let drag = ev.drag(cx);
                    let cur_x: f32 = ev.event.position.x.into();
                    let cur_y: f32 = ev.event.position.y.into();
                    let vp = window.viewport_size();
                    let vw: f32 = vp.width.into();
                    let vh: f32 = vp.height.into();
                    let near_edge = cur_x <= 32.0
                        || cur_y <= 22.0
                        || cur_x >= vw - 32.0
                        || cur_y >= vh - 32.0;
                    let pulled_down = cur_y > 140.0;
                    let armed = near_edge || pulled_down;
                    if let Ok(mut g) = drag.hover_hint.lock() {
                        *g = if armed {
                            Some(if drag.sftp_only {
                                format!("松手移回 AirTermis 主窗口 · {}", drag.title)
                            } else {
                                format!("松手拆出到独立 AirTermis SFTP · {}", drag.title)
                            })
                        } else {
                            None
                        };
                    }
                    this.dragging_sftp_tab = Some((drag.tab_id, armed));
                    // 启动跨窗口桌面置顶跟随浮窗，鼠标拖出窗口外依然可见且松手立刻触发
                    if !this
                        .desktop_drag_active
                        .swap(true, std::sync::atomic::Ordering::Relaxed)
                    {
                        let tab_id_d = drag.tab_id;
                        let sftp_only_d = drag.sftp_only;
                        let pill_label = if sftp_only_d {
                            format!("松手移回 AirTermis 主窗口 · {}", drag.title)
                        } else {
                            format!("松手拆出到独立 AirTermis SFTP · {}", drag.title)
                        };
                        let flag = this.desktop_drag_active.clone();
                        let rx = spawn_desktop_drag_tracker(
                            pill_label,
                            drag.bg,
                            drag.border,
                            drag.fg,
                            flag,
                        );
                        cx.spawn_in(window, async move |this, cx| {
                            let released_outside = cx
                                .background_executor()
                                .spawn(async move { rx.recv().unwrap_or(false) })
                                .await;
                            if released_outside {
                                let _ = this.update_in(cx, |this, window, cx| {
                                    this.dragging_sftp_tab = None;
                                    if sftp_only_d {
                                        this.dock_sftp_tab_to_main(tab_id_d, window, cx);
                                    } else {
                                        this.detach_sftp_tab_to_standalone(tab_id_d, window, cx);
                                    }
                                });
                            }
                        })
                        .detach();
                    }
                },
            ))
            .on_drop(cx.listener(|this, drag: &DragSftpTab, window, cx| {
                this.desktop_drag_active
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                if let Some((tab_id, armed)) = this.dragging_sftp_tab.take() {
                    if armed && tab_id == drag.tab_id {
                        if this.sftp_only {
                            this.dock_sftp_tab_to_main(tab_id, window, cx);
                        } else {
                            this.detach_sftp_tab_to_standalone(tab_id, window, cx);
                        }
                    }
                }
            }))
            .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, window, cx| {
                if ev.pressed_button != Some(MouseButton::Left) {
                    if let Some((tab_id, armed)) = this.dragging_sftp_tab.take() {
                        if armed {
                            if this.sftp_only {
                                this.dock_sftp_tab_to_main(tab_id, window, cx);
                            } else {
                                this.detach_sftp_tab_to_standalone(tab_id, window, cx);
                            }
                            return;
                        }
                    }
                }
                let Some(resize) = this.active_resize.clone() else {
                    return;
                };
                let cur_x: f32 = ev.position.x.into();
                let cur_y: f32 = ev.position.y.into();
                match resize {
                    ActiveResize::PaneSplit { path, vertical, start_position, start_ratio, extent } => {
                        let current = if vertical { cur_y } else { cur_x };
                        let usable = (extent - 4.0).max(1.0);
                        this.split_root.set_ratio(&path, start_ratio + (current - start_position) / usable);
                        this.pane_tab_layouts.borrow_mut().clear();
                    }
                    ActiveResize::LeftSidebar { start_x, start_w } => {
                        this.sidebar_width = (start_w + (cur_x - start_x)).clamp(170.0, 440.0);
                    }
                    ActiveResize::RightSidebar { start_x, start_w } => {
                        this.right_sidebar_width = (start_w - (cur_x - start_x)).clamp(240.0, 560.0);
                    }
                    ActiveResize::SftpSplit {
                        start_x,
                        start_ratio,
                        total_w,
                    } => {
                        let denom = total_w.max(300.0);
                        let delta = (cur_x - start_x) / denom;
                        this.sftp_split_ratio = (start_ratio + delta).clamp(0.22, 0.78);
                    }
                    ActiveResize::SftpDrawer { start_y, start_h } => {
                        this.sftp_drawer_height = (start_h - (cur_y - start_y)).clamp(90.0, 420.0);
                    }
                    ActiveResize::SftpCol {
                        tab_id,
                        is_remote,
                        col_idx,
                        start_x,
                        start_widths,
                        pane_w,
                    } => {
                        let delta = (cur_x - start_x) / pane_w.max(240.0);
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            if is_remote {
                                let next = (col_idx + 1).min(4);
                                let a = (start_widths[col_idx] + delta).clamp(0.08, 0.75);
                                let actual_delta = a - start_widths[col_idx];
                                let b = (start_widths[next] - actual_delta).clamp(0.08, 0.75);
                                let applied = start_widths[next] - b;
                                s.remote_col_widths = start_widths;
                                s.remote_col_widths[col_idx] = start_widths[col_idx] + applied;
                                s.remote_col_widths[next] = b;
                            } else if col_idx < 2 {
                                let next = col_idx + 1;
                                let a = (start_widths[col_idx] + delta).clamp(0.10, 0.75);
                                let actual_delta = a - start_widths[col_idx];
                                let b = (start_widths[next] - actual_delta).clamp(0.10, 0.75);
                                let applied = start_widths[next] - b;
                                s.local_col_widths[col_idx] = start_widths[col_idx] + applied;
                                s.local_col_widths[next] = b;
                            }
                        }
                    }
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev, window, cx| {
                    if let Some((tab_id, armed)) = this.dragging_sftp_tab.take() {
                        if armed {
                            if this.sftp_only {
                                this.dock_sftp_tab_to_main(tab_id, window, cx);
                            } else {
                                this.detach_sftp_tab_to_standalone(tab_id, window, cx);
                            }
                        }
                    }
                    if let Some(finished) = this.active_resize.take() {
                        match finished {
                            ActiveResize::LeftSidebar { .. }
                            | ActiveResize::RightSidebar { .. }
                            | ActiveResize::SftpSplit { .. }
                            | ActiveResize::SftpDrawer { .. } => {
                                this.settings.sidebar_width = this.sidebar_width;
                                this.settings.right_sidebar_width = this.right_sidebar_width;
                                this.settings.sftp_split_ratio = this.sftp_split_ratio;
                                this.settings.sftp_drawer_height = this.sftp_drawer_height;
                                this.persist_settings();
                            }
                            _ => {}
                        }
                        cx.notify();
                    }
                }),
            )
            .child(title_bar)
            .child(middle_row)
            .child(status_bar);

        if let Some(modal_overlay) = self.render_active_modal(theme, locale, cx) {
            root = root.child(modal_overlay);
        }

        if let Some(ctx_menu) = self.render_context_menu(theme, window, cx) {
            root = root.child(ctx_menu);
        }

        if let Some(toasts_layer) = self.render_toasts(&theme, cx) {
            root = root.child(toasts_layer);
        }

        root
    }
}

