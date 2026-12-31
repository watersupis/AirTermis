//! 内置 SSH 端口转发隧道插件清单声明（零运行时耦合，仅依赖 `airtermis-plugin-api`）。

use airtermis_plugin_api::{AirTermisPlugin, PluginDescriptor};

pub struct TunnelsPlugin;

impl AirTermisPlugin for TunnelsPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor = serde_json::from_str(include_str!("../plugin.json"))
            .expect("valid tunnels plugin.json");
        desc.builtin = true;
        desc
    }
}
