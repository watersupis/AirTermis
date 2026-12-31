//! GPUI Canvas 终端渲染视图：ANSI 16/256/TrueColor 渲染、客户端自动提示符与日志高亮、4 种光标形态与 `Cursor Accent`、IME 输入法与文本选区。

use crate::input::keystroke_to_bytes_with_capslock;
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config as AlacrittyConfig, Term, TermMode};
use alacritty_terminal::vte::ansi::{
    Color as AnsiColor, CursorShape, NamedColor, Processor, StdSyncHandler,
};
use gpui::{
    Animation, AnimationExt, App, AsyncApp, Bounds, Context, Edges, ElementInputHandler,
    EntityInputHandler, FocusHandle, Font, FontFallbacks, FontFeatures, FontStyle, FontWeight, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Render, ScrollEvent, SharedString, Styled, Task, TextAlign, TextRun,
    UTF16Selection, WeakEntity, Window, canvas, div, fill, point, px, rgb, size,
    transparent_black,
};
use airtermis_core::theme::{RgbColor, TerminalPalette};
use parking_lot::Mutex;
use std::io::{Read, Write};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy)]
struct TermSize {
    cols: usize,
    rows: usize,
}

impl Dimensions for TermSize {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }

    fn last_column(&self) -> Column {
        Column(self.cols.saturating_sub(1))
    }

    fn bottommost_line(&self) -> Line {
        Line(self.rows as i32 - 1)
    }

    fn topmost_line(&self) -> Line {
        Line(0)
    }
}

#[derive(Clone)]
struct TermEventProxy {
    stdin_writer: Arc<Mutex<Box<dyn Write + Send>>>,
    title_tx: flume::Sender<String>,
    last_title: Arc<Mutex<String>>,
}

impl EventListener for TermEventProxy {
    fn send_event(&self, event: Event) {
        match event {
            Event::PtyWrite(text) => {
                let mut writer = self.stdin_writer.lock();
                let _ = writer.write_all(text.as_bytes());
                let _ = writer.flush();
            }
            Event::Title(title) => {
                *self.last_title.lock() = title.clone();
                let _ = self.title_tx.send(title);
            }
            Event::ClipboardStore(_, text) => {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(text);
                }
            }
            _ => {}
        }
    }
}

/// 原生 GPUI 终端视图 `NativeTerminalView` 的初始化与渲染选项。
#[derive(Clone)]
pub struct TerminalOptions {
    /// 配置/状态字段 `cols`（类型 `usize`）。
    pub cols: usize,
    /// 配置/状态字段 `rows`（类型 `usize`）。
    pub rows: usize,
    /// 首选等宽字体名称（留空自动检测）。
    pub font_family: Option<String>,
    /// 字体大小（像素）。
    pub font_size: f32,
    /// 配置/状态字段 `line_height_multiplier`（类型 `f32`）。
    pub line_height_multiplier: f32,
    /// 终端历史回看最大行数。
    pub scrollback: usize,
    /// 配置/状态字段 `padding`（类型 `Edges<Pixels>`）。
    pub padding: Edges<Pixels>,
    /// 终端 16 色与光标配色板。
    pub palette: TerminalPalette,
    /// 是否启用光标闪烁。
    pub cursor_blink: bool,
    /// 是否启用客户端语法与提示符自动着色。
    pub auto_highlight: bool,
    /// 鼠标拖动松手后是否自动将选中文本写入系统剪贴板。
    pub copy_on_select: bool,
}

impl TerminalOptions {
    /// 使用指定终端调色板构造默认 `TerminalOptions`。
    ///
    /// # 参数
    /// - `palette` (`TerminalPalette`)
    ///
    /// # 返回
    /// - `Self`
    pub fn with_palette(palette: TerminalPalette) -> Self {
        Self {
            cols: 100,
            rows: 30,
            font_family: None,
            font_size: 14.0,
            line_height_multiplier: 1.25,
            scrollback: 10_000,
            padding: Edges::all(px(10.0)),
            palette,
            cursor_blink: true,
            auto_highlight: true,
            copy_on_select: true,
        }
    }
}

struct PaintGeometry {
    bounds: Bounds<Pixels>,
    cell_width: Pixels,
    cell_height: Pixels,
    resolved_font: SharedString,
}

/// 基于 `alacritty_terminal` 的原生 GPUI 终端模拟器视图实体。
pub struct NativeTerminalView {
    term: Arc<Mutex<Term<TermEventProxy>>>,
    _processor: Arc<Mutex<Processor<StdSyncHandler>>>,
    stdin_writer: Arc<Mutex<Box<dyn Write + Send>>>,
    focus_handle: FocusHandle,
    options: TerminalOptions,
    geometry: Arc<Mutex<PaintGeometry>>,
    selecting: bool,
    ime_marked: Option<String>,
    resize_callback: Option<Arc<dyn Fn(usize, usize) + Send + Sync>>,
    input_callback: Option<Arc<dyn Fn(&[u8]) + Send + Sync>>,
    title_callback: Option<Box<dyn Fn(String, &mut Window, &mut Context<Self>)>>,
    title_rx: flume::Receiver<String>,
    last_title: Arc<Mutex<String>>,
    transcript_file: Arc<Mutex<Option<std::fs::File>>>,
    recording_file: Arc<Mutex<Option<std::fs::File>>>,
    cursor_blink_visible: Arc<std::sync::atomic::AtomicBool>,
    last_resize_at: Arc<Mutex<Option<std::time::Instant>>>,
    _reader_task: Task<()>,
    _blink_task: Task<()>,
}

