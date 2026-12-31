//! 内置 MCP 服务插件清单声明（零运行时耦合，仅依赖 `airtermis-plugin-api`）。

use airtermis_plugin_api::{AirTermisPlugin, PluginDescriptor};

pub struct McpPlugin;

impl AirTermisPlugin for McpPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor =
            serde_json::from_str(include_str!("../plugin.json")).expect("valid mcp plugin.json");
        desc.builtin = true;
        desc
    }
}
