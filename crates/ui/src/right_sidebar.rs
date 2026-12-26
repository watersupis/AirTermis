use crate::icons::{
    ICON_BROADCAST, ICON_CHECK_ALL, ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT, ICON_CLOSE, ICON_EDIT,
    ICON_PAUSE, ICON_PLAY, ICON_PLUS, ICON_REFRESH, ICON_TRASH, icon,
};
use crate::scrollbar::{render_v_scrollbar, wrap_v_scroll};
use crate::text_input::TextInput;
use crate::toast::ToastLevel;
use crate::tooltip::text_tooltip;
use crate::workspace::{HyperShellWorkspace, TabBody};
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, InteractiveElement, KeyDownEvent, MouseButton,
    ParentElement, StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};
use hypershell_core::{AppTheme, Locale, QuickCommandSnippet, ThemeVariant};
use hypershell_plugins::PluginCapability;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone)]
pub(crate) struct PublicCommandItem {
    pub name: String,
    pub label: String,
    pub command: String,
    pub search_en: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PublicCommandGroup {
    pub key: String,
    pub name: String,
    pub items: Vec<PublicCommandItem>,
    pub children: Vec<PublicCommandGroup>,
}

fn non_flag_tokens(cmd_name: &str) -> Vec<&str> {
    cmd_name
        .split_whitespace()
        .take_while(|tok| !tok.starts_with('-'))
        .collect()
}

fn build_public_cmd_tree(
    key: String,
    display_name: String,
    depth: usize,
    raw_items: Vec<PublicCommandItem>,
) -> PublicCommandGroup {
    if depth >= 3 || raw_items.len() < 2 {
        return PublicCommandGroup {
            key,
            name: display_name,
            items: raw_items,
            children: Vec::new(),
        };
    }

    let mut direct_items = Vec::new();
    let mut buckets: BTreeMap<String, Vec<PublicCommandItem>> = BTreeMap::new();

    for item in raw_items {
        let toks = non_flag_tokens(&item.name);
        if toks.len() > depth {
            buckets
                .entry(toks[depth].to_string())
                .or_default()
                .push(item);
        } else {
            direct_items.push(item);
        }
    }

    let mut children = Vec::new();
    for (sub_tok, sub_items) in buckets {
        if sub_items.len() >= 2 {
            let child_key = format!("{key} {sub_tok}");
            let child_name = format!("{key} {sub_tok}");
            children.push(build_public_cmd_tree(child_key, child_name, depth + 1, sub_items));
        } else {
            direct_items.extend(sub_items);
        }
    }

    PublicCommandGroup {
        key,
        name: display_name,
        items: direct_items,
        children,
    }
}

#[derive(Deserialize)]
struct RawKbRoot {
    commands: Vec<RawKbCmd>,
}

#[derive(Deserialize)]
struct RawKbCmd {
    name: String,
    body: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    description_zh: String,
}

pub(crate) fn load_public_command_library() -> &'static Vec<PublicCommandGroup> {
    static CACHE: OnceLock<Vec<PublicCommandGroup>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut by_group: BTreeMap<String, Vec<PublicCommandItem>> = BTreeMap::new();
        if let Ok(parsed) =
            serde_json::from_str::<RawKbRoot>(include_str!("../assets/public_commands.json"))
        {
            for item in parsed.commands {
                let root = item
                    .name
                    .split_whitespace()
                    .next()
                    .unwrap_or("other")
                    .to_string();
                let primary_desc = if !item.description_zh.trim().is_empty() {
                    item.description_zh.trim()
                } else {
                    item.description.trim()
                };
                let label = if !primary_desc.is_empty() {
                    if primary_desc.chars().count() > 64 {
                        let short: String = primary_desc.chars().take(64).collect();
                        format!("{short}…")
                    } else {
                        primary_desc.to_string()
                    }
                } else {
                    item.name.clone()
                };
                by_group.entry(root).or_default().push(PublicCommandItem {
                    name: item.name,
                    label,
                    command: item.body,
                    search_en: item.description,
                });
            }
        }
        // Curated Chinese system ops commands
        let sys_items = by_group.entry("system".to_string()).or_default();
        for (label, cmd) in [
            ("磁盘空间概览", "df -h"),
            ("当前目录各文件夹大小", "du -sh * | sort -hr | head -n 20"),
            ("内存使用情况", "free -h"),
            ("查看监听端口与进程", "ss -tulnp"),
            ("查看 CPU 占用前 15 进程", "ps aux --sort=-%cpu | head -n 15"),
        ] {
            sys_items.push(PublicCommandItem {
                name: format!("system {cmd}"),
                label: label.to_string(),
                command: cmd.to_string(),
                search_en: String::new(),
            });
        }
        by_group
            .into_iter()
            .map(|(name, items)| build_public_cmd_tree(name.clone(), name, 1, items))
            .collect()
    })
}

