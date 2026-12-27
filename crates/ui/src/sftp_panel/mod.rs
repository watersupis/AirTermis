//! SFTP 面板主入口、顶部工具栏、筛选器与拖拽预览组件。

mod drawer;
mod local_pane;
mod remote_pane;

use crate::context_menu::{ContextAction, ContextMenuItem};
use crate::icons::{
    ICON_ARROW_LEFT, ICON_ARROW_RIGHT, ICON_ARROW_UP, ICON_BOOKMARK, ICON_CHEVRON_DOWN,
    ICON_CLIPBOARD, ICON_CLOSE, ICON_COLUMNS, ICON_COPY, ICON_DISCONNECT, ICON_FILE,
    ICON_FOLDER_SOLID, ICON_LOGS, ICON_MINIMIZE, ICON_PANEL_SINGLE, ICON_PAUSE, ICON_PLAY,
    ICON_REFRESH, ICON_SCISSORS, ICON_SEARCH, ICON_SYNC, ICON_TRANSFER, ICON_TRIANGLE_LEFT,
    ICON_TRIANGLE_RIGHT, ICON_UNDO, icon,
};
use crate::scrollbar::{render_loading_overlay, render_v_scrollbar, wrap_v_scroll};
use crate::sftp_ops::{
    PendingTransferItem, SftpDrawerTab, SftpTransferDirection, SftpTransferRecord,
    TransferItemStatus, is_archive_filename,
};
use crate::tooltip::text_tooltip;
use crate::workspace::{
    OxTermisWorkspace, LocalFileEntry, SftpBookmark, SftpSortField, SftpState, list_local_dir,
    save_sftp_bookmarks, truncate_ellipsis,
};
use chrono::{Local, TimeZone};
use gpui::prelude::FluentBuilder;
use gpui::{
    AppContext, Context, Div, ExternalPaths, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px, relative, rgb, rgba,
};
use oxtermis_core::{AppTheme, Locale, resolve_file_type_label};
use oxtermis_ssh::RemoteFileEntry;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, atomic::Ordering};

pub(super) fn estimate_inline_rename_width(name: &str) -> f32 {
    let text_px: f32 = name
        .chars()
        .map(|c| match c {
            '.' | ',' | ':' | ';' | '!' | '|' | 'i' | 'l' | 'I' | '1' | 't' | 'f' | 'r' | 'j' => 4.2,
            'm' | 'w' | 'M' | 'W' => 8.8,
            c if c.is_ascii_uppercase() => 7.0,
            c if c.is_ascii() => 6.0,
            _ => 12.0,
        })
        .sum();
    (text_px + 14.0).max(36.0)
}

pub(super) fn format_bookmark_path(path: &str, max_chars: usize) -> String {
    if path.chars().count() <= max_chars {
        return path.to_string();
    }
    let sep = if path.contains('\\') && !path.contains('/') {
        '\\'
    } else {
        '/'
    };
    let trimmed = path.trim_end_matches(sep);
    let segments: Vec<&str> = trimmed.split(sep).filter(|s| !s.is_empty()).collect();
    let Some(&tail) = segments.last() else {
        return path.to_string();
    };
    let prefix_len = 2; // "…/" or "…\"
    if tail.chars().count() + prefix_len >= max_chars {
        return format!("…{sep}{tail}");
    }
    let mut kept: Vec<&str> = vec![tail];
    let mut used = tail.chars().count();
    for &seg in segments[..segments.len() - 1].iter().rev() {
        let add = seg.chars().count() + 1; // segment + sep
        if used + add + prefix_len <= max_chars {
            kept.push(seg);
            used += add;
        } else {
            break;
        }
    }
    kept.reverse();
    format!("…{sep}{}", kept.join(&sep.to_string()))
}

pub(super) fn format_drag_action_hint(verb: &str, first_name: &str, count: usize, target_dir: &str) -> String {
    let short_name = truncate_ellipsis(first_name, 26);
    if count <= 1 {
        format!("{verb} {short_name} 到 {target_dir} 目录下")
    } else {
        format!("{verb} {short_name} 等 {count} 个项目到 {target_dir} 目录下")
    }
}

#[derive(Clone)]
pub(crate) struct DragLocalFiles {
    pub items: Vec<(PathBuf, String, u64)>,
    pub hover_hint: Arc<Mutex<Option<String>>>,
    pub bg: u32,
    pub border: u32,
    pub fg: u32,
}

