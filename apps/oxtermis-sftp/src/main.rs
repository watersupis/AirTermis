#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! OxTermis 独立 SFTP 文件管理器入口（独立单实例锁，通过 `oxtermis-ui` 精简模式启动）。

use clap::Parser;
use oxtermis_core::{activate_existing_instance, install_panic_hook};
use oxtermis_ui::{StandaloneSftpConfig, run_standalone_sftp_app};

#[derive(Parser, Debug)]
#[command(
    name = "oxtermis-sftp",
    version,
    about = "OxTermis Standalone SFTP File Manager"
)]
struct Cli {
    /// Optional SSH host name or ID to auto-open on launch
    #[arg(long)]
    host: Option<String>,
}

fn main() {
    install_panic_hook("crash-sftp.log");
    let cli = Cli::parse();

    let _instance_guard =
        match activate_existing_instance("Local\\OxTermis.Sftp.SingleInstance", "OxTermis SFTP") {
            Some(guard) => guard,
            None => return,
        };

    run_standalone_sftp_app(StandaloneSftpConfig {
        initial_host: cli.host,
        window_title: Some("OxTermis SFTP".to_string()),
    });
}
