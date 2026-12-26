#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use clap::Parser;
use gpui::{
    AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use hypershell_ui::{EmbeddedAssets, HyperShellWorkspace, LaunchMode};

#[cfg(windows)]
struct InstanceGuard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[cfg(windows)]
fn activate_existing_instance() -> Option<InstanceGuard> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, TRUE};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    let name: Vec<u16> = OsStr::new("Local\\HyperShell.Sftp.SingleInstance")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return None;
    }
    if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return Some(InstanceGuard(handle));
    }

    unsafe extern "system" fn find_window(hwnd: HWND, _: LPARAM) -> i32 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, SW_RESTORE,
            SetForegroundWindow, ShowWindow,
        };
        if unsafe { IsWindowVisible(hwnd) } == 0 {
            return TRUE;
        }
        let len = unsafe { GetWindowTextLengthW(hwnd) };
        if len <= 0 {
            return TRUE;
        }
        let mut title = vec![0u16; (len + 1) as usize];
        let copied = unsafe { GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32) };
        let title = String::from_utf16_lossy(&title[..copied.max(0) as usize]);
        if title == "HyperShell SFTP" {
            unsafe {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
            return 0;
        }
        TRUE
    }

    unsafe { EnumWindows(Some(find_window), 0) };
    unsafe { windows_sys::Win32::Foundation::CloseHandle(handle) };
    None
}

#[derive(Parser, Debug)]
#[command(
    name = "hypershell-sftp",
    version,
    about = "HyperShell Standalone SFTP File Manager"
)]
struct Cli {
    /// Optional SSH host name or ID to auto-open on launch
    #[arg(long)]
    host: Option<String>,
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let log_path = hypershell_core::config_dir().join("crash-sftp.log");
        if let Some(parent) = log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let bt = std::backtrace::Backtrace::force_capture();
        let entry = format!("=== PANIC ===\n{info}\n{bt}\n\n");
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, entry.as_bytes()));
    }));
}

fn main() {
    install_panic_hook();
    let cli = Cli::parse();

    #[cfg(windows)]
    let _instance_guard = match activate_existing_instance() {
        Some(guard) => guard,
        None => return,
    };

    let launch_mode = LaunchMode::SftpOnly { host: cli.host };
    let window_title = "HyperShell SFTP";

    gpui_platform::application()
        .with_assets(EmbeddedAssets)
        .run(move |cx| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_decorations: Some(WindowDecorations::Client),
                titlebar: Some(TitlebarOptions {
                    title: Some(window_title.into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };

            let mode = launch_mode.clone();
            cx.open_window(options, move |window, cx| {
                window.set_window_title(window_title);
                cx.new(|cx| HyperShellWorkspace::new_with_mode(mode, window, cx))
            })
            .detach();
        });
}
