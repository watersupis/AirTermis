//! 跨进程 SFTP 标签页交接（Handoff）：支持在主程序 `airtermis` 与独立 `airtermis-sftp` 之间拆出与移回标签页。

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
    airtermis_core::config_dir().join("handoff")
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

/// 当 SFTP 标签页被拖出窗口边缘时，启动一个独立的 Windows 置顶圆角主题浮窗并监听全局鼠标松手。
///
/// # 参数
/// - `label` (`String`): 浮窗中展示的提示文案。
/// - `bg` (`u32`): 主题背景色（`0xRRGGBB`）。
/// - `border` (`u32`): 主题强调边框色（`0xRRGGBB`）。
/// - `fg` (`u32`): 主题文字前景色（`0xRRGGBB`）。
/// - `active_flag` (`Arc<AtomicBool>`): 与主线程共享的活跃状态标记。
///
/// # 返回
/// - `std::sync::mpsc::Receiver<bool>`: 在窗口外松手时返回 `true`（触发拆出/移回），否则返回 `false`。
#[cfg(windows)]
pub(crate) fn spawn_desktop_drag_tracker(
    label: String,
    bg: u32,
    border: u32,
    fg: u32,
    active_flag: Arc<std::sync::atomic::AtomicBool>,
) -> std::sync::mpsc::Receiver<bool> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::Ordering;

    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MSG {
        hwnd: isize,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: POINT,
    }
    #[repr(C)]
    struct PAINTSTRUCT {
        hdc: isize,
        f_erase: i32,
        rc_paint: RECT,
        f_restore: i32,
        f_inc_update: i32,
        rgb_reserved: [u8; 32],
    }
    #[repr(C)]
    struct WNDCLASSEXW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: isize,
        h_icon: isize,
        h_cursor: isize,
        hbr_background: isize,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: isize,
    }

    struct PillPaintState {
        text_w: Vec<u16>,
        bg: u32,
        border: u32,
        fg: u32,
    }

    fn to_colorref(rgb_hex: u32) -> u32 {
        let r = (rgb_hex >> 16) & 0xFF;
        let g = (rgb_hex >> 8) & 0xFF;
        let b = rgb_hex & 0xFF;
        r | (g << 8) | (b << 16)
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(lp_point: *mut POINT) -> i32;
        fn GetAsyncKeyState(vkey: i32) -> i16;
        fn GetForegroundWindow() -> isize;
        fn GetWindowRect(hwnd: isize, lp_rect: *mut RECT) -> i32;
        fn GetClientRect(hwnd: isize, lp_rect: *mut RECT) -> i32;
        fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
        fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: isize,
            menu: isize,
            instance: isize,
            param: isize,
        ) -> isize;
        fn SetWindowPos(
            hwnd: isize,
            insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn SetWindowRgn(hwnd: isize, hrgn: isize, redraw: i32) -> i32;
        fn SetLayeredWindowAttributes(hwnd: isize, cr_key: u32, alpha: u8, flags: u32) -> i32;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, new_long: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        fn ShowWindow(hwnd: isize, cmd_show: i32) -> i32;
        fn DestroyWindow(hwnd: isize) -> i32;
        fn BeginPaint(hwnd: isize, lp_paint: *mut PAINTSTRUCT) -> isize;
        fn EndPaint(hwnd: isize, lp_paint: *const PAINTSTRUCT) -> i32;
        fn DrawTextW(
            hdc: isize,
            text: *const u16,
            count: i32,
            rect: *mut RECT,
            format: u32,
        ) -> i32;
        fn PeekMessageW(
            lp_msg: *mut MSG,
            hwnd: isize,
            min: u32,
            max: u32,
            remove: u32,
        ) -> i32;
        fn TranslateMessage(lp_msg: *const MSG) -> i32;
        fn DispatchMessageW(lp_msg: *const MSG) -> isize;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, cx: i32, cy: i32) -> isize;
        fn CreateSolidBrush(color: u32) -> isize;
        fn CreatePen(style: i32, width: i32, color: u32) -> isize;
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strikeout: u32,
            charset: u32,
            out_prec: u32,
            clip_prec: u32,
            quality: u32,
            pitch_and_family: u32,
            face_name: *const u16,
        ) -> isize;
        fn SelectObject(hdc: isize, obj: isize) -> isize;
        fn DeleteObject(obj: isize) -> i32;
        fn RoundRect(hdc: isize, l: i32, t: i32, r: i32, b: i32, rw: i32, rh: i32) -> i32;
        fn Ellipse(hdc: isize, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn SetBkMode(hdc: isize, mode: i32) -> i32;
        fn SetTextColor(hdc: isize, color: u32) -> u32;
    }

    unsafe extern "system" fn pill_wnd_proc(
        hwnd: isize,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        const WM_PAINT: u32 = 0x000F;
        const WM_ERASEBKGND: u32 = 0x0014;
        const GWLP_USERDATA: i32 = -21;
        const DT_SINGLELINE_VCENTER_LEFT: u32 = 0x0000_0024;

        if msg == WM_ERASEBKGND {
            return 1;
        }
        if msg == WM_PAINT {
            let mut ps = PAINTSTRUCT {
                hdc: 0,
                f_erase: 0,
                rc_paint: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                f_restore: 0,
                f_inc_update: 0,
                rgb_reserved: [0; 32],
            };
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const PillPaintState;
            if hdc != 0 && !ptr.is_null() {
                let st = unsafe { &*ptr };
                let mut rc = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                unsafe {
                    GetClientRect(hwnd, &mut rc);
                    let brush = CreateSolidBrush(to_colorref(st.bg));
                    let pen = CreatePen(0, 2, to_colorref(st.border));
                    let old_b = SelectObject(hdc, brush);
                    let old_p = SelectObject(hdc, pen);
                    RoundRect(hdc, 1, 1, rc.right - 1, rc.bottom - 1, 14, 14);
                    SelectObject(hdc, old_b);
                    SelectObject(hdc, old_p);
                    DeleteObject(brush);
                    DeleteObject(pen);

                    // 左侧强调色圆点徽标
                    let dot_brush = CreateSolidBrush(to_colorref(st.border));
                    let dot_pen = CreatePen(0, 1, to_colorref(st.border));
                    let old_db = SelectObject(hdc, dot_brush);
                    let old_dp = SelectObject(hdc, dot_pen);
                    let cy = rc.bottom / 2;
                    Ellipse(hdc, 13, cy - 4, 21, cy + 4);
                    SelectObject(hdc, old_db);
                    SelectObject(hdc, old_dp);
                    DeleteObject(dot_brush);
                    DeleteObject(dot_pen);

                    // ClearType 现代中文字体渲染
                    let font_name: Vec<u16> = OsStr::new("Microsoft YaHei UI")
                        .encode_wide()
                        .chain(Some(0))
                        .collect();
                    let font = CreateFontW(
                        -14,
                        0,
                        0,
                        0,
                        500,
                        0,
                        0,
                        0,
                        1,
                        0,
                        0,
                        5,
                        0,
                        font_name.as_ptr(),
                    );
                    let old_f = SelectObject(hdc, font);
                    SetBkMode(hdc, 1);
                    SetTextColor(hdc, to_colorref(st.fg));
                    let mut text_rc = RECT {
                        left: 28,
                        top: 0,
                        right: rc.right - 12,
                        bottom: rc.bottom,
                    };
                    DrawTextW(
                        hdc,
                        st.text_w.as_ptr(),
                        st.text_w.len().saturating_sub(1) as i32,
                        &mut text_rc,
                        DT_SINGLELINE_VCENTER_LEFT,
                    );
                    SelectObject(hdc, old_f);
                    DeleteObject(font);
                }
            }
            unsafe { EndPaint(hwnd, &ps) };
            return 0;
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let class_w: Vec<u16> = OsStr::new("AirTermisDragPillClass")
            .encode_wide()
            .chain(Some(0))
            .collect();
        static REG_ONCE: std::sync::Once = std::sync::Once::new();
        REG_ONCE.call_once(|| {
            let wc = WNDCLASSEXW {
                cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0x0003,
                lpfn_wnd_proc: pill_wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: 0,
                h_icon: 0,
                h_cursor: 0,
                hbr_background: 0,
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: class_w.as_ptr(),
                h_icon_sm: 0,
            };
            unsafe { RegisterClassExW(&wc) };
        });

        let mut pt = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut pt) };
        let src_hwnd = unsafe { GetForegroundWindow() };
        let mut src_rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let has_src_rect = src_hwnd != 0 && unsafe { GetWindowRect(src_hwnd, &mut src_rect) != 0 };

        let text_w: Vec<u16> = OsStr::new(&label).encode_wide().chain(Some(0)).collect();
        let paint_state = Box::new(PillPaintState {
            text_w,
            bg,
            border,
            fg,
        });
        let state_ptr = Box::into_raw(paint_state);

        // WS_EX_TOPMOST (0x8) | WS_EX_TOOLWINDOW (0x80) | WS_EX_LAYERED (0x80000) | WS_EX_NOACTIVATE (0x08000000) | WS_EX_TRANSPARENT (0x20)
        const EX_STYLE: u32 = 0x0808_00A8;
        const STYLE: u32 = 0x8000_0000; // WS_POPUP
        const HWND_TOPMOST: isize = -1;
        const SWP_NOSIZE_NOACTIVATE: u32 = 0x0011;
        const SW_SHOWNOACTIVATE: i32 = 4;
        const SW_HIDE: i32 = 0;
        const GWLP_USERDATA: i32 = -21;
        const LWA_ALPHA: u32 = 0x2;

        let est_px: i32 = label
            .chars()
            .map(|c| if c.is_ascii() { 8 } else { 15 })
            .sum();
        let pill_w = (est_px + 48).clamp(210, 440);
        let pill_h = 36;
        let hwnd = unsafe {
            CreateWindowExW(
                EX_STYLE,
                class_w.as_ptr(),
                std::ptr::null(),
                STYLE,
                pt.x + 14,
                pt.y + 14,
                pill_w,
                pill_h,
                0,
                0,
                0,
                0,
            )
        };
        if hwnd != 0 {
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
                SetLayeredWindowAttributes(hwnd, 0, 242, LWA_ALPHA);
                let rgn = CreateRoundRectRgn(0, 0, pill_w + 1, pill_h + 1, 14, 14);
                if rgn != 0 {
                    SetWindowRgn(hwnd, rgn, 1);
                }
            }
        }

        let mut shown = false;
        let mut outside_now = false;
        let mut msg = MSG {
            hwnd: 0,
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            pt: POINT { x: 0, y: 0 },
        };

        while active_flag.load(Ordering::Relaxed) {
            unsafe {
                while PeekMessageW(&mut msg, hwnd, 0, 0, 1) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let pressed = (GetAsyncKeyState(0x01) as u16 & 0x8000) != 0;
                GetCursorPos(&mut pt);
                outside_now = has_src_rect
                    && (pt.x < src_rect.left + 8
                        || pt.x > src_rect.right - 8
                        || pt.y < src_rect.top + 8
                        || pt.y > src_rect.bottom - 8);

                if !pressed {
                    break;
                }

                if hwnd != 0 {
                    if outside_now {
                        SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            pt.x + 14,
                            pt.y + 14,
                            0,
                            0,
                            SWP_NOSIZE_NOACTIVATE,
                        );
                        if !shown {
                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                            shown = true;
                        }
                    } else if shown {
                        ShowWindow(hwnd, SW_HIDE);
                        shown = false;
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
        }

        if hwnd != 0 {
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                DestroyWindow(hwnd);
            }
        }
        unsafe { drop(Box::from_raw(state_ptr)) };
        active_flag.store(false, Ordering::Relaxed);
        let _ = tx.send(outside_now);
    });
    rx
}

