//! 原生 GPUI 终端模拟器库：导出 `NativeTerminalView`、`TerminalOptions` 与本地 PTY 启动器。

pub mod input;
pub mod pty;
pub mod view;

pub use pty::{
    LocalShellProfile, PtyStreams, detect_local_shells, spawn_local_pty, spawn_local_pty_in_dir,
};
pub use view::{NativeTerminalView, TerminalOptions};
