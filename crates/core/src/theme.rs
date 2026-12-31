//! 15 套内置应用主题（11 深色 + 4 浅色）、7 套内置终端 ANSI 调色板及 20 色自定义终端主题解析。

use serde::{Deserialize, Serialize};

/// 内置应用主题标识枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    #[serde(alias = "ox-termis-dark", alias = "hyper-shell-dark")]
    AirTermisDark,
    Mocha,
    Macchiato,
    Frappe,
    Nord,
    Dracula,
    TokyoNight,
    Cherry,
    Ocean,
    Amber,
    Mint,
    #[serde(alias = "ox-termis-light", alias = "hyper-shell-light")]
    AirTermisLight,
    Latte,
    RosePineDawn,
    GruvboxLight,
}

/// 主题明暗变体枚举（浅色 / 深色）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeVariant {
    Dark,
    Light,
}

/// 24 位 sRGB 颜色三元组 `(R, G, B)`。
#[derive(Debug, Clone, Copy)]
pub struct RgbColor(pub u8, pub u8, pub u8);

impl RgbColor {
    /// 从 24 位十六进制 RGB 整数（如 `0x07111f`）构造 `RgbColor`。
    ///
    /// # 参数
    /// - `hex` (`u32`)
    ///
    /// # 返回
    /// - `Self`
    pub const fn hex(hex: u32) -> Self {
        Self(
            ((hex >> 16) & 0xff) as u8,
            ((hex >> 8) & 0xff) as u8,
            (hex & 0xff) as u8,
        )
    }

    /// 将 `RgbColor` 转换为 24 位 `0xRRGGBB` 整数。
    ///
    /// # 返回
    /// - `u32`
    pub const fn to_u32(self) -> u32 {
        ((self.0 as u32) << 16) | ((self.1 as u32) << 8) | (self.2 as u32)
    }
}

/// 终端模拟器完整 16 色 ANSI 调色板与光标/选区配色。
#[derive(Debug, Clone, Copy)]
pub struct TerminalPalette {
    /// 配置/状态字段 `background`（类型 `RgbColor`）。
    pub background: RgbColor,
    /// 配置/状态字段 `foreground`（类型 `RgbColor`）。
    pub foreground: RgbColor,
    /// 配置/状态字段 `cursor`（类型 `RgbColor`）。
    pub cursor: RgbColor,
    /// 配置/状态字段 `cursor_accent`（类型 `RgbColor`）。
    pub cursor_accent: RgbColor,
    /// 配置/状态字段 `selection_bg`（类型 `RgbColor`）。
    pub selection_bg: RgbColor,
    /// 配置/状态字段 `ansi`（类型 `[RgbColor; 16]`）。
    pub ansi: [RgbColor; 16],
}

/// 桌面工作台 UI 完整语义化主题调色板。
#[derive(Debug, Clone, Copy)]
pub struct AppTheme {
    /// 唯一标识符。
    pub id: ThemeId,
    /// 界面显示标签。
    pub label: &'static str,
    /// 主题明暗变体。
    pub variant: ThemeVariant,
    /// 配置/状态字段 `bg_canvas`（类型 `u32`）。
    pub bg_canvas: u32,
    /// 配置/状态字段 `bg_titlebar`（类型 `u32`）。
    pub bg_titlebar: u32,
    /// 配置/状态字段 `bg_sidebar`（类型 `u32`）。
    pub bg_sidebar: u32,
    /// 配置/状态字段 `bg_tab_active`（类型 `u32`）。
    pub bg_tab_active: u32,
    /// 配置/状态字段 `bg_surface`（类型 `u32`）。
    pub bg_surface: u32,
    /// 配置/状态字段 `bg_hover`（类型 `u32`）。
    pub bg_hover: u32,
    /// 配置/状态字段 `bg_active`（类型 `u32`）。
    pub bg_active: u32,
    /// 配置/状态字段 `border`（类型 `u32`）。
    pub border: u32,
    /// 配置/状态字段 `text_primary`（类型 `u32`）。
    pub text_primary: u32,
    /// 配置/状态字段 `text_secondary`（类型 `u32`）。
    pub text_secondary: u32,
    /// 配置/状态字段 `text_muted`（类型 `u32`）。
    pub text_muted: u32,
    /// 配置/状态字段 `accent`（类型 `u32`）。
    pub accent: u32,
    /// 配置/状态字段 `success`（类型 `u32`）。
    pub success: u32,
    /// 配置/状态字段 `warning`（类型 `u32`）。
    pub warning: u32,
    /// 配置/状态字段 `danger`（类型 `u32`）。
    pub danger: u32,
    /// 配置/状态字段 `terminal`（类型 `TerminalPalette`）。
    pub terminal: TerminalPalette,
}