fn parse_help_to_snippets(cmd: &str, raw_help: &str) -> Vec<QuickCommandSnippet> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let group = format!("{cmd} (自动生成)");
    let now = now_unix_secs();

    for raw_line in raw_help.lines() {
        if out.len() >= 30 {
            break;
        }
        let line = raw_line.trim_end();
        if line.len() < 4 || !line.starts_with(' ') {
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with("Usage") || trimmed.starts_with("usage") {
            continue;
        }
        // Split token + description by >=2 spaces or tab
        let split_pos = trimmed
            .find("  ")
            .or_else(|| trimmed.find('\t'));
        let Some(pos) = split_pos else {
            continue;
        };
        let left = trimmed[..pos].trim();
        let desc = trimmed[pos..].trim();
        if left.is_empty() || desc.is_empty() || left.len() > 42 {
            continue;
        }

        let generated_cmd = if left.starts_with('-') {
            // Option flag like "-a, --all" or "--format string"
            let first_flag = left
                .split([',', ' '])
                .find(|s| s.starts_with('-'))
                .unwrap_or(left);
            format!("{cmd} {first_flag} ")
        } else {
            // Subcommand like "build" or "ps"
            let sub = left.split_whitespace().next().unwrap_or("");
            if sub.is_empty()
                || !sub
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
            {
                continue;
            }
            format!("{cmd} {sub} ")
        };

        if seen.insert(generated_cmd.clone()) {
            let short_desc: String = if desc.chars().count() > 56 {
                format!("{}...", desc.chars().take(56).collect::<String>())
            } else {
                desc.to_string()
            };
            out.push(QuickCommandSnippet {
                id: format!("help-{}-{}", cmd, uuid::Uuid::new_v4()),
                title: short_desc,
                command: generated_cmd,
                group: group.clone(),
                use_count: 0,
                last_used_at: 0,
                created_at: now,
            });
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RightSidebarMode {
    None,
    QuickCommands,
    HostMonitor(String), // host_id
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuickCommandsTab {
    Snippets,
    Library,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RightMonitorTab {
    Overview,
    Disk,
    Network,
}

fn default_workspace_layout() -> String {
    "2col".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SavedWorkspacePreset {
    pub id: String,
    pub name: String,
    pub host_ids: Vec<String>,
    pub local_shell_ids: Vec<String>,
    #[serde(default = "default_workspace_layout")]
    pub layout: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RecordingItem {
    pub name: String,
    pub kind: &'static str, // "文本记录" | "会话录制"
    pub path: PathBuf,
    pub size_bytes: u64,
}

pub(crate) const BUILTIN_QUICK_SNIPPETS: &[(&str, &str)] = &[
    ("系统资源总览", "uptime && free -h && df -h /"),
    ("监听端口列表", "ss -tulnp"),
    ("Docker 容器状态", "docker ps -a"),
    ("大目录排查", "du -sh * 2>/dev/null | sort -hr | head -n 15"),
    ("查看公网出口 IP", "curl -s ifconfig.me && echo"),
    ("Nginx 测试并重载", "nginx -t && systemctl reload nginx"),
];

pub(crate) fn hypershell_data_dir() -> PathBuf {
    hypershell_core::config_dir()
}

pub(crate) fn load_workspace_presets() -> Vec<SavedWorkspacePreset> {
    let path = hypershell_data_dir().join("workspaces.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save_workspace_presets(presets: &[SavedWorkspacePreset]) {
    let dir = hypershell_data_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(presets) {
        let _ = fs::write(dir.join("workspaces.json"), json);
    }
}

pub(crate) fn list_saved_recordings() -> Vec<RecordingItem> {
    let base = hypershell_data_dir();
    let mut out = Vec::new();
    for (sub, kind) in [("transcripts", "文本记录"), ("recordings", "会话录制")] {
        let dir = base.join(sub);
        if let Ok(rd) = fs::read_dir(dir) {
            for ent in rd.flatten() {
                let path = ent.path();
                if path.is_file() {
                    let size_bytes = ent.metadata().map(|m| m.len()).unwrap_or(0);
                    let name = ent.file_name().to_string_lossy().into_owned();
                    out.push(RecordingItem {
                        name,
                        kind,
                        path,
                        size_bytes,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| b.name.cmp(&a.name));
    out
}

impl HyperShellWorkspace {
    pub(crate) fn send_command_to_active_or_broadcast(
        &mut self,
        cmd: &str,
        execute_enter: bool,
        cx: &mut Context<Self>,
    ) {
        let normalized = cmd.replace("\r\n", "\n").replace('\n', "\r");
        let payload = if execute_enter && !normalized.ends_with('\r') {
            format!("{normalized}\r")
        } else {
            normalized
        };

        if self.broadcast_enabled && self.has_capability(PluginCapability::CommandBroadcast) {
            let mut sent = 0usize;
            for tab in &self.tabs {
                if self.broadcast_target_tabs.contains(&tab.id) {
                    if let TabBody::Terminal { view, .. } = &tab.body {
                        view.read(cx).send_text(&payload);
                        sent += 1;
                    }
                }
            }
            self.status_message = if sent == 0 {
                "广播已开启，但没有选中任何终端：请在上方点选要广播的终端会话".into()
            } else {
                format!("已广播命令至 {sent} 个终端").into()
            };
            cx.notify();
            return;
        }

        if !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法发送指令",
                "请先聚焦在终端页签下，或开启「命令广播」后再发送",
                cx,
            );
            cx.notify();
            return;
        }

        if let Some(active_id) = self.active_tab_id {
            if let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) {
                if let TabBody::Terminal { view, .. } = &tab.body {
                    view.read(cx).send_text(&payload);
                    let first_line = cmd.lines().next().unwrap_or(cmd).trim();
                    self.status_message = format!("已发送命令: {first_line}").into();
                    cx.notify();
                    return;
                }
            }
        }

        cx.notify();
    }

    pub(crate) fn render_broadcast_bar(
        &self,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !self.broadcast_enabled || !self.has_capability(PluginCapability::CommandBroadcast) {
            return None;
        }

        let term_tabs: Vec<(usize, String)> = self
            .tabs
            .iter()
            .filter(|t| matches!(t.body, TabBody::Terminal { .. }))
            .map(|t| (t.id, t.title.to_string()))
            .collect();
        let all_ids: Vec<usize> = term_tabs.iter().map(|(id, _)| *id).collect();
        let total = term_tabs.len();
        let selected_count = term_tabs
            .iter()
            .filter(|(id, _)| self.broadcast_target_tabs.contains(id))
            .count();

        let mut chips = div()
            .id("bcast-chips-strip")
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0));

        if term_tabs.is_empty() {
            chips = chips.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无可广播的终端会话"),
            );
        } else {
            for (tid, title) in term_tabs {
                let is_sel = self.broadcast_target_tabs.contains(&tid);
                chips = chips.child(
                    div()
                        .id(("bcast-chip", tid))
                        .flex_shrink_0()
                        .px(px(9.0))
                        .py(px(3.0))
                        .rounded(px(99.0))
                        .bg(if is_sel {
                            rgb(theme.bg_active)
                        } else {
                            rgb(theme.bg_canvas)
                        })
                        .border_1()
                        .border_color(if is_sel {
                            rgb(theme.accent)
                        } else {
                            rgb(theme.border)
                        })
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .text_xs()
                        .text_color(if is_sel {
                            rgb(theme.accent)
                        } else {
                            rgb(theme.text_secondary)
                        })
                        .cursor_pointer()
                        .hover(move |s| s.border_color(rgb(theme.accent)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                if let Some(pos) =
                                    this.broadcast_target_tabs.iter().position(|&x| x == tid)
                                {
                                    this.broadcast_target_tabs.remove(pos);
                                } else {
                                    this.broadcast_target_tabs.push(tid);
                                }
                                this.sync_broadcast_router();
                                cx.notify();
                            }),
                        )
                        .child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgb(if is_sel {
                                    theme.success
                                } else {
                                    theme.text_muted
                                })),
                        )
                        .child(div().whitespace_nowrap().child(title)),
                );
            }
        }

        Some(
            div()
                .w_full()
                .flex_shrink_0()
                .px(px(12.0))
                .py(px(6.0))
                .bg(rgb(theme.bg_surface))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .id("bcast-live-badge")
                        .flex_shrink_0()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(5.0))
                        .bg(rgb(theme.bg_active))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .tooltip(text_tooltip(
                            "在当前聚焦终端中输入或粘贴命令，将实时同步到所有已选中的终端",
                            theme.bg_surface,
                            theme.border,
                            theme.text_primary,
                        ))
                        .child(icon(ICON_BROADCAST, 12.5, theme.accent))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.accent))
                                .child("广播中"),
                        ),
                )
                .child(chips)
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            div()
                                .id("bcast-select-all")
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .text_size(px(10.5))
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        this.broadcast_target_tabs = all_ids.clone();
                                        this.sync_broadcast_router();
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_CHECK_ALL, 11.0, theme.text_secondary))
                                .child("全选"),
                        )
                        .child(
                            div()
                                .id("bcast-clear-all")
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .text_size(px(10.5))
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.broadcast_target_tabs.clear();
                                        this.sync_broadcast_router();
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_TRASH, 11.0, theme.text_secondary))
                                .child("清空"),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.text_muted))
                                .child(format!("{selected_count}/{total}")),
                        )
                        .child(
                            div()
                                .id("bcast-close-bar")
                                .w(px(22.0))
                                .h(px(22.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .tooltip(text_tooltip(
                                    "关闭广播模式",
                                    theme.bg_surface,
                                    theme.border,
                                    theme.text_primary,
                                ))
                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.broadcast_enabled = false;
                                        this.sync_broadcast_router();
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_CLOSE, 12.0, theme.text_muted)),
                        ),
                ),
        )
    }

    pub(crate) fn render_right_sidebar(
        &self,
        theme: &AppTheme,
        _locale: Locale,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        match &self.right_sidebar {
            RightSidebarMode::None => None,
            RightSidebarMode::QuickCommands => Some(self.render_quick_commands_sidebar(theme, cx)),
            RightSidebarMode::HostMonitor(host_id) => {
                Some(self.render_right_monitor_sidebar(host_id.clone(), theme, cx))
            }
        }
    }

    fn resolved_quick_snippets(&self) -> Vec<QuickCommandSnippet> {
        match &self.settings.quick_snippets {
            Some(list) => list.clone(),
            None => BUILTIN_QUICK_SNIPPETS
                .iter()
                .enumerate()
                .map(|(i, (title, cmd))| QuickCommandSnippet {
                    id: format!("builtin-snip-{i}"),
                    title: (*title).to_string(),
                    command: (*cmd).to_string(),
                    group: "常用运维".to_string(),
                    use_count: 0,
                    last_used_at: 0,
                    created_at: 0,
                })
                .collect(),
        }
    }

    fn ensure_quick_snippets_mut(&mut self) -> &mut Vec<QuickCommandSnippet> {
        if self.settings.quick_snippets.is_none() {
            let defaults = self.resolved_quick_snippets();
            self.settings.quick_snippets = Some(defaults);
        }
        self.settings.quick_snippets.as_mut().unwrap()
    }

    pub(crate) fn record_quick_snippet_use(&mut self, snippet_id: &str) {
        let now = now_unix_secs();
        let list = self.ensure_quick_snippets_mut();
        if let Some(item) = list.iter_mut().find(|s| s.id == snippet_id) {
            item.use_count = item.use_count.saturating_add(1);
            item.last_used_at = now;
            self.persist_settings();
        }
    }

    fn paste_multiline_into_quick_cmd(
        &mut self,
        at_index: Option<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Ok(mut cb) = arboard::Clipboard::new() else {
            return false;
        };
        let Ok(raw) = cb.get_text() else {
            return false;
        };
        let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
        let pasted_lines: Vec<String> = normalized
            .lines()
            .map(|l| l.trim_end().to_string())
            .filter(|l| !l.trim().is_empty())
            .collect();
        if pasted_lines.is_empty() {
            return false;
        }
        // Only intercept Ctrl+V on single line if clipboard actually has multiple lines
        if at_index.is_some() && pasted_lines.len() <= 1 {
            return false;
        }

        let make_inp = |idx: usize, val: String, cx: &mut Context<Self>| {
            let ph = format!("第 {} 行命令", idx + 1);
            cx.new(|cx| TextInput::new(ph, cx).with_value(val))
        };

        let only_single_empty = self.quick_cmd_lines.len() == 1
            && self.quick_cmd_lines[0].read(cx).value().trim().is_empty();
        if only_single_empty {
            self.quick_cmd_lines = pasted_lines
                .into_iter()
                .enumerate()
                .map(|(i, l)| make_inp(i, l, cx))
                .collect();
        } else if let Some(idx) = at_index {
            let cur_val = self
                .quick_cmd_lines
                .get(idx)
                .map(|inp| inp.read(cx).value().to_string())
                .unwrap_or_default();
            let mut it = pasted_lines.into_iter();
            if let Some(first) = it.next() {
                if let Some(target_inp) = self.quick_cmd_lines.get(idx) {
                    let combined = if cur_val.trim().is_empty() {
                        first
                    } else {
                        format!("{cur_val}{first}")
                    };
                    target_inp.update(cx, |i, cx| i.set_value(combined, cx));
                }
            }
            let mut insert_pos = idx + 1;
            for line in it {
                let inp = make_inp(insert_pos, line, cx);
                self.quick_cmd_lines.insert(insert_pos, inp);
                insert_pos += 1;
            }
        } else {
            let start = self.quick_cmd_lines.len();
            for (offset, line) in pasted_lines.into_iter().enumerate() {
                let inp = make_inp(start + offset, line, cx);
                self.quick_cmd_lines.push(inp);
            }
        }
        cx.notify();
        true
    }

    fn generate_snippets_from_help(&mut self, cx: &mut Context<Self>) {
        if self.quick_cmd_help_loading {
            return;
        }
        let raw_cmd = self.quick_cmd_help_input.read(cx).value().trim().to_string();
        let cmd_name = raw_cmd.split_whitespace().next().unwrap_or("").to_string();
        if cmd_name.is_empty()
            || !cmd_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            self.push_toast(
                ToastLevel::Warning,
                "命令名称无效",
                "请输入合法的命令名（如 docker、git、nginx、ss）",
                cx,
            );
            return;
        }

        // Prefer currently focused SSH host if active tab is SSH; otherwise run locally
        let active_ssh_host = self.active_tab_id.and_then(|aid| {
            self.tabs.iter().find(|t| t.id == aid).and_then(|t| {
                if let TabBody::Terminal {
                    host_id: Some(hid), ..
                } = &t.body
                {
                    self.ssh_hosts.iter().find(|h| &h.id == hid).cloned()
                } else {
                    None
                }
            })
        });

        self.quick_cmd_help_loading = true;
        self.status_message = format!("正在解析 {cmd_name} --help...").into();
        cx.notify();

        let cmd_c = cmd_name.clone();
        cx.spawn(async move |this, cx| {
            let help_res: Result<String, String> = cx
                .background_executor()
                .spawn(async move {
                    if let Some(host) = active_ssh_host {
                        let shell_cmd = format!(
                            "LC_ALL=C {cmd_c} --help 2>&1 || LC_ALL=C {cmd_c} -h 2>&1"
                        );
                        match hypershell_ssh::exec_ssh_command(&host, &shell_cmd, 15) {
                            Ok(out) => {
                                let combined = if out.stdout.trim().is_empty() {
                                    out.stderr
                                } else {
                                    out.stdout
                                };
                                Ok(combined)
                            }
                            Err(e) => Err(format!("远程执行失败: {e:#}")),
                        }
                    } else {
                        #[cfg(windows)]
                        use std::os::windows::process::CommandExt;
                        let mut c = std::process::Command::new(&cmd_c);
                        c.arg("--help");
                        #[cfg(windows)]
                        c.creation_flags(0x0800_0000);
                        match c.output() {
                            Ok(out) => {
                                let s = String::from_utf8_lossy(&out.stdout).into_owned();
                                let e = String::from_utf8_lossy(&out.stderr).into_owned();
                                Ok(if s.trim().is_empty() { e } else { s })
                            }
                            Err(e) => Err(format!("本地执行 {cmd_c} --help 失败: {e}")),
                        }
                    }
                })
                .await;

            let _ = this.update(cx, |this, cx| {
                this.quick_cmd_help_loading = false;
                match help_res {
                    Ok(text) => {
                        let generated = parse_help_to_snippets(&cmd_name, &text);
                        if generated.is_empty() {
                            this.push_toast(
                                ToastLevel::Warning,
                                "未解析出可用指令",
                                format!("{cmd_name} --help 输出格式不标准或命令不存在"),
                                cx,
                            );
                        } else {
                            let count = generated.len();
                            let list = this.ensure_quick_snippets_mut();
                            for item in generated.into_iter().rev() {
                                if !list.iter().any(|e| e.command == item.command) {
                                    list.insert(0, item);
                                }
                            }
                            this.persist_settings();
                            this.quick_cmd_tab = QuickCommandsTab::Snippets;
                            this.quick_cmd_help_open = false;
                            this.quick_cmd_help_input
                                .update(cx, |i, cx| i.set_value("", cx));
                            this.push_toast(
                                ToastLevel::Success,
                                "指令集生成成功",
                                format!("已从 {cmd_name} --help 生成 {count} 条快捷指令"),
                                cx,
                            );
                        }
                    }
                    Err(err) => {
                        this.push_toast(ToastLevel::Error, "获取 --help 失败", err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save_quick_snippet_form(&mut self, cx: &mut Context<Self>) {
        let title = self.quick_cmd_title_input.read(cx).value().trim().to_string();
        let group = self.quick_cmd_group_input.read(cx).value().trim().to_string();
        let mut lines: Vec<String> = self
            .quick_cmd_lines
            .iter()
            .map(|inp| inp.read(cx).value().trim_end().to_string())
            .collect();
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        let command = lines.join("\n");
        if title.is_empty() || command.trim().is_empty() {
            self.push_toast(
                ToastLevel::Warning,
                "信息不完整",
                "指令名称与命令内容不能为空",
                cx,
            );
            return;
        }
        let editing_id = self.quick_cmd_editing_id.clone();
        let now = now_unix_secs();
        let list = self.ensure_quick_snippets_mut();
        if let Some(eid) = editing_id {
            if let Some(item) = list.iter_mut().find(|s| s.id == eid) {
                item.title = title.clone();
                item.group = group;
                item.command = command;
            }
        } else {
            let id = format!("snip-{}", uuid::Uuid::new_v4());
            list.insert(
                0,
                QuickCommandSnippet {
                    id,
                    title: title.clone(),
                    command,
                    group,
                    use_count: 0,
                    last_used_at: 0,
                    created_at: now,
                },
            );
        }
        self.persist_settings();
        self.quick_cmd_form_open = false;
        self.quick_cmd_editing_id = None;
        self.quick_cmd_title_input
            .update(cx, |i, cx| i.set_value("", cx));
        self.quick_cmd_group_input
            .update(cx, |i, cx| i.set_value("", cx));
        self.quick_cmd_lines = vec![
            cx.new(|cx| TextInput::new("第 1 行命令（支持 Ctrl+V 粘贴多行自动拆分）", cx)),
        ];
        self.push_toast(ToastLevel::Success, "已保存快捷指令", title, cx);
        cx.notify();
    }

    fn delete_quick_snippet(&mut self, id: &str, cx: &mut Context<Self>) {
        let list = self.ensure_quick_snippets_mut();
        let removed = list
            .iter()
            .position(|s| s.id == id)
            .map(|pos| list.remove(pos));
        if let Some(item) = removed {
            if self.quick_cmd_editing_id.as_deref() == Some(id) {
                self.quick_cmd_form_open = false;
                self.quick_cmd_editing_id = None;
            }
            self.persist_settings();
            self.push_toast(ToastLevel::Info, "已删除快捷指令", item.title, cx);
            cx.notify();
        }
    }

    fn render_quick_commands_sidebar(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let filter = self
            .quick_cmd_filter
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let active_tab = self.quick_cmd_tab;

        let mut list = div()
            .id("quick-cmd-scroll")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .overflow_y_scroll();

        if active_tab == QuickCommandsTab::Snippets {
            let mut snippets = self.resolved_quick_snippets();
            if snippets.is_empty() {
                list = list.child(
                    div()
                        .py(px(16.0))
                        .text_xs()
                        .text_color(rgb(theme.text_muted))
                        .child("暂无快捷指令，点击上方「+ 新增」或「--help」生成。"),
                );
            } else {
                // Sort: frequently used (>=2) first by use_count desc, then most recently used/created first
                snippets.sort_by(|a, b| {
                    let a_freq = if a.use_count >= 2 { a.use_count } else { 0 };
                    let b_freq = if b.use_count >= 2 { b.use_count } else { 0 };
                    b_freq
                        .cmp(&a_freq)
                        .then_with(|| {
                            b.last_used_at
                                .max(b.created_at)
                                .cmp(&a.last_used_at.max(a.created_at))
                        })
                        .then_with(|| b.use_count.cmp(&a.use_count))
                });

                // Group while preserving priority order of first occurrence
                let mut grouped: Vec<(String, Vec<QuickCommandSnippet>)> = Vec::new();
                for snip in snippets {
                    let gname = if snip.group.trim().is_empty() {
                        "默认分组".to_string()
                    } else {
                        snip.group.trim().to_string()
                    };
                    if !filter.is_empty()
                        && !snip.title.to_lowercase().contains(&filter)
                        && !snip.command.to_lowercase().contains(&filter)
                        && !gname.to_lowercase().contains(&filter)
                    {
                        continue;
                    }
                    if let Some((_, items)) = grouped.iter_mut().find(|(g, _)| g == &gname) {
                        items.push(snip);
                    } else {
                        grouped.push((gname, vec![snip]));
                    }
                }

                let mut global_idx = 0usize;
                for (g_idx, (gname, items)) in grouped.into_iter().enumerate() {
                    let is_open =
                        !filter.is_empty() || !self.quick_cmd_collapsed_groups.contains(&gname);
                    let gname_toggle = gname.clone();
                    let mut group_el = div().flex().flex_col().gap(px(4.0)).child(
                        div()
                            .id(("qsnip-grp", g_idx))
                            .px(px(6.0))
                            .py(px(4.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if this.quick_cmd_collapsed_groups.contains(&gname_toggle) {
                                        this.quick_cmd_collapsed_groups.remove(&gname_toggle);
                                    } else {
                                        this.quick_cmd_collapsed_groups.insert(gname_toggle.clone());
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(icon(
                                        if is_open {
                                            ICON_CHEVRON_DOWN
                                        } else {
                                            ICON_CHEVRON_RIGHT
                                        },
                                        11.0,
                                        theme.text_muted,
                                    ))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(theme.text_secondary))
                                            .child(gname),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!("{}", items.len())),
                            ),
                    );

                    if is_open {
                        for snip in items {
                            let idx = global_idx;
                            global_idx += 1;
                            let id_run = snip.id.clone();
                            let title_run = snip.title.clone();
                            let cmd_run = snip.command.clone();
                            let id_edit = snip.id.clone();
                            let title_edit = snip.title.clone();
                            let group_edit = snip.group.clone();
                            let cmd_edit = snip.command.clone();
                            let id_del = snip.id.clone();
                            let use_cnt = snip.use_count;
                            let theme_c = *theme;
                            let line_count = snip.command.lines().count().max(1);
                            let mut cmd_preview = div().flex().flex_col().gap(px(1.0));
                            for ln in snip.command.lines().take(4) {
                                cmd_preview = cmd_preview.child(
                                    div()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme_c.text_muted))
                                        .child(ln.to_string()),
                                );
                            }
                            if line_count > 4 {
                                cmd_preview = cmd_preview.child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme_c.text_muted))
                                        .child(format!("... 共 {line_count} 行")),
                                );
                            }
                            group_el = group_el.child(
                                div()
                                    .id(("qsnip", idx))
                                    .px(px(10.0))
                                    .py(px(7.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme_c.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme_c.border))
                                    .cursor_pointer()
                                    .hover(move |s| s.border_color(rgb(theme_c.accent)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _window, cx| {
                                            this.request_send_quick_command(
                                                Some(id_run.clone()),
                                                title_run.clone(),
                                                cmd_run.clone(),
                                                true,
                                                cx,
                                            );
                                        }),
                                    )
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(4.0))
                                                    .child(
                                                        div()
                                                            .min_w_0()
                                                            .whitespace_nowrap()
                                                            .overflow_hidden()
                                                            .text_ellipsis()
                                                            .text_xs()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(rgb(theme_c.text_primary))
                                                            .child(snip.title),
                                                    )
                                                    .children((line_count > 1).then(|| {
                                                        div()
                                                            .flex_shrink_0()
                                                            .px(px(4.0))
                                                            .py(px(0.5))
                                                            .rounded(px(3.0))
                                                            .bg(rgb(theme_c.bg_surface))
                                                            .border_1()
                                                            .border_color(rgb(theme_c.border))
                                                            .text_size(px(9.5))
                                                            .text_color(rgb(theme_c.accent))
                                                            .child(format!("{line_count}行"))
                                                    }))
                                                    .children((use_cnt > 0).then(|| {
                                                        div()
                                                            .flex_shrink_0()
                                                            .px(px(4.0))
                                                            .py(px(0.5))
                                                            .rounded(px(3.0))
                                                            .bg(rgb(theme_c.bg_surface))
                                                            .text_size(px(9.5))
                                                            .text_color(rgb(theme_c.text_muted))
                                                            .child(format!("{use_cnt}次"))
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(3.0))
                                                    .child(
                                                        div()
                                                            .id(("qsnip-edit", idx))
                                                            .w(px(20.0))
                                                            .h(px(20.0))
                                                            .rounded(px(4.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .cursor_pointer()
                                                            .tooltip(text_tooltip(
                                                                "编辑指令",
                                                                theme_c.bg_surface,
                                                                theme_c.border,
                                                                theme_c.text_primary,
                                                            ))
                                                            .hover(move |s| {
                                                                s.bg(rgb(theme_c.bg_hover))
                                                            })
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    move |this, _ev, window, cx| {
                                                                        cx.stop_propagation();
                                                                        this.quick_cmd_form_open =
                                                                            true;
                                                                        this.quick_cmd_editing_id =
                                                                            Some(id_edit.clone());
                                                                        let t_v =
                                                                            title_edit.clone();
                                                                        let g_v =
                                                                            group_edit.clone();
                                                                        this.quick_cmd_title_input
                                                                            .update(cx, |i, cx| {
                                                                                i.set_value(t_v, cx)
                                                                            });
                                                                        this.quick_cmd_group_input
                                                                            .update(cx, |i, cx| {
                                                                                i.set_value(g_v, cx)
                                                                            });
                                                                        let split_lines: Vec<String> =
                                                                            cmd_edit
                                                                                .lines()
                                                                                .map(|s| {
                                                                                    s.to_string()
                                                                                })
                                                                                .collect();
                                                                        this.quick_cmd_lines =
                                                                            if split_lines
                                                                                .is_empty()
                                                                            {
                                                                                vec![cx.new(|cx| {
                                                                                    TextInput::new(
                                                                                        "第 1 行命令",
                                                                                        cx,
                                                                                    )
                                                                                })]
                                                                            } else {
                                                                                split_lines
                                                                                    .into_iter()
                                                                                    .enumerate()
                                                                                    .map(|(li, val)| {
                                                                                        let ph = format!(
                                                                                            "第 {} 行命令",
                                                                                            li + 1
                                                                                        );
                                                                                        cx.new(|cx| {
                                                                                            TextInput::new(
                                                                                                ph,
                                                                                                cx,
                                                                                            )
                                                                                            .with_value(
                                                                                                val,
                                                                                            )
                                                                                        })
                                                                                    })
                                                                                    .collect()
                                                                            };
                                                                        this.quick_cmd_title_input
                                                                            .read(cx)
                                                                            .focus_handle()
                                                                            .clone()
                                                                            .focus(window, cx);
                                                                        cx.notify();
                                                                    },
                                                                ),
                                                            )
                                                            .child(icon(
                                                                ICON_EDIT,
                                                                11.5,
                                                                theme_c.text_muted,
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .id(("qsnip-del", idx))
                                                            .w(px(20.0))
                                                            .h(px(20.0))
                                                            .rounded(px(4.0))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .cursor_pointer()
                                                            .tooltip(text_tooltip(
                                                                "删除指令",
                                                                theme_c.bg_surface,
                                                                theme_c.border,
                                                                theme_c.text_primary,
                                                            ))
                                                            .hover(move |s| {
                                                                s.bg(rgb(theme_c.bg_hover))
                                                            })
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    move |this, _ev, _window, cx| {
                                                                        cx.stop_propagation();
                                                                        this.delete_quick_snippet(
                                                                            &id_del, cx,
                                                                        );
                                                                    },
                                                                ),
                                                            )
                                                            .child(icon(
                                                                ICON_TRASH,
                                                                11.5,
                                                                theme_c.danger,
                                                            )),
                                                    ),
                                            ),
                                    )
                                    .child(cmd_preview),
                            );
                        }
                    }
                    list = list.child(group_el);
                }
            }
        } else {
            let public_lib = load_public_command_library();
            let mut id_counter: usize = 0;
            for cat in public_lib.iter() {
                if let Some(el) =
                    self.render_public_cmd_group(cat, 0, &filter, &mut id_counter, theme, cx)
                {
                    list = list.child(el);
                }
            }
        }

        let can_send_directly = self.broadcast_enabled || self.is_active_tab_host_terminal();
        let is_dark = theme.variant == ThemeVariant::Dark;

        let mut lines_editor = div().flex().flex_col().gap(px(5.0));
        let total_lines = self.quick_cmd_lines.len();
        for (li, line_inp) in self.quick_cmd_lines.iter().enumerate() {
            lines_editor = lines_editor.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _w, cx| {
                        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
                        if ctrl && ev.keystroke.key.eq_ignore_ascii_case("v") {
                            if this.paste_multiline_into_quick_cmd(Some(li), cx) {
                                cx.stop_propagation();
                            }
                        }
                    }))
                    .child(
                        div()
                            .w(px(18.0))
                            .text_size(px(10.5))
                            .text_color(rgb(theme.text_muted))
                            .child(format!("{}.", li + 1)),
                    )
                    .child(div().flex_1().min_w_0().child(line_inp.clone()))
                    .children((total_lines > 1).then(|| {
                        div()
                            .id(("qcmd-line-del", li))
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    if this.quick_cmd_lines.len() > 1 && li < this.quick_cmd_lines.len() {
                                        this.quick_cmd_lines.remove(li);
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(icon(ICON_CLOSE, 11.0, theme.text_muted))
                    })),
            );
        }

        div()
            .w(px(self.right_sidebar_width))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_sidebar))
            .child(
                div()
                    .h(px(38.0))
                    .px(px(14.0))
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
                            .child("快捷指令中心"),
                    )
                    .child(
                        div()
                            .id("close-right-qcmd")
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(text_tooltip(
                                "关闭右侧边栏",
                                theme.bg_surface,
                                theme.border,
                                theme.text_primary,
                            ))
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.right_sidebar = RightSidebarMode::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                    ),
            )
            .child(
                div()
                    .px(px(14.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        div()
                            .id("qcmd-tab-snippets")
                            .py(px(8.0))
                            .border_b_2()
                            .border_color(if active_tab == QuickCommandsTab::Snippets {
                                rgb(theme.accent)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active_tab == QuickCommandsTab::Snippets {
                                rgb(theme.text_primary)
                            } else {
                                rgb(theme.text_muted)
                            })
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.quick_cmd_tab = QuickCommandsTab::Snippets;
                                    cx.notify();
                                }),
                            )
                            .child("快捷指令"),
                    )
                    .child(
                        div()
                            .id("qcmd-tab-library")
                            .py(px(8.0))
                            .border_b_2()
                            .border_color(if active_tab == QuickCommandsTab::Library {
                                rgb(theme.accent)
                            } else {
                                rgb(theme.bg_sidebar)
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active_tab == QuickCommandsTab::Library {
                                rgb(theme.text_primary)
                            } else {
                                rgb(theme.text_muted)
                            })
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.quick_cmd_tab = QuickCommandsTab::Library;
                                    cx.notify();
                                }),
                            )
                            .child("公共指令库"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .child(div().flex_1().min_w_0().child(self.quick_cmd_filter.clone()))
                            .child(
                                div()
                                    .id("qcmd-help-gen-toggle")
                                    .h(px(30.0))
                                    .px(px(7.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(if self.quick_cmd_help_open {
                                        theme.bg_active
                                    } else {
                                        theme.bg_canvas
                                    }))
                                    .border_1()
                                    .border_color(rgb(if self.quick_cmd_help_open {
                                        theme.accent
                                    } else {
                                        theme.border
                                    }))
                                    .flex()
                                    .items_center()
                                    .text_size(px(11.0))
                                    .text_color(rgb(if self.quick_cmd_help_open {
                                        theme.accent
                                    } else {
                                        theme.text_secondary
                                    }))
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "自动运行 <命令> --help 解析并生成整套快捷指令",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.quick_cmd_help_open = !this.quick_cmd_help_open;
                                            if this.quick_cmd_help_open {
                                                this.quick_cmd_help_input
                                                    .read(cx)
                                                    .focus_handle()
                                                    .clone()
                                                    .focus(window, cx);
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child("--help"),
                            )
                            .child(
                                div()
                                    .id("qcmd-add-btn")
                                    .h(px(30.0))
                                    .px(px(9.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, window, cx| {
                                            this.quick_cmd_tab = QuickCommandsTab::Snippets;
                                            this.quick_cmd_form_open = true;
                                            this.quick_cmd_editing_id = None;
                                            this.quick_cmd_title_input
                                                .update(cx, |i, cx| i.set_value("", cx));
                                            this.quick_cmd_group_input
                                                .update(cx, |i, cx| i.set_value("", cx));
                                            this.quick_cmd_lines = vec![cx.new(|cx| {
                                                TextInput::new(
                                                    "第 1 行命令（支持 Ctrl+V 粘贴多行自动拆分）",
                                                    cx,
                                                )
                                            })];
                                            this.quick_cmd_title_input
                                                .read(cx)
                                                .focus_handle()
                                                .clone()
                                                .focus(window, cx);
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 12.0, 0xffffff))
                                    .child("新增"),
                            ),
                    )
                    .children(self.quick_cmd_help_open.then(|| {
                        div()
                            .p(px(9.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.accent))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("从 --help 自动生成命令集（优先在当前 SSH 主机解析）"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _w, cx| {
                                        if ev.keystroke.key == "enter" {
                                            this.generate_snippets_from_help(cx);
                                        }
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(self.quick_cmd_help_input.clone()),
                                    )
                                    .child(
                                        div()
                                            .id("qcmd-help-gen-run")
                                            .h(px(28.0))
                                            .px(px(10.0))
                                            .rounded(px(5.0))
                                            .bg(rgb(theme.accent))
                                            .flex()
                                            .items_center()
                                            .text_xs()
                                            .text_color(rgb(0xffffff))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _ev, _w, cx| {
                                                    this.generate_snippets_from_help(cx);
                                                }),
                                            )
                                            .child(if self.quick_cmd_help_loading {
                                                "解析中..."
                                            } else {
                                                "生成"
                                            }),
                                    ),
                            )
                    }))
                    .children(if self.quick_cmd_form_open {
                        let is_editing = self.quick_cmd_editing_id.is_some();
                        Some(
                            div()
                                .p(px(10.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.bg_canvas))
                                .border_1()
                                .border_color(rgb(theme.accent))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(theme.text_primary))
                                                .child(if is_editing {
                                                    "编辑快捷指令"
                                                } else {
                                                    "新增快捷指令"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .id("qcmd-paste-lines-btn")
                                                        .px(px(7.0))
                                                        .py(px(2.0))
                                                        .rounded(px(4.0))
                                                        .bg(rgb(theme.bg_surface))
                                                        .border_1()
                                                        .border_color(rgb(theme.border))
                                                        .text_size(px(10.5))
                                                        .text_color(rgb(theme.text_secondary))
                                                        .cursor_pointer()
                                                        .tooltip(text_tooltip(
                                                            "从剪贴板一键粘贴多行命令并自动拆分",
                                                            theme.bg_surface,
                                                            theme.border,
                                                            theme.text_primary,
                                                        ))
                                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _ev, _w, cx| {
                                                                if !this
                                                                    .paste_multiline_into_quick_cmd(
                                                                        None, cx,
                                                                    )
                                                                {
                                                                    this.push_toast(
                                                                        ToastLevel::Warning,
                                                                        "剪贴板为空",
                                                                        "请先复制多行命令再点击粘贴",
                                                                        cx,
                                                                    );
                                                                }
                                                            }),
                                                        )
                                                        .child("粘贴多行"),
                                                )
                                                .child(
                                                    div()
                                                        .id("qcmd-add-line-btn")
                                                        .px(px(7.0))
                                                        .py(px(2.0))
                                                        .rounded(px(4.0))
                                                        .bg(rgb(theme.bg_surface))
                                                        .border_1()
                                                        .border_color(rgb(theme.border))
                                                        .text_size(px(10.5))
                                                        .text_color(rgb(theme.accent))
                                                        .cursor_pointer()
                                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _ev, window, cx| {
                                                                let next_no =
                                                                    this.quick_cmd_lines.len() + 1;
                                                                let inp = cx.new(|cx| {
                                                                    TextInput::new(
                                                                        format!(
                                                                            "第 {next_no} 行命令"
                                                                        ),
                                                                        cx,
                                                                    )
                                                                });
                                                                inp.read(cx)
                                                                    .focus_handle()
                                                                    .clone()
                                                                    .focus(window, cx);
                                                                this.quick_cmd_lines.push(inp);
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .child("+ 加一行"),
                                                ),
                                        ),
                                )
                                .child(self.quick_cmd_title_input.clone())
                                .child(self.quick_cmd_group_input.clone())
                                .child(lines_editor)
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .id("qcmd-form-cancel")
                                                .px(px(10.0))
                                                .py(px(4.0))
                                                .rounded(px(5.0))
                                                .border_1()
                                                .border_color(rgb(theme.border))
                                                .text_xs()
                                                .text_color(rgb(theme.text_secondary))
                                                .cursor_pointer()
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, _w, cx| {
                                                        this.quick_cmd_form_open = false;
                                                        this.quick_cmd_editing_id = None;
                                                        cx.notify();
                                                    }),
                                                )
                                                .child("取消"),
                                        )
                                        .child(
                                            div()
                                                .id("qcmd-form-save")
                                                .px(px(12.0))
                                                .py(px(4.0))
                                                .rounded(px(5.0))
                                                .bg(rgb(theme.accent))
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(0xffffff))
                                                .cursor_pointer()
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|this, _ev, _w, cx| {
                                                        this.save_quick_snippet_form(cx);
                                                    }),
                                                )
                                                .child(if is_editing { "保存" } else { "添加" }),
                                        ),
                                ),
                        )
                    } else {
                        None
                    })
                    .child({
                        let qcmd_scroll = self.scroll_handle("sidebar:quick-cmd");
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .w_full()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(list.track_scroll(&qcmd_scroll))
                            .children(render_v_scrollbar(&qcmd_scroll, theme))
                            .children((!can_send_directly && !self.quick_cmd_form_open).then(|| {
                                let glass_bg = if is_dark {
                                    rgba(0x0f172ad8)
                                } else {
                                    rgba(0xf8fafcd8)
                                };
                                div()
                                    .absolute()
                                    .inset_0()
                                    .occlude()
                                    .on_scroll(|_ev: &gpui::ScrollEvent, _w, cx| {
                                        cx.stop_propagation();
                                    })
                                    .overflow_hidden()
                                    .rounded(px(8.0))
                                    .bg(glass_bg)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .p(px(12.0))
                                    .on_mouse_down(MouseButton::Left, |_ev, _w, cx| {
                                        cx.stop_propagation();
                                    })
                                    .child(
                                        div()
                                            .w_full()
                                            .max_w_full()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .p(px(14.0))
                                            .rounded(px(10.0))
                                            .bg(rgb(theme.bg_surface))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .shadow_md()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(icon(ICON_BROADCAST, 20.0, theme.accent))
                                            .child(
                                                div()
                                                    .w_full()
                                                    .text_center()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(theme.text_primary))
                                                    .child("请先聚焦终端"),
                                            )
                                            .child(
                                                div()
                                                    .w_full()
                                                    .text_center()
                                                    .text_size(px(11.0))
                                                    .text_color(rgb(theme.text_secondary))
                                                    .child("当前页签不是终端。请切换到本地或 SSH 终端页签，或开启「命令广播」后再点击发送快捷指令。"),
                                            ),
                                    )
                            }))
                    }),
            )
    }

    fn public_cmd_item_matches(group_name: &str, item: &PublicCommandItem, filter: &str) -> bool {
        filter.is_empty()
            || group_name.to_lowercase().contains(filter)
            || item.label.to_lowercase().contains(filter)
            || item.command.to_lowercase().contains(filter)
            || item.search_en.to_lowercase().contains(filter)
    }

    fn count_matching_public_cmds(group: &PublicCommandGroup, filter: &str) -> usize {
        let direct = group
            .items
            .iter()
            .filter(|i| Self::public_cmd_item_matches(&group.name, i, filter))
            .count();
        let nested: usize = group
            .children
            .iter()
            .map(|c| Self::count_matching_public_cmds(c, filter))
            .sum();
        direct + nested
    }

    fn render_public_cmd_group(
        &self,
        group: &PublicCommandGroup,
        depth: usize,
        filter: &str,
        id_counter: &mut usize,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let total_matches = Self::count_matching_public_cmds(group, filter);
        if total_matches == 0 {
            return None;
        }
        let header_id = *id_counter;
        *id_counter += 1;

        let is_open = !filter.is_empty() || self.quick_cmd_expanded_cats.contains(&group.key);
        let group_key = group.key.clone();
        let indent = (depth as f32) * 12.0;

        let mut container = div().flex().flex_col().gap(px(2.0)).child(
            div()
                .id(("qcat", header_id))
                .ml(px(indent))
                .px(px(8.0))
                .py(px(if depth == 0 { 6.0 } else { 4.5 }))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _window, cx| {
                        if this.quick_cmd_expanded_cats.contains(&group_key) {
                            this.quick_cmd_expanded_cats.remove(&group_key);
                        } else {
                            this.quick_cmd_expanded_cats.insert(group_key.clone());
                        }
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
                        .child(icon(
                            if is_open {
                                ICON_CHEVRON_DOWN
                            } else {
                                ICON_CHEVRON_RIGHT
                            },
                            11.0,
                            theme.text_muted,
                        ))
                        .child(
                            div()
                                .min_w_0()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_xs()
                                .font_weight(if depth == 0 {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(rgb(if depth == 0 {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                }))
                                .child(group.name.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_muted))
                        .child(format!("{total_matches}")),
                ),
        );

        if is_open {
            let matching_direct: Vec<&PublicCommandItem> = group
                .items
                .iter()
                .filter(|i| Self::public_cmd_item_matches(&group.name, i, filter))
                .collect();
            let display_limit = if filter.is_empty() { 60 } else { 120 };
            let item_indent = ((depth + 1) as f32) * 12.0;

            for item in matching_direct.iter().take(display_limit) {
                let row_id = *id_counter;
                *id_counter += 1;
                let cmd_owned = item.command.clone();
                let lbl_owned = item.label.clone();
                let lbl_confirm = item.label.clone();
                let cmd_disp = item.command.clone();
                container = container.child(
                    div()
                        .id(("qcmd", row_id))
                        .ml(px(item_indent))
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _window, cx| {
                                let enter = !cmd_owned.ends_with(' ');
                                this.request_send_quick_command(
                                    None,
                                    lbl_confirm.clone(),
                                    cmd_owned.clone(),
                                    enter,
                                    cx,
                                );
                            }),
                        )
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_xs()
                                .text_color(rgb(theme.text_primary))
                                .child(lbl_owned),
                        )
                        .child(
                            div()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(10.5))
                                .text_color(rgb(theme.text_muted))
                                .child(cmd_disp),
                        ),
                );
            }
            if matching_direct.len() > display_limit {
                container = container.child(
                    div()
                        .ml(px(item_indent))
                        .px(px(8.0))
                        .py(px(4.0))
                        .text_size(px(10.5))
                        .text_color(rgb(theme.text_muted))
                        .child(format!(
                            "... 共 {} 条，请输入关键字筛选更多",
                            matching_direct.len()
                        )),
                );
            }

            for child in &group.children {
                if let Some(child_el) = self.render_public_cmd_group(
                    child,
                    depth + 1,
                    filter,
                    id_counter,
                    theme,
                    cx,
                ) {
                    container = container.child(child_el);
                }
            }
        }

        Some(container)
    }

    fn render_right_monitor_sidebar(
        &self,
        host_id: String,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let host_name = self
            .ssh_hosts
            .iter()
            .find(|h| h.id == host_id)
            .map(|h| h.name.clone())
            .unwrap_or_else(|| "当前主机".into());
        let snap = self
            .monitor_state
            .snapshots
            .iter()
            .find(|s| s.host_name == host_name);

        let cpu = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.cpu_percent)
            .unwrap_or(0.0);
        let mem_used = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.mem_used_mb)
            .unwrap_or(0);
        let mem_total = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.mem_total_mb)
            .unwrap_or(0);
        let mem_pct = if mem_total > 0 {
            (mem_used as f32 / mem_total as f32) * 100.0
        } else {
            0.0
        };
        let disk_pct = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.disk_percent)
            .unwrap_or(0.0);
        let load = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| m.load_avg.clone())
            .unwrap_or_else(|| "—".into());
        let uptime = snap
            .and_then(|s| s.metrics.as_ref())
            .map(|m| hypershell_core::format_uptime(&m.uptime, self.settings.locale))
            .unwrap_or_else(|| "—".into());
        let avail_gb = mem_total.saturating_sub(mem_used) as f32 / 1024.0;
        let sub_tab = self.right_monitor_tab;

        let make_bar = |pct: f32, color: u32| {
            let fill_w = (pct.clamp(0.0, 100.0) / 100.0 * 124.0).max(2.0);
            div()
                .h(px(4.0))
                .w(px(124.0))
                .rounded_full()
                .bg(rgb(theme.bg_hover))
                .child(div().h_full().w(px(fill_w)).rounded_full().bg(rgb(color)))
        };

        let mut body = div()
            .id("rmon-body-scroll")
            .flex_1()
            .min_h_0()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .overflow_y_scroll();

        // Segmented sub-tabs: 概览 | 磁盘 | 网络
        let mut seg = div()
            .p(px(3.0))
            .rounded(px(7.0))
            .bg(rgb(theme.bg_canvas))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .gap(px(2.0));
        for (idx, (tab_val, label)) in [
            (RightMonitorTab::Overview, "概览"),
            (RightMonitorTab::Disk, "磁盘"),
            (RightMonitorTab::Network, "网络"),
        ]
        .iter()
        .enumerate()
        {
            let active = sub_tab == *tab_val;
            let tv = *tab_val;
            seg = seg.child(
                div()
                    .id(("rmon-sub", idx))
                    .flex_1()
                    .py(px(5.0))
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
                    .bg(if active {
                        rgb(theme.bg_surface)
                    } else {
                        rgb(theme.bg_canvas)
                    })
                    .text_color(if active {
                        rgb(theme.text_primary)
                    } else {
                        rgb(theme.text_muted)
                    })
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _window, cx| {
                            this.right_monitor_tab = tv;
                            cx.notify();
                        }),
                    )
                    .child(*label),
            );
        }
        body = body.child(seg);

        // Host title + updated status
        body = body.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded_full()
                                .bg(rgb(theme.success)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child(host_name.clone()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(theme.text_muted))
                        .child(if self.monitor_state.is_refreshing {
                            "刷新中...".to_string()
                        } else {
                            self.monitor_state.status.clone()
                        }),
                ),
        );

        match sub_tab {
            RightMonitorTab::Overview => {
                // 2x2 Metric Cards
                let row1 = div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(theme.success))
                                            .child("处理器"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme.success))
                                            .child(format!("{cpu:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!("负载 {load}")),
                            )
                            .child(make_bar(cpu, theme.success)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(theme.accent))
                                            .child("内存"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme.accent))
                                            .child(format!("{mem_pct:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child(format!(
                                        "{:.1} MB / {:.1} GB",
                                        mem_used as f32,
                                        mem_total as f32 / 1024.0
                                    )),
                            )
                            .child(make_bar(mem_pct, theme.accent)),
                    );

                let row2 = div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(theme.warning))
                                            .child("磁盘"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme.warning))
                                            .child(format!("{disk_pct:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child("已用空间"),
                            )
                            .child(make_bar(disk_pct, theme.warning)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0xdb2777))
                                            .child("网络"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xdb2777))
                                            .child("在线"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme.text_muted))
                                    .child("SSH 实时采集"),
                            )
                            .child(make_bar(35.0, 0xdb2777)),
                    );

                let kv_card = div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_muted)).child("可用内存"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(format!("{avail_gb:.1} GB")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_muted)).child("系统负载"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(load.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_muted)).child("运行时长"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child(uptime.clone()),
                            ),
                    );

                let disk_card = div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("▼ 磁盘分区"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgb(theme.text_secondary)).child("/"))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child(format!("{disk_pct:.0}%")),
                            ),
                    )
                    .child(
                        div()
                            .h(px(5.0))
                            .w_full()
                            .rounded_full()
                            .bg(rgb(theme.bg_hover))
                            .child(
                                div()
                                    .h_full()
                                    .w(px((disk_pct.clamp(0.0, 100.0) / 100.0 * 280.0).max(4.0)))
                                    .rounded_full()
                                    .bg(rgb(theme.success)),
                            ),
                    );

                body = body.child(row1).child(row2).child(kv_card).child(disk_card);
            }
            RightMonitorTab::Disk => {
                body = body.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("根分区 (/) 使用率"),
                        )
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme.warning))
                                .child(format!("{disk_pct:.1}%")),
                        )
                        .child(make_bar(disk_pct, theme.warning)),
                );
            }
            RightMonitorTab::Network => {
                body = body.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("网络与连接状态"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .child(format!("主机: {host_name}")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child(format!("系统负载: {load}")),
                        ),
                );
            }
        }

        div()
            .w(px(self.right_sidebar_width))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(theme.bg_sidebar))
            .child(
                div()
                    .h(px(38.0))
                    .px(px(12.0))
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
                            .child("主机性能监控"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                self.render_select_dropdown_width(
                                    "rmon-interval", 72.0, self.monitor_state.interval_secs,
                                    vec![(2, "2 秒"), (5, "5 秒"), (10, "10 秒"), (30, "30 秒")],
                                    theme, cx, |this, secs, cx| {
                                        this.monitor_state.interval_secs = secs;
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                div()
                                    .id("rmon-refresh")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "立即刷新",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.monitor_refresh_all(cx);
                                        }),
                                    )
                                    .child(icon(ICON_REFRESH, 12.0, theme.text_secondary)),
                            )
                            .child(
                                div()
                                    .id("rmon-pause")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        if self.monitor_state.paused {
                                            "恢复自动刷新"
                                        } else {
                                            "暂停自动刷新"
                                        },
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.monitor_state.paused = !this.monitor_state.paused;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(
                                        if self.monitor_state.paused {
                                            ICON_PLAY
                                        } else {
                                            ICON_PAUSE
                                        },
                                        12.0,
                                        theme.text_secondary,
                                    )),
                            )
                            .child(
                                div()
                                    .id("rmon-close")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .tooltip(text_tooltip(
                                        "关闭性能监控侧边栏",
                                        theme.bg_surface,
                                        theme.border,
                                        theme.text_primary,
                                    ))
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.right_sidebar = RightSidebarMode::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_CLOSE, 13.0, theme.text_secondary)),
                            ),
                    ),
            )
            .child(wrap_v_scroll(
                body,
                &self.scroll_handle("sidebar:right-monitor"),
                true,
                theme,
            ))
    }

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