/// 过滤 Windows ConPTY 在窗口尺寸变更时误发的 `CSI 3 J`（清除滚动回看历史）序列。
fn strip_csi_3j(bytes: &[u8]) -> Vec<u8> {
    const SEQ: &[u8] = b"\x1b[3J";
    if !bytes.windows(SEQ.len()).any(|w| w == SEQ) {
        return bytes.to_vec();
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if i + SEQ.len() <= bytes.len() && &bytes[i..i + SEQ.len()] == SEQ {
            i += SEQ.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

fn rgb_to_hsla(c: RgbColor) -> Hsla {
    rgb(c.to_u32()).into()
}

fn resolve_ansi_color(color: AnsiColor, palette: &TerminalPalette) -> Hsla {
    match color {
        AnsiColor::Named(named) => match named {
            NamedColor::Black | NamedColor::DimBlack => rgb_to_hsla(palette.ansi[0]),
            NamedColor::Red | NamedColor::DimRed => rgb_to_hsla(palette.ansi[1]),
            NamedColor::Green | NamedColor::DimGreen => rgb_to_hsla(palette.ansi[2]),
            NamedColor::Yellow | NamedColor::DimYellow => rgb_to_hsla(palette.ansi[3]),
            NamedColor::Blue | NamedColor::DimBlue => rgb_to_hsla(palette.ansi[4]),
            NamedColor::Magenta | NamedColor::DimMagenta => rgb_to_hsla(palette.ansi[5]),
            NamedColor::Cyan | NamedColor::DimCyan => rgb_to_hsla(palette.ansi[6]),
            NamedColor::White | NamedColor::DimWhite => rgb_to_hsla(palette.ansi[7]),
            NamedColor::BrightBlack => rgb_to_hsla(palette.ansi[8]),
            NamedColor::BrightRed => rgb_to_hsla(palette.ansi[9]),
            NamedColor::BrightGreen => rgb_to_hsla(palette.ansi[10]),
            NamedColor::BrightYellow => rgb_to_hsla(palette.ansi[11]),
            NamedColor::BrightBlue => rgb_to_hsla(palette.ansi[12]),
            NamedColor::BrightMagenta => rgb_to_hsla(palette.ansi[13]),
            NamedColor::BrightCyan => rgb_to_hsla(palette.ansi[14]),
            NamedColor::BrightWhite => rgb_to_hsla(palette.ansi[15]),
            NamedColor::Foreground | NamedColor::BrightForeground | NamedColor::DimForeground => {
                rgb_to_hsla(palette.foreground)
            }
            NamedColor::Background => rgb_to_hsla(palette.background),
            NamedColor::Cursor => rgb_to_hsla(palette.cursor),
        },
        AnsiColor::Spec(rgb_spec) => rgb_to_hsla(RgbColor(rgb_spec.r, rgb_spec.g, rgb_spec.b)),
        AnsiColor::Indexed(idx) => {
            if (idx as usize) < 16 {
                rgb_to_hsla(palette.ansi[idx as usize])
            } else if idx < 232 {
                let n = idx - 16;
                let r = (n / 36) % 6;
                let g = (n / 6) % 6;
                let b = n % 6;
                let to_byte = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
                rgb_to_hsla(RgbColor(to_byte(r), to_byte(g), to_byte(b)))
            } else {
                let gray = 8 + (idx - 232) * 10;
                rgb_to_hsla(RgbColor(gray, gray, gray))
            }
        }
    }
}

fn detect_best_font(configured: Option<&str>, window: &Window) -> SharedString {
    if let Some(name) = configured {
        if !name.trim().is_empty() {
            return name.to_string().into();
        }
    }
    let available = window.text_system().all_font_names();
    let preferred: &[&str] = if cfg!(windows) {
        &[
            "CaskaydiaMono NFM",
            "CaskaydiaMono Nerd Font Mono",
            "CaskaydiaMono Nerd Font",
            "CaskaydiaCove NFM",
            "JetBrainsMono NFM",
            "JetBrainsMono Nerd Font Mono",
            "MesloLGS NF",
            "FiraCode Nerd Font Mono",
            "Cascadia Mono",
            "Cascadia Code",
            "Consolas",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "MesloLGS NF",
            "JetBrainsMono Nerd Font Mono",
            "JetBrains Mono",
            "SF Mono",
            "Menlo",
        ]
    } else {
        &[
            "JetBrainsMono Nerd Font Mono",
            "CaskaydiaMono Nerd Font Mono",
            "DejaVu Sans Mono",
            "monospace",
        ]
    };

    for candidate in preferred {
        if available.iter().any(|f| f.eq_ignore_ascii_case(candidate)) {
            return (*candidate).into();
        }
    }
    if cfg!(windows) {
        "Consolas".into()
    } else {
        "monospace".into()
    }
}

fn font_fallbacks() -> Option<FontFallbacks> {
    if cfg!(windows) {
        Some(FontFallbacks::from_fonts(vec![
            "Microsoft YaHei UI".to_string(),
            "Segoe UI Emoji".to_string(),
            "Cascadia Mono".to_string(),
            "Consolas".to_string(),
        ]))
    } else if cfg!(target_os = "macos") {
        Some(FontFallbacks::from_fonts(vec![
            "PingFang SC".to_string(),
            "Apple Color Emoji".to_string(),
            "Menlo".to_string(),
        ]))
    } else {
        Some(FontFallbacks::from_fonts(vec![
            "Noto Sans CJK SC".to_string(),
            "Noto Color Emoji".to_string(),
            "DejaVu Sans Mono".to_string(),
        ]))
    }
}

impl NativeTerminalView {
    /// 创建新的原生 GPUI 终端视图 `NativeTerminalView` 并启动后台输出读取线程。
    ///
    /// # 参数
    /// - `writer` (`W`)
    /// - `reader` (`R`)
    /// - `options` (`TerminalOptions`)
    /// - `cx` (`&mut Context<Self>`)
    ///
    /// # 返回
    /// - `Self`
    pub fn new<W, R>(
        writer: W,
        mut reader: R,
        options: TerminalOptions,
        cx: &mut Context<Self>,
    ) -> Self
    where
        W: Write + Send + 'static,
        R: Read + Send + 'static,
    {
        let stdin_writer = Arc::new(Mutex::new(Box::new(writer) as Box<dyn Write + Send>));
        let (title_tx, title_rx) = flume::unbounded::<String>();
        let last_title = Arc::new(Mutex::new(String::new()));
        let event_proxy = TermEventProxy {
            stdin_writer: stdin_writer.clone(),
            title_tx,
            last_title: last_title.clone(),
        };

        let mut alacritty_cfg = AlacrittyConfig::default();
        alacritty_cfg.scrolling_history = options.scrollback;

        let term = Arc::new(Mutex::new(Term::new(
            alacritty_cfg,
            &TermSize {
                cols: options.cols,
                rows: options.rows,
            },
            event_proxy,
        )));
        let processor = Arc::new(Mutex::new(Processor::<StdSyncHandler>::new()));
        let focus_handle = cx.focus_handle();

        let (bytes_tx, bytes_rx) = flume::unbounded::<Vec<u8>>();
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if bytes_tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let term_for_task = term.clone();
        let processor_for_task = processor.clone();
        let transcript_file: Arc<Mutex<Option<std::fs::File>>> = Arc::new(Mutex::new(None));
        let recording_file: Arc<Mutex<Option<std::fs::File>>> = Arc::new(Mutex::new(None));
        let cursor_blink_visible = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let last_resize_at: Arc<Mutex<Option<std::time::Instant>>> = Arc::new(Mutex::new(None));
        let transcript_for_task = transcript_file.clone();
        let recording_for_task = recording_file.clone();
        let blink_for_reader = cursor_blink_visible.clone();
        let resize_at_for_reader = last_resize_at.clone();
        let reader_task = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            while let Ok(first) = bytes_rx.recv_async().await {
                // Batch any immediately queued chunks to minimize lock/repaint churn on burst output.
                let mut combined = first;
                while let Ok(more) = bytes_rx.try_recv() {
                    combined.extend_from_slice(&more);
                    if combined.len() >= 64 * 1024 {
                        break;
                    }
                }
                if let Some(ref mut f) = *transcript_for_task.lock() {
                    let _ = f.write_all(&combined);
                    let _ = f.flush();
                }
                if let Some(ref mut f) = *recording_for_task.lock() {
                    let _ = f.write_all(&combined);
                    let _ = f.flush();
                }
                // ConPTY frequently emits ESC[3J right after a pane resize, wiping scrollback history.
                let recently_resized = resize_at_for_reader
                    .lock()
                    .map(|t| t.elapsed() < Duration::from_millis(650))
                    .unwrap_or(false);
                let payload = if recently_resized {
                    strip_csi_3j(&combined)
                } else {
                    combined
                };
                {
                    let mut term_guard = term_for_task.lock();
                    let mut proc_guard = processor_for_task.lock();
                    proc_guard.advance(&mut *term_guard, &payload);
                }
                blink_for_reader.store(true, std::sync::atomic::Ordering::Relaxed);
                if this.update(cx, |_view, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });

        let blink_flag = cursor_blink_visible.clone();
        let blink_task = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(530))
                    .await;
                let res = this.update(cx, |view, cx| {
                    if view.options.cursor_blink {
                        let prev = blink_flag.load(std::sync::atomic::Ordering::Relaxed);
                        blink_flag.store(!prev, std::sync::atomic::Ordering::Relaxed);
                        cx.notify();
                    } else if !blink_flag.load(std::sync::atomic::Ordering::Relaxed) {
                        blink_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                        cx.notify();
                    }
                });
                if res.is_err() {
                    break;
                }
            }
        });

        let geometry = Arc::new(Mutex::new(PaintGeometry {
            bounds: Bounds::default(),
            cell_width: px(options.font_size * 0.6),
            cell_height: px(options.font_size * options.line_height_multiplier),
            resolved_font: options
                .font_family
                .clone()
                .unwrap_or_else(|| "Consolas".to_string())
                .into(),
        }));

        Self {
            term,
            _processor: processor,
            stdin_writer,
            focus_handle,
            options,
            geometry,
            selecting: false,
            ime_marked: None,
            resize_callback: None,
            input_callback: None,
            title_callback: None,
            title_rx,
            last_title,
            transcript_file,
            recording_file,
            cursor_blink_visible,
            last_resize_at,
            _reader_task: reader_task,
            _blink_task: blink_task,
        }
    }

    /// 注册终端行列尺寸变更回调（用于通知本地 PTY 或远程 SSH PTY 同步调整）。
    ///
    /// # 参数
    /// - `callback` (`impl Fn(usize, usize) + Send + Sync + 'static`)
    ///
    /// # 返回
    /// - `Self`
    pub fn with_resize_callback(
        mut self,
        callback: impl Fn(usize, usize) + Send + Sync + 'static,
    ) -> Self {
        self.resize_callback = Some(Arc::new(callback));
        self
    }

    /// 注册用户输入字节监听回调（用于多终端实时命令广播）。
    ///
    /// # 参数
    /// - `callback` (`impl Fn(&[u8]) + Send + Sync + 'static`)
    ///
    /// # 返回
    /// - `Self`
    pub fn with_input_callback(
        mut self,
        callback: impl Fn(&[u8]) + Send + Sync + 'static,
    ) -> Self {
        self.input_callback = Some(Arc::new(callback));
        self
    }

    /// 克隆线程安全的终端标准输入写入句柄（供快捷指令与广播发送使用）。
    ///
    /// # 返回
    /// - `Arc<dyn Fn(&[u8]) + Send + Sync>`
    pub fn clone_writer(&self) -> Arc<dyn Fn(&[u8]) + Send + Sync> {
        let writer = self.stdin_writer.clone();
        Arc::new(move |bytes: &[u8]| {
            let mut lock = writer.lock();
            let _ = lock.write_all(bytes);
            let _ = lock.flush();
        })
    }

    /// 注册终端 OSC 窗口标题变更回调。
    ///
    /// # 参数
    /// - `callback` (`impl Fn(String, &mut Window, &mut Context<Self>) + 'static`)
    ///
    /// # 返回
    /// - `Self`
    pub fn with_title_callback(
        mut self,
        callback: impl Fn(String, &mut Window, &mut Context<Self>) + 'static,
    ) -> Self {
        self.title_callback = Some(Box::new(callback));
        self
    }

    /// 获取终端视图的 GPUI 焦点句柄。
    ///
    /// # 返回
    /// - `&FocusHandle`
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    /// 动态更新终端调色板并触发重绘。
    ///
    /// # 参数
    /// - `palette` (`TerminalPalette`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn set_palette(&mut self, palette: TerminalPalette, cx: &mut Context<Self>) {
        self.options.palette = palette;
        cx.notify();
    }

    /// 动态切换终端光标闪烁开关并触发重绘。
    ///
    /// # 参数
    /// - `enabled` (`bool`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn set_cursor_blink(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.options.cursor_blink = enabled;
        cx.notify();
    }

    /// 动态切换客户端自动提示符与日志关键词高亮开关并触发重绘。
    ///
    /// # 参数
    /// - `enabled` (`bool`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn set_auto_highlight(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.options.auto_highlight = enabled;
        cx.notify();
    }

    /// 动态调整终端字号（限制在 `10.0..=28.0`）并触发重绘。
    ///
    /// # 参数
    /// - `font_size` (`f32`)
    /// - `cx` (`&mut Context<Self>`)
    pub fn set_font_size(&mut self, font_size: f32, cx: &mut Context<Self>) {
        self.options.font_size = font_size.clamp(10.0, 28.0);
        cx.notify();
    }

    /// 动态调整终端行间距倍数并触发重绘。
    pub fn set_line_height(&mut self, line_height: f32, cx: &mut Context<Self>) {
        self.options.line_height_multiplier = line_height.clamp(1.0, 2.2);
        cx.notify();
    }

    /// 动态切换鼠标选中自动复制开关。
    pub fn set_copy_on_select(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.options.copy_on_select = enabled;
        cx.notify();
    }

    /// 返回当前实际匹配生效的等宽字体名称。
    ///
    /// # 返回
    /// - `SharedString`
    pub fn resolved_font_name(&self) -> SharedString {
        self.geometry.lock().resolved_font.clone()
    }

    /// 向终端写入 UTF-8 文本（自动转为字节发送）。
    ///
    /// # 参数
    /// - `ext` (`&str`)
    pub fn send_text(&self, text: &str) {
        self.write_raw_bytes(text.as_bytes());
    }

    /// 直接向终端底层的 PTY/SSH 输入通道写入原始字节。
    ///
    /// # 参数
    /// - `bytes` (`&[u8]`)
    pub fn write_raw_bytes(&self, bytes: &[u8]) {
        let mut writer = self.stdin_writer.lock();
        let _ = writer.write_all(bytes);
        let _ = writer.flush();
    }

    /// 返回当前终端是否正在录制纯文本会话日志。
    ///
    /// # 返回
    /// - `bool`
    pub fn is_logging_transcript(&self) -> bool {
        self.transcript_file.lock().is_some()
    }

    /// 开启或关闭终端纯文本日志记录目标文件。
    ///
    /// # 参数
    /// - `file` (`Option<std::fs::File>`)
    pub fn set_transcript_file(&self, file: Option<std::fs::File>) {
        *self.transcript_file.lock() = file;
    }

    /// 返回当前终端是否正在进行带时间戳的回放录制。
    ///
    /// # 返回
    /// - `bool`
    pub fn is_recording(&self) -> bool {
        self.recording_file.lock().is_some()
    }

    /// 开启或关闭终端会话回放录制目标文件。
    ///
    /// # 参数
    /// - `file` (`Option<std::fs::File>`)
    pub fn set_recording_file(&self, file: Option<std::fs::File>) {
        *self.recording_file.lock() = file;
    }

    /// Best-effort detection of the remote shell's current working directory
    /// from OSC title (e.g. `user@host:/path` or `file://host/path`) or the
    /// active prompt line in the terminal grid.
    ///
    /// # 返回
    /// - `Option<String>`
    pub fn detect_remote_cwd(&self) -> Option<String> {
        // 1. Check latest OSC terminal title
        let title = self.last_title.lock().trim().to_string();
        if let Some(p) = parse_cwd_from_title(&title) {
            return Some(p);
        }

        // 2. Fallback: scan cursor row and up to 2 rows above in the grid
        let term = self.term.lock();
        let grid = term.grid();
        let cursor_line = grid.cursor.point.line.0;
        let cols = grid.columns();
        for delta in 0..=2i32 {
            let line_idx = cursor_line - delta;
            if line_idx < 0 {
                break;
            }
            let mut row_text = String::with_capacity(cols);
            for col in 0..cols {
                let c = grid[Point::new(Line(line_idx), Column(col))].c;
                row_text.push(c);
            }
            if let Some(p) = parse_cwd_from_prompt(row_text.trim()) {
                return Some(p);
            }
        }
        None
    }

    fn write_bytes(&self, bytes: &[u8]) {
        self.write_raw_bytes(bytes);
        if let Some(ref cb) = self.input_callback {
            cb(bytes);
        }
    }

    fn copy_selection(&self) -> bool {
        let selected = {
            let term = self.term.lock();
            term.selection_to_string()
        };
        if let Some(text) = selected {
            if !text.is_empty() {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(text);
                    return true;
                }
            }
        }
        false
    }

    fn paste_clipboard(&self) {
        let Ok(mut cb) = arboard::Clipboard::new() else {
            return;
        };
        let Ok(text) = cb.get_text() else {
            return;
        };
        if text.is_empty() {
            return;
        }
        let bracketed = self.term.lock().mode().contains(TermMode::BRACKETED_PASTE);
        if bracketed {
            let mut payload = Vec::with_capacity(text.len() + 12);
            payload.extend_from_slice(b"\x1b[200~");
            payload.extend_from_slice(text.as_bytes());
            payload.extend_from_slice(b"\x1b[201~");
            self.write_bytes(&payload);
        } else {
            self.write_bytes(text.as_bytes());
        }
    }

    fn pixel_to_grid_point(&self, pos: gpui::Point<Pixels>) -> (Point, Side) {
        let geom = self.geometry.lock();
        let rel_x: f32 = (pos.x - geom.bounds.origin.x - self.options.padding.left).into();
        let rel_y: f32 = (pos.y - geom.bounds.origin.y - self.options.padding.top).into();
        let cw: f32 = geom.cell_width.into();
        let ch: f32 = geom.cell_height.into();
        let cw = cw.max(1.0);
        let ch = ch.max(1.0);

        let term = self.term.lock();
        let cols = term.columns();
        let rows = term.screen_lines();
        let display_offset = term.grid().display_offset() as i32;

        let col_f = (rel_x / cw).max(0.0);
        let col = (col_f as usize).min(cols.saturating_sub(1));
        let side = if col_f.fract() < 0.5 {
            Side::Left
        } else {
            Side::Right
        };
        let row = ((rel_y / ch).max(0.0) as usize).min(rows.saturating_sub(1));
        let line = Line(row as i32 - display_offset);
        (Point::new(line, Column(col)), side)
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let mods = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();

        // Let the workspace handle the global quick search shortcut.
        if (mods.control || mods.platform)
            && !mods.shift
            && key.eq_ignore_ascii_case("k")
        {
            return;
        }

        // Copy: Ctrl+Shift+C, or Ctrl+C when text is selected
        if mods.control && key.eq_ignore_ascii_case("c") {
            let has_selection = self
                .term
                .lock()
                .selection_to_string()
                .map(|s| !s.is_empty())
                .unwrap_or(false);
            if mods.shift || has_selection {
                if self.copy_selection() {
                    self.term.lock().selection = None;
                    cx.notify();
                }
                return;
            }
        }

        // Paste: Ctrl+Shift+V or Ctrl+V
        if mods.control && key.eq_ignore_ascii_case("v") {
            self.paste_clipboard();
            self.term.lock().scroll_display(Scroll::Bottom);
            cx.notify();
            return;
        }

        // Font zoom: Ctrl+= / Ctrl+- / Ctrl+0
        if mods.control && !mods.alt {
            if key == "=" || key == "+" {
                self.set_font_size(self.options.font_size + 1.0, cx);
                return;
            }
            if key == "-" {
                self.set_font_size(self.options.font_size - 1.0, cx);
                return;
            }
            if key == "0" {
                self.set_font_size(14.0, cx);
                return;
            }
        }

        // PageUp / PageDown with Shift scrolls history
        if mods.shift && key == "pageup" {
            self.term.lock().scroll_display(Scroll::PageUp);
            cx.notify();
            return;
        }
        if mods.shift && key == "pagedown" {
            self.term.lock().scroll_display(Scroll::PageDown);
            cx.notify();
            return;
        }

        let is_special_or_mod = mods.control
            || mods.alt
            || mods.platform
            || matches!(
                key,
                "enter"
                    | "backspace"
                    | "tab"
                    | "escape"
                    | "up"
                    | "down"
                    | "left"
                    | "right"
                    | "home"
                    | "end"
                    | "insert"
                    | "delete"
                    | "pageup"
                    | "pagedown"
                    | "f1"
                    | "f2"
                    | "f3"
                    | "f4"
                    | "f5"
                    | "f6"
                    | "f7"
                    | "f8"
                    | "f9"
                    | "f10"
                    | "f11"
                    | "f12"
            );

        if is_special_or_mod {
            let mode = {
                let mut term = self.term.lock();
                if term.grid().display_offset() > 0 {
                    term.scroll_display(Scroll::Bottom);
                }
                term.selection = None;
                *term.mode()
            };
            let capslock_on = window.capslock().on;
            if let Some(bytes) =
                keystroke_to_bytes_with_capslock(&event.keystroke, mode, capslock_on)
            {
                self.write_bytes(&bytes);
                cx.stop_propagation();
                cx.notify();
            }
        }
        // Normal printable keys and IME input are intentionally left unhandled here so GPUI's
        // Windows WM_CHAR / WM_IME_COMPOSITION pipeline delivers them via EntityInputHandler.
    }

    fn on_left_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        let (pt, side) = self.pixel_to_grid_point(event.position);
        let sel_type = match event.click_count {
            2 => SelectionType::Semantic,
            3 => SelectionType::Lines,
            _ => SelectionType::Simple,
        };
        let mut term = self.term.lock();
        term.selection = Some(Selection::new(sel_type, pt, side));
        self.selecting = true;
        cx.notify();
    }

    fn on_right_mouse_down(
        &mut self,
        _event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        if self.copy_selection() {
            self.term.lock().selection = None;
        } else {
            self.paste_clipboard();
        }
        cx.notify();
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selecting {
            return;
        }
        let (pt, side) = self.pixel_to_grid_point(event.position);
        let mut term = self.term.lock();
        if let Some(ref mut sel) = term.selection {
            sel.update(pt, side);
        }
        cx.notify();
    }

    fn on_left_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selecting {
            return;
        }
        self.selecting = false;
        let mut term = self.term.lock();
        match term.selection_to_string() {
            Some(selected) if !selected.is_empty() => {
                if self.options.copy_on_select {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(selected);
                    }
                }
            }
            _ => {
                term.selection = None;
            }
        }
        cx.notify();
    }

    fn on_scroll_wheel(
        &mut self,
        event: &ScrollEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cell_h = self.geometry.lock().cell_height;
        let delta_y: f32 = event.delta.pixel_delta(cell_h).y.into();
        let ch: f32 = cell_h.into();
        let lines = if delta_y.abs() < 0.01 {
            0
        } else {
            let step = (delta_y / ch.max(1.0)).round() as i32;
            if step == 0 {
                if delta_y > 0.0 { 3 } else { -3 }
            } else {
                step * 3
            }
        };
        if lines != 0 {
            self.term.lock().scroll_display(Scroll::Delta(lines));
            cx.notify();
        }
    }
}