const DARK_ANSI: [RgbColor; 16] = [
    RgbColor::hex(0x0f172a),
    RgbColor::hex(0xf87171),
    RgbColor::hex(0x34d399),
    RgbColor::hex(0xfbbf24),
    RgbColor::hex(0x60a5fa),
    RgbColor::hex(0xc084fc),
    RgbColor::hex(0x22d3ee),
    RgbColor::hex(0xe2e8f0),
    RgbColor::hex(0x475569),
    RgbColor::hex(0xfca5a5),
    RgbColor::hex(0x6ee7b7),
    RgbColor::hex(0xfde047),
    RgbColor::hex(0x93c5fd),
    RgbColor::hex(0xd8b4fe),
    RgbColor::hex(0x67e8f9),
    RgbColor::hex(0xf8fafc),
];

const DEFAULT_DARK_TERMINAL: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0x07111f),
    foreground: RgbColor::hex(0xe2e8f0),
    cursor: RgbColor::hex(0x38bdf8),
    cursor_accent: RgbColor::hex(0x07111f),
    selection_bg: RgbColor::hex(0x1e3a5f),
    ansi: DARK_ANSI,
};

const fn dark_theme(
    id: ThemeId,
    label: &'static str,
    canvas: u32,
    sidebar: u32,
    surface: u32,
    hover: u32,
    border: u32,
    text_primary: u32,
    text_secondary: u32,
    text_muted: u32,
    accent: u32,
) -> AppTheme {
    AppTheme {
        id,
        label,
        variant: ThemeVariant::Dark,
        bg_canvas: canvas,
        bg_titlebar: sidebar,
        bg_sidebar: sidebar,
        bg_tab_active: canvas,
        bg_surface: surface,
        bg_hover: hover,
        bg_active: hover,
        border,
        text_primary,
        text_secondary,
        text_muted,
        accent,
        success: 0x34d399,
        warning: 0xfbbf24,
        danger: 0xf87171,
        terminal: TerminalPalette {
            background: RgbColor::hex(canvas),
            foreground: RgbColor::hex(text_primary),
            cursor: RgbColor::hex(accent),
            cursor_accent: RgbColor::hex(canvas),
            selection_bg: RgbColor::hex(hover),
            ansi: DARK_ANSI,
        },
    }
}

