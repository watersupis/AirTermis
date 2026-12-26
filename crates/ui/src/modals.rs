use crate::icons::{
    ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CLOSE, ICON_CMD, ICON_COPY, ICON_DOWNLOAD,
    ICON_FOLDER, ICON_GITHUB, ICON_INFO, ICON_LOGS, ICON_PALETTE, ICON_PLUS, ICON_POWERSHELL,
    ICON_REFRESH, ICON_RESTORE, ICON_SERVER, ICON_SETTINGS, ICON_TERMINAL, ICON_UPLOAD, ICON_WSL,
    icon,
};
use crate::scrollbar::{render_v_scrollbar, wrap_v_scroll};
use crate::workspace::{
    ActiveModal, HyperShellWorkspace, SessionKind, SettingsSection, parse_hex_color,
};
use gpui::{
    AppContext, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    PathPromptOptions, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};
use hypershell_core::{
    AppTheme, Locale, ThemeVariant, all_themes, builtin_terminal_themes, config_dir, db_path, t,
};
use hypershell_plugins::PluginSlot;

const HOST_COLORS: &[&str] = &[
    "#ef4444", "#f97316", "#eab308", "#22c55e", "#0284c7", "#3b82f6", "#8b5cf6", "#ec4899",
];

fn color_dot_ring(
    id: impl Into<gpui::ElementId>,
    col_u32: u32,
    selected: bool,
    theme: &AppTheme,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .w(px(22.0))
        .h(px(22.0))
        .rounded_full()
        .border_1()
        .border_color(rgba(if selected {
            (theme.accent << 8) | 0xff
        } else {
            (col_u32 << 8) | 0x45
        }))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(div().w(px(14.0)).h(px(14.0)).rounded_full().bg(rgb(col_u32)))
}

fn color_clear_ring(
    id: impl Into<gpui::ElementId>,
    selected: bool,
    theme: &AppTheme,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .w(px(22.0))
        .h(px(22.0))
        .rounded_full()
        .bg(rgb(theme.bg_canvas))
        .border_1()
        .border_color(rgb(if selected {
            theme.accent
        } else {
            theme.border
        }))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.0))
        .text_color(rgb(theme.text_muted))
        .cursor_pointer()
        .child("⊘")
}

fn checkbox_box(checked: bool, theme: &AppTheme) -> Div {
    div()
        .w(px(16.0))
        .h(px(16.0))
        .rounded(px(4.0))
        .bg(rgb(if checked { theme.accent } else { theme.bg_canvas }))
        .border_1()
        .border_color(rgb(if checked { theme.accent } else { theme.border }))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.0))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(0xffffff))
        .child(if checked { "✓" } else { "" })
}

fn scan_ssh_key_files() -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(ssh_dir) = dirs::home_dir().map(|h| h.join(".ssh")) {
        if let Ok(rd) = std::fs::read_dir(&ssh_dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if !name.ends_with(".pub")
                        && name != "known_hosts"
                        && name != "known_hosts.old"
                        && name != "config"
                        && name != "authorized_keys"
                    {
                        keys.push(p.display().to_string());
                    }
                }
            }
        }
    }
    keys.sort();
    keys
}

fn mask_secret_token(tok: &str) -> String {
    let chars: Vec<char> = tok.chars().collect();
    if chars.len() <= 12 {
        return "•".repeat(chars.len().max(8));
    }
    let head: String = chars[..6].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}••••••••••••••{tail}")
}

fn toggle_switch(
    id: impl Into<gpui::ElementId>,
    checked: bool,
    theme: &AppTheme,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .w(px(36.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded_full()
        .flex()
        .items_center()
        .cursor_pointer()
        .bg(rgb(if checked { theme.accent } else { theme.border }))
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded_full()
                .bg(rgb(0xffffff))
                .ml(px(if checked { 16.0 } else { 0.0 })),
        )
}

#[allow(dead_code)]
fn dropdown_btn(
    id: impl Into<gpui::ElementId>,
    label: impl Into<String>,
    theme: &AppTheme,
) -> gpui::Stateful<Div> {
    let bg_hover = theme.bg_hover;
    div()
        .id(id)
        .w(px(140.0))
        .h(px(28.0))
        .px(px(10.0))
        .rounded(px(6.0))
        .bg(rgb(theme.bg_surface))
        .border_1()
        .border_color(rgb(theme.border))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .text_xs()
        .text_color(rgb(theme.text_primary))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(bg_hover)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(label.into()),
        )
        .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted))
}

fn stepper_box<F1, F2>(
    id_dec: impl Into<gpui::ElementId>,
    id_inc: impl Into<gpui::ElementId>,
    value_text: impl Into<String>,
    theme: &AppTheme,
    on_dec: F1,
    on_inc: F2,
) -> Div
where
    F1: Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    F2: Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) + 'static,
{
    let bg_hover = theme.bg_hover;
    div()
        .w(px(140.0))
        .h(px(28.0))
        .rounded(px(6.0))
        .bg(rgb(theme.bg_surface))
        .border_1()
        .border_color(rgb(theme.border))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(
            div()
                .id(id_dec)
                .w(px(30.0))
                .h_full()
                .border_r_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(theme.text_primary))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(bg_hover)))
                .on_mouse_down(MouseButton::Left, on_dec)
                .child("-"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .justify_center()
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .text_xs()
                .text_color(rgb(theme.text_primary))
                .child(value_text.into()),
        )
        .child(
            div()
                .id(id_inc)
                .w(px(30.0))
                .h_full()
                .border_l_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(theme.text_primary))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(bg_hover)))
                .on_mouse_down(MouseButton::Left, on_inc)
                .child("+"),
        )
}

fn setting_row(
    title: &str,
    desc: &str,
    theme: &AppTheme,
    control: impl gpui::IntoElement,
) -> Div {
    div()
        .py(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme.text_primary))
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_muted))
                        .child(desc.to_string()),
                ),
        )
        .child(div().flex_shrink_0().child(control))
}

