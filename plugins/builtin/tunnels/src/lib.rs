//! 内置 SSH 端口转发隧道插件清单声明（零运行时耦合，仅依赖 `oxtermis-plugin-api`）。

use oxtermis_plugin_api::{OxTermisPlugin, PluginDescriptor};

pub struct TunnelsPlugin;

impl OxTermisPlugin for TunnelsPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor = serde_json::from_str(include_str!("../plugin.json"))
            .expect("valid tunnels plugin.json");
        desc.builtin = true;
        desc
    }
}