pub const THEMES: &[AppTheme] = &[
    // 11 Dark Themes (1:1 with Electron appThemes.ts)
    dark_theme(ThemeId::AirTermisDark, "AirTermis Dark", 0x07111f, 0x0b1020, 0x0e1b2e, 0x1e293b, 0x1e293b, 0xe2e8f0, 0x94a3b8, 0x64748b, 0x38bdf8),
    dark_theme(ThemeId::Mocha, "Mocha", 0x1e1e2e, 0x181825, 0x25253a, 0x313244, 0x313244, 0xcdd6f4, 0xa6adc8, 0x7f849c, 0xcba6f7),
    dark_theme(ThemeId::Macchiato, "Macchiato", 0x24273a, 0x1e2030, 0x2d3149, 0x363a4f, 0x363a4f, 0xcad3f5, 0xa5adcb, 0x8087a2, 0x8aadf4),
    dark_theme(ThemeId::Frappe, "Frappé", 0x303446, 0x292c3c, 0x3a3e52, 0x414559, 0x414559, 0xc6d0f5, 0xa5adce, 0x838ba7, 0x8caaee),
    dark_theme(ThemeId::Nord, "Nord", 0x2e3440, 0x272c36, 0x3b4252, 0x434c5e, 0x434c5e, 0xeceff4, 0xd8dee9, 0x81a1c1, 0x88c0d0),
    dark_theme(ThemeId::Dracula, "Dracula", 0x282a36, 0x21222c, 0x383a59, 0x44475a, 0x44475a, 0xf8f8f2, 0xbd93f9, 0x6272a4, 0xbd93f9),
    dark_theme(ThemeId::TokyoNight, "Tokyo Night", 0x1a1b26, 0x16161e, 0x24283b, 0x2f3549, 0x292e42, 0xc0caf5, 0x9aa5ce, 0x565f89, 0x7aa2f7),
    dark_theme(ThemeId::Cherry, "Cherry", 0x18141a, 0x130f15, 0x2a202e, 0x35283a, 0x35283a, 0xf5e8f2, 0xc9b0c5, 0x8c7388, 0xf472b6),
    dark_theme(ThemeId::Ocean, "Ocean", 0x0d1b2a, 0x09131e, 0x1b263b, 0x24344d, 0x24344d, 0xe0f2fe, 0x94b8d0, 0x60829c, 0x22d3ee),
    dark_theme(ThemeId::Amber, "Amber", 0x1a1710, 0x13110c, 0x2a2419, 0x383021, 0x383021, 0xfef3c7, 0xd6c298, 0x968564, 0xf59e0b),
    dark_theme(ThemeId::Mint, "Mint", 0x0f1a16, 0x0b1310, 0x1a2e27, 0x233d34, 0x233d34, 0xd1fae5, 0x93c5b1, 0x5e8c7a, 0x34d399),
    // 4 Light Themes (1:1 with Electron appThemes.ts)
    AppTheme {
        id: ThemeId::AirTermisLight,
        label: "AirTermis Light",
        variant: ThemeVariant::Light,
        bg_canvas: 0xe3e8f0,
        bg_titlebar: 0xe3e8f0,
        bg_sidebar: 0xe3e8f0,
        bg_tab_active: 0xedf0f5,
        bg_surface: 0xedf0f5,
        bg_hover: 0xdbe1ea,
        bg_active: 0xd0d9e6,
        border: 0xcbd4e1,
        text_primary: 0x1a2332,
        text_secondary: 0x3e4f63,
        text_muted: 0x6b7b8f,
        accent: 0x0284c7,
        success: 0x059669,
        warning: 0xd97706,
        danger: 0xdc2626,
        terminal: DEFAULT_DARK_TERMINAL,
    },
    AppTheme {
        id: ThemeId::Latte,
        label: "Latte",
        variant: ThemeVariant::Light,
        bg_canvas: 0xeff1f5,
        bg_titlebar: 0xe6e9ef,
        bg_sidebar: 0xe6e9ef,
        bg_tab_active: 0xffffff,
        bg_surface: 0xf8f9fc,
        bg_hover: 0xdce0e8,
        bg_active: 0xd2d8e5,
        border: 0xccd0da,
        text_primary: 0x4c4f69,
        text_secondary: 0x5c5f77,
        text_muted: 0x7c7f93,
        accent: 0x1e66f5,
        success: 0x40a02b,
        warning: 0xdf8e1d,
        danger: 0xd20f39,
        terminal: DEFAULT_DARK_TERMINAL,
    },
    AppTheme {
        id: ThemeId::RosePineDawn,
        label: "Rosé Pine Dawn",
        variant: ThemeVariant::Light,
        bg_canvas: 0xfaf4ed,
        bg_titlebar: 0xf2e9e1,
        bg_sidebar: 0xf2e9e1,
        bg_tab_active: 0xfffaf3,
        bg_surface: 0xfffaf3,
        bg_hover: 0xece3da,
        bg_active: 0xe6dcd2,
        border: 0xdfdad9,
        text_primary: 0x575279,
        text_secondary: 0x797593,
        text_muted: 0x9893a5,
        accent: 0xb4637a,
        success: 0x286983,
        warning: 0xea9d34,
        danger: 0xb4637a,
        terminal: DEFAULT_DARK_TERMINAL,
    },
    AppTheme {
        id: ThemeId::GruvboxLight,
        label: "Gruvbox Light",
        variant: ThemeVariant::Light,
        bg_canvas: 0xfbf1c7,
        bg_titlebar: 0xf2e5bc,
        bg_sidebar: 0xf2e5bc,
        bg_tab_active: 0xf9f5d7,
        bg_surface: 0xf9f5d7,
        bg_hover: 0xebdbb2,
        bg_active: 0xe5d4a6,
        border: 0xd5c4a1,
        text_primary: 0x3c3836,
        text_secondary: 0x504945,
        text_muted: 0x7c6f64,
        accent: 0xb57614,
        success: 0x79740e,
        warning: 0xb57614,
        danger: 0x9d0006,
        terminal: DEFAULT_DARK_TERMINAL,
    },
];

