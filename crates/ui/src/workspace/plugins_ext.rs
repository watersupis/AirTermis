//! 工作区插件能力/权限门控、声明式插槽调用、插件安装/卸载/打包与广播快捷指令控制。

use super::*;

/// 返回指定插件的前置依赖插件 ID 列表。
pub(crate) fn plugin_dependencies(plugin_id: &str) -> &'static [&'static str] {
    match plugin_id {
        "sftp"
        | "tunnels"
        | "org.airtermis.host-monitor"
        | "org.airtermis.process-manager"
        | "org.airtermis.docker-manager" => &["ssh"],
        _ => &[],
    }
}

/// 返回依赖指定插件的下游插件 ID 列表（用于在停用/卸载前置插件时级联停用）。
pub(crate) fn plugin_dependents(plugin_id: &str) -> &'static [&'static str] {
    match plugin_id {
        "ssh" => &[
            "sftp",
            "tunnels",
            "org.airtermis.host-monitor",
            "org.airtermis.process-manager",
            "org.airtermis.docker-manager",
        ],
        _ => &[],
    }
}

impl AirTermisWorkspace {
    pub(crate) fn is_plugin_enabled(&self, plugin_id: &str) -> bool {
        if self.settings.disabled_plugins.iter().any(|id| id == plugin_id)
            || self.settings.uninstalled_plugins.iter().any(|id| id == plugin_id)
        {
            return false;
        }
        plugin_dependencies(plugin_id)
            .iter()
            .all(|dep| !self.settings.disabled_plugins.iter().any(|id| id == dep)
                && !self.settings.uninstalled_plugins.iter().any(|id| id == dep))
    }

    /// Decoupled capability query: host UI checks declared capabilities, never hardcoded plugin IDs.
    pub(crate) fn has_capability(&self, cap: PluginCapability) -> bool {
        self.plugins
            .iter()
            .any(|p| self.is_plugin_enabled(&p.id) && p.capabilities.contains(&cap))
    }

    /// Permission check for plugin runtime operations.
    pub(crate) fn plugin_has_permission(&self, plugin_id: &str, perm: PluginPermission) -> bool {
        self.plugins
            .iter()
            .find(|p| p.id == plugin_id && self.is_plugin_enabled(&p.id))
            .is_some_and(|p| p.permissions.contains(&perm))
    }

