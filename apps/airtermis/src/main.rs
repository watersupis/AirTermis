#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! AirTermis 主桌面应用入口：单实例控制、CLI 参数（`--mcp-only` / `--sftp-only` / 插件打包安装）与 GPUI 窗口启动。

use clap::Parser;
use gpui::{
    AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use airtermis_core::{activate_existing_instance, install_panic_hook};
use airtermis_storage::Storage;
use airtermis_ui::{EmbeddedAssets, LaunchMode, AirTermisWorkspace};

#[derive(Parser, Debug)]
#[command(name = "airtermis", version, about = "AirTermis Native Rust + GPUI Terminal")]
struct Cli {
    /// Run headless MCP server only without opening any GUI window
    #[arg(long)]
    mcp_only: bool,

    /// Override MCP bind host (e.g. 127.0.0.1 or 0.0.0.0)
    #[arg(long)]
    mcp_host: Option<String>,

    /// Override MCP listen port
    #[arg(long)]
    mcp_port: Option<u16>,

    /// Launch directly into standalone SFTP File Manager mode (no default terminal)
    #[arg(long)]
    sftp_only: bool,

    /// Optional SSH host name or ID to auto-open when using --sftp-only
    #[arg(long)]
    host: Option<String>,

    /// Package an external plugin directory into a .hsplugin archive and exit
    #[arg(long)]
    pack_plugin: Option<std::path::PathBuf>,

    /// Optional output path for --pack-plugin
    #[arg(long)]
    out: Option<std::path::PathBuf>,

    /// Install an external plugin from a .hsplugin archive and exit
    #[arg(long)]
    install_plugin: Option<std::path::PathBuf>,

    /// Uninstall a user-installed external plugin by ID and exit
    #[arg(long)]
    uninstall_plugin: Option<String>,
}

fn main() {
    install_panic_hook("crash.log");
    let cli = Cli::parse();

    if let Some(dir) = cli.pack_plugin {
        match airtermis_plugins::package_external_plugin(&dir, cli.out.as_deref()) {
            Ok(out_path) => println!("Packaged plugin: {}", out_path.display()),
            Err(e) => {
                eprintln!("Failed to package plugin: {e:#}");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(pkg) = cli.install_plugin {
        match airtermis_plugins::install_external_plugin(&pkg) {
            Ok(desc) => println!(
                "Installed plugin {} v{} -> {}",
                desc.id,
                desc.version,
                desc.root_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            ),
            Err(e) => {
                eprintln!("Failed to install plugin: {e:#}");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(pid) = cli.uninstall_plugin {
        match airtermis_plugins::uninstall_external_plugin(&pid) {
            Ok(_) => println!("Uninstalled plugin: {pid}"),
            Err(e) => {
                eprintln!("Failed to uninstall plugin: {e:#}");
                std::process::exit(1);
            }
        }
        return;
    }

    if cli.mcp_only {
        let storage = Storage::open_default().expect("Failed to open AirTermis SQLite database");
        let mut settings = storage.load_settings();
        let active_plugins = airtermis_plugins::list_active_plugins(&settings.uninstalled_plugins);
        let mcp_allowed = active_plugins.iter().any(|p| {
            !settings.disabled_plugins.iter().any(|id| id == &p.id)
                && p.capabilities
                    .contains(&airtermis_plugins::PluginCapability::McpServer)
                && p.permissions
                    .contains(&airtermis_plugins::PluginPermission::NetworkListen)
        });
        if !mcp_allowed {
            eprintln!("MCP plugin is disabled or lacks network_listen permission.");
            std::process::exit(1);
        }
        if let Some(host) = cli.mcp_host {
            settings.mcp.host = host;
        }
        if let Some(port) = cli.mcp_port {
            settings.mcp.port = port;
        }
        println!(
            "[AirTermis MCP] Listening on http://{}:{}/mcp (headless --mcp-only mode)",
            settings.mcp.host, settings.mcp.port
        );
        let _ = storage.append_log(
            "INFO",
            "mcp",
            &format!(
                "Started headless --mcp-only server on http://{}:{}/mcp",
                settings.mcp.host, settings.mcp.port
            ),
            None,
        );
        airtermis_mcp::run_mcp_server_on_dedicated_runtime(storage, settings.mcp)
            .expect("MCP server exited with error");
        return;
    }

    let (mutex_name, window_title) = if cli.sftp_only {
        ("Local\\AirTermis.Sftp.SingleInstance", "AirTermis SFTP")
    } else {
        ("Local\\AirTermis.SingleInstance", "AirTermis")
    };
    let _instance_guard = match activate_existing_instance(mutex_name, window_title) {
        Some(guard) => guard,
        None => return,
    };

    let launch_mode = if cli.sftp_only {
        LaunchMode::SftpOnly { host: cli.host }
    } else {
        LaunchMode::Normal
    };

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
                cx.new(|cx| AirTermisWorkspace::new_with_mode(mode, window, cx))
            })
            .detach();
        });
}
