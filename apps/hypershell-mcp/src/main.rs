//! HyperShell 独立无界面 MCP 服务端入口（零 GPUI 依赖，共享 `~/.hypershell/hypershell.db`）。

use clap::Parser;
use hypershell_storage::Storage;

#[derive(Parser, Debug)]
#[command(
    name = "hypershell-mcp",
    version,
    about = "HyperShell Standalone Headless MCP Server"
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

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let log_path = hypershell_core::config_dir().join("crash-mcp.log");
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

fn main() {
    install_panic_hook();
    let cli = Cli::parse();

    let storage = Storage::open_default().expect("Failed to open HyperShell SQLite database");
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
        "[HyperShell MCP] Listening on http://{}:{}/mcp (standalone mode)",
        settings.mcp.host, settings.mcp.port
    );
    let _ = storage.append_log(
        "INFO",
        "mcp",
        &format!(
            "Started standalone hypershell-mcp server on http://{}:{}/mcp",
            settings.mcp.host, settings.mcp.port
        ),
        None,
    );

    hypershell_ssh::runtime()
        .block_on(hypershell_mcp::run_mcp_server_blocking(storage, settings.mcp))
        .expect("MCP server exited with error");
}