    /// Map a plugin's declarative icon key to a bundled SVG asset.
    pub(crate) fn plugin_icon_asset(key: Option<&str>) -> &'static str {
        match key {
            Some("folder") => ICON_FOLDER,
            Some("server") => ICON_SERVER,
            Some("cpu") => ICON_CPU,
            Some("docker") => ICON_DOCKER,
            Some("network") => ICON_NETWORK,
            Some("activity") => ICON_ACTIVITY,
            Some("logs") => ICON_LOGS,
            Some("terminal") => ICON_TERMINAL,
            Some("broadcast") => ICON_BROADCAST,
            Some("list") => ICON_LIST,
            _ => ICON_PUZZLE,
        }
    }

    /// Unified router for host-scoped plugin slot actions (host context menu & terminal toolbar).
    pub(crate) fn dispatch_host_plugin_contribution(
        &mut self,
        plugin_id: &str,
        contrib_id: &str,
        host_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        match contrib_id {
            "host.process_manager" | "term.process_manager" => {
                if let Some(hid) = host_id {
                    self.ops_state.host_id = Some(hid);
                } else if self.ops_state.host_id.is_none() {
                    self.ops_state.host_id = self
                        .selected_host_id
                        .clone()
                        .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));
                }
                self.ops_state.sub_tab = OpsSubTab::Processes;
                self.open_singleton_tab(SessionKind::Ops, "进程与端口", ICON_CPU, cx);
                self.ops_refresh(cx);
            }
            "host.containers" | "term.containers" => {
                if let Some(hid) = host_id {
                    self.container_state.host_id = Some(hid);
                } else if self.container_state.host_id.is_none() {
                    self.container_state.host_id = self
                        .selected_host_id
                        .clone()
                        .or_else(|| self.ssh_hosts.first().map(|h| h.id.clone()));
                }
                self.open_singleton_tab(SessionKind::Containers, "容器管理", ICON_DOCKER, cx);
                self.containers_refresh(cx);
            }
            "host.tunnels" | "term.tunnels" => {
                self.tunnels = self.storage.list_tunnels().unwrap_or_default();
                self.open_singleton_tab(SessionKind::Tunnels, "SSH 隧道", ICON_NETWORK, cx);
            }
            _ => {
                self.invoke_plugin_contribution(plugin_id, contrib_id, host_id, cx);
            }
        }
    }

    /// Unified router for host-properties slot actions registered by plugins.
    pub(crate) fn dispatch_host_properties_contribution(
        &mut self,
        plugin_id: &str,
        contrib_id: &str,
        host_id: String,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::None;
        match contrib_id {
            "host.open_sftp" => {
                self.open_sftp_tab(Some(host_id), cx);
            }
            _ => {
                self.invoke_plugin_contribution(plugin_id, contrib_id, Some(host_id), cx);
            }
        }
    }

    /// Collect all dynamic UI contributions registered by enabled plugins for a given slot.
    pub(crate) fn slot_contributions(
        &self,
        slot: PluginSlot,
    ) -> Vec<(PluginDescriptor, PluginContribution)> {
        let mut out = Vec::new();
        for p in &self.plugins {
            if !self.is_plugin_enabled(&p.id) || !p.permissions.contains(&PluginPermission::UiPanel)
            {
                continue;
            }
            for c in &p.contributions {
                if c.slot == slot {
                    out.push((p.clone(), c.clone()));
                }
            }
        }
        out
    }

    /// Permission-checked invocation gateway for any plugin slot contribution.
    pub(crate) fn invoke_plugin_contribution(
        &mut self,
        plugin_id: &str,
        contribution_id: &str,
        host_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(plugin) = self
            .plugins
            .iter()
            .find(|p| p.id == plugin_id && self.is_plugin_enabled(&p.id))
            .cloned()
        else {
            self.push_toast(
                ToastLevel::Warning,
                "插件不可用",
                format!("插件 {plugin_id} 当前未启用或已卸载"),
                cx,
            );
            cx.notify();
            return;
        };
        let Some(contrib) = plugin
            .contributions
            .iter()
            .find(|c| c.id == contribution_id)
            .cloned()
        else {
            return;
        };

        let host_name = host_id.as_deref().and_then(|hid| {
            self.ssh_hosts
                .iter()
                .find(|h| h.id == hid)
                .map(|h| h.name.clone())
        });
        let active_tab_title = self.active_tab_id.and_then(|tid| {
            self.tabs
                .iter()
                .find(|t| t.id == tid)
                .map(|t| t.title.to_string())
        });
        let inv_ctx = PluginInvocationContext {
            host_id,
            host_name,
            active_tab_title,
        };

        let storage = self.storage.clone();
        let label = contrib.label.clone();
        self.status_message = format!("正在执行插件扩展: {label}...").into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { run_plugin_contribution(&plugin, Some(&contrib), &inv_ctx) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(out) => {
                        let summary = out.lines().next().unwrap_or("执行完成").to_string();
                        let _ = storage.append_log(
                            "INFO",
                            "plugin",
                            &format!("[{label}] {summary}"),
                            Some(&out),
                        );
                        this.status_message = summary.clone().into();
                        this.push_toast(ToastLevel::Success, label, summary, cx);
                    }
                    Err(e) => {
                        let msg = format!("{e:#}");
                        let _ = storage.append_log(
                            "ERROR",
                            "plugin",
                            &format!("[{label}] {msg}"),
                            None,
                        );
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Error, format!("{label} 失败"), msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Whether the currently focused tab is a terminal tab (SSH or Local).
    pub(crate) fn is_active_tab_host_terminal(&self) -> bool {
        let Some(active_id) = self.active_tab_id else {
            return false;
        };
        self.tabs
            .iter()
            .find(|t| t.id == active_id)
            .is_some_and(|t| matches!(t.body, TabBody::Terminal { .. }))
    }

    pub(crate) fn scroll_handle(&self, key: &str) -> gpui::ScrollHandle {
        let mut map = self.scroll_handles.borrow_mut();
        map.entry(key.to_string()).or_default().clone()
    }

    pub(crate) fn sync_broadcast_router(&self) {
        if let Ok(mut guard) = self.broadcast_router.lock() {
            guard.enabled = self.broadcast_enabled;
            guard.target_tabs = self.broadcast_target_tabs.iter().copied().collect();
        }
    }

    pub(crate) fn request_send_quick_command(
        &mut self,
        snippet_id: Option<String>,
        title: String,
        command: String,
        execute_enter: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.broadcast_enabled && !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法发送指令",
                "请先聚焦在终端页签下，或开启「命令广播」后再发送",
                cx,
            );
            cx.notify();
            return;
        }
        self.modal = ActiveModal::QuickCmdConfirm {
            snippet_id,
            title,
            command,
            execute_enter,
        };
        cx.notify();
    }

    pub(crate) fn toggle_broadcast(&mut self, cx: &mut Context<Self>) {
        if !self.has_capability(PluginCapability::CommandBroadcast) {
            self.broadcast_enabled = false;
            self.sync_broadcast_router();
            self.push_toast(
                ToastLevel::Warning,
                "命令广播不可用",
                "提供命令广播能力的插件当前未启用",
                cx,
            );
            cx.notify();
            return;
        }
        if self.broadcast_enabled {
            self.broadcast_enabled = false;
            self.sync_broadcast_router();
            cx.notify();
            return;
        }
        if !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法开启命令广播",
                "请先聚焦在终端页签下，再开启命令广播",
                cx,
            );
            cx.notify();
            return;
        }
        self.broadcast_enabled = true;
        self.broadcast_target_tabs = self
            .tabs
            .iter()
            .filter(|t| matches!(t.body, TabBody::Terminal { .. }))
            .map(|t| t.id)
            .collect();
        self.sync_broadcast_router();
        cx.notify();
    }

    pub(crate) fn toggle_quick_commands(&mut self, cx: &mut Context<Self>) {
        if matches!(self.right_sidebar, RightSidebarMode::QuickCommands) {
            self.right_sidebar = RightSidebarMode::None;
            cx.notify();
            return;
        }
        if !self.broadcast_enabled && !self.is_active_tab_host_terminal() {
            self.push_toast(
                ToastLevel::Warning,
                "无法打开快捷指令中心",
                "请先聚焦在终端页签下，再打开快捷指令中心",
                cx,
            );
            cx.notify();
            return;
        }
        self.right_sidebar = RightSidebarMode::QuickCommands;
        cx.notify();
    }

    pub(super) fn reconcile_plugin_ui_state(&mut self) {
        if !self.has_capability(PluginCapability::QuickCommands)
            && matches!(self.right_sidebar, RightSidebarMode::QuickCommands)
        {
            self.right_sidebar = RightSidebarMode::None;
        }
        if !self.has_capability(PluginCapability::CommandBroadcast) {
            self.broadcast_enabled = false;
            self.sync_broadcast_router();
        }
        if !self.has_capability(PluginCapability::HostMonitor)
            && matches!(self.right_sidebar, RightSidebarMode::HostMonitor(_))
        {
            self.right_sidebar = RightSidebarMode::None;
        }
        // 停用 MCP 插件时立即释放后台监听端口；重新启用且开关开启时自动拉起
        if !self.has_capability(PluginCapability::McpServer) {
            if let Some(mut handle) = self.mcp_handle.take() {
                handle.stop();
            }
        } else if !self.sftp_only && self.settings.mcp.enabled && self.mcp_handle.is_none() {
            self.mcp_handle = Some(spawn_mcp_server_background(
                self.storage.clone(),
                self.settings.mcp.clone(),
            ));
        }
        // 停用 SSH 或 SSH 隧道插件时立即关闭所有运行中的端口转发隧道
        if !self.is_plugin_enabled("tunnels") && !self.active_tunnels.is_empty() {
            self.active_tunnels.clear();
        }
    }

    pub(crate) fn restart_application(&self) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            let args: Vec<String> = std::env::args().skip(1).collect();
            cmd.args(args);
            let _ = cmd.spawn();
        }
        std::process::exit(0);
    }

    pub(crate) fn toggle_plugin(&mut self, plugin_id: &str, cx: &mut Context<Self>) {
        if let Some(pos) = self
            .settings
            .disabled_plugins
            .iter()
            .position(|id| id == plugin_id)
        {
            // 启用插件：同时自动启用其前置依赖（例如启用 SFTP/隧道时自动启用 SSH）
            self.settings.disabled_plugins.remove(pos);
            let mut auto_enabled = Vec::new();
            for &dep in plugin_dependencies(plugin_id) {
                if let Some(dpos) = self
                    .settings
                    .disabled_plugins
                    .iter()
                    .position(|id| id == dep)
                {
                    self.settings.disabled_plugins.remove(dpos);
                    auto_enabled.push(dep);
                }
            }
            if !auto_enabled.is_empty() {
                self.push_toast(
                    ToastLevel::Info,
                    "已自动启用前置依赖插件",
                    format!("同步启用: {}", auto_enabled.join(", ")),
                    cx,
                );
            }
        } else {
            // 停用插件：同时级联停用所有依赖它的下游插件
            self.settings.disabled_plugins.push(plugin_id.to_string());
            let mut cascaded = Vec::new();
            for &dep_child in plugin_dependents(plugin_id) {
                if !self
                    .settings
                    .disabled_plugins
                    .iter()
                    .any(|id| id == dep_child)
                    && self.plugins.iter().any(|p| p.id == dep_child)
                {
                    self.settings.disabled_plugins.push(dep_child.to_string());
                    cascaded.push(dep_child);
                }
            }
            if !cascaded.is_empty() {
                self.push_toast(
                    ToastLevel::Warning,
                    "已级联停用关联插件",
                    format!("依赖 {plugin_id} 的 {} 个插件已同步停用", cascaded.len()),
                    cx,
                );
            }
        }
        self.persist_settings();
        self.reconcile_plugin_ui_state();
        self.plugins_pending_restart = true;
        self.modal = ActiveModal::PluginRestartRequired {
            force_mandatory: false,
        };
        cx.notify();
    }

    pub(crate) fn reload_plugins(&mut self, cx: &mut Context<Self>) {
        self.plugins = list_active_plugins(&self.settings.uninstalled_plugins);
        self.reconcile_plugin_ui_state();
        let msg = format!("已刷新，当前共加载 {} 个插件", self.plugins.len());
        self.plugin_status = Some(msg.clone());
        self.status_message = msg.into();
        cx.notify();
    }

    pub(crate) fn create_plugin_template(&mut self, cx: &mut Context<Self>) {
        let count = self.plugins.iter().filter(|p| !p.builtin).count() + 1;
        let slug = format!("custom-plugin-{count}");
        match scaffold_external_plugin(&slug) {
            Ok(dir) => {
                self.plugins = list_active_plugins(&self.settings.uninstalled_plugins);
                let msg = format!("已新建外置插件模板: {}", dir.display());
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.into();
                let _ = self.storage.append_log(
                    "INFO",
                    "plugin",
                    &format!("Scaffolded external plugin org.airtermis.{slug}"),
                    Some(&dir.display().to_string()),
                );
            }
            Err(e) => {
                let msg = format!("新建插件失败: {e:#}");
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.into();
            }
        }
        cx.notify();
    }

    pub(crate) fn run_plugin_async(&mut self, plugin: PluginDescriptor, cx: &mut Context<Self>) {
        if !self.plugin_has_permission(&plugin.id, PluginPermission::LocalExec) {
            self.push_toast(
                ToastLevel::Warning,
                "权限不足",
                format!("插件 {} 未声明「本地命令执行」权限，已拒绝运行", plugin.name),
                cx,
            );
            cx.notify();
            return;
        }
        let storage = self.storage.clone();
        let start_msg = format!("正在运行插件 {}...", plugin.name);
        self.plugin_status = Some(start_msg.clone());
        self.status_message = start_msg.into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { run_external_plugin(&plugin) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(out) => {
                        let summary = out.lines().next().unwrap_or("插件运行完成").to_string();
                        let _ = storage.append_log("INFO", "plugin", &summary, Some(&out));
                        this.plugin_status = Some(format!("运行输出: {summary}"));
                        this.status_message = summary.clone().into();
                        this.push_toast(ToastLevel::Success, "插件运行完成", summary, cx);
                    }
                    Err(e) => {
                        let msg = format!("插件运行失败: {e:#}");
                        let _ = storage.append_log("ERROR", "plugin", &msg, None);
                        this.plugin_status = Some(msg.clone());
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Error, "插件运行失败", msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn install_plugin_from_dialog(&mut self, cx: &mut Context<Self>) {
        let storage = self.storage.clone();
        let existing_ids: Vec<String> = self.plugins.iter().map(|p| p.id.clone()).collect();
        self.plugin_status = Some("正在打开文件选择器，可多选 .hsplugin / .zip 插件包...".into());
        self.status_message = "请选择一个或多个 .hsplugin 插件包...".into();
        cx.notify();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("选择 AirTermis 外置插件包 (.hsplugin / .zip，支持多选安装或更新)".into()),
        });
        cx.spawn(async move |this, cx| {
            let paths = match rx.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => paths,
                _ => {
                    let _ = this.update(cx, |this, cx| {
                        this.plugin_status = Some("已取消安装/更新插件".into());
                        this.status_message = "已取消安装/更新插件".into();
                        cx.notify();
                    });
                    return;
                }
            };
            let results = cx
                .background_executor()
                .spawn(async move {
                    let mut out = Vec::new();
                    for path in paths {
                        let r = install_or_update_external_plugin(&path, &existing_ids);
                        out.push((path, r));
                    }
                    out
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let mut installed = Vec::new();
                let mut updated = Vec::new();
                let mut failed = Vec::new();
                for (path, res) in results {
                    match res {
                        Ok((desc, was_update)) => {
                            this.settings.uninstalled_plugins.retain(|id| id != &desc.id);
                            let label = format!("{} v{}", desc.name, desc.version);
                            if was_update {
                                updated.push(label);
                            } else {
                                installed.push(label);
                            }
                        }
                        Err(e) => {
                            let fname = path
                                .file_name()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.display().to_string());
                            failed.push(format!("{fname}: {e:#}"));
                        }
                    }
                }
                if !installed.is_empty() || !updated.is_empty() {
                    this.persist_settings();
                    this.plugins = list_active_plugins(&this.settings.uninstalled_plugins);
                    this.reconcile_plugin_ui_state();
                    let mut parts = Vec::new();
                    if !installed.is_empty() {
                        parts.push(format!("新安装 {}: {}", installed.len(), installed.join("、")));
                    }
                    if !updated.is_empty() {
                        parts.push(format!("已更新 {}: {}", updated.len(), updated.join("、")));
                    }
                    if !failed.is_empty() {
                        parts.push(format!("失败 {}", failed.len()));
                    }
                    let summary = parts.join("；");
                    let _ = storage.append_log("INFO", "plugin", &summary, None);
                    this.plugin_status = Some(summary.clone());
                    this.status_message = summary.clone().into();
                    this.push_toast(ToastLevel::Success, "插件安装/更新完成", summary, cx);
                    this.plugins_pending_restart = true;
                    this.modal = ActiveModal::PluginRestartRequired {
                        force_mandatory: false,
                    };
                } else if !failed.is_empty() {
                    let msg = failed.join("；");
                    let _ = storage.append_log("ERROR", "plugin", &msg, None);
                    this.plugin_status = Some(msg.clone());
                    this.status_message = msg.clone().into();
                    this.push_toast(ToastLevel::Error, "插件安装失败", msg, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn pack_plugin_async(&mut self, plugin: PluginDescriptor, cx: &mut Context<Self>) {
        let Some(root_dir) = plugin.root_dir.clone() else {
            let msg = "仅支持打包外置目录插件".to_string();
            self.plugin_status = Some(msg.clone());
            self.status_message = msg.into();
            cx.notify();
            return;
        };
        let storage = self.storage.clone();
        let pname = plugin.name.clone();
        let msg = format!("正在打包插件 {pname}...");
        self.plugin_status = Some(msg.clone());
        self.status_message = msg.into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { package_external_plugin(&root_dir, None) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(out) => {
                        let msg = format!("打包成功: {}", out.display());
                        let _ = storage.append_log("INFO", "plugin", &msg, None);
                        this.plugin_status = Some(msg.clone());
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Success, "插件打包成功", msg, cx);
                    }
                    Err(e) => {
                        let msg = format!("打包失败: {e:#}");
                        let _ = storage.append_log("ERROR", "plugin", &msg, None);
                        this.plugin_status = Some(msg.clone());
                        this.status_message = msg.clone().into();
                        this.push_toast(ToastLevel::Error, "插件打包失败", msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn uninstall_plugin_by_id(&mut self, plugin_id: String, cx: &mut Context<Self>) {
        match uninstall_external_plugin(&plugin_id) {
            Ok(_removed_dir) => {
                if !self
                    .settings
                    .uninstalled_plugins
                    .iter()
                    .any(|id| id == &plugin_id)
                {
                    self.settings.uninstalled_plugins.push(plugin_id.clone());
                }
                self.settings.disabled_plugins.retain(|id| id != &plugin_id);
                self.persist_settings();
                self.plugins = list_active_plugins(&self.settings.uninstalled_plugins);
                self.reconcile_plugin_ui_state();
                let msg = format!("已卸载外置插件: {plugin_id}");
                let _ = self.storage.append_log("INFO", "plugin", &msg, None);
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.clone().into();
                self.push_toast(ToastLevel::Info, "插件已卸载", msg, cx);
                self.plugins_pending_restart = true;
                self.modal = ActiveModal::PluginRestartRequired {
                    force_mandatory: false,
                };
            }
            Err(e) => {
                let msg = format!("卸载插件失败: {e:#}");
                self.plugin_status = Some(msg.clone());
                self.status_message = msg.clone().into();
                self.push_toast(ToastLevel::Error, "卸载插件失败", msg, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn open_plugins_folder(&mut self, cx: &mut Context<Self>) {
        let dir = airtermis_plugins::external_plugins_dir();
        let _ = fs::create_dir_all(&dir);
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
        #[cfg(not(windows))]
        let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
        self.plugin_status = Some(format!("已打开外置插件目录: {}", dir.display()));
        cx.notify();
    }
}