/// 返回全部 15 套内置应用主题（11 套深色 + 4 套浅色）。
///
/// # 返回
/// - `&'static [AppTheme]`
pub fn all_themes() -> &'static [AppTheme] {
    THEMES
}

/// 按 `ThemeId` 查找对应的内置 `AppTheme` 配置。
///
/// # 参数
/// - `id` (`ThemeId`)
///
/// # 返回
/// - `&'static AppTheme`
pub fn theme_by_id(id: ThemeId) -> &'static AppTheme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

/// 内置预设终端配色方案定义。
#[derive(Debug, Clone, Copy)]
pub struct BuiltinTerminalTheme {
    /// 唯一标识符。
    pub id: &'static str,
    /// 界面显示标签。
    pub label: &'static str,
    /// 终端 16 色与光标配色板。
    pub palette: TerminalPalette,
}

/// 用户自定义终端配色方案定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomTerminalTheme {
    /// 唯一标识符。
    pub id: String,
    /// 展示名称或别名。
    pub name: String,
    /// 配置/状态字段 `background`（类型 `String`）。
    pub background: String,
    /// 配置/状态字段 `foreground`（类型 `String`）。
    pub foreground: String,
    /// 配置/状态字段 `cursor`（类型 `String`）。
    pub cursor: String,
    /// 配置/状态字段 `cursor_accent`（类型 `String`）。
    #[serde(default)]
    pub cursor_accent: String,
    /// 配置/状态字段 `selection_bg`（类型 `String`）。
    pub selection_bg: String,
    /// 配置/状态字段 `black`（类型 `String`）。
    #[serde(default)]
    pub black: String,
    /// 配置/状态字段 `red`（类型 `String`）。
    pub red: String,
    /// 配置/状态字段 `green`（类型 `String`）。
    pub green: String,
    /// 配置/状态字段 `yellow`（类型 `String`）。
    pub yellow: String,
    /// 配置/状态字段 `blue`（类型 `String`）。
    pub blue: String,
    /// 配置/状态字段 `magenta`（类型 `String`）。
    pub magenta: String,
    /// 配置/状态字段 `cyan`（类型 `String`）。
    pub cyan: String,
    /// 配置/状态字段 `white`（类型 `String`）。
    #[serde(default)]
    pub white: String,
    /// 配置/状态字段 `bright_black`（类型 `String`）。
    #[serde(default)]
    pub bright_black: String,
    /// 配置/状态字段 `bright_red`（类型 `String`）。
    #[serde(default)]
    pub bright_red: String,
    /// 配置/状态字段 `bright_green`（类型 `String`）。
    #[serde(default)]
    pub bright_green: String,
    /// 配置/状态字段 `bright_yellow`（类型 `String`）。
    #[serde(default)]
    pub bright_yellow: String,
    /// 配置/状态字段 `bright_blue`（类型 `String`）。
    #[serde(default)]
    pub bright_blue: String,
    /// 配置/状态字段 `bright_magenta`（类型 `String`）。
    #[serde(default)]
    pub bright_magenta: String,
    /// 配置/状态字段 `bright_cyan`（类型 `String`）。
    #[serde(default)]
    pub bright_cyan: String,
    /// 配置/状态字段 `bright_white`（类型 `String`）。
    #[serde(default)]
    pub bright_white: String,
}

