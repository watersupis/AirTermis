//! 跨平台本地伪终端（ConPTY / Unix PTY）启动器及 Windows/WSL/PowerShell/CMD 本地 Shell 自动发现。

use anyhow::{Context, Result};
use parking_lot::Mutex;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// 检测到的本地 Shell 环境描述（PowerShell / CMD / WSL / Bash）。
#[derive(Debug, Clone)]
pub struct LocalShellProfile {
    /// 唯一标识符。
    pub id: String,
    /// 界面显示标签。
    pub label: String,
    /// 可执行程序路径或命令名。
    pub program: String,
    /// 启动命令行参数列表。
    pub args: Vec<String>,
}

/// 本地伪终端（PTY）子进程的读写流与主控句柄集合。
pub struct PtyStreams {
    /// 终端输入写入流。
    pub writer: Box<dyn Write + Send>,
    /// 终端输出读取流。
    pub reader: Box<dyn Read + Send>,
    /// 伪终端主控端句柄（用于调整窗口行列尺寸）。
    pub master: Arc<Mutex<Box<dyn MasterPty + Send>>>,
    /// 底层子进程控制句柄。
    pub child: Box<dyn Child + Send + Sync>,
}

fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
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

/// `wsl.exe -l -q` writes UTF-16LE on Windows; decode cleanly and strip BOM / NULs.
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
        .map(|line| line.trim_matches(|c: char| c == '\u{feff}' || c == '\0' || c.is_whitespace()))
        .filter(|line| !line.is_empty())
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower != "docker-desktop" && lower != "docker-desktop-data"
        })
        .map(|s| s.to_string())
        .collect()
}

fn detect_wsl_distros() -> Vec<String> {
    let output = hidden_command("wsl.exe")
        .args(["-l", "-q"])
        .output();
    match output {
        Ok(out) if out.status.success() => parse_wsl_distros(&out.stdout),
        _ => Vec::new(),
    }
}

/// 自动扫描本机可用的本地 Shell（PowerShell 7 / Windows PowerShell / CMD / WSL 发行版等）。
///
/// # 返回
/// - `Vec<LocalShellProfile>`
pub fn detect_local_shells() -> Vec<LocalShellProfile> {
    let mut shells = Vec::new();
    if cfg!(windows) {
        if let Some(path) = resolve_command_path("pwsh.exe") {
            shells.push(LocalShellProfile {
                id: "pwsh".into(),
                label: "PowerShell 7".into(),
                program: path,
                args: vec!["-NoLogo".into()],
            });
        }
        if let Some(path) = resolve_command_path("powershell.exe") {
            shells.push(LocalShellProfile {
                id: "powershell".into(),
                label: "Windows PowerShell".into(),
                program: path,
                args: vec!["-NoLogo".into()],
            });
        }
        if let Some(path) = resolve_command_path("cmd.exe") {
            shells.push(LocalShellProfile {
                id: "cmd".into(),
                label: "Command Prompt".into(),
                program: path,
                args: vec![],
            });
        }
        let program_files = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
        let git_bash = format!(r"{program_files}\Git\bin\bash.exe");
        if Path::new(&git_bash).exists() {
            shells.push(LocalShellProfile {
                id: "git-bash".into(),
                label: "Git Bash".into(),
                program: git_bash,
                args: vec!["--login".into()],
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
                });
            } else {
                for distro in distros {
                    shells.push(LocalShellProfile {
                        id: format!("wsl:{distro}"),
                        label: format!("{distro} (WSL)"),
                        program: wsl_path.clone(),
                        args: vec!["-d".into(), distro],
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
            });
        }
        if let Some(path) = resolve_command_path("bash") {
            shells.push(LocalShellProfile {
                id: "bash".into(),
                label: "Bash".into(),
                program: path,
                args: vec![],
            });
        }
        shells.push(LocalShellProfile {
            id: "sh".into(),
            label: "POSIX sh".into(),
            program: "/bin/sh".into(),
            args: vec![],
        });
    }
    shells
}

/// 启动本地伪终端（ConPTY / Unix PTY）进程并返回读写流与子进程句柄。
///
/// # 参数
/// - `profile` (`&LocalShellProfile`)
/// - `cols` (`u16`)
/// - `rows` (`u16`)
///
/// # 返回
/// - `Result<PtyStreams>`
pub fn spawn_local_pty(profile: &LocalShellProfile, cols: u16, rows: u16) -> Result<PtyStreams> {
    spawn_local_pty_in_dir(profile, cols, rows, None)
}

/// 在指定初始工作目录中启动本地伪终端（PTY）子进程并返回读写流与控制器。
///
/// # 参数
/// - `profile` (`&LocalShellProfile`)
/// - `cols` (`u16`)
/// - `rows` (`u16`)
/// - `cwd` (`Option<&std::path::Path>`)
///
/// # 返回
/// - `Result<PtyStreams>`
pub fn spawn_local_pty_in_dir(
    profile: &LocalShellProfile,
    cols: u16,
    rows: u16,
    cwd: Option<&std::path::Path>,
) -> Result<PtyStreams> {
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .context("Failed to open local PTY")?;

    let mut cmd = CommandBuilder::new(&profile.program);
    for arg in &profile.args {
        cmd.arg(arg);
    }
    if let Some(dir) = cwd.filter(|d| d.is_dir()) {
        cmd.cwd(dir);
    } else if !profile.id.starts_with("wsl") {
        if let Some(home) = dirs::home_dir() {
            cmd.cwd(home);
        }
    }
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    cmd.env("TERM_PROGRAM", "OxTermis");
    cmd.env("WT_SESSION", "oxtermis");
    cmd.env_remove("NO_COLOR");

    let child = pair
        .slave
        .spawn_command(cmd)
        .with_context(|| format!("Failed to spawn {}", profile.program))?;
    drop(pair.slave);

    let reader = pair
        .master
        .try_clone_reader()
        .context("Failed to clone PTY reader")?;
    let writer = pair
        .master
        .take_writer()
        .context("Failed to take PTY writer")?;
    let master = Arc::new(Mutex::new(pair.master));

    Ok(PtyStreams {
        writer,
        reader,
        master,
        child,
    })
}
