//! 内置 SFTP 文件管理插件清单声明（零运行时耦合，仅依赖 `oxtermis-plugin-api`）。

use oxtermis_plugin_api::{OxTermisPlugin, PluginDescriptor};

pub struct SftpPlugin;

impl OxTermisPlugin for SftpPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor =
            serde_json::from_str(include_str!("../plugin.json")).expect("valid sftp plugin.json");
        desc.builtin = true;
        desc
    }
}