fn parse_rgb_hex(s: &str, fallback: u32) -> RgbColor {
    let clean = s.trim().trim_start_matches('#');
    if clean.is_empty() {
        return RgbColor::hex(fallback);
    }
    let val = u32::from_str_radix(clean, 16).unwrap_or(fallback);
    RgbColor::hex(val)
}

impl CustomTerminalTheme {
    /// 将用户自定义的 20 色终端主题配置解析为运行时 `TerminalPalette`。
    ///
    /// # 返回
    /// - `TerminalPalette`
    pub fn to_palette(&self) -> TerminalPalette {
        let bg = parse_rgb_hex(&self.background, 0x07111f);
        let fg = parse_rgb_hex(&self.foreground, 0xe2e8f0);
        let cursor = parse_rgb_hex(&self.cursor, 0x38bdf8);
        let cursor_accent = parse_rgb_hex(&self.cursor_accent, bg.to_u32());
        let sel = parse_rgb_hex(&self.selection_bg, 0x1e3a5f);
        let black = parse_rgb_hex(&self.black, bg.to_u32());
        let red = parse_rgb_hex(&self.red, 0xf87171);
        let green = parse_rgb_hex(&self.green, 0x34d399);
        let yellow = parse_rgb_hex(&self.yellow, 0xfbbf24);
        let blue = parse_rgb_hex(&self.blue, 0x60a5fa);
        let magenta = parse_rgb_hex(&self.magenta, 0xc084fc);
        let cyan = parse_rgb_hex(&self.cyan, 0x22d3ee);
        let white = parse_rgb_hex(&self.white, fg.to_u32());
        let b_black = parse_rgb_hex(&self.bright_black, 0x475569);
        let b_red = parse_rgb_hex(&self.bright_red, red.to_u32());
        let b_green = parse_rgb_hex(&self.bright_green, green.to_u32());
        let b_yellow = parse_rgb_hex(&self.bright_yellow, yellow.to_u32());
        let b_blue = parse_rgb_hex(&self.bright_blue, blue.to_u32());
        let b_magenta = parse_rgb_hex(&self.bright_magenta, magenta.to_u32());
        let b_cyan = parse_rgb_hex(&self.bright_cyan, cyan.to_u32());
        let b_white = parse_rgb_hex(&self.bright_white, 0xf8fafc);
        TerminalPalette {
            background: bg,
            foreground: fg,
            cursor,
            cursor_accent,
            selection_bg: sel,
            ansi: [
                black, red, green, yellow, blue, magenta, cyan, white,
                b_black, b_red, b_green, b_yellow, b_blue, b_magenta, b_cyan, b_white,
            ],
        }
    }
}

const DRACULA_PALETTE: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0x282a36),
    foreground: RgbColor::hex(0xf8f8f2),
    cursor: RgbColor::hex(0xff79c6),
    cursor_accent: RgbColor::hex(0x282a36),
    selection_bg: RgbColor::hex(0x44475a),
    ansi: [
        RgbColor::hex(0x21222c), RgbColor::hex(0xff5555), RgbColor::hex(0x50fa7b), RgbColor::hex(0xf1fa8c),
        RgbColor::hex(0xbd93f9), RgbColor::hex(0xff79c6), RgbColor::hex(0x8be9fd), RgbColor::hex(0xf8f8f2),
        RgbColor::hex(0x6272a4), RgbColor::hex(0xff6e6e), RgbColor::hex(0x69ff94), RgbColor::hex(0xffffa5),
        RgbColor::hex(0xd6acff), RgbColor::hex(0xff92df), RgbColor::hex(0xa4ffff), RgbColor::hex(0xffffff),
    ],
};

