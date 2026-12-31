//! AirTermis 独立无界面 MCP 服务端入口（零 GPUI 依赖，共享 `~/.airtermis/airtermis.db`）。

use clap::Parser;
use airtermis_core::install_panic_hook;
use airtermis_storage::Storage;

#[derive(Parser, Debug)]
#[command(
    name = "airtermis-mcp",
    version,
    about = "AirTermis Standalone Headless MCP Server"
)]
struct Cli {
    /// Override MCP bind host (e.g. 127.0.0.1 or 0.0.0.0)
    #[arg(long)]
    host: Option<String>,

    /// Override MCP listen port
    #[arg(long)]
    port: Option<u16>,

    /// Override MCP bearer auth token
    #[arg(long)]
    token: Option<String>,
}

fn main() {
    install_panic_hook("crash-mcp.log");
    let cli = Cli::parse();

    let storage = Storage::open_default().expect("Failed to open AirTermis SQLite database");
    let mut settings = storage.load_settings();

    if let Some(host) = cli.host {
        settings.mcp.host = host;
    }
    if let Some(port) = cli.port {
        settings.mcp.port = port;
    }
    if let Some(token) = cli.token {
        settings.mcp.token = token;
    }

    println!(
        "[AirTermis MCP] Listening on http://{}:{}/mcp (standalone mode)",
        settings.mcp.host, settings.mcp.port
    );
    let _ = storage.append_log(
        "INFO",
        "mcp",
        &format!(
            "Started standalone airtermis-mcp server on http://{}:{}/mcp",
            settings.mcp.host, settings.mcp.port
        ),
        None,
    );

    airtermis_mcp::run_mcp_server_on_dedicated_runtime(storage, settings.mcp)
        .expect("MCP server exited with error");
}
