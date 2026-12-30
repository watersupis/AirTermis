//! 跨平台本地 Shell 环境发现（无 GUI / PTY 重依赖，供桌面端与无头 MCP 服务端共同复用）。

use crate::config::CustomLocalProfile;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// 检测到的或用户自定义的本地 Shell 环境描述（PowerShell / CMD / WSL / Bash 等）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalShellProfile {
    /// 唯一标识符。
    pub id: String,
    /// 界面显示标签。
    pub label: String,
    /// 可执行程序路径或命令名。
    pub program: String,
    /// 启动命令行参数列表。
    #[serde(default)]
    pub args: Vec<String>,
    /// 默认初始工作目录（可选）。
    #[serde(default)]
    pub starting_dir: Option<String>,
    /// 注入子进程的自定义环境变量列表。
    #[serde(default)]
    pub env_vars: Vec<(String, String)>,
}

impl LocalShellProfile {
    /// 从持久化的用户自定义本地终端配置构造 `LocalShellProfile`。
    pub fn from_custom(cp: &CustomLocalProfile) -> Self {
        let starting_dir = {
            let trimmed = cp.starting_dir.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        };
        Self {
            id: cp.id.clone(),
            label: cp.name.clone(),
            program: cp.executable.clone(),
            args: cp.args.split_whitespace().map(str::to_string).collect(),
            starting_dir,
            env_vars: cp.env_vars.clone(),
        }
    }
}

fn hidden_command(program: &str) -> Command {
    #[cfg(windows)]
    {
        let mut cmd = Command::new(program);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    {
        Command::new(program)
    }
}

fn resolve_command_path(program: &str) -> Option<String> {
    let probe = if cfg!(windows) { "where" } else { "which" };
    let output = hidden_command(probe).arg(program).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// `wsl.exe -l -q` 在 Windows 上输出 UTF-16LE；自动兼容解码并剔除 BOM / NUL 及 Docker 内部发行版。
fn parse_wsl_distros(stdout: &[u8]) -> Vec<String> {
    let text = if stdout.len() >= 2 && stdout.iter().skip(1).step_by(2).take(8).any(|&b| b == 0) {
        let u16s: Vec<u16> = stdout
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(stdout).into_owned()
    };

    text.lines()
        .map(|line| {
            line.trim_matches(|c: char| c == '\u{feff}' || c == '\0' || c.is_whitespace())
        })
        .filter(|line| !line.is_empty())
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower != "docker-desktop" && lower != "docker-desktop-data"
        })
        .map(str::to_string)
        .collect()
}

fn detect_wsl_distros() -> Vec<String> {
    let output = hidden_command("wsl.exe").args(["-l", "-q"]).output();
    match output {
        Ok(out) if out.status.success() => parse_wsl_distros(&out.stdout),
        _ => Vec::new(),
    }
}

/// 自动扫描本机可用的本地 Shell（PowerShell 7 / Windows PowerShell / CMD / Git Bash / WSL / Zsh / Bash）。
pub fn detect_local_shells() -> Vec<LocalShellProfile> {
    let mut shells = Vec::new();
    if cfg!(windows) {
        if let Some(path) = resolve_command_path("pwsh.exe") {
            shells.push(LocalShellProfile {
                id: "pwsh".into(),
                label: "PowerShell 7".into(),
                program: path,
                args: vec!["-NoLogo".into()],
                ..Default::default()
            });
        }
        if let Some(path) = resolve_command_path("powershell.exe") {
            shells.push(LocalShellProfile {
                id: "powershell".into(),
                label: "Windows PowerShell".into(),
                program: path,
                args: vec!["-NoLogo".into()],
                ..Default::default()
            });
        }
        if let Some(path) = resolve_command_path("cmd.exe") {
            shells.push(LocalShellProfile {
                id: "cmd".into(),
                label: "Command Prompt".into(),
                program: path,
                args: vec![],
                ..Default::default()
            });
        }
        let program_files =
            std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
        let git_bash = format!(r"{program_files}\Git\bin\bash.exe");
        if Path::new(&git_bash).exists() {
            shells.push(LocalShellProfile {
                id: "git-bash".into(),
                label: "Git Bash".into(),
                program: git_bash,
                args: vec!["--login".into()],
                ..Default::default()
            });
        }
        if let Some(wsl_path) = resolve_command_path("wsl.exe") {
            let distros = detect_wsl_distros();
            if distros.is_empty() {
                shells.push(LocalShellProfile {
                    id: "wsl".into(),
                    label: "WSL".into(),
                    program: wsl_path,
                    args: vec![],
                    ..Default::default()
                });
            } else {
                for distro in distros {
                    shells.push(LocalShellProfile {
                        id: format!("wsl:{distro}"),
                        label: format!("{distro} (WSL)"),
                        program: wsl_path.clone(),
                        args: vec!["-d".into(), distro],
                        ..Default::default()
                    });
                }
            }
        }
    } else {
        if let Some(path) = resolve_command_path("zsh") {
            shells.push(LocalShellProfile {
                id: "zsh".into(),
                label: "Zsh".into(),
                program: path,
                args: vec![],
                ..Default::default()
            });
        }
        if let Some(path) = resolve_command_path("bash") {
            shells.push(LocalShellProfile {
                id: "bash".into(),
                label: "Bash".into(),
                program: path,
                args: vec![],
                ..Default::default()
            });
        }
        shells.push(LocalShellProfile {
            id: "sh".into(),
            label: "POSIX sh".into(),
            program: "/bin/sh".into(),
            args: vec![],
            ..Default::default()
        });
    }
    shells
}
