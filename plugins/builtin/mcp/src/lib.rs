//! 内置 MCP 服务插件清单声明（零运行时耦合，仅依赖 `oxtermis-plugin-api`）。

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
