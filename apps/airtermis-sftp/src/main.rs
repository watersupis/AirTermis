#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! AirTermis 独立 SFTP 文件管理器入口（独立单实例锁，通过 `airtermis-ui` 精简模式启动）。

use clap::Parser;
use airtermis_core::{activate_existing_instance, install_panic_hook};
use airtermis_ui::{StandaloneSftpConfig, run_standalone_sftp_app};

#[derive(Parser, Debug)]
#[command(
    name = "airtermis-sftp",
    version,
    about = "AirTermis Standalone SFTP File Manager"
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
        match activate_existing_instance("Local\\AirTermis.Sftp.SingleInstance", "AirTermis SFTP") {
            Some(guard) => guard,
            None => return,
        };

    run_standalone_sftp_app(StandaloneSftpConfig {
        initial_host: cli.host,
        window_title: Some("AirTermis SFTP".to_string()),
    });
}
