//! 全局模态弹窗分发中心与公共设置行、下拉框、开关、颜色圆点控件。

mod file_editor;
mod host_form;
#[cfg(feature = "full")]
mod local_profile;
mod misc;
mod settings_appearance;
mod settings_core;
#[cfg(feature = "full")]
mod settings_mcp;
mod settings_sftp;
mod sftp_modals;
#[cfg(feature = "full")]
mod workspaces_recordings;

#[allow(unused_imports)]
use crate::icons::{
    ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CLOSE, ICON_CMD, ICON_COPY, ICON_DOWNLOAD,
    ICON_FOLDER, ICON_GITHUB, ICON_INFO, ICON_LOGS, ICON_PALETTE, ICON_PLUS, ICON_POWERSHELL,
    ICON_REFRESH, ICON_RESTORE, ICON_SERVER, ICON_SETTINGS, ICON_TERMINAL, ICON_UPLOAD, ICON_WSL,
    icon, oxtermis_logo_badge,
};
use crate::scrollbar::{render_v_scrollbar, wrap_v_scroll};
use crate::workspace::{
    ActiveModal, OxTermisWorkspace, SessionKind, SettingsSection, parse_hex_color,
};
use gpui::{
    AppContext, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    PathPromptOptions, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};
use oxtermis_core::{
    AppTheme, Locale, ThemeVariant, all_themes, builtin_terminal_themes, config_dir, db_path, t,
};
#[cfg(feature = "full")]
use oxtermis_plugins::PluginSlot;
#[cfg(not(feature = "full"))]
use crate::full_stubs::PluginSlot;

pub(super) const HOST_COLORS: &[&str] = &[
    "#ef4444", "#f97316", "#eab308", "#22c55e", "#0284c7", "#3b82f6", "#8b5cf6", "#ec4899",
];

pub(super) fn color_dot_ring(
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

pub(super) fn color_clear_ring(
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

pub(super) fn checkbox_box(checked: bool, theme: &AppTheme) -> Div {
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

pub(super) fn scan_ssh_key_files() -> Vec<String> {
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

pub(super) fn mask_secret_token(tok: &str) -> String {
    let chars: Vec<char> = tok.chars().collect();
    if chars.len() <= 12 {
        return "•".repeat(chars.len().max(8));
    }
    let head: String = chars[..6].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}••••••••••••••{tail}")
}

pub(super) fn toggle_switch(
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
pub(super) fn dropdown_btn(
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

pub(super) fn stepper_box<F1, F2>(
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

pub(super) fn setting_row(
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


impl OxTermisWorkspace {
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
            ActiveModal::SftpFileEditor {
                file_path,
                is_local,
                crlf,
                editor,
                saving,
                ..
            } => self.render_sftp_file_editor_modal(
                file_path,
                *is_local,
                *crlf,
                editor,
                *saving,
                theme,
                cx,
            ),
        };

        let block_backdrop_close = matches!(
            self.modal,
            ActiveModal::PluginRestartRequired {
                force_mandatory: true
            } | ActiveModal::SftpHashToolConfirm { .. }
                | ActiveModal::SftpFileEditor { .. }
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
}
