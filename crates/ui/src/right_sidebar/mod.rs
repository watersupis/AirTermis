//! 右侧辅助边栏模型、公共指令库前缀树加载器与工作区预设持久化。

mod broadcast;
mod monitor_sidebar;
mod quick_commands;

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
    AppContext, Context, Div, FontWeight, InteractiveElement, KeyDownEvent, MouseButton,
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

pub(super) fn now_unix_secs() -> u64 {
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

pub(super) fn non_flag_tokens(cmd_name: &str) -> Vec<&str> {
    cmd_name
        .split_whitespace()
        .take_while(|tok| !tok.starts_with('-'))
        .collect()
}

pub(super) fn build_public_cmd_tree(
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
    pub(crate) name: String,
    body: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    description_zh: String,
}

pub(crate) fn load_public_command_library() -> &'static Vec<PublicCommandGroup> {
    static CACHE: OnceLock<Vec<PublicCommandGroup>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut by_group: BTreeMap<String, Vec<PublicCommandItem>> = BTreeMap::new();
        if let Ok(parsed) =
            serde_json::from_str::<RawKbRoot>(include_str!("../../assets/public_commands.json"))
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

pub(super) fn parse_help_to_snippets(cmd: &str, raw_help: &str) -> Vec<QuickCommandSnippet> {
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

pub(super) fn default_workspace_layout() -> String {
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

