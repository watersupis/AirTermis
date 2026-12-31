//! 桌面与无头进程共享的启动支撑：崩溃日志钩子与 Windows 单实例互斥锁/精确窗口置前唤醒。

use crate::config::config_dir;

/// 安装全局 Panic 崩溃日志钩子，将回溯信息追加写入 `~/.airtermis/<log_file_name>`。
pub fn install_panic_hook(log_file_name: &'static str) {
    std::panic::set_hook(Box::new(move |info| {
        let log_path = config_dir().join(log_file_name);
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

/// 进程存活期间持有的单实例系统互斥句柄（Drop 时自动释放）。
#[cfg(windows)]
pub struct InstanceGuard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(not(windows))]
pub struct InstanceGuard;

/// 尝试获取命名单实例锁；若同名实例已运行，则按**精确窗口标题**将其恢复并置前，返回 `None`。
#[cfg(windows)]
pub fn activate_existing_instance(
    mutex_name: &str,
    exact_window_title: &str,
) -> Option<InstanceGuard> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, TRUE};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    let name: Vec<u16> = OsStr::new(mutex_name)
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

    unsafe extern "system" fn find_window(hwnd: HWND, lparam: LPARAM) -> i32 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindowVisible, SW_RESTORE,
            SetForegroundWindow, ShowWindow,
        };
        if unsafe { IsWindowVisible(hwnd) } == 0 {
            return TRUE;
        }
        let len = unsafe { GetWindowTextLengthW(hwnd) };
        if len <= 0 {
            return TRUE;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        let title = String::from_utf16_lossy(&buf[..copied.max(0) as usize]);
        let target = unsafe { &*(lparam as *const &str) };
        if title == *target {
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
            return 0;
        }
        TRUE
    }

    let target_ref: &str = exact_window_title;
    let lparam = (&target_ref as *const &str) as LPARAM;
    unsafe { EnumWindows(Some(find_window), lparam) };
    unsafe {
        windows_sys::Win32::Foundation::CloseHandle(handle);
    }
    None
}

#[cfg(not(windows))]
pub fn activate_existing_instance(
    _mutex_name: &str,
    _exact_window_title: &str,
) -> Option<InstanceGuard> {
    Some(InstanceGuard)
}
