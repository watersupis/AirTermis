//! 独立 SFTP 桌面应用启动入口（供 `apps/hypershell-sftp` 调用，复用 `crates/ui` 内同一套 SFTP 引擎）。

use crate::workspace::{HyperShellWorkspace, LaunchMode};
use gpui::{
    AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use hypershell_ui_kit::EmbeddedAssets;

/// Launch configuration for the standalone HyperShell SFTP desktop application.
#[derive(Debug, Clone, Default)]
pub struct StandaloneSftpConfig {
    /// Optional SSH host name or ID to auto-open on launch.
    pub initial_host: Option<String>,
    /// Window title (defaults to `"HyperShell SFTP"`).
    pub window_title: Option<String>,
}

/// Launch HyperShell SFTP as an independent desktop application.
pub fn run_standalone_sftp_app(config: StandaloneSftpConfig) {
    let window_title = config
        .window_title
        .unwrap_or_else(|| "HyperShell SFTP".to_string());
    let launch_mode = LaunchMode::SftpOnly {
        host: config.initial_host,
    };

    gpui_platform::application()
        .with_assets(EmbeddedAssets)
        .run(move |cx| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_decorations: Some(WindowDecorations::Client),
                titlebar: Some(TitlebarOptions {
                    title: Some(window_title.clone().into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };

            let mode = launch_mode.clone();
            let title_for_win = window_title.clone();
            cx.open_window(options, move |window, cx| {
                window.set_window_title(&title_for_win);
                cx.new(|cx| HyperShellWorkspace::new_with_mode(mode, window, cx))
            })
            .detach();
        });
}