const MONOKAI_PALETTE: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0x272822),
    foreground: RgbColor::hex(0xf8f8f2),
    cursor: RgbColor::hex(0xf8f8f0),
    cursor_accent: RgbColor::hex(0x272822),
    selection_bg: RgbColor::hex(0x49483e),
    ansi: [
        RgbColor::hex(0x272822), RgbColor::hex(0xf92672), RgbColor::hex(0xa6e22e), RgbColor::hex(0xf4bf75),
        RgbColor::hex(0x66d9ef), RgbColor::hex(0xae81ff), RgbColor::hex(0xa1efe4), RgbColor::hex(0xf8f8f2),
        RgbColor::hex(0x75715e), RgbColor::hex(0xf92672), RgbColor::hex(0xa6e22e), RgbColor::hex(0xe6db74),
        RgbColor::hex(0x66d9ef), RgbColor::hex(0xae81ff), RgbColor::hex(0xa1efe4), RgbColor::hex(0xf9f8f5),
    ],
};

const SOLARIZED_DARK_PALETTE: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0x002b36),
    foreground: RgbColor::hex(0x839496),
    cursor: RgbColor::hex(0x93a1a1),
    cursor_accent: RgbColor::hex(0x002b36),
    selection_bg: RgbColor::hex(0x073642),
    ansi: [
        RgbColor::hex(0x073642), RgbColor::hex(0xdc322f), RgbColor::hex(0x859900), RgbColor::hex(0xb58900),
        RgbColor::hex(0x268bd2), RgbColor::hex(0xd33682), RgbColor::hex(0x2aa198), RgbColor::hex(0xeee8d5),
        RgbColor::hex(0x002b36), RgbColor::hex(0xcb4b16), RgbColor::hex(0x586e75), RgbColor::hex(0x657b83),
        RgbColor::hex(0x839496), RgbColor::hex(0x6c71c4), RgbColor::hex(0x93a1a1), RgbColor::hex(0xfdf6e3),
    ],
};

const NORD_PALETTE: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0x2e3440),
    foreground: RgbColor::hex(0xd8dee9),
    cursor: RgbColor::hex(0x88c0d0),
    cursor_accent: RgbColor::hex(0x2e3440),
    selection_bg: RgbColor::hex(0x434c5e),
    ansi: [
        RgbColor::hex(0x3b4252), RgbColor::hex(0xbf616a), RgbColor::hex(0xa3be8c), RgbColor::hex(0xebcb8b),
        RgbColor::hex(0x81a1c1), RgbColor::hex(0xb48ead), RgbColor::hex(0x88c0d0), RgbColor::hex(0xe5e9f0),
        RgbColor::hex(0x4c566a), RgbColor::hex(0xbf616a), RgbColor::hex(0xa3be8c), RgbColor::hex(0xebcb8b),
        RgbColor::hex(0x81a1c1), RgbColor::hex(0xb48ead), RgbColor::hex(0x8fbcbb), RgbColor::hex(0xeceff4),
    ],
};

