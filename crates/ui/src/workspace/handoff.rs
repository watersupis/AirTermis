//! 跨进程 SFTP 标签页交接（Handoff）：支持在主程序 `oxtermis` 与独立 `oxtermis-sftp` 之间拆出与移回标签页。

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

const PREFIX_TO_SFTP: &str = "to-sftp-";
const PREFIX_TO_MAIN: &str = "to-main-";

/// 跟随光标平滑移动的 SFTP 标签页拖拽预览卡片（参考文件拖拽预览）。
#[derive(Clone)]
pub(crate) struct DragSftpTab {
    pub tab_id: usize,
    pub title: String,
    pub sftp_only: bool,
    pub hover_hint: Arc<Mutex<Option<String>>>,
    pub bg: u32,
    pub border: u32,
    pub fg: u32,
}

impl Render for DragSftpTab {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let hint = self.hover_hint.lock().ok().and_then(|g| g.clone());
        let label = hint.unwrap_or_else(|| {
            if self.sftp_only {
                format!("拖动 {}（拖到窗口外移回主窗口）", self.title)
            } else {
                format!("拖动 {}（拖到窗口外拆出独立 SFTP）", self.title)
            }
        });
        div()
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(7.0))
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.border))
            .shadow_md()
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_xs()
            .text_color(rgb(self.fg))
            .whitespace_nowrap()
            .child(crate::icons::icon(
                crate::icons::ICON_FOLDER,
                13.0,
                self.border,
            ))
            .child(label)
    }
}

/// 跨进程传递的 SFTP 标签页状态快照。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SftpTabHandoff {
    pub host_id: Option<String>,
    pub local_dir: String,
    pub remote_dir: String,
}

fn handoff_dir() -> PathBuf {
    oxtermis_core::config_dir().join("handoff")
}

fn target_prefix(for_sftp_process: bool) -> &'static str {
    if for_sftp_process {
        PREFIX_TO_SFTP
    } else {
        PREFIX_TO_MAIN
    }
}

/// 检查当前进程是否有待消费的跨进程 SFTP 标签页交接文件。
pub(crate) fn has_pending_handoffs(for_sftp_process: bool) -> bool {
    let dir = handoff_dir();
    let prefix = target_prefix(for_sftp_process);
    let Ok(rd) = fs::read_dir(&dir) else {
        return false;
    };
    rd.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        name.starts_with(prefix) && name.ends_with(".json")
    })
}

/// 轮询并消费发往当前进程的全部 SFTP 标签页交接请求。
pub(crate) fn poll_handoffs(for_sftp_process: bool) -> Vec<SftpTabHandoff> {
    let dir = handoff_dir();
    let prefix = target_prefix(for_sftp_process);
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(prefix) && n.ends_with(".json"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();

    let mut out = Vec::new();
    for path in files {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(payload) = serde_json::from_str::<SftpTabHandoff>(&raw) {
                out.push(payload);
            }
        }
        let _ = fs::remove_file(&path);
    }
    out
}

fn write_handoff_file(to_sftp: bool, payload: &SftpTabHandoff) -> Result<(), String> {
    let dir = handoff_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建交接目录失败: {e}"))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let prefix = target_prefix(to_sftp);
    let tmp_path = dir.join(format!("{prefix}{nanos}.tmp"));
    let final_path = dir.join(format!("{prefix}{nanos}.json"));
    let json = serde_json::to_string(payload).map_err(|e| format!("序列化交接数据失败: {e}"))?;
    fs::write(&tmp_path, json.as_bytes()).map_err(|e| format!("写入交接文件失败: {e}"))?;
    fs::rename(&tmp_path, &final_path).map_err(|e| format!("提交交接文件失败: {e}"))?;
    Ok(())
}

fn sibling_exe(base_name: &str) -> Option<PathBuf> {
    let cur = std::env::current_exe().ok()?;
    let dir = cur.parent()?;
    let file_name = if cfg!(windows) {
        format!("{base_name}.exe")
    } else {
        base_name.to_string()
    };
    let candidate = dir.join(file_name);
    candidate.is_file().then_some(candidate)
}

/// 将 SFTP 标签页发送到独立 `oxtermis-sftp` 进程（未运行则自动启动，已运行则自动置前并接收）。
pub(crate) fn send_handoff_to_sftp(payload: &SftpTabHandoff) -> Result<(), String> {
    write_handoff_file(true, payload)?;
    if let Some(sftp_exe) = sibling_exe("oxtermis-sftp") {
        Command::new(sftp_exe)
            .spawn()
            .map_err(|e| format!("启动 oxtermis-sftp 失败: {e}"))?;
        return Ok(());
    }
    if let Some(main_exe) = sibling_exe("oxtermis") {
        Command::new(main_exe)
            .arg("--sftp-only")
            .spawn()
            .map_err(|e| format!("启动独立 SFTP 窗口失败: {e}"))?;
        return Ok(());
    }
    Err("未在当前程序目录找到 oxtermis-sftp 可执行文件".to_string())
}

/// 将 SFTP 标签页移回主程序 `oxtermis` 进程（未运行则自动启动，已运行则自动置前并接收）。
pub(crate) fn send_handoff_to_main(payload: &SftpTabHandoff) -> Result<(), String> {
    write_handoff_file(false, payload)?;
    if let Some(main_exe) = sibling_exe("oxtermis") {
        Command::new(main_exe)
            .spawn()
            .map_err(|e| format!("启动 oxtermis 主程序失败: {e}"))?;
        return Ok(());
    }
    Err("未在当前程序目录找到 oxtermis 主程序可执行文件".to_string())
}
