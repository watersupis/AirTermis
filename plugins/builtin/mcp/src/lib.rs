//! 内置 MCP 服务插件清单与后台 HTTP/JSON-RPC MCP 服务重导出。

pub use oxtermis_mcp::{McpServerHandle, run_mcp_server_blocking, spawn_mcp_server_background};
use oxtermis_plugin_api::{OxTermisPlugin, PluginDescriptor};

pub struct McpPlugin;

impl OxTermisPlugin for McpPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor =
            serde_json::from_str(include_str!("../plugin.json")).expect("valid mcp plugin.json");
        desc.builtin = true;
        desc
    }
}