const TOKYO_NIGHT_PALETTE: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0x1a1b26),
    foreground: RgbColor::hex(0xc0caf5),
    cursor: RgbColor::hex(0x7aa2f7),
    cursor_accent: RgbColor::hex(0x1a1b26),
    selection_bg: RgbColor::hex(0x33467c),
    ansi: [
        RgbColor::hex(0x15161e), RgbColor::hex(0xf7768e), RgbColor::hex(0x9ece6a), RgbColor::hex(0xe0af68),
        RgbColor::hex(0x7aa2f7), RgbColor::hex(0xbb9af7), RgbColor::hex(0x7dcfff), RgbColor::hex(0xa9b1d6),
        RgbColor::hex(0x414868), RgbColor::hex(0xf7768e), RgbColor::hex(0x9ece6a), RgbColor::hex(0xe0af68),
        RgbColor::hex(0x7aa2f7), RgbColor::hex(0xbb9af7), RgbColor::hex(0x7dcfff), RgbColor::hex(0xc0caf5),
    ],
};

const SOLARIZED_LIGHT_PALETTE: TerminalPalette = TerminalPalette {
    background: RgbColor::hex(0xfdf6e3),
    foreground: RgbColor::hex(0x657b83),
    cursor: RgbColor::hex(0x586e75),
    cursor_accent: RgbColor::hex(0xfdf6e3),
    selection_bg: RgbColor::hex(0xeee8d5),
    ansi: [
        RgbColor::hex(0x073642), RgbColor::hex(0xdc322f), RgbColor::hex(0x859900), RgbColor::hex(0xb58900),
        RgbColor::hex(0x268bd2), RgbColor::hex(0xd33682), RgbColor::hex(0x2aa198), RgbColor::hex(0xeee8d5),
        RgbColor::hex(0x002b36), RgbColor::hex(0xcb4b16), RgbColor::hex(0x586e75), RgbColor::hex(0x657b83),
        RgbColor::hex(0x839496), RgbColor::hex(0x6c71c4), RgbColor::hex(0x93a1a1), RgbColor::hex(0xfdf6e3),
    ],
};

const BUILTIN_TERMINAL_THEMES: &[BuiltinTerminalTheme] = &[
    BuiltinTerminalTheme {
        id: "default",
        label: "Default",
        palette: DEFAULT_DARK_TERMINAL,
    },
    BuiltinTerminalTheme {
        id: "dracula",
        label: "Dracula",
        palette: DRACULA_PALETTE,
    },
    BuiltinTerminalTheme {
        id: "monokai",
        label: "Monokai",
        palette: MONOKAI_PALETTE,
    },
    BuiltinTerminalTheme {
        id: "solarized-dark",
        label: "Solarized Dark",
        palette: SOLARIZED_DARK_PALETTE,
    },
    BuiltinTerminalTheme {
        id: "nord",
        label: "Nord",
        palette: NORD_PALETTE,
    },
    BuiltinTerminalTheme {
        id: "tokyo-night",
        label: "Tokyo Night",
        palette: TOKYO_NIGHT_PALETTE,
    },
    BuiltinTerminalTheme {
        id: "solarized-light",
        label: "Solarized Light",
        palette: SOLARIZED_LIGHT_PALETTE,
    },
];

/// 返回全部 7 套内置终端 ANSI 主题（Default / Dracula / Monokai 等）。
///
/// # 返回
/// - `&'static [BuiltinTerminalTheme]`
pub fn builtin_terminal_themes() -> &'static [BuiltinTerminalTheme] {
    BUILTIN_TERMINAL_THEMES
}

/// 按终端主题 ID 解析最终生效的 `TerminalPalette`（优先匹配内置，其次自定义主题）。
///
/// # 参数
/// - `erminal_theme_id` (`&str`)
/// - `custom_themes` (`&[CustomTerminalTheme]`)
///
/// # 返回
/// - `TerminalPalette`
pub fn resolve_terminal_palette(
    terminal_theme_id: &str,
    custom_themes: &[CustomTerminalTheme],
) -> TerminalPalette {
    if let Some(bt) = BUILTIN_TERMINAL_THEMES
        .iter()
        .find(|t| t.id == terminal_theme_id)
    {
        return bt.palette;
    }
    if let Some(ct) = custom_themes.iter().find(|t| t.id == terminal_theme_id) {
        return ct.to_palette();
    }
    DEFAULT_DARK_TERMINAL
}