impl Render for DragLocalFiles {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let dynamic = self.hover_hint.lock().ok().and_then(|g| g.clone());
        let label = dynamic.unwrap_or_else(|| {
            let short = truncate_ellipsis(&self.items[0].1, 26);
            if self.items.len() == 1 {
                format!("拖拽 {short}")
            } else {
                format!("拖拽 {short} 等 {} 个项目", self.items.len())
            }
        });
        div()
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(6.0))
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.border))
            .shadow_md()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(self.fg))
            .child(label)
    }
}

#[derive(Clone)]
pub(crate) struct DragRemoteFiles {
    pub items: Vec<(String, String, u64)>,
    pub hover_hint: Arc<Mutex<Option<String>>>,
    pub bg: u32,
    pub border: u32,
    pub fg: u32,
}

impl Render for DragRemoteFiles {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let dynamic = self.hover_hint.lock().ok().and_then(|g| g.clone());
        let label = dynamic.unwrap_or_else(|| {
            let short = truncate_ellipsis(&self.items[0].1, 26);
            if self.items.len() == 1 {
                format!("拖拽 {short}")
            } else {
                format!("拖拽 {short} 等 {} 个项目", self.items.len())
            }
        });
        div()
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(6.0))
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.border))
            .shadow_md()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(self.fg))
            .child(label)
    }
}

pub(super) fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

pub(super) fn format_mtime(epoch_secs: u64) -> String {
    if epoch_secs == 0 {
        return "—".into();
    }
    match Local.timestamp_opt(epoch_secs as i64, 0).single() {
        Some(dt) => dt.format("%Y-%m-%d %H:%M").to_string(),
        None => "—".into(),
    }
}

pub(super) fn format_perms(mode: u32) -> String {
    if mode == 0 {
        "—".into()
    } else {
        format!("{:04o}", mode & 0o7777)
    }
}

pub(super) fn sort_indicator(active: SftpSortField, asc: bool, field: SftpSortField) -> &'static str {
    if active != field {
        ""
    } else if asc {
        " ▲"
    } else {
        " ▼"
    }
}

pub(super) fn matches_filter(name: &str, query: &str, case_sensitive: bool, use_regex: bool) -> bool {
    if query.is_empty() {
        return true;
    }
    if use_regex {
        let pattern = if case_sensitive {
            query.to_string()
        } else {
            format!("(?i){query}")
        };
        if let Ok(re) = regex_lite_match(&pattern, name) {
            return re;
        }
    }
    if case_sensitive {
        name.contains(query)
    } else {
        name.to_ascii_lowercase().contains(&query.to_ascii_lowercase())
    }
}

