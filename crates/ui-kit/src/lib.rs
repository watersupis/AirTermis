//! AirTermis 零终端/零 MCP 依赖的纯 GPUI 基础组件库，供主工作台与独立桌面应用复用。

pub mod code_editor;
pub mod icons;
pub mod scrollbar;
pub mod text_input;
pub mod tooltip;

pub use code_editor::CodeEditor;
pub use icons::{EmbeddedAssets, refresh_icon};
pub use text_input::{TextInput, set_global_input_theme};
pub use tooltip::text_tooltip;