impl EntityInputHandler for NativeTerminalView {
    fn text_for_range(
        &mut self,
        range_utf16: std::ops::Range<usize>,
        adjusted_range: &mut Option<std::ops::Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let marked = self.ime_marked.as_deref().unwrap_or("");
        let u16_len = marked.encode_utf16().count();
        let s = range_utf16.start.min(u16_len);
        let e = range_utf16.end.min(u16_len);
        adjusted_range.replace(s..e);
        Some(marked.to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let u16_len = self
            .ime_marked
            .as_deref()
            .map(|s| s.encode_utf16().count())
            .unwrap_or(0);
        Some(UTF16Selection {
            range: u16_len..u16_len,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<std::ops::Range<usize>> {
        self.ime_marked
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| 0..s.encode_utf16().count())
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.ime_marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _range_utf16: Option<std::ops::Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked = None;
        if !text.is_empty() {
            {
                let mut term = self.term.lock();
                if term.grid().display_offset() > 0 {
                    term.scroll_display(Scroll::Bottom);
                }
                term.selection = None;
            }
            self.write_bytes(text.as_bytes());
            cx.notify();
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range_utf16: Option<std::ops::Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<std::ops::Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ime_marked = if new_text.is_empty() {
            None
        } else {
            Some(new_text.to_string())
        };
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: std::ops::Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let geom = self.geometry.lock();
        let cw: f32 = geom.cell_width.into();
        let ch: f32 = geom.cell_height.into();
        let term = self.term.lock();
        let content = term.renderable_content();
        let cursor = content.cursor;
        let cx_pos = element_bounds.left()
            + self.options.padding.left
            + px(cursor.point.column.0 as f32 * cw);
        let cy_pos = element_bounds.top()
            + self.options.padding.top
            + px(cursor.point.line.0.max(0) as f32 * ch);
        Some(Bounds::new(point(cx_pos, cy_pos), size(geom.cell_width, geom.cell_height)))
    }

    fn character_index_for_point(
        &mut self,
        _pt: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(0)
    }
}

impl Render for NativeTerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        while let Ok(title) = self.title_rx.try_recv() {
            if let Some(ref cb) = self.title_callback {
                cb(title, window, cx);
            }
        }

        let term_arc = self.term.clone();
        let geom_arc = self.geometry.clone();
        let resize_cb = self.resize_callback.clone();
        let options = self.options.clone();
        let bg_u32 = options.palette.background.to_u32();
        let focus_handle_ime = self.focus_handle.clone();
        let entity_ime = cx.entity().clone();
        let ime_marked_text = self.ime_marked.clone();
        let cursor_blink = options.cursor_blink;
        let cursor_blink_on = self
            .cursor_blink_visible
            .load(std::sync::atomic::Ordering::Relaxed);
        let resize_at_arc = self.last_resize_at.clone();
        let cursor_focused = self.focus_handle.is_focused(window);
        let cursor_info = {
            let term = term_arc.lock();
            let content = term.renderable_content();
            (
                content.cursor.point.column.0,
                content.cursor.point.line.0,
                content.cursor.shape != CursorShape::Hidden && content.display_offset == 0,
                content.cursor.shape,
            )
        };
        let cursor_geometry = geom_arc.lock();
        let cursor_width = cursor_geometry.cell_width;
        let cursor_left = options.padding.left
            + px(cursor_info.0 as f32 * f32::from(cursor_width));
        let cursor_top = options.padding.top
            + px(cursor_info.1.max(0) as f32 * f32::from(cursor_geometry.cell_height));
        let cursor_height = cursor_geometry.cell_height;
        drop(cursor_geometry);
        let cursor_color = options.palette.cursor.to_u32();
        let cursor_shape = cursor_info.3;

        let mut terminal = div()
            .size_full()
            .bg(rgb(bg_u32))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_left_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_left_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_scroll(cx.listener(Self::on_scroll_wheel))
            .child(
                canvas(
                    move |bounds, _window, _cx| bounds,
                    move |bounds, _, window: &mut Window, cx: &mut App| {
                        window.handle_input(
                            &focus_handle_ime,
                            ElementInputHandler::new(bounds, entity_ime.clone()),
                            cx,
                        );
                        let resolved_font =
                            detect_best_font(options.font_family.as_deref(), window);
                        let fallbacks = font_fallbacks();
                        let font_size = px(options.font_size);

                        let base_font = Font {
                            family: resolved_font.clone(),
                            features: FontFeatures::default(),
                            fallbacks: fallbacks.clone(),
                            weight: FontWeight::NORMAL,
                            style: FontStyle::Normal,
                        };
                        let measure_run = TextRun {
                            len: 1,
                            font: base_font.clone(),
                            color: gpui::white(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        let shaped_m = window.text_system().shape_line(
                            SharedString::from("M"),
                            font_size,
                            &[measure_run],
                            None,
                        );
                        let cell_w_f32: f32 = shaped_m.width.into();
                        let cell_w = px(cell_w_f32.max(options.font_size * 0.55));
                        let cell_h = px((options.font_size * options.line_height_multiplier).max(12.0));

                        {
                            let mut geom = geom_arc.lock();
                            geom.bounds = bounds;
                            geom.cell_width = cell_w;
                            geom.cell_height = cell_h;
                            geom.resolved_font = resolved_font.clone();
                        }

                        let avail_w: f32 = (bounds.size.width
                            - options.padding.left
                            - options.padding.right)
                            .into();
                        let avail_h: f32 = (bounds.size.height
                            - options.padding.top
                            - options.padding.bottom)
                            .into();
                        let cw_f32: f32 = cell_w.into();
                        let ch_f32: f32 = cell_h.into();
                        let cols = ((avail_w / cw_f32) as usize).max(2);
                        let rows = ((avail_h / ch_f32) as usize).max(2);

                        let mut resized = false;
                        {
                            let mut term = term_arc.lock();
                            if cols != term.columns() || rows != term.screen_lines() {
                                term.resize(TermSize { cols, rows });
                                resized = true;
                            }
                        }
                        if resized {
                            *resize_at_arc.lock() = Some(std::time::Instant::now());
                            if let Some(ref cb) = resize_cb {
                                let cb_clone = cb.clone();
                                std::thread::spawn(move || cb_clone(cols, rows));
                            }
                        }
                        let term = term_arc.lock();

                        let palette = &options.palette;
                        let bg_hsla = rgb_to_hsla(palette.background);
                        let sel_hsla = rgb_to_hsla(palette.selection_bg);

                        // Paint terminal background
                        window.paint_quad(fill(bounds, bg_hsla));

                        let content = term.renderable_content();
                        let display_offset = content.display_offset as i32;
                        let selection_range = content.selection;
                        let cursor = content.cursor;
                        let origin_x = bounds.origin.x + options.padding.left;
                        let origin_y = bounds.origin.y + options.padding.top;

                        // Optional client-side auto-highlighting for uncolored shell prompts & log keywords
                        // (skipped in alternate screen apps like vim/htop/tmux).
                        let auto_hl_rows: Vec<Vec<(usize, u8, bool)>> = if options.auto_highlight
                            && !term.mode().contains(TermMode::ALT_SCREEN)
                        {
                            let mut row_bufs: Vec<Vec<(usize, char, bool)>> =
                                vec![Vec::new(); rows];
                            let hl_content = term.renderable_content();
                            for indexed in hl_content.display_iter {
                                let cell = indexed.cell;
                                if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                                    continue;
                                }
                                let sr = indexed.point.line.0 + display_offset;
                                if sr < 0 || sr >= rows as i32 {
                                    continue;
                                }
                                let is_def = cell.fg == AnsiColor::Named(NamedColor::Foreground)
                                    && cell.bg == AnsiColor::Named(NamedColor::Background);
                                row_bufs[sr as usize].push((indexed.point.column.0, cell.c, is_def));
                            }
                            row_bufs
                                .iter()
                                .map(|buf| compute_row_highlights(buf))
                                .collect()
                        } else {
                            Vec::new()
                        };

                        // Paint cells
                        for indexed in content.display_iter {
                            let pt = indexed.point;
                            let cell = indexed.cell;
                            if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                                continue;
                            }

                            let screen_row = pt.line.0 + display_offset;
                            if screen_row < 0 || screen_row >= rows as i32 {
                                continue;
                            }

                            let col_idx = pt.column.0;
                            let cell_span = if cell.flags.contains(Flags::WIDE_CHAR) {
                                2.0
                            } else {
                                1.0
                            };
                            let x = origin_x + px(col_idx as f32 * cw_f32);
                            let y = origin_y + px(screen_row as f32 * ch_f32);
                            let cell_rect = Bounds::new(
                                point(x, y),
                                size(px(cw_f32 * cell_span), cell_h),
                            );

                            let selected = selection_range
                                .as_ref()
                                .map(|r| {
                                    let p = pt;
                                    if p.line < r.start.line || p.line > r.end.line {
                                        false
                                    } else if r.start.line == r.end.line {
                                        p.column >= r.start.column && p.column <= r.end.column
                                    } else if p.line == r.start.line {
                                        p.column >= r.start.column
                                    } else if p.line == r.end.line {
                                        p.column <= r.end.column
                                    } else {
                                        true
                                    }
                                })
                                .unwrap_or(false);

                            let mut fg = resolve_ansi_color(cell.fg, palette);
                            let mut bg = resolve_ansi_color(cell.bg, palette);
                            let mut auto_bold = false;
                            if !auto_hl_rows.is_empty()
                                && cell.fg == AnsiColor::Named(NamedColor::Foreground)
                                && cell.bg == AnsiColor::Named(NamedColor::Background)
                            {
                                if let Some(row_hl) = auto_hl_rows.get(screen_row as usize) {
                                    if let Some(&(_, ansi_idx, is_bold)) =
                                        row_hl.iter().find(|&&(c, _, _)| c == col_idx)
                                    {
                                        fg = rgb_to_hsla(palette.ansi[ansi_idx as usize]);
                                        auto_bold = is_bold;
                                    }
                                }
                            }
                            if cell.flags.contains(Flags::INVERSE) {
                                std::mem::swap(&mut fg, &mut bg);
                            }

                            let is_block_cursor_cell = display_offset == 0
                                && cursor_focused
                                && (!cursor_blink || cursor_blink_on)
                                && cursor.shape == CursorShape::Block
                                && pt == cursor.point;

                            if is_block_cursor_cell {
                                window.paint_quad(fill(cell_rect, rgb_to_hsla(palette.cursor)));
                            } else if selected {
                                window.paint_quad(fill(cell_rect, sel_hsla));
                            } else if bg != bg_hsla {
                                window.paint_quad(fill(cell_rect, bg));
                            }

                            let ch = cell.c;
                            if ch != ' ' && ch != '\0' {
                                let mut glyph = String::with_capacity(4);
                                glyph.push(ch);
                                if let Some(zerowidth) = cell.zerowidth() {
                                    for zw in zerowidth {
                                        glyph.push(*zw);
                                    }
                                }
                                let run = TextRun {
                                    len: glyph.len(),
                                    font: Font {
                                        family: resolved_font.clone(),
                                        features: FontFeatures::default(),
                                        fallbacks: fallbacks.clone(),
                                        weight: if cell.flags.contains(Flags::BOLD) || auto_bold {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::NORMAL
                                        },
                                        style: if cell.flags.contains(Flags::ITALIC) {
                                            FontStyle::Italic
                                        } else {
                                            FontStyle::Normal
                                        },
                                    },
                                    color: if is_block_cursor_cell {
                                        rgb_to_hsla(palette.cursor_accent)
                                    } else if selected {
                                        selection_text_color(palette.selection_bg)
                                    } else {
                                        fg
                                    },
                                    background_color: None,
                                    underline: None,
                                    strikethrough: None,
                                };
                                let shaped = window.text_system().shape_line(
                                    SharedString::from(glyph),
                                    font_size,
                                    &[run],
                                    None,
                                );
                                let _ = shaped.paint(
                                    point(x, y),
                                    cell_h,
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );
                            }
                        }

                        // The cursor is rendered as an animated GPUI layer above the canvas.
                        if display_offset == 0 {
                            let cur_row = cursor.point.line.0;
                            if cur_row >= 0 && cur_row < rows as i32 {
                                let cx_pos = origin_x + px(cursor.point.column.0 as f32 * cw_f32);
                                let cy_pos = origin_y + px(cur_row as f32 * ch_f32);
                                if let Some(ref preedit) = ime_marked_text {
                                    if !preedit.is_empty() {
                                        let run = TextRun {
                                            len: preedit.len(),
                                            font: base_font.clone(),
                                            color: rgb_to_hsla(palette.foreground),
                                            background_color: Some(rgb_to_hsla(palette.selection_bg)),
                                            underline: Some(gpui::UnderlineStyle {
                                                thickness: px(1.5),
                                                color: Some(rgb_to_hsla(palette.cursor)),
                                                wavy: false,
                                            }),
                                            strikethrough: None,
                                        };
                                        let shaped_ime = window.text_system().shape_line(
                                            SharedString::from(preedit.clone()),
                                            font_size,
                                            &[run],
                                            None,
                                        );
                                        let _ = shaped_ime.paint(
                                            point(cx_pos, cy_pos),
                                            cell_h,
                                            TextAlign::Left,
                                            None,
                                            window,
                                            cx,
                                        );
                                    }
                                }
                            }
                        }
                    },
                )
                .size_full(),
            );

        if cursor_info.2 {
            if !cursor_focused {
                // Unfocused hollow outline cursor
                terminal = terminal.child(
                    div()
                        .absolute()
                        .left(cursor_left)
                        .top(cursor_top)
                        .w(cursor_width)
                        .h(cursor_height)
                        .border_1()
                        .border_color(rgb(cursor_color)),
                );
            } else {
                match cursor_shape {
                    CursorShape::Block => {
                        // Solid block + cursor_accent text is painted directly inside the canvas
                        // so the character under the cursor stays crisp and readable.
                    }
                    CursorShape::HollowBlock => {
                        terminal = terminal.child(
                            div()
                                .absolute()
                                .left(cursor_left)
                                .top(cursor_top)
                                .w(cursor_width)
                                .h(cursor_height)
                                .border_1()
                                .border_color(rgb(cursor_color)),
                        );
                    }
                    CursorShape::Underline => {
                        let underline = div()
                            .absolute()
                            .left(cursor_left)
                            .top(cursor_top + cursor_height - px(2.0))
                            .w(cursor_width)
                            .h(px(2.0));
                        terminal = terminal.child(underline.with_animation(
                            "terminal-cursor-blink",
                            Animation::new(Duration::from_millis(1000)).repeat(),
                            move |element, delta| {
                                element.bg(if !cursor_blink || delta < 0.5 {
                                    rgb(cursor_color).into()
                                } else {
                                    transparent_black()
                                })
                            },
                        ));
                    }
                    CursorShape::Beam | CursorShape::Hidden => {
                        let caret = div()
                            .absolute()
                            .left(cursor_left)
                            .top(cursor_top)
                            .w(px(2.0))
                            .h(cursor_height);
                        terminal = terminal.child(caret.with_animation(
                            "terminal-cursor-blink",
                            Animation::new(Duration::from_millis(1000)).repeat(),
                            move |element, delta| {
                                element.bg(if !cursor_blink || delta < 0.5 {
                                    rgb(cursor_color).into()
                                } else {
                                    transparent_black()
                                })
                            },
                        ));
                    }
                }
            }
        }

        terminal
    }
}

fn compute_row_highlights(row_chars: &[(usize, char, bool)]) -> Vec<(usize, u8, bool)> {
    let mut out: Vec<(usize, u8, bool)> = Vec::new();
    if row_chars.is_empty() {
        return out;
    }

    // 1. Shell prompt detection at column 0 (only when prompt prefix uses default colors)
    if let Some(&(first_col, first_ch, first_def)) = row_chars.first() {
        if first_col == 0 && first_def {
            if first_ch == '[' {
                // Style A: `[user@host dir]# ` or `[user@host dir]$ ` (OpenCloudOS / CentOS / RHEL / Rocky)
                if let Some(close_pos) = row_chars.iter().position(|&(_, c, _)| c == ']') {
                    if close_pos > 3 && close_pos + 1 < row_chars.len() {
                        let sigil = row_chars[close_pos + 1].1;
                        let after_ok = close_pos + 2 >= row_chars.len()
                            || row_chars[close_pos + 2].1 == ' ';
                        let all_default = row_chars[..=close_pos + 1].iter().all(|x| x.2);
                        if (sigil == '#' || sigil == '$') && after_ok && all_default {
                            if let Some(at_pos) =
                                row_chars[1..close_pos].iter().position(|&(_, c, _)| c == '@')
                            {
                                let at_abs = 1 + at_pos;
                                if let Some(sp_rel) = row_chars[at_abs + 1..close_pos]
                                    .iter()
                                    .position(|&(_, c, _)| c == ' ')
                                {
                                    let sp = at_abs + 1 + sp_rel;
                                    for &(col, _, _) in &row_chars[1..sp] {
                                        out.push((col, 2, true)); // Bold Green: user@host
                                    }
                                    for &(col, _, _) in &row_chars[sp + 1..close_pos] {
                                        out.push((col, 4, true)); // Bold Blue: cwd
                                    }
                                }
                            }
                        }
                    }
                }
            } else if first_ch.is_ascii_alphanumeric() || first_ch == '_' {
                // Style B: `user@host:dir$ ` or `user@host:dir# `
                if let Some(colon_pos) = row_chars.iter().take(64).position(|&(_, c, _)| c == ':') {
                    let has_at = row_chars[..colon_pos].iter().any(|&(_, c, _)| c == '@');
                    let no_space = !row_chars[..colon_pos].iter().any(|&(_, c, _)| c == ' ');
                    if has_at && no_space {
                        if let Some(sig_rel) = row_chars[colon_pos + 1..]
                            .iter()
                            .take(64)
                            .position(|&(_, c, _)| c == '$' || c == '#')
                        {
                            let sig_pos = colon_pos + 1 + sig_rel;
                            let no_space_dir = !row_chars[colon_pos + 1..sig_pos]
                                .iter()
                                .any(|&(_, c, _)| c == ' ');
                            let after_ok = sig_pos + 1 >= row_chars.len()
                                || row_chars[sig_pos + 1].1 == ' ';
                            let all_default = row_chars[..=sig_pos].iter().all(|x| x.2);
                            if no_space_dir && after_ok && all_default {
                                for &(col, _, _) in &row_chars[..colon_pos] {
                                    out.push((col, 2, true)); // Bold Green: user@host
                                }
                                for &(col, _, _) in &row_chars[colon_pos + 1..sig_pos] {
                                    out.push((col, 4, true)); // Bold Blue: cwd
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Log level / status keyword highlighting on uncolored words
    let mut i = 0;
    while i < row_chars.len() {
        let (_, ch, is_def) = row_chars[i];
        if is_def && (ch.is_ascii_alphabetic() || ch == '_') {
            let start = i;
            while i < row_chars.len()
                && row_chars[i].2
                && (row_chars[i].1.is_ascii_alphanumeric() || row_chars[i].1 == '_')
            {
                i += 1;
            }
            let len = i - start;
            if (2..=12).contains(&len) {
                let mut word = String::with_capacity(len);
                for &(_, c, _) in &row_chars[start..i] {
                    word.push(c.to_ascii_uppercase());
                }
                let color_idx = match word.as_str() {
                    "ERROR" | "ERR" | "FATAL" | "FAILED" | "FAIL" | "PANIC" | "CRITICAL"
                    | "DENIED" => Some(1), // Red
                    "WARN" | "WARNING" | "DEPRECATED" => Some(3), // Yellow
                    "OK" | "SUCCESS" | "PASSED" | "CONNECTED" | "ACTIVE" | "READY" => Some(2), // Green
                    "INFO" | "NOTICE" => Some(6), // Cyan
                    _ => None,
                };
                if let Some(ci) = color_idx {
                    for &(col, _, _) in &row_chars[start..i] {
                        if !out.iter().any(|&(c, _, _)| c == col) {
                            out.push((col, ci, false));
                        }
                    }
                }
            }
        } else {
            i += 1;
        }
    }

    out
}

fn selection_text_color(background: RgbColor) -> Hsla {
    let linear = |channel: u8| {
        let value = f32::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(background.0)
        + 0.7152 * linear(background.1)
        + 0.0722 * linear(background.2);
    if luminance > 0.42 {
        rgb(0x111827).into()
    } else {
        rgb(0xf8fafc).into()
    }
}

fn parse_cwd_from_title(title: &str) -> Option<String> {
    let t = title.trim();
    if t.is_empty() {
        return None;
    }
    // OSC 7 style: file://hostname/path/to/dir
    if let Some(rest) = t.strip_prefix("file://") {
        if let Some(idx) = rest.find('/') {
            let p = rest[idx..].trim();
            if !p.is_empty() {
                return Some(p.to_string());
            }
        }
    }
    // Common Linux/macOS OSC 0/2 title: `user@host:/abs/path` or `user@host:~/sub`
    if let Some((_, rhs)) = t.rsplit_once(':') {
        let p = rhs.trim();
        if p.starts_with('/') || p == "~" || p.starts_with("~/") {
            return Some(p.to_string());
        }
    }
    if t.starts_with('/') || t == "~" || t.starts_with("~/") {
        return Some(t.to_string());
    }
    None
}

fn parse_cwd_from_prompt(line: &str) -> Option<String> {
    let s = line.trim();
    if s.is_empty() {
        return None;
    }
    // Pattern 1: `[user@host /abs/path]#` or `[user@host ~]$`
    if let Some(start) = s.find('[') {
        if let Some(end_rel) = s[start + 1..].find(']') {
            let inside = s[start + 1..start + 1 + end_rel].trim();
            if let Some(last_tok) = inside.split_whitespace().last() {
                if last_tok.starts_with('/') || last_tok == "~" || last_tok.starts_with("~/") {
                    return Some(last_tok.to_string());
                }
            }
        }
    }
    // Pattern 2: `user@host:/abs/path$` or `user@host:~/sub#`
    let prompt_prefix = s
        .split_once("$ ")
        .or_else(|| s.split_once("# "))
        .or_else(|| s.split_once("% "))
        .map(|(p, _)| p)
        .unwrap_or_else(|| s.trim_end_matches(['$', '#', '%', '>']).trim());
    if let Some((_, rhs)) = prompt_prefix.rsplit_once(':') {
        let p = rhs.trim();
        if p.starts_with('/') || p == "~" || p.starts_with("~/") {
            return Some(p.to_string());
        }
    }
    None
}