/// Simple wildcard/regex-like matcher supporting `.*`, `.`, `^`, `$`, `|` without adding extra crate deps.
pub(super) fn regex_lite_match(pattern: &str, text: &str) -> Result<bool, ()> {
    let (ci, pat) = if let Some(rest) = pattern.strip_prefix("(?i)") {
        (true, rest)
    } else {
        (false, pattern)
    };
    let haystack = if ci { text.to_ascii_lowercase() } else { text.to_string() };
    for branch in pat.split('|') {
        let b = if ci { branch.to_ascii_lowercase() } else { branch.to_string() };
        let anchored_start = b.starts_with('^');
        let anchored_end = b.ends_with('$');
        let core = b.trim_start_matches('^').trim_end_matches('$');
        let parts: Vec<&str> = core.split(".*").collect();
        if parts.len() == 1 {
            let matched = match (anchored_start, anchored_end) {
                (true, true) => haystack == core,
                (true, false) => haystack.starts_with(core),
                (false, true) => haystack.ends_with(core),
                (false, false) => haystack.contains(core),
            };
            if matched {
                return Ok(true);
            }
        } else {
            let mut pos = 0usize;
            let mut ok = true;
            for (i, part) in parts.iter().enumerate() {
                if part.is_empty() {
                    continue;
                }
                if i == 0 && anchored_start {
                    if !haystack[pos..].starts_with(part) {
                        ok = false;
                        break;
                    }
                    pos += part.len();
                } else if let Some(found) = haystack[pos..].find(part) {
                    pos += found + part.len();
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && (!anchored_end || haystack.ends_with(parts.last().copied().unwrap_or(""))) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(super) fn sftp_nav_local(state: &mut SftpState, target: PathBuf, cx: &mut Context<OxTermisWorkspace>) {
    if state.local_dir != target {
        state.local_history.truncate(state.local_history_idx + 1);
        state.local_history.push(target.clone());
        state.local_history_idx = state.local_history.len().saturating_sub(1);
        state.local_dir = target;
        state.selected_local = None;
        state.selected_local_set.clear();
        state.bookmark_outlined_local = None;
    }
    state.local_entries = list_local_dir(&state.local_dir);
    let disp = state.local_dir.display().to_string();
    let inp = state.local_path_input.clone();
    inp.update(cx, |i, cx| i.set_value(disp, cx));
    OxTermisWorkspace::scroll_sftp_bc_to_end(state.local_bc_scroll.clone(), cx);
}

pub(super) fn sftp_nav_remote(state: &mut SftpState, target: String, cx: &mut Context<OxTermisWorkspace>) {
    let norm = if target.is_empty() {
        "/".to_string()
    } else {
        target
    };
    if state.remote_dir != norm {
        state.remote_history.truncate(state.remote_history_idx + 1);
        state.remote_history.push(norm.clone());
        state.remote_history_idx = state.remote_history.len().saturating_sub(1);
        state.remote_dir = norm.clone();
        state.selected_remote = None;
        state.selected_remote_set.clear();
        state.bookmark_outlined_remote = None;
    }
    let inp = state.remote_path_input.clone();
    inp.update(cx, |i, cx| i.set_value(norm, cx));
    OxTermisWorkspace::scroll_sftp_bc_to_end(state.remote_bc_scroll.clone(), cx);
}

pub(super) fn join_remote(dir: &str, name: &str) -> String {
    let base = dir.trim_end_matches('/');
    if base.is_empty() {
        format!("/{name}")
    } else {
        format!("{base}/{name}")
    }
}


impl OxTermisWorkspace {
    pub(crate) fn render_sftp_panel(
        &self,
        tab_id: usize,
        sftp_state: &SftpState,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme_c = *theme;
        let active_host_id = sftp_state.host_id.clone();
        let filter_query = sftp_state.filter_input.read(cx).value().trim().to_string();
        let filter_cs = sftp_state.filter_case_sensitive;
        let filter_re = sftp_state.filter_regex;
        let remote_only = sftp_state.remote_only;

        let log_badge_count = sftp_state.op_logs.len();
        let active_pending_count = sftp_state
            .active_transfer
            .as_ref()
            .map(|b| {
                b.items
                    .iter()
                    .filter(|i| matches!(i.status, TransferItemStatus::Pending | TransferItemStatus::Running))
                    .count()
            })
            .unwrap_or(0);
        let transfer_badge_count = active_pending_count + sftp_state.transfer_history.len();

        let tb_btn = |id: (&'static str, usize),
                      icon_path: &'static str,
                      tip: &'static str,
                      active: bool,
                      danger: bool| {
            let col = if danger {
                theme_c.danger
            } else if active {
                theme_c.accent
            } else {
                theme_c.text_secondary
            };
            div()
                .id(id)
                .w(px(26.0))
                .h(px(26.0))
                .rounded(px(5.0))
                .bg(rgb(if active {
                    theme_c.bg_active
                } else {
                    theme_c.bg_sidebar
                }))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tooltip(text_tooltip(
                    tip,
                    theme_c.bg_surface,
                    theme_c.border,
                    theme_c.text_primary,
                ))
                .hover(move |s| s.bg(rgb(theme_c.bg_hover)))
                .child(icon(icon_path, 14.0, col))
        };

        // ── 1. Top Toolbar (图 7 & 图 8) ──
        let paste_blocked_cross_cut = sftp_state
            .clipboard
            .as_ref()
            .is_some_and(|c| c.is_cut && c.is_remote != sftp_state.active_pane_is_remote);
        let can_paste = sftp_state.clipboard.is_some() && !paste_blocked_cross_cut;
        let paste_tip = if sftp_state.clipboard.is_none() {
            "粘贴（剪贴板为空）"
        } else if paste_blocked_cross_cut {
            "禁止跨窗格剪切粘贴（跨窗格请使用复制）"
        } else {
            "粘贴 (Ctrl+V)"
        };

        let paste_btn = if can_paste {
            tb_btn(("sftp-tb-paste", tab_id), ICON_CLIPBOARD, paste_tip, true, false)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        cx.stop_propagation();
                        this.sftp_paste_from_toolbar(tab_id, cx);
                    }),
                )
        } else {
            div()
                .id(("sftp-tb-paste", tab_id))
                .w(px(26.0))
                .h(px(26.0))
                .rounded(px(5.0))
                .opacity(0.38)
                .flex()
                .items_center()
                .justify_center()
                .cursor_default()
                .tooltip(text_tooltip(
                    paste_tip,
                    theme_c.bg_surface,
                    theme_c.border,
                    theme_c.text_primary,
                ))
                .child(icon(ICON_CLIPBOARD, 14.0, theme_c.text_muted))
        };

        let mut right_tools = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                tb_btn(("sftp-tb-copy", tab_id), ICON_COPY, "复制 (Ctrl+C)", false, false)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            cx.stop_propagation();
                            this.sftp_copy_selected(tab_id, false, cx);
                        }),
                    ),
            )
            .child(
                tb_btn(("sftp-tb-cut", tab_id), ICON_SCISSORS, "剪切 (Ctrl+X)", false, false)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            cx.stop_propagation();
                            this.sftp_copy_selected(tab_id, true, cx);
                        }),
                    ),
            )
            .child(paste_btn);

        // Inline expandable filter bar (auto-closes on blur / outside click)
        if sftp_state.search_open {
            right_tools = right_tools.child(
                div()
                    .h(px(28.0))
                    .px(px(4.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme_c.bg_surface))
                    .border_1()
                    .border_color(rgb(theme_c.border))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .gap(px(3.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(div().w(px(148.0)).h(px(22.0)).child(sftp_state.filter_input.clone()))
                    .child(
                        div()
                            .id(("sftp-flt-close", tab_id))
                            .w(px(22.0))
                            .h(px(20.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme_c.bg_active))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "关闭文件筛选",
                                theme_c.bg_surface,
                                theme_c.border,
                                theme_c.text_primary,
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        s.search_open = false;
                                        s.filter_input.update(cx, |i, cx| i.set_value("", cx));
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_SEARCH, 12.0, theme_c.accent)),
                    )
                    .child(
                        div()
                            .id(("sftp-flt-aa", tab_id))
                            .px(px(5.0))
                            .h(px(20.0))
                            .rounded(px(4.0))
                            .bg(rgb(if filter_cs {
                                theme_c.bg_active
                            } else {
                                theme_c.bg_surface
                            }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if filter_cs {
                                theme_c.accent
                            } else {
                                theme_c.text_muted
                            }))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "区分大小写",
                                theme_c.bg_surface,
                                theme_c.border,
                                theme_c.text_primary,
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        s.filter_case_sensitive = !s.filter_case_sensitive;
                                    }
                                    cx.notify();
                                }),
                            )
                            .child("Aa"),
                    )
                    .child(
                        div()
                            .id(("sftp-flt-re", tab_id))
                            .px(px(5.0))
                            .h(px(20.0))
                            .rounded(px(4.0))
                            .bg(rgb(if filter_re {
                                theme_c.bg_active
                            } else {
                                theme_c.bg_surface
                            }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if filter_re {
                                theme_c.accent
                            } else {
                                theme_c.text_muted
                            }))
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "正则表达式筛选",
                                theme_c.bg_surface,
                                theme_c.border,
                                theme_c.text_primary,
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        s.filter_regex = !s.filter_regex;
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(".*"),
                    ),
            );
        } else {
            right_tools = right_tools.child(
                tb_btn(("sftp-tb-search", tab_id), ICON_SEARCH, "筛选 (Ctrl+F)", false, false)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            cx.stop_propagation();
                            if let Some(s) = this.sftp_state_mut(tab_id) {
                                s.search_open = true;
                                s.filter_input.read(cx).focus_handle().clone().focus(window, cx);
                            }
                            cx.notify();
                        }),
                    ),
            );
        }

        let drawer_toggle_btn = |id: (&'static str, usize),
                                 icon_path: &'static str,
                                 tip: &'static str,
                                 target_tab: SftpDrawerTab,
                                 badge: usize| {
            let active = sftp_state.bottom_drawer == Some(target_tab)
                && sftp_state.open_drawer_tabs.contains(&target_tab);
            div()
                .relative()
                .child(tb_btn(id, icon_path, tip, active, false).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            if !s.open_drawer_tabs.contains(&target_tab) {
                                s.open_drawer_tabs.push(target_tab);
                                s.bottom_drawer = Some(target_tab);
                            } else if s.bottom_drawer != Some(target_tab) {
                                s.bottom_drawer = Some(target_tab);
                            } else {
                                s.open_drawer_tabs.retain(|t| *t != target_tab);
                                s.bottom_drawer = s.open_drawer_tabs.last().copied();
                            }
                        }
                        cx.notify();
                    }),
                ))
                .children((badge > 0).then(|| {
                    div()
                        .absolute()
                        .top(px(-2.0))
                        .right(px(-2.0))
                        .px(px(3.5))
                        .rounded_full()
                        .bg(rgb(theme_c.text_muted))
                        .text_size(px(9.0))
                        .text_color(rgb(0xffffff))
                        .child(if badge > 99 { "99+".into() } else { badge.to_string() })
                }))
        };

        right_tools = right_tools
            .child(drawer_toggle_btn(
                ("sftp-tb-bm", tab_id),
                ICON_BOOKMARK,
                "书签管理",
                SftpDrawerTab::Bookmarks,
                0,
            ))
            .child(drawer_toggle_btn(
                ("sftp-tb-oplog", tab_id),
                ICON_LOGS,
                "操作日志管理",
                SftpDrawerTab::OpLog,
                log_badge_count,
            ))
            .child(drawer_toggle_btn(
                ("sftp-tb-sync", tab_id),
                ICON_SYNC,
                "同步管理",
                SftpDrawerTab::Sync,
                0,
            ))
            .child(drawer_toggle_btn(
                ("sftp-tb-transfers", tab_id),
                ICON_TRANSFER,
                "传输管理",
                SftpDrawerTab::Transfers,
                transfer_badge_count,
            ))
            .child(
                tb_btn(("sftp-tb-disconnect", tab_id), ICON_DISCONNECT, "断开 SFTP 连接", false, true)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, window, cx| {
                            this.close_tab(tab_id, window, cx);
                        }),
                    ),
            );

        let can_undo = !sftp_state.undo_stack.is_empty();
        let top_undo_btn = if can_undo {
            tb_btn(("sftp-tb-undo", tab_id), ICON_UNDO, "撤销上一操作", true, false)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        cx.stop_propagation();
                        this.sftp_undo_last(tab_id, cx);
                    }),
                )
        } else {
            div()
                .id(("sftp-tb-undo", tab_id))
                .w(px(26.0))
                .h(px(26.0))
                .rounded(px(5.0))
                .opacity(0.38)
                .flex()
                .items_center()
                .justify_center()
                .cursor_default()
                .tooltip(text_tooltip(
                    "撤销（暂无可撤销操作）",
                    theme_c.bg_surface,
                    theme_c.border,
                    theme_c.text_primary,
                ))
                .child(icon(ICON_UNDO, 14.0, theme_c.text_muted))
        };

        let top_toolbar = div()
            .h(px(36.0))
            .w_full()
            .flex_shrink_0()
            .px(px(10.0))
            .bg(rgb(theme_c.bg_canvas))
            .border_b_1()
            .border_color(rgb(theme_c.border))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(top_undo_btn)
                    .child(
                        tb_btn(
                            ("sftp-tb-dual", tab_id),
                            if remote_only {
                                ICON_PANEL_SINGLE
                            } else {
                                ICON_COLUMNS
                            },
                            if remote_only {
                                "当前：仅远程视图（点击切换双栏）"
                            } else {
                                "当前：双栏视图（点击切换仅远程）"
                            },
                            !remote_only,
                            false,
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                cx.stop_propagation();
                                if let Some(s) = this.sftp_state_mut(tab_id) {
                                    s.remote_only = !s.remote_only;
                                }
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(right_tools);


        let left_pane = if !remote_only {
            Some(self.render_sftp_local_pane(
                tab_id,
                sftp_state,
                theme,
                locale,
                &active_host_id,
                &filter_query,
                filter_cs,
                filter_re,
                cx,
            ))
        } else {
            None
        };
        let right_pane = self.render_sftp_remote_pane(
            tab_id,
            sftp_state,
            theme,
            locale,
            &active_host_id,
            &filter_query,
            filter_cs,
            filter_re,
            cx,
        );
        self.render_sftp_body_and_drawer(
            tab_id,
            sftp_state,
            theme,
            locale,
            active_host_id,
            can_undo,
            log_badge_count,
            transfer_badge_count,
            top_toolbar,
            left_pane,
            right_pane,
            cx,
        )
    }
}
