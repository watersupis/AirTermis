//! 跨平台本地伪终端（ConPTY / Unix PTY）启动器，并重导出 `airtermis-core` 的本地 Shell 发现能力。

use anyhow::{Context, Result};
pub use airtermis_core::{LocalShellProfile, detect_local_shells};
use parking_lot::Mutex;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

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
    } else if let Some(custom_dir) = profile
        .starting_dir
        .as_deref()
        .map(Path::new)
        .filter(|d| d.is_dir())
    {
        cmd.cwd(custom_dir);
    } else if !profile.id.starts_with("wsl") {
        if let Some(home) = dirs::home_dir() {
            cmd.cwd(home);
        }
    }
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    cmd.env("TERM_PROGRAM", "AirTermis");
    cmd.env("WT_SESSION", "airtermis");
    cmd.env_remove("NO_COLOR");
    for (k, v) in &profile.env_vars {
        let key = k.trim();
        if !key.is_empty() {
            cmd.env(key, v);
        }
    }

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