impl HyperShellWorkspace {
    pub(crate) fn render_select_dropdown<T, F>(
        &self,
        id: &'static str,
        current_value: T,
        options: Vec<(T, &'static str)>,
        theme: &AppTheme,
        cx: &mut Context<Self>,
        on_select: F,
    ) -> Div
    where
        T: Copy + PartialEq + 'static,
        F: Fn(&mut Self, T, &mut Context<Self>) + Clone + 'static,
    {
        self.render_select_dropdown_width(id, 140.0, current_value, options, theme, cx, on_select)
    }

    pub(crate) fn render_select_dropdown_width<T, F>(
        &self,
        id: &'static str,
        width: f32,
        current_value: T,
        options: Vec<(T, &'static str)>,
        theme: &AppTheme,
        cx: &mut Context<Self>,
        on_select: F,
    ) -> Div
    where
        T: Copy + PartialEq + 'static,
        F: Fn(&mut Self, T, &mut Context<Self>) + Clone + 'static,
    {
        let is_open = self.open_dropdown_id == Some(id);
        let current_label = options
            .iter()
            .find(|(v, _)| *v == current_value)
            .map(|(_, l)| *l)
            .unwrap_or("—");
        let theme_c = *theme;

        let trigger = div()
            .id(id)
            .w(px(width))
            .h(px(28.0))
            .px(px(10.0))
            .rounded(px(6.0))
            .bg(rgb(theme_c.bg_surface))
            .border_1()
            .border_color(rgb(if is_open { theme_c.accent } else { theme_c.border }))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .text_xs()
            .text_color(rgb(theme_c.text_primary))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _ev, _w, cx| {
                    cx.stop_propagation();
                    this.monitor_state.host_dropdown_open = false;
                    this.ops_state.host_dropdown_open = false;
                    this.container_state.host_dropdown_open = false;
                    if this.open_dropdown_id == Some(id) {
                        this.open_dropdown_id = None;
                    } else {
                        this.open_dropdown_id = Some(id);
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
                    .child(current_label),
            )
            .child(icon(ICON_CHEVRON_DOWN, 12.0, theme_c.text_muted));

        let mut wrapper = div().relative().w(px(width)).child(trigger);

        if is_open {
            let mut menu = div()
                .absolute()
                .top(px(30.0))
                .left_0()
                .w(px(width))
                .rounded(px(4.0))
                .overflow_hidden()
                .bg(rgb(theme_c.bg_surface))
                .border_1()
                .border_color(rgb(theme_c.border))
                .shadow_md()
                .occlude()
                .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| cx.stop_propagation())
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

            for (idx, (val, lbl)) in options.into_iter().enumerate() {
                let selected = val == current_value;
                let cb = on_select.clone();
                menu = menu.child(
                    div()
                        .id((id, idx))
                        .w_full()
                        .px(px(10.0))
                        .py(px(6.0))
                        .bg(rgb(if selected {
                            theme_c.accent
                        } else {
                            theme_c.bg_surface
                        }))
                        .text_xs()
                        .text_color(rgb(if selected {
                            0xffffff
                        } else {
                            theme_c.text_primary
                        }))
                        .cursor_pointer()
                        .hover(move |s| {
                            if selected {
                                s
                            } else {
                                s.bg(rgb(theme_c.bg_hover))
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                cx.stop_propagation();
                                this.open_dropdown_id = None;
                                cb(this, val, cx);
                            }),
                        )
                        .child(lbl),
                );
            }

            wrapper = wrapper.child(gpui::deferred(menu).with_priority(10));
        }

        wrapper
    }

    pub(crate) fn render_active_modal(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let dialog = match &self.modal {
            ActiveModal::None => return None,
            ActiveModal::HostForm(form) => self.render_host_form_modal(form, theme, locale, cx),
            ActiveModal::LocalProfileForm(form) => {
                self.render_local_profile_modal(form, theme, locale, cx)
            }
            ActiveModal::HostProperties(host_id) => {
                self.render_host_properties_modal(host_id, theme, cx)
            }
            ActiveModal::ConnectionHistory(host_id) => {
                self.render_connection_history_modal(host_id.as_deref(), theme, cx)
            }
            ActiveModal::SftpRemoteProps {
                entry,
                pending_mode,
                ..
            } => self.render_sftp_remote_props_modal(entry, *pending_mode, theme, cx),
            ActiveModal::SftpDeleteConfirm {
                tab_id,
                is_remote,
                items,
            } => self.render_sftp_delete_confirm_modal(*tab_id, *is_remote, items, theme, cx),
            ActiveModal::SftpConflict {
                direction,
                target_dir,
                conflicts,
                decide_each,
                ..
            } => self.render_sftp_conflict_modal(*direction, target_dir, conflicts, *decide_each, theme, cx),
            ActiveModal::Settings(section) => {
                self.render_settings_modal(*section, theme, locale, cx)
            }
            ActiveModal::QuickSearch { input, selected_idx } => {
                self.render_quick_search_modal(input, *selected_idx, theme, locale, cx)
            }
            ActiveModal::Workspaces(name_input) => {
                self.render_workspaces_modal(name_input, theme, cx)
            }
            ActiveModal::Recordings(preview) => {
                self.render_recordings_modal(preview, theme, cx)
            }
            ActiveModal::OpsDetail { title, rows } => {
                self.render_ops_detail_modal(title, rows, theme, cx)
            }
            ActiveModal::PluginRestartRequired { force_mandatory } => {
                self.render_plugin_restart_modal(*force_mandatory, theme, cx)
            }
            ActiveModal::QuickCmdConfirm {
                snippet_id,
                title,
                command,
                execute_enter,
            } => self.render_quick_cmd_confirm_modal(
                snippet_id.as_deref(),
                title,
                command,
                *execute_enter,
                theme,
                cx,
            ),
            ActiveModal::SftpHashToolConfirm { decision, message, install_failed } => {
                self.render_sftp_hash_tool_confirm_modal(decision.clone(), message, *install_failed, theme, cx)
            }
        };

        let block_backdrop_close = matches!(
            self.modal,
            ActiveModal::PluginRestartRequired {
                force_mandatory: true
            } | ActiveModal::SftpHashToolConfirm { .. }
        );

        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| {
                    cx.stop_propagation();
                })
                .bg(rgba(0x00000066))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _window, cx| {
                        if !block_backdrop_close {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }
                    }),
                )
                .child(dialog),
        )
    }

    fn render_plugin_restart_modal(
        &self,
        force_mandatory: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.text_primary))
                    .child(if force_mandatory {
                        "需要立即重启 HyperShell"
                    } else {
                        "插件变更需要重启生效"
                    }),
            );

        if !force_mandatory {
            header = header.child(
                div()
                    .id("plugin-restart-close-x")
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
                        cx.listener(|this, _ev, _w, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
            );
        }

        let mut footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.0));

        if !force_mandatory {
            footer = footer.child(
                div()
                    .id("plugin-restart-later")
                    .px(px(14.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_secondary))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child("稍后重启"),
            );
        }

        footer = footer.child(
            div()
                .id("plugin-restart-now")
                .px(px(16.0))
                .py(px(7.0))
                .rounded(px(6.0))
                .bg(rgb(theme.accent))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(0xffffff))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, _cx| {
                        this.restart_application();
                    }),
                )
                .child("立即重启软件"),
        );

        div()
            .w(px(440.0))
            .p(px(20.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .on_mouse_down(MouseButton::Left, |_ev, _window, cx| {
                cx.stop_propagation();
            })
            .child(header)
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_secondary))
                    .child(if force_mandatory {
                        "检测到您已对插件执行了安装、更新、卸载或启停操作。关闭插件管理前必须重启软件，以确保所有插件权限、接口与界面状态完全生效。"
                    } else {
                        "插件状态已更新，需要重启软件后完全生效。若您还需要继续操作其他插件，可点击右上角关闭或「稍后重启」，关闭插件管理页签时会再次提示重启。"
                    }),
            )
            .child(footer)
    }

    fn render_quick_cmd_confirm_modal(
        &self,
        snippet_id: Option<&str>,
        title: &str,
        command: &str,
        execute_enter: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_broadcast = self.broadcast_enabled;
        let target_desc = if is_broadcast {
            let names: Vec<String> = self
                .tabs
                .iter()
                .filter(|t| self.broadcast_target_tabs.contains(&t.id))
                .map(|t| t.title.to_string())
                .collect();
            if names.is_empty() {
                "广播模式：当前未选择任何目标终端".to_string()
            } else {
                format!("广播模式：将同步发送至 {} 个终端（{}）", names.len(), names.join("、"))
            }
        } else {
            let active_name = self
                .active_tab_id
                .and_then(|aid| self.tabs.iter().find(|t| t.id == aid))
                .map(|t| t.title.to_string())
                .unwrap_or_else(|| "当前终端".to_string());
            format!("目标终端：{active_name}")
        };

        let mut cmd_box = div()
            .id("qcmd-confirm-preview")
            .max_h(px(180.0))
            .p(px(10.0))
            .rounded(px(6.0))
            .bg(rgb(theme.bg_canvas))
            .border_1()
            .border_color(rgb(theme.border))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(3.0));
        for line in command.lines() {
            cmd_box = cmd_box.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_primary))
                    .child(line.to_string()),
            );
        }

        let sid_fill = snippet_id.map(|s| s.to_string());
        let cmd_fill = command.to_string();
        let sid_exec = snippet_id.map(|s| s.to_string());
        let cmd_exec = command.to_string();

        div()
            .w(px(460.0))
            .p(px(18.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .on_mouse_down(MouseButton::Left, |_ev, _w, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(format!("确认发送指令：{}", title)),
                    )
                    .child(
                        div()
                            .id("qcmd-confirm-close")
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
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            )
            .child(
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_broadcast {
                        theme.bg_active
                    } else {
                        theme.bg_canvas
                    }))
                    .border_1()
                    .border_color(rgb(if is_broadcast {
                        theme.accent
                    } else {
                        theme.border
                    }))
                    .text_xs()
                    .text_color(rgb(if is_broadcast {
                        theme.accent
                    } else {
                        theme.text_secondary
                    }))
                    .child(target_desc),
            )
            .child(wrap_v_scroll(
                cmd_box,
                &self.scroll_handle("modal:qcmd-confirm"),
                false,
                theme,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("qcmd-confirm-cancel")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_secondary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("取消"),
                    )
                    .child(
                        div()
                            .id("qcmd-confirm-fill")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    if let Some(ref sid) = sid_fill {
                                        this.record_quick_snippet_use(sid);
                                    }
                                    this.send_command_to_active_or_broadcast(&cmd_fill, false, cx);
                                }),
                            )
                            .child("仅填入"),
                    )
                    .child(
                        div()
                            .id("qcmd-confirm-send")
                            .px(px(14.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    if let Some(ref sid) = sid_exec {
                                        this.record_quick_snippet_use(sid);
                                    }
                                    this.send_command_to_active_or_broadcast(
                                        &cmd_exec,
                                        execute_enter,
                                        cx,
                                    );
                                }),
                            )
                            .child("确认发送"),
                    ),
            )
    }

    fn render_sftp_hash_tool_confirm_modal(
        &self,
        decision: std::sync::Arc<std::sync::atomic::AtomicU8>,
        message: &str,
        install_failed: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        use std::sync::atomic::Ordering;
        let skip = decision.clone();
        let install = decision.clone();
        let mut actions = div().flex().justify_end().gap(px(8.0))
            .child(div().id("sftp-hash-skip").px(px(12.0)).py(px(7.0))
                .rounded(px(6.0)).cursor_pointer().bg(rgb(theme.bg_hover))
                .text_color(rgb(theme.text_primary)).text_xs()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _w, cx| {
                    skip.store(2, Ordering::Release);
                    this.modal = ActiveModal::None;
                    cx.notify();
                })).child("暂不配置"));
        if !install_failed {
            actions = actions.child(div().id("sftp-hash-install").px(px(12.0)).py(px(7.0))
                .rounded(px(6.0)).cursor_pointer().bg(rgb(theme.accent))
                .text_color(rgb(theme.bg_canvas)).text_xs()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _w, cx| {
                    install.store(1, Ordering::Release);
                    this.modal = ActiveModal::None;
                    cx.notify();
                })).child("尝试安装"));
        }
        actions = actions.child(div().id("sftp-hash-helper").px(px(12.0)).py(px(7.0))
            .rounded(px(6.0)).cursor_pointer().bg(rgb(theme.bg_hover))
            .text_color(rgb(theme.text_primary)).text_xs()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _w, cx| {
                if !this.settings.sftp.sha256_helper_path.trim().is_empty() {
                    decision.store(3, Ordering::Release);
                    this.modal = ActiveModal::None;
                    cx.notify();
                    return;
                }
                let rx = cx.prompt_for_paths(PathPromptOptions {
                    files: true, directories: false, multiple: false,
                    prompt: Some("选择可信、适配远端系统的 sha256sum 程序并允许临时上传".into()),
                });
                let decision = decision.clone();
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = rx.await {
                        if let Some(path) = paths.first() {
                            let _ = this.update(cx, |this, cx| {
                                if !matches!(&this.modal, ActiveModal::SftpHashToolConfirm { decision: d, .. } if std::sync::Arc::ptr_eq(d, &decision)) {
                                    return;
                                }
                                this.settings.sftp.sha256_helper_path = path.display().to_string();
                                this.persist_settings();
                                decision.store(3, Ordering::Release);
                                this.modal = ActiveModal::None;
                                cx.notify();
                            });
                        }
                    }
                }).detach();
            })).child(if self.settings.sftp.sha256_helper_path.trim().is_empty() {
                "选择并允许临时程序"
            } else { "允许临时程序" }));
        div().w(px(540.0)).p(px(18.0)).rounded(px(12.0))
            .bg(rgb(theme.bg_surface)).border_1().border_color(rgb(theme.border))
            .shadow_lg().flex().flex_col().gap(px(12.0))
            .on_mouse_down(MouseButton::Left, |_ev, _w, cx| cx.stop_propagation())
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme.text_primary)).child("远端缺少 SHA-256 校验工具"))
            .child(div().text_xs().text_color(rgb(theme.text_secondary)).child(message.to_string()))
            .child(div().text_xs().text_color(rgb(theme.text_muted)).child(format!(
                "临时程序：{}", if self.settings.sftp.sha256_helper_path.is_empty() {
                    "尚未选择" } else { &self.settings.sftp.sha256_helper_path })))
            .child(actions)
    }

    fn render_host_form_modal(
        &self,
        form: &crate::workspace::HostFormState,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_edit = form.editing_id.is_some();
        let host_name_val = form.name.read(cx).value().to_string();
        let title_str = if is_edit {
            if host_name_val.trim().is_empty() {
                "编辑主机".to_string()
            } else {
                format!("编辑主机: {host_name_val}")
            }
        } else {
            "新建主机".to_string()
        };

        let field = |label: &str, input: gpui::Entity<crate::text_input::TextInput>| {
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme.text_primary))
                        .child(label.to_string()),
                )
                .child(input)
        };

        let section_label = |title: &str| {
            div()
                .pt(px(6.0))
                .pb(px(2.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.text_muted))
                .child(title.to_string())
        };

        // Available SSH keys for dropdown
        let mut scanned_keys = scan_ssh_key_files();
        let cur_key = form.identity_file.read(cx).value().trim().to_string();
        if !cur_key.is_empty() && !scanned_keys.contains(&cur_key) {
            scanned_keys.insert(0, cur_key.clone());
        }
        let mut key_items: Vec<(String, String)> =
            vec![(String::new(), "不使用已保存密钥".to_string())];
        for k in scanned_keys {
            key_items.push((k.clone(), k));
        }

        let auth_method = form.auth_method.clone();
        let auth_method_label = match auth_method.as_str() {
            "password" => "密码",
            "agent" => "SSH Agent",
            _ => "密钥文件",
        };
        let _cur_key_label = if cur_key.is_empty() {
            "不使用已保存密钥".to_string()
        } else {
            cur_key.clone()
        };
        let id_input_for_browse = form.identity_file.clone();
        let key_dd_open = self.open_dropdown_id == Some("host-ssh-key-dd");
        let method_dd_open = self.open_dropdown_id == Some("host-auth-method-dd");

        // Tags chips
        let mut tags_area = div().flex().flex_wrap().gap(px(6.0));
        if self.settings.host_tags_catalog.is_empty() && form.tags.is_empty() {
            tags_area = tags_area.child(
                div()
                    .w_full()
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("尚未定义标签。使用“管理标签”创建可重复使用的标签。"),
            );
        } else {
            let mut all_tags = self.settings.host_tags_catalog.clone();
            for t_tag in &form.tags {
                if !all_tags.contains(t_tag) {
                    all_tags.push(t_tag.clone());
                }
            }
            for (idx, tag_name) in all_tags.into_iter().enumerate() {
                let active = form.tags.contains(&tag_name);
                let tn = tag_name.clone();
                tags_area = tags_area.child(
                    div()
                        .id(("host-tag-chip", idx))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(4.0))
                        .bg(rgb(if active { theme.bg_active } else { theme.bg_canvas }))
                        .border_1()
                        .border_color(rgb(if active { theme.accent } else { theme.border }))
                        .text_xs()
                        .text_color(rgb(if active { theme.accent } else { theme.text_secondary }))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if let ActiveModal::HostForm(ref mut f) = this.modal {
                                    if let Some(pos) = f.tags.iter().position(|x| x == &tn) {
                                        f.tags.remove(pos);
                                    } else {
                                        f.tags.push(tn.clone());
                                    }
                                    cx.notify();
                                }
                            }),
                        )
                        .child(tag_name),
                );
            }
        }

        // Env vars section
        let mut env_body = div().flex().flex_col().gap(px(6.0));
        if form.env_expanded {
            env_body = env_body.child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("打开此主机的 SSH 终端会话时应用这些变量。"),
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
                                    .id(("host-env-del", idx))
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
                                            if let ActiveModal::HostForm(ref mut f) = this.modal {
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
                        .id("host-env-add")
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
                                if let ActiveModal::HostForm(ref mut f) = this.modal {
                                    f.env_vars.push((k, v));
                                    cx.notify();
                                }
                            }),
                        )
                        .child("添加变量"),
                ),
            );
        }

        let mut scroll_body = div()
            .id("host-form-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(20.0))
            .py(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            // === 连接 ===
            .child(section_label("连接"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("配置"),
                            )
                            .child(
                                div()
                                    .id("host-manage-profile-btn")
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.push_toast(
                                                crate::toast::ToastLevel::Info,
                                                "主机配置",
                                                "当前主机直接使用下方独立参数配置",
                                                cx,
                                            );
                                        }),
                                    )
                                    .child("管理配置"),
                            ),
                    )
                    .child(
                        div()
                            .h(px(32.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child("不使用配置")
                            .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
                    ),
            )
            .child(field("名称", form.name.clone()))
            .child(field("主机名", form.hostname.clone()))
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(div().flex_1().child(field("端口", form.port.clone())))
                    .child(div().flex_1().child(field("用户名", form.username.clone()))),
            )
            // === 身份验证 ===
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(section_label("身份验证"))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_primary))
                            .child("认证方式"),
                    )
                    .child(
                        div()
                            .id("host-auth-method-dd")
                            .w_full()
                            .h(px(32.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(if method_dd_open {
                                theme.accent
                            } else {
                                theme.border
                            }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    this.open_dropdown_id =
                                        if this.open_dropdown_id == Some("host-auth-method-dd") {
                                            None
                                        } else {
                                            Some("host-auth-method-dd")
                                        };
                                    cx.notify();
                                }),
                            )
                            .child(auth_method_label)
                            .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
                    )
                    .children(if method_dd_open {
                        let mut menu = div()
                            .w_full()
                            .p(px(4.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .shadow_md()
                            .flex()
                            .flex_col()
                            .gap(px(2.0));
                        for (idx, (code, lbl)) in [
                            ("key", "密钥文件"),
                            ("password", "密码"),
                            ("agent", "SSH Agent"),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let sel = auth_method == code;
                            let c_owned = code.to_string();
                            menu = menu.child(
                                div()
                                    .id(("host-auth-method-opt", idx))
                                    .px(px(8.0))
                                    .py(px(5.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(if sel {
                                        theme.bg_active
                                    } else {
                                        theme.bg_surface
                                    }))
                                    .text_xs()
                                    .text_color(rgb(if sel {
                                        theme.accent
                                    } else {
                                        theme.text_primary
                                    }))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            cx.stop_propagation();
                                            this.open_dropdown_id = None;
                                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                f.auth_method = c_owned.clone();
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(lbl),
                            );
                        }
                        Some(menu)
                    } else {
                        None
                    }),
            );

        if auth_method == "key" {
            scroll_body = scroll_body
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
                                .child("私钥文件"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().flex_1().child(form.identity_file.clone()))
                                .child(
                                    div()
                                        .id("host-ssh-key-dd")
                                        .w(px(30.0))
                                        .h(px(30.0))
                                        .rounded(px(6.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(if key_dd_open {
                                            theme.accent
                                        } else {
                                            theme.border
                                        }))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _w, cx| {
                                                cx.stop_propagation();
                                                this.open_dropdown_id =
                                                    if this.open_dropdown_id == Some("host-ssh-key-dd") {
                                                        None
                                                    } else {
                                                        Some("host-ssh-key-dd")
                                                    };
                                                cx.notify();
                                            }),
                                        )
                                        .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
                                )
                                .child(
                                    div()
                                        .id("host-browse-key-btn")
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
                                                    prompt: Some("选择 SSH 私钥文件".into()),
                                                });
                                                let ent = id_input_for_browse.clone();
                                                cx.spawn(async move |_this, cx| {
                                                    if let Ok(Ok(Some(paths))) = rx.await {
                                                        if let Some(p) = paths.first() {
                                                            let pstr = p.display().to_string();
                                                            let _ = ent.update(cx, |i, cx| {
                                                                i.set_value(pstr, cx);
                                                            });
                                                        }
                                                    }
                                                })
                                                .detach();
                                            }),
                                        )
                                        .child(icon(ICON_UPLOAD, 13.0, theme.text_secondary)),
                                ),
                        )
                        .children(if key_dd_open {
                            let mut menu = div()
                                .w_full()
                                .p(px(4.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.bg_surface))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .shadow_md()
                                .flex()
                                .flex_col()
                                .gap(px(2.0));
                            for (idx, (val, lbl)) in key_items.into_iter().enumerate() {
                                let sel = val == cur_key;
                                let v_c = val.clone();
                                menu = menu.child(
                                    div()
                                        .id(("host-ssh-key-opt", idx))
                                        .px(px(8.0))
                                        .py(px(5.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(if sel {
                                            theme.bg_active
                                        } else {
                                            theme.bg_surface
                                        }))
                                        .text_xs()
                                        .text_color(rgb(if sel {
                                            theme.accent
                                        } else {
                                            theme.text_primary
                                        }))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                cx.stop_propagation();
                                                this.open_dropdown_id = None;
                                                if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                    let ent = f.identity_file.clone();
                                                    ent.update(cx, |i, cx| {
                                                        i.set_value(v_c.clone(), cx)
                                                    });
                                                }
                                                cx.notify();
                                            }),
                                        )
                                        .child(lbl),
                                );
                            }
                            Some(menu)
                        } else {
                            None
                        }),
                )
                .child(field("私钥口令 (可选)", form.passphrase.clone()));
        } else if auth_method == "password" {
            scroll_body = scroll_body.child(field("密码", form.password.clone()));
        } else if auth_method == "agent" {
            let agent_detected = {
                #[cfg(windows)]
                {
                    std::path::Path::new(r"\\.\pipe\openssh-ssh-agent").exists()
                }
                #[cfg(not(windows))]
                {
                    std::env::var("SSH_AUTH_SOCK")
                        .map(|s| !s.trim().is_empty())
                        .unwrap_or(false)
                }
            };
            scroll_body = scroll_body.child(
                div()
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if agent_detected {
                                theme.success
                            } else {
                                theme.warning
                            }))
                            .child(if agent_detected {
                                "● 已检测到系统 SSH Agent 服务"
                            } else {
                                "● 未检测到运行中的系统 SSH Agent"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(
                                "SSH Agent 用于委托系统密钥代理（如 Windows OpenSSH Agent / Pageant）托管私钥并自动认证，无需在此填写私钥路径或重复输入口令。当前 Rust SSH 内核尚未接入 Agent 协议，请暂用“密钥文件”或“密码”认证。",
                            ),
                    ),
            );
        }

        // === 组织 ===
        scroll_body = scroll_body
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(section_label("组织"))
            .child(field("用户组", form.group.clone()))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("Tags"),
                            )
                            .child(
                                div()
                                    .id("host-manage-tags-btn")
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                f.managing_tags = !f.managing_tags;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child("管理标签"),
                            ),
                    )
                    .child(tags_area)
                    .children(if form.managing_tags {
                        Some(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().flex_1().child(form.tag_input.clone()))
                                .child(
                                    div()
                                        .id("host-tag-add-confirm")
                                        .px(px(10.0))
                                        .py(px(5.0))
                                        .rounded(px(5.0))
                                        .bg(rgb(theme.accent))
                                        .text_xs()
                                        .text_color(rgb(0xffffff))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _w, cx| {
                                                let new_tag = if let ActiveModal::HostForm(ref f) =
                                                    this.modal
                                                {
                                                    f.tag_input.read(cx).value().trim().to_string()
                                                } else {
                                                    String::new()
                                                };
                                                if !new_tag.is_empty() {
                                                    if !this
                                                        .settings
                                                        .host_tags_catalog
                                                        .contains(&new_tag)
                                                    {
                                                        this.settings
                                                            .host_tags_catalog
                                                            .push(new_tag.clone());
                                                        this.persist_settings();
                                                    }
                                                    if let ActiveModal::HostForm(ref mut f) =
                                                        this.modal
                                                    {
                                                        if !f.tags.contains(&new_tag) {
                                                            f.tags.push(new_tag);
                                                        }
                                                        let inp = f.tag_input.clone();
                                                        inp.update(cx, |i, cx| {
                                                            i.set_value(String::new(), cx)
                                                        });
                                                    }
                                                    cx.notify();
                                                }
                                            }),
                                        )
                                        .child("添加"),
                                ),
                        )
                    } else {
                        None
                    })
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(if form.tags.is_empty() {
                                "未选择标签。".to_string()
                            } else {
                                format!("已选择: {}", form.tags.join(", "))
                            }),
                    ),
            )
            // === 高级 ===
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(section_label("高级"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("host-env-toggle")
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    if let ActiveModal::HostForm(ref mut f) = this.modal {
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
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("环境变量"),
                            ),
                    )
                    .child(env_body),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(field("跳板机 (ProxyJump)", form.proxy_jump.clone()))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("SSH 跳板链。多级跳板请用逗号分隔（例如 bastion1,bastion2）。"),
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
                            .child("保活间隔"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().flex_1().child(form.keepalive_secs.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child("秒"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("留空使用默认值 (30 秒)，设为 0 可禁用。"),
                    ),
            )
            .child(
                div()
                    .id("host-chk-reconnect")
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                f.auto_reconnect = !f.auto_reconnect;
                                cx.notify();
                            }
                        }),
                    )
                    .child(checkbox_box(form.auto_reconnect, theme))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child("断开后自动重连"),
                    ),
            )
            .child(
                div()
                    .id("host-chk-tmux")
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                f.detect_tmux = !f.detect_tmux;
                                cx.notify();
                            }
                        }),
                    )
                    .child(checkbox_box(form.detect_tmux, theme))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child("连接后检测 tmux 会话"),
                    ),
            )
            .child(
                div()
                    .id("host-chk-runcmd")
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                f.show_running_cmd = !f.show_running_cmd;
                                cx.notify();
                            }
                        }),
                    )
                    .child(div().pt(px(2.0)).child(checkbox_box(form.show_running_cmd, theme)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child("在标签页标题显示运行中的命令"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("会话打开时向 bash/zsh 发送一行钩子命令。"),
                            ),
                    ),
            );

        div()
            .w(px(540.0))
            .max_h(px(680.0))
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
                            .child(title_str),
                    )
                    .child(
                        div()
                            .id("close-host-modal")
                            .p(px(4.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                    ),
            )
            .child(wrap_v_scroll(
                scroll_body,
                &self.scroll_handle("modal:host-editor"),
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
                                    .id("save-host-btn")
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
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.save_host_form(cx);
                                        }),
                                    )
                                    .child(if is_edit { "更新主机" } else { "添加主机" }),
                            )
                            .child(
                                div()
                                    .id("cancel-host-btn")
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
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t(locale, "Cancel")),
                            ),
                    )
                    .child(if is_edit {
                        div()
                            .id("delete-host-btn")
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
                                cx.listener(|this, _ev, _window, cx| {
                                    this.delete_editing_host(cx);
                                }),
                            )
                            .child(t(locale, "Delete"))
                    } else {
                        div().id("delete-host-placeholder")
                    }),
            )
    }

    fn render_local_profile_modal(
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

    fn render_settings_modal(
        &self,
        section: SettingsSection,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let right_pane = match section {
            SettingsSection::General => self.render_settings_general(theme, locale, cx),
            SettingsSection::Security => self.render_settings_security(theme, cx),
            SettingsSection::Terminal => self.render_settings_terminal(theme, cx),
            SettingsSection::Appearance => self.render_settings_appearance(theme, cx),
            SettingsSection::SshKeys => self.render_settings_ssh_keys(theme, cx),
            SettingsSection::HostImport => self.render_settings_host_import(theme, cx),
            SettingsSection::Sftp => self.render_settings_sftp(theme, cx),
            SettingsSection::Mcp => self.render_settings_mcp(theme, locale, cx),
            SettingsSection::Backup => self.render_settings_backup(theme, cx),
            SettingsSection::Updates => self.render_settings_updates(theme, cx),
            SettingsSection::About => self.render_settings_about(theme, cx),
        };

        let nav_item = |id: &'static str,
                        label: &'static str,
                        target: SettingsSection,
                        icon_path: &'static str| {
            let active = section == target;
            div()
                .id(id)
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(6.0))
                .border_l_2()
                .border_color(if active {
                    rgb(theme.accent)
                } else {
                    rgb(theme.bg_canvas)
                })
                .flex()
                .items_center()
                .gap(px(9.0))
                .cursor_pointer()
                .bg(if active {
                    rgb(theme.bg_active)
                } else {
                    rgb(theme.bg_canvas)
                })
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _window, cx| {
                        this.modal = ActiveModal::Settings(target);
                        if target == SettingsSection::SshKeys {
                            this.refresh_ssh_keys_cache(cx);
                        }
                        cx.notify();
                    }),
                )
                .child(icon(
                    icon_path,
                    14.0,
                    if active { theme.accent } else { theme.text_muted },
                ))
                .child(
                    div()
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active {
                            rgb(theme.accent)
                        } else {
                            rgb(theme.text_primary)
                        })
                        .child(t(locale, label)),
                )
        };

        div()
            .w(px(740.0))
            .h(px(540.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_canvas))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .h(px(46.0))
                    .px(px(20.0))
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
                            .child("Settings"),
                    )
                    .child(
                        div()
                            .id("close-settings")
                            .p(px(4.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child({
                        let nav_scroll = self.scroll_handle("modal:settings-nav");
                        div()
                            .relative()
                            .w(px(176.0))
                            .flex_shrink_0()
                            .border_r_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id("settings-nav-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .p(px(12.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .overflow_y_scroll()
                                    .track_scroll(&nav_scroll)
                            .child(nav_item("set-gen", "General", SettingsSection::General, ICON_SETTINGS))
                            .child(nav_item("set-sec", "Security", SettingsSection::Security, ICON_LOGS))
                            .child(nav_item("set-term", "Terminal", SettingsSection::Terminal, ICON_TERMINAL))
                            .child(nav_item("set-app", "Appearance", SettingsSection::Appearance, ICON_PALETTE))
                            .child(nav_item("set-keys", "SSH Keys", SettingsSection::SshKeys, ICON_SERVER))
                            .child(nav_item("set-imp", "Host Import", SettingsSection::HostImport, ICON_DOWNLOAD))
                            .children(
                                self.slot_contributions(PluginSlot::SettingsTab)
                                    .into_iter()
                                    .enumerate()
                                    .map(|(idx, (plg, contrib))| {
                                        let icon_path =
                                            HyperShellWorkspace::plugin_icon_asset(contrib.icon.as_deref());
                                        let label = contrib.label.clone();
                                        let mapped_sec = match contrib.id.as_str() {
                                            "settings.sftp" => Some(SettingsSection::Sftp),
                                            "settings.mcp" => Some(SettingsSection::Mcp),
                                            _ => None,
                                        };
                                        if let Some(sec) = mapped_sec {
                                            let active = section == sec;
                                            div()
                                                .id(("set-plg-tab", idx))
                                                .px(px(10.0))
                                                .py(px(7.0))
                                                .rounded(px(6.0))
                                                .border_l_2()
                                                .border_color(if active {
                                                    rgb(theme.accent)
                                                } else {
                                                    rgb(theme.bg_canvas)
                                                })
                                                .flex()
                                                .items_center()
                                                .gap(px(9.0))
                                                .cursor_pointer()
                                                .bg(if active {
                                                    rgb(theme.bg_active)
                                                } else {
                                                    rgb(theme.bg_canvas)
                                                })
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _ev, _window, cx| {
                                                        this.modal = ActiveModal::Settings(sec);
                                                        cx.notify();
                                                    }),
                                                )
                                                .child(icon(
                                                    icon_path,
                                                    14.0,
                                                    if active {
                                                        theme.accent
                                                    } else {
                                                        theme.text_muted
                                                    },
                                                ))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(if active {
                                                            FontWeight::SEMIBOLD
                                                        } else {
                                                            FontWeight::NORMAL
                                                        })
                                                        .text_color(rgb(if active {
                                                            theme.accent
                                                        } else {
                                                            theme.text_secondary
                                                        }))
                                                        .child(label),
                                                )
                                        } else {
                                            let pid = plg.id.clone();
                                            let cid = contrib.id.clone();
                                            div()
                                                .id(("set-plg-tab", idx))
                                                .px(px(10.0))
                                                .py(px(7.0))
                                                .rounded(px(6.0))
                                                .border_l_2()
                                                .border_color(rgb(theme.bg_canvas))
                                                .flex()
                                                .items_center()
                                                .gap(px(9.0))
                                                .cursor_pointer()
                                                .bg(rgb(theme.bg_canvas))
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _ev, _window, cx| {
                                                        this.invoke_plugin_contribution(
                                                            &pid, &cid, None, cx,
                                                        );
                                                    }),
                                                )
                                                .child(icon(icon_path, 14.0, theme.text_muted))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(theme.text_secondary))
                                                        .child(label),
                                                )
                                        }
                                    }),
                            )
                            .child(nav_item("set-bak", "Backup", SettingsSection::Backup, ICON_LOGS))
                            .child(nav_item("set-upd", "Updates", SettingsSection::Updates, ICON_REFRESH))
                            .child(nav_item("set-about", "About", SettingsSection::About, ICON_INFO)),
                            )
                            .children(render_v_scrollbar(&nav_scroll, theme))
                    })
                    .child(wrap_v_scroll(
                        div()
                            .id("settings-body-scroll")
                            .min_w_0()
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .p(px(20.0))
                            .overflow_y_scroll()
                            .child(right_pane),
                        &self.scroll_handle("modal:settings-body"),
                        true,
                        theme,
                    )),
            )
    }

    fn render_quick_search_modal(
        &self,
        input: &gpui::Entity<crate::text_input::TextInput>,
        selected_idx: usize,
        theme: &AppTheme,
        _locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = input.read(cx).value().trim().to_ascii_lowercase();
        let mut results = div()
            .id("qs-results-scroll")
            .max_h(px(320.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .py(px(4.0));

        let mut flat_idx: usize = 0;

        for tab in self.tabs.iter().filter(|tab| {
            matches!(tab.kind, SessionKind::Local | SessionKind::Ssh)
                && (query.is_empty() || tab.title.to_ascii_lowercase().contains(&query))
        }) {
            let is_sel = flat_idx == selected_idx;
            let tab_id = tab.id;
            let title = tab.title.clone();
            let row_idx = flat_idx;
            flat_idx += 1;
            results = results.child(
                div()
                    .id(("qs-item", row_idx))
                    .mx(px(6.0))
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_sel { theme.bg_active } else { theme.bg_surface }))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .hover(move |st| st.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.select_tab(tab_id, window, cx);
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_TERMINAL, 14.0, theme.text_secondary))
                    .child(div().text_xs().text_color(rgb(theme.text_primary)).child(title))
                    .child(
                        div()
                            .ml_auto()
                            .text_size(px(10.0))
                            .text_color(rgb(theme.text_muted))
                            .child("已打开"),
                    ),
            );
        }

        for host in &self.ssh_hosts {
            if !query.is_empty()
                && !host.name.to_ascii_lowercase().contains(&query)
                && !host.hostname.to_ascii_lowercase().contains(&query)
                && !host.group_name.to_ascii_lowercase().contains(&query)
                && !host.username.to_ascii_lowercase().contains(&query)
            {
                continue;
            }
            let is_sel = flat_idx == selected_idx;
            let h = host.clone();
            let row_idx = flat_idx;
            flat_idx += 1;
            results = results.child(
                div()
                    .id(("qs-item", row_idx))
                    .mx(px(6.0))
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_sel {
                        theme.bg_active
                    } else {
                        theme.bg_surface
                    }))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .hover(move |st| st.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.modal = ActiveModal::None;
                            this.open_ssh_tab(h.clone(), window, cx);
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .w(px(3.0))
                                    .h(px(26.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(rgb(if is_sel {
                                        theme.accent
                                    } else {
                                        theme.bg_surface
                                    })),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(host.name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .px(px(7.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_secondary))
                            .child("SSH"),
                    ),
            );
        }

        {
            for shell in &self.local_shells {
                if !query.is_empty() && !shell.label.to_ascii_lowercase().contains(&query) {
                    continue;
                }
                let is_sel = flat_idx == selected_idx;
                let s = shell.clone();
                let row_idx = flat_idx;
                flat_idx += 1;
                results = results.child(
                    div()
                        .id(("qs-item", row_idx))
                        .mx(px(6.0))
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(if is_sel {
                            theme.bg_active
                        } else {
                            theme.bg_surface
                        }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .hover(move |st| st.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, window, cx| {
                                this.modal = ActiveModal::None;
                                this.open_local_tab(s.clone(), false, window, cx);
                            }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w(px(3.0))
                                        .h(px(22.0))
                                        .rounded_full()
                                        .flex_shrink_0()
                                        .bg(rgb(if is_sel {
                                            theme.accent
                                        } else {
                                            theme.bg_surface
                                        })),
                                )
                                .child(icon(ICON_TERMINAL, 14.0, theme.text_secondary))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme.text_primary))
                                        .child(shell.label.clone()),
                                ),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_size(px(10.0))
                                .text_color(rgb(theme.text_muted))
                                .child("LOCAL"),
                        ),
                );
            }
        }

        if flat_idx == 0 {
            results = results.child(
                div()
                    .py(px(24.0))
                    .flex()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("未找到匹配的终端或主机"),
            );
        }

        div()
            .w(px(480.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(12.0))
                    .py(px(10.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(icon(crate::icons::ICON_SEARCH, 15.0, theme.accent))
                    .child(div().flex_1().child(input.clone()))
                    .child(
                        div()
                            .id("qs-esc-btn")
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_size(px(10.0))
                            .text_color(rgb(theme.text_muted))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("ESC"),
                    ),
            )
            .child(wrap_v_scroll(
                results,
                &self.scroll_handle("modal:quick-search"),
                false,
                theme,
            ))
            .child(
                div()
                    .px(px(14.0))
                    .py(px(8.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .bg(rgb(theme.bg_canvas))
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("↑↓ navigate")
                    .child("Enter connect")
                    .child("Esc close"),
            )
    }

    fn render_settings_general(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(setting_row(
                "语言",
                "选择 HyperShell 的界面语言",
                theme,
                self.render_select_dropdown(
                    "set-lang-toggle",
                    locale,
                    vec![(Locale::En, "English"), (Locale::ZhCn, "简体中文")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.locale = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(
                div()
                    .pt(px(8.0))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("会话"),
            )
            .child(setting_row(
                "会话恢复提示",
                "启动时显示恢复上次会话提示",
                theme,
                toggle_switch("sw-rec", self.settings.session_recovery_prompt, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.session_recovery_prompt = !this.settings.session_recovery_prompt;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "意外退出恢复提示",
                "意外关闭后提示重新打开未正常关闭的会话",
                theme,
                toggle_switch("sw-crash", self.settings.crash_recovery_prompt, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.crash_recovery_prompt = !this.settings.crash_recovery_prompt;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "在标签标题中显示运行程序",
                "在标签标题、提示和状态栏中显示前台程序名称",
                theme,
                toggle_switch("sw-prog", self.settings.show_running_program_in_tab, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.show_running_program_in_tab =
                                !this.settings.show_running_program_in_tab;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "关闭时确认",
                "关闭仍有活动会话的窗口前进行确认",
                theme,
                toggle_switch("sw-close", self.settings.confirm_on_close, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.confirm_on_close = !this.settings.confirm_on_close;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(
                div()
                    .pt(px(8.0))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("协议"),
            )
            .child(setting_row(
                "启用 Telnet / 原始 TCP",
                "显示用于网络设备和原始 TCP 服务的快速连接选项",
                theme,
                toggle_switch("sw-telnet", self.settings.enable_telnet, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.enable_telnet = !this.settings.enable_telnet;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
    }

    fn render_settings_security(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let ttl = self.settings.credential_cache_ttl_minutes;
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("认证"),
            )
            .child(setting_row(
                "凭据缓存",
                "在主进程内存中缓存 SSH 密码用于重连（永不写入磁盘）",
                theme,
                toggle_switch("sw-cred-cache", self.settings.credential_cache_enabled, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.credential_cache_enabled =
                                !this.settings.credential_cache_enabled;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "缓存超时（分钟）",
                "缓存的凭据在此不活动时间后自动过期",
                theme,
                stepper_box(
                    "ttl-dec",
                    "ttl-inc",
                    format!("{ttl} 分钟"),
                    theme,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.credential_cache_ttl_minutes =
                            this.settings.credential_cache_ttl_minutes.saturating_sub(5).max(5);
                        this.persist_settings();
                        cx.notify();
                    }),
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.credential_cache_ttl_minutes =
                            (this.settings.credential_cache_ttl_minutes + 5).min(240);
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(
                div()
                    .mt(px(6.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).child("纯 Rust 传输加密与本地数据库"))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(format!("SQLite WAL: {}", db_path().display())),
                    ),
            )
    }

    fn render_settings_appearance(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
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

    fn render_settings_terminal(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let fs = self.settings.font_size;
        let lh = self.settings.line_height;
        let sb = self.settings.scrollback_lines;
        let idle = self.settings.idle_disconnect_minutes;
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("会话录制与超时"))
            .child(setting_row(
                "自动录制会话",
                "每次终端连接时自动开始可回放录制",
                theme,
                toggle_switch("sw-autorec", self.settings.auto_record_sessions, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.auto_record_sessions = !this.settings.auto_record_sessions;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "空闲自动断线",
                "终端长时间无输入输出后自动断开连接",
                theme,
                self.render_select_dropdown(
                    "cycle-idle-btn",
                    idle,
                    vec![
                        (0u32, "不限制"),
                        (15, "15 分钟"),
                        (30, "30 分钟"),
                        (60, "60 分钟"),
                        (120, "120 分钟"),
                    ],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.idle_disconnect_minutes = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(div().pt(px(6.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("字体"))
            .child(setting_row(
                "字号",
                "调整终端字符渲染大小（10 - 24 px）",
                theme,
                stepper_box(
                    "font-dec",
                    "font-inc",
                    format!("{fs:.0} px"),
                    theme,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.font_size = (this.settings.font_size - 1.0).max(10.0);
                        this.persist_settings();
                        cx.notify();
                    }),
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.font_size = (this.settings.font_size + 1.0).min(24.0);
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "行高",
                "终端行间距倍数（1.00 - 1.80）",
                theme,
                stepper_box(
                    "lh-dec",
                    "lh-inc",
                    format!("{lh:.2}"),
                    theme,
                    cx.listener(|this, _ev, _window, cx| {
                        let next = ((this.settings.line_height - 0.05) * 20.0).round() / 20.0;
                        this.settings.line_height = next.clamp(1.00, 1.80);
                        this.persist_settings();
                        cx.notify();
                    }),
                    cx.listener(|this, _ev, _window, cx| {
                        let next = ((this.settings.line_height + 0.05) * 20.0).round() / 20.0;
                        this.settings.line_height = next.clamp(1.00, 1.80);
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(div().pt(px(6.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("行为"))
            .child(setting_row(
                "光标闪烁",
                "在终端中启用光标闪烁动画",
                theme,
                toggle_switch("sw-blink", self.settings.cursor_blink, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.cursor_blink = !this.settings.cursor_blink;
                        let enabled = this.settings.cursor_blink;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |view, cx| view.set_cursor_blink(enabled, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "自动提示符与日志高亮",
                "为未着色的 Shell 提示符及 ERROR/WARN/OK 等关键词按当前终端主题自动上色（不影响 vim/htop）",
                theme,
                toggle_switch(
                    "sw-auto-hl",
                    self.settings.terminal_auto_highlight,
                    theme,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.terminal_auto_highlight =
                            !this.settings.terminal_auto_highlight;
                        let enabled = this.settings.terminal_auto_highlight;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |view, cx| view.set_auto_highlight(enabled, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "回看缓冲行数",
                "保留在终端滚动历史中的最大行数",
                theme,
                self.render_select_dropdown(
                    "cycle-sb-btn",
                    sb,
                    vec![
                        (5_000usize, "5000 行"),
                        (10_000, "10000 行"),
                        (20_000, "20000 行"),
                        (50_000, "50000 行"),
                    ],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.scrollback_lines = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(setting_row(
                "选中即复制",
                "鼠标拖动选中文本后自动写入系统剪贴板",
                theme,
                toggle_switch("sw-copysel", self.settings.copy_on_select, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.copy_on_select = !this.settings.copy_on_select;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
    }

    fn render_settings_ssh_keys(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let ssh_dir = dirs::home_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join(".ssh");
        let keys = &self.ssh_keys_cache;

        let mut list = div().flex().flex_col().gap(px(6.0));
        if self.ssh_keys_loading && keys.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("正在读取 SSH 密钥与指纹..."),
            );
        } else if keys.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child(format!("未在 {} 中检测到私钥文件", ssh_dir.display())),
            );
        } else {
            for (idx, item) in keys.iter().enumerate() {
                let name = item.name.clone();
                let full_path = item.full_path.clone();
                let has_public = item.has_public;
                let fingerprint = item.fingerprint.clone();
                let copy_p = full_path.clone();
                let public_copy_path = format!("{full_path}.pub");
                let private_key_path = full_path.clone();
                list = list.child(
                    div()
                        .id(("ssh-key-row", idx))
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
                                .overflow_hidden()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).child(name))
                                        .child(
                                            div()
                                                .px(px(5.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .bg(rgb(theme.bg_active))
                                                .text_size(px(9.0))
                                                .text_color(rgb(theme.accent))
                                                .child("SSH"),
                                        )
                                        .child(
                                            div()
                                                .px(px(5.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .bg(rgb(theme.bg_canvas))
                                                .text_size(px(9.0))
                                                .text_color(rgb(theme.text_muted))
                                                .child(if has_public { ".pub" } else { "无公钥" }),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(fingerprint),
                                ),
                        )
                        .child(
                            div()
                                .id(("copy-key", idx))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        if let Ok(mut cb) = arboard::Clipboard::new() {
                                            let _ = cb.set_text(copy_p.clone());
                                            this.status_message = "已复制私钥路径".into();
                                            cx.notify();
                                        }
                                    }),
                                )
                                .child(icon(ICON_COPY, 11.5, theme.text_secondary))
                                .child("复制路径"),
                        )
                        .children(has_public.then(|| {
                            div()
                                .id(("copy-public-key", idx))
                                .ml(px(6.0))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _window, cx| {
                                    let public_key = std::fs::read_to_string(&public_copy_path)
                                        .unwrap_or_else(|_| "无法读取公钥文件".into());
                                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                                        let _ = clipboard.set_text(public_key);
                                        this.status_message = format!("已复制 {} 的公钥", std::path::Path::new(&private_key_path).file_name().and_then(|name| name.to_str()).unwrap_or("SSH 密钥")).into();
                                        cx.notify();
                                    }
                                }))
                                .child(icon(ICON_COPY, 11.5, theme.text_secondary))
                                .child("复制公钥")
                        })),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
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
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                            .child(format!("管理 {} 中的 OpenSSH 私钥；指纹由 ssh-keygen 读取", ssh_dir.display())),
                    )
                    .child(
                        div()
                            .id("ssh-key-import-ppk")
                            .px(px(9.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme.bg_active))
                            .text_xs()
                            .text_color(rgb(theme.warning))
                            .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, cx.listener(|_this, _ev, _window, cx| {
                                let rx = cx.prompt_for_paths(PathPromptOptions {
                                    files: true,
                                    directories: false,
                                    multiple: false,
                                    prompt: Some("选择 PuTTY .ppk 私钥文件（需要安装 puttygen）".into()),
                                });
                                cx.spawn(async move |this, cx| {
                                    let path = match rx.await {
                                        Ok(Ok(Some(mut paths))) => paths.pop(),
                                        _ => None,
                                    };
                                    let Some(path) = path else { return; };
                                    let result = (|| -> std::io::Result<std::path::PathBuf> {
                                        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("imported-key");
                                        let dest_dir = dirs::home_dir().unwrap_or_default().join(".ssh");
                                        std::fs::create_dir_all(&dest_dir)?;
                                        let mut dest = dest_dir.join(stem);
                                        if dest.exists() {
                                            dest = dest_dir.join(format!("{stem}-imported-{}", std::process::id()));
                                        }
                                        let output = std::process::Command::new("puttygen")
                                            .arg(&path)
                                            .args(["-O", "private-openssh", "-o"])
                                            .arg(&dest)
                                            .output()?;
                                        if !output.status.success() {
                                            return Err(std::io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
                                        }
                                        Ok(dest)
                                    })();
                                    let _ = this.update(cx, |this, cx| {
                                        match result {
                                            Ok(dest) => this.push_toast(crate::toast::ToastLevel::Success, "已导入 SSH 密钥", format!("已转换为 OpenSSH 私钥：{}", dest.display()), cx),
                                            Err(err) => this.push_toast(crate::toast::ToastLevel::Error, "导入 PPK 失败", format!("请确认 puttygen 已加入 PATH。{err}"), cx),
                                        }
                                        cx.notify();
                                    });
                                }).detach();
                            }))
                            .child("导入 PPK"),
                    )
                    .child(
                        div()
                            .id("ssh-key-generate-ed25519")
                            .px(px(9.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _window, cx| {
                                let result = (|| -> std::io::Result<std::path::PathBuf> {
                                    let dir = dirs::home_dir().unwrap_or_default().join(".ssh");
                                    std::fs::create_dir_all(&dir)?;
                                    let base = dir.join("id_ed25519_hypershell");
                                    let path = if base.exists() {
                                        dir.join(format!("id_ed25519_hypershell-{}", chrono::Local::now().format("%Y%m%d-%H%M%S")))
                                    } else { base };
                                    let mut cmd = std::process::Command::new("ssh-keygen");
                                    cmd.args(["-q", "-t", "ed25519", "-N", ""])
                                        .arg("-C")
                                        .arg("HyperShell")
                                        .arg("-f")
                                        .arg(&path);
                                    #[cfg(windows)]
                                    {
                                        use std::os::windows::process::CommandExt;
                                        cmd.creation_flags(0x0800_0000);
                                    }
                                    let output = cmd.output()?;
                                    if !output.status.success() {
                                        return Err(std::io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
                                    }
                                    Ok(path)
                                })();
                                match result {
                                    Ok(path) => {
                                        this.push_toast(crate::toast::ToastLevel::Success, "SSH 密钥已生成", format!("{}（未设置口令）", path.display()), cx);
                                        this.refresh_ssh_keys_cache(cx);
                                    }
                                    Err(err) => this.push_toast(crate::toast::ToastLevel::Error, "生成 SSH 密钥失败", format!("请确认 OpenSSH ssh-keygen 已安装。{err}"), cx),
                                }
                                cx.notify();
                            }))
                            .child("生成密钥"),
                    ),
            )
            .child(list)
    }

    fn render_settings_host_import(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let import_action = |id: &'static str,
                             title: &'static str,
                             description: &'static str,
                             label: &'static str,
                             icon_path: &'static str,
                             action: Box<dyn Fn(&mut HyperShellWorkspace, &mut Window, &mut Context<HyperShellWorkspace>) + 'static>,
                             _this: &HyperShellWorkspace,
                             cx: &mut Context<HyperShellWorkspace>| {
            let action = std::rc::Rc::new(action);
            div()
                .id(id)
                .py(px(10.0))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(div().text_xs().text_color(rgb(theme.text_primary)).child(title))
                        .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child(description)),
                )
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .text_xs()
                        .text_color(rgb(theme.text_primary))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .cursor_pointer()
                        .hover(move |style| style.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, window, cx| {
                            action(this, window, cx);
                        }))
                        .child(icon(icon_path, 12.0, theme.text_secondary))
                        .child(label),
                )
        };

        let ssh_config_action: Box<dyn Fn(&mut HyperShellWorkspace, &mut Window, &mut Context<HyperShellWorkspace>) + 'static> = Box::new(|this, _window, cx| {
            this.import_ssh_hosts_from_dialog(cx);
        });
        let putty_action: Box<dyn Fn(&mut HyperShellWorkspace, &mut Window, &mut Context<HyperShellWorkspace>) + 'static> = Box::new(|this, _window, cx| {
            #[cfg(windows)]
            {
                let output = std::process::Command::new("reg")
                    .args(["query", "HKCU\\Software\\SimonTatham\\PuTTY\\Sessions", "/s"])
                    .output();
                let parsed = output.ok().filter(|result| result.status.success()).map(|result| {
                    let text = String::from_utf8_lossy(&result.stdout);
                    let mut hosts = Vec::new();
                    let mut name = None;
                    let mut hostname = String::new();
                    let mut username = "root".to_string();
                    let mut port = 22u16;
                    let flush = |name: &mut Option<String>, hostname: &mut String, username: &mut String, port: &mut u16, hosts: &mut Vec<hypershell_core::SshHostEntry>| {
                        if let Some(name) = name.take() {
                            if !hostname.trim().is_empty() {
                                hosts.push(hypershell_core::SshHostEntry { id: uuid::Uuid::new_v4().to_string(), name: name.replace("%20", " "), hostname: std::mem::take(hostname), port: *port, username: std::mem::replace(username, "root".into()), group_name: "UNGROUPED".into(), color: String::new(), password: None, identity_file: None, passphrase: None });
                            }
                            *port = 22;
                        }
                    };
                    for line in text.lines() {
                        let line = line.trim();
                        if line.starts_with("HKEY_CURRENT_USER\\") {
                            flush(&mut name, &mut hostname, &mut username, &mut port, &mut hosts);
                            name = line.rsplit('\\').next().map(str::to_string);
                        } else {
                            let mut parts = line.split_whitespace();
                            let Some(key) = parts.next() else { continue; };
                            let _kind = parts.next();
                            let value = parts.collect::<Vec<_>>().join(" ");
                            match key.to_ascii_lowercase().as_str() {
                                "hostname" => hostname = value,
                                "username" => username = value,
                                "portnumber" => port = value.strip_prefix("0x").and_then(|v| u16::from_str_radix(v, 16).ok()).or_else(|| value.parse().ok()).unwrap_or(22),
                                _ => {}
                            }
                        }
                    }
                    flush(&mut name, &mut hostname, &mut username, &mut port, &mut hosts);
                    hosts
                }).unwrap_or_default();
                if parsed.is_empty() {
                    this.push_toast(crate::toast::ToastLevel::Warning, "未找到 PuTTY 会话", "请确认当前 Windows 用户的 PuTTY 会话注册表存在。", cx);
                } else {
                    let count = parsed.len();
                    for host in parsed { let _ = this.storage.upsert_host(&host); }
                    this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                    this.probe_all_hosts_reachability(cx);
                    this.push_toast(crate::toast::ToastLevel::Success, "PuTTY 导入完成", format!("已导入 {count} 个会话"), cx);
                }
            }
            #[cfg(not(windows))]
            this.push_toast(crate::toast::ToastLevel::Warning, "当前平台不支持", "PuTTY 会话注册表导入仅适用于 Windows。", cx);
            cx.notify();
        });
        let sshmanager_action: Box<dyn Fn(&mut HyperShellWorkspace, &mut Window, &mut Context<HyperShellWorkspace>) + 'static> = Box::new(|_this, _window, cx| {
            let rx = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some("选择 SshManager SQLite 数据库".into()) });
            cx.spawn(async move |this, cx| {
                let path = match rx.await { Ok(Ok(Some(mut paths))) => paths.pop(), _ => None };
                let Some(path) = path else { return; };
                let _ = this.update(cx, |this, cx| {
                    match this.storage.import_sshmanager_database(&path) {
                        Ok(count) if count > 0 => {
                            this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                            this.probe_all_hosts_reachability(cx);
                            this.push_toast(crate::toast::ToastLevel::Success, "SshManager 导入完成", format!("已导入 {count} 台主机"), cx);
                        }
                        Ok(_) => this.push_toast(crate::toast::ToastLevel::Warning, "未找到主机数据", "数据库中没有可识别的主机表或地址字段。", cx),
                        Err(err) => this.push_toast(crate::toast::ToastLevel::Error, "SshManager 导入失败", format!("{err:#}"), cx),
                    }
                    cx.notify();
                });
            }).detach();
        });
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgb(theme.text_primary)).child("主机导入"))
            .child(import_action("import-ssh-config", "导入 SSH 配置", "读取 ~/.ssh/config 中的 Host、HostName、User、Port 与 IdentityFile。", "打开", ICON_FOLDER, ssh_config_action, self, cx))
            .child(import_action("import-putty", "从 PuTTY 导入", "从当前 Windows 用户的 PuTTY 会话注册表读取连接信息。", "导入", ICON_DOWNLOAD, putty_action, self, cx))
            .child(import_action("import-sshmanager", "从 SshManager 导入", "选择 SshManager SQLite 数据库并识别主机、分组与密钥字段。", "打开", ICON_FOLDER, sshmanager_action, self, cx))
    }

    fn render_settings_sftp(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let ka = self.settings.sftp_keepalive_secs;
        let fc = self.settings.sftp_file_concurrency;
        let ct = self.settings.sftp_chunk_threads;
        let local_init_for_browse = self.sftp_default_local_dir_input.clone();
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("初始目录"))
            .child(
                div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("打开双栏 SFTP 时自动定位的默认本地与远程目录（留空则使用默认主目录 / 根目录）"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w(px(86.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child("本地初始目录"),
                            )
                            .child(div().flex_1().child(self.sftp_default_local_dir_input.clone()))
                            .child(
                                div()
                                    .id("sftp-init-local-browse")
                                    .px(px(9.0))
                                    .py(px(5.0))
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
                                        cx.listener(move |_this, _ev, _w, cx| {
                                            let rx = cx.prompt_for_paths(PathPromptOptions {
                                                files: false,
                                                directories: true,
                                                multiple: false,
                                                prompt: Some("选择 SFTP 本地初始目录".into()),
                                            });
                                            let ent = local_init_for_browse.clone();
                                            cx.spawn(async move |this, cx| {
                                                if let Ok(Ok(Some(paths))) = rx.await {
                                                    if let Some(p) = paths.first() {
                                                        let s = p.display().to_string();
                                                        let _ = ent.update(cx, |i, cx| {
                                                            i.set_value(s.clone(), cx);
                                                        });
                                                        let _ = this.update(cx, |this, cx| {
                                                            this.settings.sftp.default_local_dir = s;
                                                            this.persist_settings();
                                                            this.push_toast(
                                                                crate::toast::ToastLevel::Success,
                                                                "已保存初始目录",
                                                                "本地初始目录已更新",
                                                                cx,
                                                            );
                                                        });
                                                    }
                                                }
                                            })
                                            .detach();
                                        }),
                                    )
                                    .child("浏览"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w(px(86.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child("远程初始目录"),
                            )
                            .child(div().flex_1().child(self.sftp_default_remote_dir_input.clone()))
                            .child(
                                div()
                                    .id("sftp-init-dirs-save")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.settings.sftp.default_local_dir = this
                                                .sftp_default_local_dir_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            this.settings.sftp.default_remote_dir = this
                                                .sftp_default_remote_dir_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            this.persist_settings();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已保存 SFTP 初始目录",
                                                "新打开的 SFTP 双栏将自动定位到所设目录",
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child("保存"),
                            ),
                    ),
            )
            .child(div().pt(px(4.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("文件浏览器"))
            .child(setting_row(
                "允许同一主机打开多个 SFTP 浏览器",
                "每次点击 SFTP 打开新标签，而非复用已有标签",
                theme,
                toggle_switch("sw-sftp-multi", self.settings.sftp_allow_multiple, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.sftp_allow_multiple = !this.settings.sftp_allow_multiple;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "显示隐藏文件",
                "在 SFTP 本地与远程文件列表中显示以 . 开头的隐藏文件",
                theme,
                toggle_switch("sw-sftp-hid", self.settings.sftp_show_hidden, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.sftp_show_hidden = !this.settings.sftp_show_hidden;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "保活间隔（秒）",
                "SFTP 持久连接池心跳保活间隔",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-ka",
                    ka,
                    vec![(0u32, "关闭"), (15, "15 秒"), (30, "30 秒"), (60, "60 秒")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp_keepalive_secs = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(div().pt(px(6.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("传输"))
            .child(setting_row(
                "自动隐藏已完成的传输",
                "所有传输任务完成后自动收起传输状态条",
                theme,
                toggle_switch("sw-sftp-autohide", self.settings.sftp_auto_hide_transfers, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.sftp_auto_hide_transfers =
                                !this.settings.sftp_auto_hide_transfers;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "并发文件传输数",
                "同时传输的最大文件数量（1 - 4）",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-fc",
                    fc,
                    vec![(1u8, "1 个"), (2, "2 个"), (3, "3 个"), (4, "4 个")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp_file_concurrency = val;
                        this.settings.sftp.max_concurrent_transfers = val as u32;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(setting_row(
                "上传后 SHA-256 校验",
                "启用后首次打开主机 SFTP 时检查工具；上传完成后比对本地与远端 SHA-256，不再弹出安装提示",
                theme,
                toggle_switch("sw-sftp-sha256", self.settings.sftp.verify_upload_sha256, theme)
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                        this.settings.sftp.verify_upload_sha256 = !this.settings.sftp.verify_upload_sha256;
                        this.persist_settings();
                        cx.notify();
                    })),
            ))
            .child(setting_row(
                "临时 SHA-256 程序",
                "选择可信且适配远端系统/CPU 的 sha256sum 兼容程序；首次提示中授权后临时上传，用后删除",
                theme,
                div().flex().gap(px(6.0))
                    .child(div().id("sftp-sha256-browse").px(px(9.0)).py(px(5.0))
                        .rounded(px(5.0)).cursor_pointer().bg(rgb(theme.bg_hover))
                        .text_xs().text_color(rgb(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, cx.listener(|_this, _ev, _w, cx| {
                            let rx = cx.prompt_for_paths(PathPromptOptions {
                                files: true, directories: false, multiple: false,
                                prompt: Some("选择适配远端系统的 sha256sum 程序".into()),
                            });
                            cx.spawn(async move |this, cx| {
                                if let Ok(Ok(Some(paths))) = rx.await {
                                    if let Some(path) = paths.first() {
                                        let _ = this.update(cx, |this, cx| {
                                            this.settings.sftp.sha256_helper_path = path.display().to_string();
                                            this.persist_settings();
                                            cx.notify();
                                        });
                                    }
                                }
                            }).detach();
                        })).child(if self.settings.sftp.sha256_helper_path.is_empty() { "选择程序" } else { "更换程序" }))
                    .child(div().id("sftp-sha256-clear").px(px(9.0)).py(px(5.0))
                        .rounded(px(5.0)).cursor_pointer().bg(rgb(theme.bg_hover))
                        .text_xs().text_color(rgb(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                            this.settings.sftp.sha256_helper_path.clear();
                            this.sftp_hash_helpers.clear();
                            this.persist_settings();
                            cx.notify();
                        })).child("清除")),
            ))
            .child(div().text_xs().text_color(rgb(theme.text_muted))
                .child(self.settings.sftp.sha256_helper_path.clone()))
            .child(setting_row(
                "断点续传",
                "上传或下载中断后自动从已传输字节偏移量继续",
                theme,
                toggle_switch("sw-sftp-resume", self.settings.sftp.enable_resume, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.sftp.enable_resume = !this.settings.sftp.enable_resume;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "分块传输大小",
                "流式分块读写缓冲区大小（越大吞吐越高）",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-chunk",
                    self.settings.sftp.chunk_size_kb,
                    vec![
                        (64u32, "64 KB"),
                        (128, "128 KB"),
                        (256, "256 KB"),
                        (512, "512 KB"),
                        (1024, "1024 KB"),
                    ],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp.chunk_size_kb = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(setting_row(
                "传输线程数",
                "单个大文件分片并行传输线程数",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-ct",
                    ct,
                    vec![(1u8, "1 线程"), (2, "2 线程"), (4, "4 线程")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp_chunk_threads = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(
                div()
                    .pt(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("删除恢复备份目录"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_1().child(self.sftp_backup_dir_input.clone()))
                            .child(
                                div()
                                    .id("save-sftp-backup-dir")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let val = this.sftp_backup_dir_input.read(cx).value().trim().to_string();
                                            this.settings.sftp.backup_dir = val;
                                            this.persist_settings();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已保存备份目录",
                                                this.settings.sftp.resolved_backup_dir().display().to_string(),
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_FOLDER, 12.0, 0xffffff))
                                    .child("保存"),
                            ),
                    ),
            )
            .child({
                let mut mappings_box = div()
                    .pt(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("文件类型映射（用于 SFTP 属性与单栏类型列）"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(110.0)).child(self.sftp_ext_input.clone()))
                            .child(div().flex_1().child(self.sftp_label_input.clone()))
                            .child(
                                div()
                                    .id("add-sftp-filetype")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let raw_ext = this.sftp_ext_input.read(cx).value().trim().to_string();
                                            let raw_lbl = this.sftp_label_input.read(cx).value().trim().to_string();
                                            if raw_ext.is_empty() || raw_lbl.is_empty() {
                                                this.push_toast(
                                                    crate::toast::ToastLevel::Warning,
                                                    "请填写完整",
                                                    "扩展名和类型名称均不能为空",
                                                    cx,
                                                );
                                                return;
                                            }
                                            let ext = if raw_ext.starts_with('.') {
                                                raw_ext.to_ascii_lowercase()
                                            } else {
                                                format!(".{}", raw_ext.to_ascii_lowercase())
                                            };
                                            if let Some(existing) = this
                                                .settings
                                                .sftp
                                                .file_type_mappings
                                                .iter_mut()
                                                .find(|m| m.extension.eq_ignore_ascii_case(&ext))
                                            {
                                                existing.label_zh = raw_lbl.clone();
                                                existing.label_en = raw_lbl.clone();
                                                existing.label = raw_lbl.clone();
                                            } else {
                                                this.settings.sftp.file_type_mappings.insert(
                                                    0,
                                                    hypershell_core::FileTypeMapping {
                                                        extension: ext.clone(),
                                                        label_zh: raw_lbl.clone(),
                                                        label_en: raw_lbl.clone(),
                                                        label: raw_lbl.clone(),
                                                    },
                                                );
                                            }
                                            this.sftp_ext_input.update(cx, |i, cx| i.set_value("", cx));
                                            this.sftp_label_input.update(cx, |i, cx| i.set_value("", cx));
                                            this.persist_settings();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已保存文件类型",
                                                format!("{ext} -> {raw_lbl}"),
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 12.0, 0xffffff))
                                    .child("新增/更新"),
                            ),
                    );

                let mut chips = div().flex().flex_wrap().gap(px(5.0));
                let cur_locale = self.settings.locale;
                for (idx, m) in self.settings.sftp.file_type_mappings.iter().enumerate() {
                    let ext_del = m.extension.clone();
                    let disp_label = m.display_label(cur_locale).to_string();
                    chips = chips.child(
                        div()
                            .px(px(7.0))
                            .py(px(3.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .text_size(px(10.5))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.accent))
                                    .child(m.extension.clone()),
                            )
                            .child(div().text_color(rgb(theme.text_secondary)).child(disp_label))
                            .child(
                                div()
                                    .id(("del-sftp-ft", idx))
                                    .text_color(rgb(theme.text_muted))
                                    .cursor_pointer()
                                    .hover(move |s| s.text_color(rgb(theme.danger)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            this.settings
                                                .sftp
                                                .file_type_mappings
                                                .retain(|x| x.extension != ext_del);
                                            this.persist_settings();
                                            cx.notify();
                                        }),
                                    )
                                    .child("×"),
                            ),
                    );
                }
                mappings_box = mappings_box.child(chips);
                mappings_box
            })
            .child(
                div()
                    .mt(px(4.0))
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("独立 SFTP 启动模式：hypershell.exe --sftp-only [--host <主机名>]"),
            )
    }

    fn render_settings_mcp(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let running = self.mcp_handle.is_some();
        let bind_host = &self.settings.mcp.host;
        let port = self.settings.mcp.port;
        let allow_lan = bind_host == "0.0.0.0";
        let local_url = format!("http://127.0.0.1:{port}/mcp");
        let status_addr = format!("{bind_host}:{port} ({local_url})");
        let tok_raw = self.settings.mcp.token.clone();
        let tok_disp = if self.mcp_token_visible {
            tok_raw.clone()
        } else {
            mask_secret_token(&tok_raw)
        };
        let tok_for_copy = tok_raw.clone();
        let snippet = format!(
            "{{\n  \"mcpServers\": {{\n    \"hypershell\": {{\n      \"serverUrl\": \"{local_url}\",\n      \"headers\": {{ \"Authorization\": \"Bearer {tok_raw}\" }}\n    }}\n  }}\n}}"
        );
        let snippet_for_copy = snippet.clone();

        let mcp_chk_row = |id: &'static str, title: &str, desc: &str, checked: bool| {
            div()
                .id(id)
                .py(px(6.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .cursor_pointer()
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.text_primary))
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(desc.to_string()),
                        ),
                )
                .child(checkbox_box(checked, theme))
        };

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            // 顶部状态卡片
            .child(
                div()
                    .px(px(14.0))
                    .py(px(12.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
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
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(rgb(if running {
                                                theme.success
                                            } else {
                                                theme.text_muted
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(theme.text_primary))
                                            .child(if running {
                                                "MCP 服务运行中"
                                            } else {
                                                "MCP 服务未运行"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child(status_addr),
                            ),
                    )
                    .child(
                        div()
                            .id("mcp-status-refresh")
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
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
                                    this.restart_mcp_server(cx);
                                    this.push_toast(
                                        crate::toast::ToastLevel::Info,
                                        "MCP 状态已刷新",
                                        format!(
                                            "{}:{}",
                                            this.settings.mcp.host, this.settings.mcp.port
                                        ),
                                        cx,
                                    );
                                }),
                            )
                            .child("刷新"),
                    ),
            )
            // 服务分区
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("服务"))
            .child(
                mcp_chk_row(
                    "mcp-toggle-btn",
                    "启用本地 MCP 服务",
                    "启动 MCP 服务，让 Claude Code、Codex、Antigravity 无需知道 IP 或密码即可操作已保存的主机",
                    running,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.toggle_mcp_server(cx);
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-lan-toggle",
                    "允许 WSL / 局域网访问 (0.0.0.0)",
                    "改为监听 0.0.0.0（需携带访问令牌鉴权），便于 WSL2 或局域网内的 CLI 直接连接",
                    allow_lan,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.mcp.host = if this.settings.mcp.host == "0.0.0.0" {
                            "127.0.0.1".to_string()
                        } else {
                            "0.0.0.0".to_string()
                        };
                        this.restart_mcp_server(cx);
                    }),
                ),
            )
            // 端口行
            .child(
                div()
                    .py(px(4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("端口"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("本地监听端口 (1024-65535)"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(96.0)).child(self.mcp_port_input.clone()))
                            .child(
                                div()
                                    .id("mcp-port-apply")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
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
                                            let raw = this
                                                .mcp_port_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            match raw.parse::<u16>() {
                                                Ok(p) if p >= 1024 => {
                                                    this.settings.mcp.port = p;
                                                    this.restart_mcp_server(cx);
                                                    this.push_toast(
                                                        crate::toast::ToastLevel::Success,
                                                        "MCP 端口已更新",
                                                        format!("当前监听端口: {p}"),
                                                        cx,
                                                    );
                                                }
                                                _ => {
                                                    this.push_toast(
                                                        crate::toast::ToastLevel::Warning,
                                                        "无效端口",
                                                        "请输入 1024 - 65535 之间的有效端口号",
                                                        cx,
                                                    );
                                                }
                                            }
                                        }),
                                    )
                                    .child("应用"),
                            ),
                    ),
            )
            // 访问令牌行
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
                            .child("访问令牌"),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("每次 MCP 请求均需在 Authorization: Bearer 请求头中携带"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(30.0))
                                    .px(px(10.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .flex()
                                    .items_center()
                                    .overflow_hidden()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(tok_disp),
                            )
                            .child(
                                div()
                                    .id("mcp-token-eye")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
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
                                            this.mcp_token_visible = !this.mcp_token_visible;
                                            cx.notify();
                                        }),
                                    )
                                    .child(if self.mcp_token_visible { "隐藏" } else { "显示" }),
                            )
                            .child(
                                div()
                                    .id("mcp-token-copy")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                                let _ = cb.set_text(tok_for_copy.clone());
                                                this.push_toast(
                                                    crate::toast::ToastLevel::Success,
                                                    "已复制访问令牌",
                                                    "已复制到剪贴板",
                                                    cx,
                                                );
                                            }
                                        }),
                                    )
                                    .child("复制"),
                            )
                            .child(
                                div()
                                    .id("mcp-token-reset")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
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
                                            this.reset_mcp_token(cx);
                                        }),
                                    )
                                    .child("重置令牌"),
                            ),
                    ),
            )
            // 权限分区
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("权限"))
            .child(
                mcp_chk_row(
                    "mcp-remote-exec",
                    "允许执行远程命令",
                    "启用 exec_command 工具",
                    self.settings.mcp.allow_remote_exec,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_remote_exec = !this.settings.mcp.allow_remote_exec;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-local",
                    "允许本地终端执行命令",
                    "启用 list_local_shells 与 exec_local_command 工具",
                    self.settings.mcp.allow_local_exec,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_local_exec = !this.settings.mcp.allow_local_exec;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-read",
                    "允许远程浏览、读取与下载文件",
                    "启用 list_files、read_remote_file 与 download_file 工具",
                    self.settings.mcp.allow_file_read,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_file_read = !this.settings.mcp.allow_file_read;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-write",
                    "允许远程写入与上传文件",
                    "启用 write_remote_file 与 upload_file 工具",
                    self.settings.mcp.allow_file_write,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_file_write = !this.settings.mcp.allow_file_write;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            )
            .child(
                div()
                    .pt(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("mcp-copy-cfg")
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .text_color(rgb(0xffffff))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        let _ = cb.set_text(snippet_for_copy.clone());
                                        this.push_toast(
                                            crate::toast::ToastLevel::Success,
                                            "已复制 MCP 配置",
                                            "JSON 配置已复制到剪贴板",
                                            cx,
                                        );
                                    }
                                }),
                            )
                            .child(icon(ICON_COPY, 12.0, 0xffffff))
                            .child(t(locale, "Copy Config")),
                    ),
            )
    }

    fn render_settings_backup(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let bak_dir = config_dir().join("backups");
        let bak_dir_btn = bak_dir.clone();
        let mut backups: Vec<(String, std::path::PathBuf, u64, Option<std::time::SystemTime>)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&bak_dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("db") {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let modified = entry.metadata().ok().and_then(|metadata| metadata.modified().ok());
                    backups.push((name, p, size, modified));
                }
            }
        }
        backups.sort_by(|a, b| b.0.cmp(&a.0));

        let mut list = div().flex().flex_col().gap(px(6.0));
        if backups.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无历史备份文件。"),
            );
        } else {
            for (idx, (name, path, size, modified)) in backups.into_iter().take(10).enumerate() {
                let restore_path = path.clone();
                let restore_backup_dir = bak_dir.clone();
                let modified_label = modified
                    .map(|time| chrono::DateTime::<chrono::Local>::from(time).format("%Y/%m/%d %H:%M:%S").to_string())
                    .unwrap_or_else(|| "时间未知".into());
                list = list.child(
                    div()
                        .id(("bak-row", idx))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(div().text_xs().text_color(rgb(theme.text_primary)).child(name))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(format!(
                                            "{} · {:.1} MB{}",
                                            modified_label,
                                            size as f64 / (1024.0 * 1024.0),
                                            if idx == 0 { "  ·  最新" } else { "" }
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .id(("bak-restore", idx))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        let pre_restore = restore_backup_dir.join(format!(
                                            "hypershell-before-restore-{}.db",
                                            chrono::Local::now().format("%Y%m%d-%H%M%S")
                                        ));
                                        let backup_result = this.storage.backup_to(&pre_restore);
                                        match backup_result.and_then(|_| this.storage.restore_from(&restore_path)) {
                                            Ok(_) => {
                                                this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                                                this.probe_all_hosts_reachability(cx);
                                                this.status_message = format!(
                                                    "数据库已恢复；恢复前数据已保存到 {}",
                                                    pre_restore.display()
                                                ).into();
                                            }
                                            Err(e) => {
                                                this.status_message =
                                                    format!("恢复失败: {e}").into();
                                            }
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_RESTORE, 11.5, theme.text_secondary))
                                .child("恢复"),
                        ),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("数据库备份"))
            .child(setting_row(
                "创建备份",
                &format!("保存至 {}", bak_dir.display()),
                theme,
                div()
                    .id("btn-backup-now")
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.accent))
                    .text_xs()
                    .text_color(rgb(0xffffff))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            let dest = bak_dir_btn.join(format!(
                                "hypershell-backup-{}.db",
                                chrono::Local::now().format("%Y-%m-%dT%H-%M-%S")
                            ));
                            match this.storage.backup_to(&dest) {
                                Ok(_) => {
                                    this.status_message =
                                        format!("已备份至 {}", dest.display()).into();
                                }
                                Err(e) => {
                                    this.status_message = format!("备份失败: {e}").into();
                                }
                            }
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_DOWNLOAD, 12.0, 0xffffff))
                    .child("立即备份"),
            ))
            .child(div().pt(px(4.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("历史备份"))
            .child(list)
    }

    fn render_settings_updates(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let current_ver = env!("CARGO_PKG_VERSION");
        let avail_ver = self.update_available_version.clone();
        let release_url = self
            .update_release_url
            .clone()
            .unwrap_or_else(|| "https://github.com/watersupis/HyperShell/releases".to_string());
        let checking = self.update_checking;

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("应用更新"))
            .child(setting_row(
                "当前版本",
                &format!("v{current_ver} (Native Rust + GPUI)"),
                theme,
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .children(avail_ver.map(|ver| {
                        let url_c = release_url.clone();
                        div()
                            .id("btn-open-release")
                            .px(px(12.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .text_color(rgb(0xffffff))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, _cx| {
                                    this.open_external_url(&url_c);
                                }),
                            )
                            .child(icon(ICON_DOWNLOAD, 12.0, 0xffffff))
                            .child(format!("下载 {ver}"))
                    }))
                    .child(
                        div()
                            .id("btn-check-upd")
                            .px(px(12.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.check_for_updates(false, cx);
                                }),
                            )
                            .child(icon(ICON_REFRESH, 12.0, theme.text_secondary))
                            .child(if checking { "检查中..." } else { "检查更新" }),
                    ),
            ))
            .child(
                div()
                    .p(px(14.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .text_xs()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("开源 Rust 组件栈"))
                    .child(div().text_color(rgb(theme.text_secondary)).child(
                        "gpui 0.3 · alacritty_terminal · portable-pty · russh · russh-sftp · rusqlite · axum · clap",
                    ))
                    .child(
                        div()
                            .text_color(rgb(theme.text_muted))
                            .child("支持无界面后台 MCP 模式 (--mcp-only) 与独立 SFTP 窗口模式 (--sftp-only)"),
                    ),
            )
    }

    fn render_settings_about(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let current_ver = env!("CARGO_PKG_VERSION");
        let oss_items: &[(&str, &str, &str, &str)] = &[
            ("gpui / gpui_platform", "0.3", "Apache-2.0", "Zed 高性能 GPU 加速原生桌面 UI 框架"),
            ("alacritty_terminal", "0.26", "Apache-2.0 / MIT", "VT100 / ANSI 终端模拟器内核"),
            ("portable-pty", "0.9", "MIT", "跨平台本地伪终端 ConPTY / Unix PTY（源自 WezTerm）"),
            ("russh", "0.66", "Apache-2.0", "纯 Rust 异步 SSH2 客户端与端口转发协议栈"),
            ("russh-sftp", "4", "Apache-2.0", "纯 Rust 异步 SFTP 文件传输协议客户端"),
            ("tokio", "1", "MIT", "Rust 异步多线程运行时与网络 I/O 引擎"),
            ("axum", "0.8", "MIT", "轻量级 HTTP/JSON 服务框架（内置 MCP 服务）"),
            ("rusqlite (SQLite)", "0.44", "MIT / Public Domain", "嵌入式本地关系数据库（主机、配置与日志存储）"),
            ("serde / serde_json", "1", "MIT / Apache-2.0", "高性能序列化与 JSON 编解码框架"),
            ("clap", "4", "MIT / Apache-2.0", "命令行参数解析（--mcp-only / --sftp-only）"),
            ("arboard", "3", "MIT / Apache-2.0", "跨平台系统剪贴板读写"),
            ("zip", "9", "MIT", "ZIP 压缩与归档打包（备份与删前本地归档）"),
            ("chrono", "0.4", "MIT / Apache-2.0", "日期与时间处理"),
            ("anyhow", "1", "MIT / Apache-2.0", "错误链与上下文封装"),
            ("parking_lot", "0.13", "MIT / Apache-2.0", "高性能同步互斥锁原语"),
            ("flume", "0.12", "Apache-2.0 / MIT", "多生产者/多消费者异步通道"),
            ("dirs", "7", "MIT / Apache-2.0", "跨平台用户目录与配置路径解析"),
            ("sha2", "0.11", "MIT / Apache-2.0", "SHA-2 哈希与指纹计算"),
            ("uuid", "1", "Apache-2.0 / MIT", "唯一标识符（UUID v4）生成"),
            ("windows-sys", "0.61", "MIT / Apache-2.0", "Windows 原生 Win32 API 绑定"),
            ("Lucide Icons", "SVG", "ISC", "界面线性矢量图标风格参考"),
        ];

        let mut list = div()
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col();

        for (idx, (name, ver, license, desc)) in oss_items.iter().enumerate() {
            let mut row = div()
                .px(px(12.0))
                .py(px(8.0))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme.text_primary))
                                        .child(*name),
                                )
                                .child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(format!("v{ver}")),
                                ),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .py(px(1.5))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_active))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.accent))
                                .child(*license),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_secondary))
                        .child(*desc),
                );
            if idx + 1 < oss_items.len() {
                row = row.border_b_1().border_color(rgb(theme.border));
            }
            list = list.child(row);
        }

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .p(px(14.0))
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
                                            .flex()
                                            .items_center()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .child(
                                                div()
                                                    .text_color(rgb(theme.text_primary))
                                                    .child("HyperShell"),
                                            )
                                            .child(
                                                div()
                                                    .text_color(rgb(theme.accent))
                                                    .child(">_"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.5))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme.bg_canvas))
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.text_secondary))
                                            .child(format!("v{current_ver}")),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.5))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme.bg_active))
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.accent))
                                            .child("MIT License"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("原生 Rust + GPUI 桌面端 SSH / SFTP / MCP 终端工作台"),
                            ),
                    )
                    .child(
                        div()
                            .id("about-github-btn")
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, _cx| {
                                    this.open_external_url("https://github.com/watersupis/HyperShell");
                                }),
                            )
                            .child(icon(ICON_GITHUB, 13.0, theme.text_primary))
                            .child("GitHub"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_muted))
                            .child(format!("开源框架与第三方组件协议（共 {} 项）", oss_items.len())),
                    ),
            )
            .child(list)
    }

    fn render_host_properties_modal(
        &self,
        host_id: &str,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let host = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned();
        let history = self
            .storage
            .list_connection_history(Some(host_id), 50)
            .unwrap_or_default();
        let conn_count = history.len();
        let last_connected = history
            .first()
            .map(|e| e.connected_at.clone())
            .unwrap_or_else(|| "暂无连接记录".into());

        let prop_row = |label: &str, val: String, mono: bool| {
            let mut val_div = div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.text_primary));
            if mono {
                val_div = val_div.font_family("Consolas");
            }
            div()
                .py(px(5.0))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(132.0))
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child(label.to_string()),
                )
                .child(val_div.child(val))
        };

        let mut card = div()
            .w(px(540.0))
            .max_h(px(680.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(4.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("主机属性"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child({
                                let hid_refresh = host_id.to_string();
                                let loading = self.host_props_loading.contains(host_id);
                                div()
                                    .id("refresh-host-props")
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.refresh_host_properties(hid_refresh.clone(), cx);
                                        }),
                                    )
                                    .child(if loading { "采集中..." } else { "重新采集" })
                            })
                            .child(
                                div()
                                    .id("close-host-props")
                                    .p(px(4.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                            ),
                    ),
            );

        if let Some(h) = host {
            let auth_desc = match (
                h.identity_file.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                h.password.as_deref().filter(|s| !s.is_empty()),
            ) {
                (Some(key), Some(_)) => format!("私钥 ({key}) + 密码已配置"),
                (Some(key), None) => format!("私钥 ({key})"),
                (None, Some(_)) => "密码已配置".into(),
                (None, None) => "未配置凭据".into(),
            };
            let color_hex = h.color.clone();
            let color_val = parse_hex_color(&h.color, theme.success);
            let h_edit = h.clone();
            let h_ssh = h.clone();
            let h_sftp_id = h.id.clone();

            let mut scroll_content = div()
                .id("host-props-scroll")
                .track_scroll(&self.host_props_scroll)
                .flex_1()
                .min_h_0()
                .pr(px(12.0))
                .flex()
                .flex_col()
                .overflow_y_scroll();

            scroll_content = scroll_content
                .child(prop_row("主机名", h.name.clone(), false))
                .child(prop_row("用户名", h.username.clone(), true))
                .child(prop_row("分组", h.group_name.clone(), false))
                .child(prop_row("认证方式", auth_desc, false))
                .child(
                    div()
                        .py(px(5.0))
                        .border_b_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(132.0))
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child("颜色标记"),
                        )
                        .child(if h.color.trim().is_empty() {
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child("未设置")
                        } else {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .w(px(12.0))
                                        .h(px(12.0))
                                        .rounded_full()
                                        .bg(rgb(color_val)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_family("Consolas")
                                        .text_color(rgb(theme.text_primary))
                                        .child(color_hex),
                                )
                        }),
                )
                .child(prop_row("累计连接次数", format!("{conn_count} 次"), false))
                .child(prop_row("最近连接时间", last_connected, true));

            let sys_loading = self.host_props_loading.contains(host_id);
            let sys_err = self.host_props_error.get(host_id);
            let sys_props = self.host_props_cache.get(host_id);

            scroll_content = scroll_content.child(
                div()
                    .pt(px(8.0))
                    .pb(px(2.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.accent))
                    .child("系统信息"),
            );

            if let Some(p) = sys_props {
                scroll_content = scroll_content
                    .child(prop_row("操作系统", p.os_name.clone(), false))
                    .child(prop_row("主机名", p.hostname.clone(), true))
                    .child(prop_row("内核版本", p.kernel.clone(), true))
                    .child(prop_row("系统架构", p.arch.clone(), true))
                    .child(prop_row("处理器", p.cpu.clone(), false))
                    .child(prop_row("内存", p.memory.clone(), true))
                    .child(prop_row("运行时间", hypershell_core::format_uptime(&p.uptime, self.settings.locale), true))
                    .child(
                        div()
                            .pt(px(8.0))
                            .pb(px(2.0))
                            .border_b_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.accent))
                            .child("SSH 协商算法"),
                    )
                    .child(prop_row(
                        "密钥交换算法",
                        p.kex_algorithm.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "主机密钥算法",
                        p.host_key_algorithm.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "加密算法 (C→S)",
                        p.cipher_c2s.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "消息认证码 (C→S)",
                        p.mac_c2s.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "加密算法 (S→C)",
                        p.cipher_s2c.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(prop_row(
                        "消息认证码 (S→C)",
                        p.mac_s2c.clone().unwrap_or_else(|| "—".into()),
                        true,
                    ))
                    .child(
                        div()
                            .pt(px(6.0))
                            .text_size(px(11.0))
                            .font_family("Consolas")
                            .text_color(rgb(theme.text_muted))
                            .child(format!("采集时间: {}", p.collected_at)),
                    );
            } else if sys_loading {
                scroll_content = scroll_content.child(
                    div()
                        .py(px(6.0))
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child("正在通过 SSH 采集系统信息..."),
                );
            } else if let Some(err) = sys_err {
                scroll_content = scroll_content.child(
                    div()
                        .py(px(6.0))
                        .text_xs()
                        .text_color(rgb(theme.danger))
                        .child(format!("采集失败: {err}")),
                );
            } else {
                scroll_content = scroll_content.child(
                    div()
                        .py(px(6.0))
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child("暂无已缓存的系统信息。连接 SSH 后将自动采集保存，或点击右上角「重新采集」。"),
                );
            }

            card = card.child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(scroll_content)
                    .children(render_v_scrollbar(&self.host_props_scroll, theme)),
            );

            card = card
                .child(
                    div()
                        .pt(px(10.0))
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("props-edit-host")
                                .px(px(11.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .text_color(rgb(theme.text_primary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, window, cx| {
                                        this.open_host_form(Some(&h_edit), window, cx);
                                    }),
                                )
                                .child("编辑主机"),
                        )
                        .children(
                            self.slot_contributions(PluginSlot::HostPropertiesAction)
                                .into_iter()
                                .enumerate()
                                .map(|(idx, (plg, contrib))| {
                                    let pid = plg.id.clone();
                                    let cid = contrib.id.clone();
                                    let hid = h_sftp_id.clone();
                                    let label = contrib.label.clone();
                                    div()
                                        .id(("props-plg-action", idx))
                                        .px(px(11.0))
                                        .py(px(5.0))
                                        .rounded(px(6.0))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .text_xs()
                                        .text_color(rgb(theme.text_primary))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _window, cx| {
                                                this.dispatch_host_properties_contribution(
                                                    &pid,
                                                    &cid,
                                                    hid.clone(),
                                                    cx,
                                                );
                                            }),
                                        )
                                        .child(label)
                                }),
                        )
                        .child(
                            div()
                                .id("props-connect-ssh")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.accent))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(0xffffff))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, window, cx| {
                                        this.modal = ActiveModal::None;
                                        this.open_ssh_tab(h_ssh.clone(), window, cx);
                                    }),
                                )
                                .child("连接 SSH"),
                        ),
                );
        } else {
            card = card.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("未找到该主机配置"),
            );
        }

        card
    }

    fn render_ops_detail_modal(
        &self,
        title: &str,
        rows: &[(String, String)],
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut list = div()
            .id("ops-detail-scroll")
            .max_h(px(420.0))
            .flex()
            .flex_col()
            .overflow_y_scroll();

        for (idx, (label, val)) in rows.iter().enumerate() {
            let copy_val = val.clone();
            list = list.child(
                div()
                    .py(px(7.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div()
                            .w(px(108.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child(label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .font_family("Consolas")
                            .text_color(rgb(theme.text_primary))
                            .child(val.clone()),
                    )
                    .child(
                        div()
                            .id(("ops-detail-copy", idx))
                            .w(px(22.0))
                            .h(px(22.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        let _ = cb.set_text(copy_val.clone());
                                        this.status_message = format!("已复制: {copy_val}").into();
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(icon(ICON_COPY, 12.0, theme.text_muted)),
                    ),
            );
        }

        div()
            .w(px(560.0))
            .max_h(px(560.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(4.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(title.to_string()),
                    )
                    .child(
                        div()
                            .id("ops-detail-close")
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
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_muted)),
                    ),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("modal:ops-detail"),
                false,
                theme,
            ))
    }

    fn render_connection_history_modal(
        &self,
        host_id: Option<&str>,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let host_obj = host_id.and_then(|id| self.ssh_hosts.iter().find(|h| h.id == id).cloned());
        let title_str = match &host_obj {
            Some(h) => format!("连接历史 · {}", h.name),
            None => "连接历史".into(),
        };
        let entries = self
            .storage
            .list_connection_history(host_id, 50)
            .unwrap_or_default();
        let host_id_clear = host_id.map(str::to_string);

        let mut list = div()
            .id("conn-history-scroll")
            .max_h(px(300.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(4.0));

        if entries.is_empty() {
            list = list.child(
                div()
                    .py(px(16.0))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无连接历史记录"),
            );
        } else {
            for (idx, item) in entries.into_iter().enumerate() {
                list = list.child(
                    div()
                        .id(("hist-row", idx))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(rgb(theme.bg_canvas))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_active))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.accent))
                                        .child(item.kind.to_uppercase()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.text_primary))
                                        .child(item.target),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(item.connected_at),
                        ),
                );
            }
        }

        let mut footer = div()
            .pt(px(8.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .id("hist-clear-btn")
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(rgb(theme.danger))
                    .text_xs()
                    .text_color(rgb(theme.danger))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            let _ = this
                                .storage
                                .clear_connection_history(host_id_clear.as_deref());
                            this.status_message = "已清空连接历史".into();
                            cx.notify();
                        }),
                    )
                    .child("清空历史"),
            );

        let mut right_btns = div().flex().items_center().gap(px(8.0));
        if let Some(h) = host_obj {
            right_btns = right_btns.child(
                div()
                    .id("hist-reconnect-btn")
                    .px(px(12.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.accent))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0xffffff))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.modal = ActiveModal::None;
                            this.open_ssh_tab(h.clone(), window, cx);
                        }),
                    )
                    .child("重新连接"),
            );
        }
        right_btns = right_btns.child(
            div()
                .id("hist-close-btn")
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(rgb(theme.border))
                .text_xs()
                .text_color(rgb(theme.text_secondary))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.modal = ActiveModal::None;
                        cx.notify();
                    }),
                )
                .child("关闭"),
        );
        footer = footer.child(right_btns);

        div()
            .w(px(500.0))
            .p(px(18.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(title_str),
                    )
                    .child(
                        div()
                            .id("close-conn-history")
                            .p(px(4.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                    ),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("modal:conn-history"),
                false,
                theme,
            ))
            .child(footer)
    }

    fn render_sftp_remote_props_modal(
        &self,
        entry: &hypershell_plugins::sftp::RemoteFileEntry,
        pending_mode: u32,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let orig_mode = if entry.permissions == 0 {
            if entry.is_dir { 0o755 } else { 0o644 }
        } else {
            entry.permissions & 0o7777
        };
        let is_dirty = (pending_mode & 0o7777) != orig_mode;
        let orig_perm_str = format!(
            "{:04o} ({})",
            orig_mode,
            crate::sftp_ops::format_mode_rwx(orig_mode)
        );
        let pending_perm_str = format!(
            "{:04o} ({})",
            pending_mode & 0o7777,
            crate::sftp_ops::format_mode_rwx(pending_mode)
        );
        let file_type = hypershell_core::resolve_file_type_label(
            &entry.name,
            entry.is_dir,
            self.settings.locale,
            &self.settings.sftp.file_type_mappings,
        );
        let size_human = if entry.size >= 1024 * 1024 * 1024 {
            format!("{:.2} GB ({} 字节)", entry.size as f64 / (1024.0 * 1024.0 * 1024.0), entry.size)
        } else if entry.size >= 1024 * 1024 {
            format!("{:.1} MB ({} 字节)", entry.size as f64 / (1024.0 * 1024.0), entry.size)
        } else if entry.size >= 1024 {
            format!("{:.1} KB ({} 字节)", entry.size as f64 / 1024.0, entry.size)
        } else {
            format!("{} B ({} 字节)", entry.size, entry.size)
        };
        let mtime_str = if entry.modified == 0 {
            "—".to_string()
        } else {
            use chrono::TimeZone;
            chrono::Local
                .timestamp_opt(entry.modified as i64, 0)
                .single()
                .map(|dt| dt.format("%Y年%m月%d日 %H:%M").to_string())
                .unwrap_or_else(|| "—".into())
        };

        let info_row = |label: &'static str, val: String| {
            div()
                .px(px(18.0))
                .py(px(8.0))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .text_xs()
                .child(div().w(px(120.0)).text_color(rgb(theme.text_muted)).child(label))
                .child(div().flex_1().text_color(rgb(theme.text_primary)).child(val))
        };

        let bit_btn = |id: &'static str, label: &'static str, mask: u32| {
            let active = (pending_mode & mask) != 0;
            div()
                .id(id)
                .w(px(32.0))
                .h(px(28.0))
                .rounded(px(6.0))
                .bg(rgb(if active { theme.bg_active } else { theme.bg_surface }))
                .border_1()
                .border_color(rgb(if active { theme.accent } else { theme.border }))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if active { theme.accent } else { theme.text_muted }))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let ActiveModal::SftpRemoteProps { ref mut pending_mode, .. } = this.modal {
                            *pending_mode ^= mask;
                            cx.notify();
                        }
                    }),
                )
                .child(label)
        };

        let special_btn = |id: &'static str, label: &'static str, mask: u32| {
            let active = (pending_mode & mask) != 0;
            div()
                .id(id)
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(rgb(if active { theme.bg_active } else { theme.bg_surface }))
                .border_1()
                .border_color(rgb(if active { theme.accent } else { theme.border }))
                .text_xs()
                .text_color(rgb(if active { theme.accent } else { theme.text_secondary }))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let ActiveModal::SftpRemoteProps { ref mut pending_mode, .. } = this.modal {
                            *pending_mode ^= mask;
                            cx.notify();
                        }
                    }),
                )
                .child(label)
        };

        div()
            .w(px(480.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(18.0))
                    .py(px(14.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("属性"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child(entry.path.clone()),
                    ),
            )
            .child(info_row("文件类型", file_type))
            .child(info_row("大小", size_human))
            .child(info_row("修改时间", mtime_str))
            .child(info_row("权限", orig_perm_str))
            .child(info_row("所有者 UID", entry.uid.to_string()))
            .child(info_row("组 GID", entry.gid.to_string()))
            .child(
                div()
                    .px(px(18.0))
                    .py(px(12.0))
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
                                    .child("编辑权限"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child(pending_perm_str),
                            ),
                    )
                    .child(
                        div()
                            .p(px(12.0))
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
                                    .gap(px(10.0))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child(div().w(px(76.0)))
                                    .child(div().w(px(32.0)).flex().justify_center().child("R"))
                                    .child(div().w(px(32.0)).flex().justify_center().child("W"))
                                    .child(div().w(px(32.0)).flex().justify_center().child("X")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(div().w(px(76.0)).text_xs().text_color(rgb(theme.text_secondary)).child("所有者"))
                                    .child(bit_btn("perm-ur", "R", 0o400))
                                    .child(bit_btn("perm-uw", "W", 0o200))
                                    .child(bit_btn("perm-ux", "X", 0o100)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(div().w(px(76.0)).text_xs().text_color(rgb(theme.text_secondary)).child("用户组"))
                                    .child(bit_btn("perm-gr", "R", 0o040))
                                    .child(bit_btn("perm-gw", "W", 0o020))
                                    .child(bit_btn("perm-gx", "X", 0o010)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(div().w(px(76.0)).text_xs().text_color(rgb(theme.text_secondary)).child("其他用户"))
                                    .child(bit_btn("perm-or", "R", 0o004))
                                    .child(bit_btn("perm-ow", "W", 0o002))
                                    .child(bit_btn("perm-ox", "X", 0o001)),
                            ),
                    )
                    .child(
                        div()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("特殊权限位"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(special_btn("perm-suid", "设置 UID", 0o4000))
                                    .child(special_btn("perm-sgid", "设置 GID", 0o2000))
                                    .child(special_btn("perm-sticky", "粘滞位", 0o1000)),
                            ),
                    ),
            )
            .child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if is_dirty { theme.accent } else { theme.text_muted }))
                            .child(if is_dirty { "有未应用的权限修改" } else { "权限已是最新状态" }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("reset-sftp-chmod")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if let ActiveModal::SftpRemoteProps { ref mut pending_mode, .. } = this.modal {
                                                *pending_mode = orig_mode;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child("还原"),
                            )
                            .child(
                                div()
                                    .id("save-sftp-chmod")
                                    .px(px(14.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.submit_sftp_chmod(None, cx);
                                        }),
                                    )
                                    .child("应用"),
                            ),
                    ),
            )
            .child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .id("cancel-sftp-chmod")
                            .px(px(14.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("关闭"),
                    ),
            )
    }

    fn render_sftp_delete_confirm_modal(
        &self,
        tab_id: usize,
        is_remote: bool,
        items: &[(String, bool)],
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let count = items.len();
        let items_backup = items.to_vec();
        let items_direct = items.to_vec();
        div()
            .w(px(380.0))
            .p(px(20.0))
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
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme.text_primary))
                    .child("删除"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child(format!("确定删除 {count} 个项目吗？")),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(if is_remote {
                                "请选择删除前是否先打包下载到本地备份目录以防止误删。"
                            } else {
                                "本地文件删除后无法恢复，请确认。"
                            }),
                    ),
            )
            .child(
                div()
                    .pt(px(6.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("sftp-del-cancel")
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
                            .child("取消"),
                    )
                    .children(is_remote.then(|| {
                        div()
                            .id("sftp-del-backup")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.warning))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.warning))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.sftp_execute_delete(
                                        tab_id,
                                        true,
                                        items_backup.clone(),
                                        true,
                                        cx,
                                    );
                                }),
                            )
                            .child("备份后删除")
                    }))
                    .child(
                        div()
                            .id("sftp-del-direct")
                            .px(px(14.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.danger))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.sftp_execute_delete(
                                        tab_id,
                                        is_remote,
                                        items_direct.clone(),
                                        false,
                                        cx,
                                    );
                                }),
                            )
                            .child("物理删除"),
                    ),
            )
    }

    fn render_sftp_conflict_modal(
        &self,
        direction: crate::sftp_ops::SftpTransferDirection,
        target_dir: &str,
        conflicts: &[crate::sftp_ops::ConflictTransferItem],
        decide_each: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::sftp_ops::{ConflictResolution, SftpTransferDirection};
        let count = conflicts.len();
        let verb = match direction {
            SftpTransferDirection::Upload => "正在上传到",
            SftpTransferDirection::Download => "正在下载到",
            SftpTransferDirection::LocalCopy | SftpTransferDirection::RemoteCopy => "正在复制到",
            SftpTransferDirection::LocalMove | SftpTransferDirection::RemoteMove => "正在移动到",
        };

        let header = div()
            .px(px(18.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme.text_primary))
                    .child(format!("{count} 个文件冲突")),
            )
            .child(
                div()
                    .id("conflict-close-x")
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
            );

        if !decide_each {
            let opt_btn = |id: &'static str, label: &'static str, action: Option<ConflictResolution>| {
                div()
                    .id(id)
                    .w_full()
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme.text_primary))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)).border_color(rgb(theme.accent)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| match action {
                            Some(res) => this.sftp_resolve_conflict_all(res, cx),
                            None => {
                                if let ActiveModal::SftpConflict { ref mut decide_each, .. } = this.modal {
                                    *decide_each = true;
                                    cx.notify();
                                }
                            }
                        }),
                    )
                    .child(label)
            };

            return div()
                .w(px(460.0))
                .rounded(px(10.0))
                .overflow_hidden()
                .bg(rgb(theme.bg_surface))
                .border_1()
                .border_color(rgb(theme.border))
                .shadow_lg()
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(header)
                .child(
                    div()
                        .p(px(18.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("如何处理这些文件？"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(format!("{verb} {target_dir} · 目标位置有 {count} 个同名项目。")),
                        )
                        .child(opt_btn("conflict-all-replace", "替换目标中的文件", Some(ConflictResolution::Replace)))
                        .child(opt_btn("conflict-all-skip", "跳过这些文件", Some(ConflictResolution::Skip)))
                        .child(opt_btn("conflict-decide-each", "让我决定每个文件", None)),
                )
                .child(
                    div()
                        .px(px(18.0))
                        .py(px(10.0))
                        .border_t_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .justify_end()
                        .child(
                            div()
                                .id("conflict-cancel")
                                .px(px(12.0))
                                .py(px(5.0))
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
                                .child("取消"),
                        ),
                );
        }

        // Per-file decision view (图 13)
        let all_decided = conflicts.iter().all(|c| c.resolution.is_some());
        let mut list = div()
            .id("conflict-each-scroll")
            .max_h(px(360.0))
            .overflow_y_scroll()
            .flex()
            .flex_col();

        for (idx, c) in conflicts.iter().enumerate() {
            let cur = c.resolution;
            let choice_btn = |sub: &'static str, label: &'static str, target_res: ConflictResolution| {
                let active = cur == Some(target_res);
                div()
                    .id((sub, idx))
                    .flex_1()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(rgb(if active { theme.bg_active } else { theme.bg_canvas }))
                    .border_1()
                    .border_color(rgb(if active { theme.accent } else { theme.border }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(rgb(if active { theme.accent } else { theme.text_primary }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let ActiveModal::SftpConflict { ref mut conflicts, .. } = this.modal {
                                if let Some(entry) = conflicts.get_mut(idx) {
                                    entry.resolution = Some(target_res);
                                }
                                cx.notify();
                            }
                        }),
                    )
                    .child(label)
            };

            list = list.child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(c.item.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(theme.text_muted))
                            .child(c.item.dst_path.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(choice_btn("c-rep", "替换", ConflictResolution::Replace))
                            .child(choice_btn("c-skip", "跳过", ConflictResolution::Skip))
                            .child(choice_btn("c-ren", "重命名副本", ConflictResolution::RenameCopy)),
                    ),
            );
        }

        div()
            .w(px(520.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(header)
            .child(
                div()
                    .px(px(18.0))
                    .py(px(8.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("请分别选择如何处理每个冲突文件。"),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("modal:conflict-each"),
                false,
                theme,
            ))
            .child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("conflict-back")
                            .px(px(12.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_secondary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    if let ActiveModal::SftpConflict { ref mut decide_each, .. } = this.modal {
                                        *decide_each = false;
                                        cx.notify();
                                    }
                                }),
                            )
                            .child("后退"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("conflict-cancel-2")
                                    .px(px(12.0))
                                    .py(px(5.0))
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
                                    .child("取消"),
                            )
                            .child(
                                div()
                                    .id("conflict-continue")
                                    .px(px(14.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(if all_decided { theme.accent } else { theme.border }))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if all_decided { 0xffffff } else { theme.text_muted }))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if all_decided {
                                                this.sftp_apply_conflict_decisions(cx);
                                            }
                                        }),
                                    )
                                    .child("继续"),
                            ),
                    ),
            )
    }
}
