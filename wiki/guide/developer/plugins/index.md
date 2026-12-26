# 外置插件开发与打包指南

HyperShell 外置插件以标准 ZIP 归档格式 **`.hsplugin`** 分发，安装在用户目录 `~/.hypershell/plugins/<plugin-id>/`，通过 `plugin.json` 声明权限与 UI 扩展槽位，无需修改主程序代码即可动态接入工作台。

## 1. 快速开始（应用内一键生成模板）

1. 打开 HyperShell 左侧活动栏的「插件管理」。
2. 点击顶部「`+ 新建外置插件模板`」，宿主会在 `~/.hypershell/plugins/org.hypershell.custom-plugin-N/` 生成可立即运行的标准模板。
3. 编辑该目录下的 `plugin.json`，自定义 `name`、`version`、`permissions`、`contributions` 与 `command` / `args`。
4. 刷新插件列表并重启软件，即可在左侧活动栏、主机右键菜单或 SSH 终端浮动工具栏看到新注册的入口。

## 2. 完整 `plugin.json` 示例

```json
{
  "id": "org.example.health-check",
  "name": "主机巡检助手",
  "version": "0.1.0",
  "description": "一键对选中主机执行自定义本地巡检脚本",
  "builtin": false,
  "permissions": ["local_exec", "ui_panel"],
  "capabilities": [],
  "contributions": [
    {
      "id": "health-check.host-menu",
      "slot": "host_context_menu",
      "label": "运行巡检脚本",
      "icon": "activity",
      "tooltip": "在后台运行巡检脚本并展示结果",
      "required_permissions": ["local_exec"]
    },
    {
      "id": "health-check.term-btn",
      "slot": "terminal_toolbar",
      "label": "主机巡检",
      "icon": "activity",
      "required_permissions": ["local_exec"]
    }
  ],
  "command": "pwsh.exe",
  "args": [
    "-NoLogo",
    "-NoProfile",
    "-Command",
    "Write-Output \"Checked host: $env:HYPERSHELL_HOST_NAME ($env:HYPERSHELL_HOST_ID)\""
  ]
}
```

## 3. 打包、安装与卸载

### 方式 A：应用内图形界面
- **打包**：在「插件管理」中点击目标外置目录插件的「打包」，产物自动输出至 `~/.hypershell/packages/<id>-<version>.hsplugin`。
- **多选批量安装 / 更新**：点击顶部「安装 / 更新插件（多选）」，可一次选中多个 `.hsplugin` 或 `.zip` 包；系统中已存在同 ID 插件则自动覆盖更新，不存在则全新安装。
- **卸载**：所有外置插件均支持点击「卸载」移除，并在重启后生效。

### 方式 B：命令行 CLI
```powershell
# 打包插件目录为 .hsplugin
cargo run --bin hypershell -- --pack-plugin path/to/my-plugin --out my-plugin-0.1.0.hsplugin

# 安装或更新 .hsplugin
cargo run --bin hypershell -- --install-plugin my-plugin-0.1.0.hsplugin

# 卸载指定外置插件
cargo run --bin hypershell -- --uninstall-plugin org.example.health-check
```

## 4. 版本递增与工程边界

- **独立版本递增**：每个插件版本号从 `0.1.0` 开始独立演进，每次功能更新递增补丁/次版本号（如 `0.1.0` → `0.1.1`）；若为仓库内 Rust 插件 crate，需同步更新该插件的 `Cargo.toml` 与 `plugin.json`。
- **零耦合边界**：插件之间不得相互依赖，也不得依赖主 UI 私有状态；所有宿主交互必须通过 [`crates/plugin-api`](../plugin-api) 声明的权限与槽位完成。
- **不透传凭据**：外置插件仅接收 `HYPERSHELL_HOST_ID` / `HYPERSHELL_HOST_NAME` 等非敏感标识，严禁读取或外传用户密钥与密码。