#[cfg(not(windows))]
pub(crate) fn spawn_desktop_drag_tracker(
    _label: String,
    _bg: u32,
    _border: u32,
    _fg: u32,
    active_flag: Arc<std::sync::atomic::AtomicBool>,
) -> std::sync::mpsc::Receiver<bool> {
    let (tx, rx) = std::sync::mpsc::channel();
    active_flag.store(false, std::sync::atomic::Ordering::Relaxed);
    let _ = tx.send(false);
    rx
}

/// 将 SFTP 标签页发送到独立 `airtermis-sftp` 进程（未运行则自动启动，已运行则自动置前并接收）。
pub(crate) fn send_handoff_to_sftp(payload: &SftpTabHandoff) -> Result<(), String> {
    write_handoff_file(true, payload)?;
    if let Some(sftp_exe) = sibling_exe("airtermis-sftp") {
        Command::new(sftp_exe)
            .spawn()
            .map_err(|e| format!("启动 airtermis-sftp 失败: {e}"))?;
        return Ok(());
    }
    if let Some(main_exe) = sibling_exe("airtermis") {
        Command::new(main_exe)
            .arg("--sftp-only")
            .spawn()
            .map_err(|e| format!("启动独立 SFTP 窗口失败: {e}"))?;
        return Ok(());
    }
    Err("未在当前程序目录找到 airtermis-sftp 可执行文件".to_string())
}

/// 将 SFTP 标签页移回主程序 `airtermis` 进程（未运行则自动启动，已运行则自动置前并接收）。
pub(crate) fn send_handoff_to_main(payload: &SftpTabHandoff) -> Result<(), String> {
    write_handoff_file(false, payload)?;
    if let Some(main_exe) = sibling_exe("airtermis") {
        Command::new(main_exe)
            .spawn()
            .map_err(|e| format!("启动 airtermis 主程序失败: {e}"))?;
        return Ok(());
    }
    Err("未在当前程序目录找到 airtermis 主程序可执行文件".to_string())
}
