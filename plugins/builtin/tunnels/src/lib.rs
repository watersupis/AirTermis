//! 内置 SSH 端口转发隧道插件清单与隧道能力重导出。

use oxtermis_plugin_api::{OxTermisPlugin, PluginDescriptor};
pub use oxtermis_ssh::{TunnelHandle, start_local_tunnel};

pub struct TunnelsPlugin;

impl OxTermisPlugin for TunnelsPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor = serde_json::from_str(include_str!("../plugin.json"))
            .expect("valid tunnels plugin.json");
        desc.builtin = true;
        desc
    }
}
