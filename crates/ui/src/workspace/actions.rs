//! 主机属性采集、连通性与延迟探测、导入导出、主题/语言/更新检测、表单保存与 MCP 启停。

use super::*;

impl HyperShellWorkspace {
    pub(crate) fn load_cached_host_properties(&mut self, host_id: &str) {
        if self.host_props_cache.contains_key(host_id) {
            return;
        }
        if let Ok(Some(json_str)) = self.storage.load_host_properties(host_id) {
            if let Ok(props) = serde_json::from_str::<HostSystemProperties>(&json_str) {
                self.host_props_cache.insert(host_id.to_string(), props);
            }
        }
    }

    pub(crate) fn refresh_host_properties(&mut self, host_id: String, cx: &mut Context<Self>) {
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        if self.host_props_loading.contains(&host_id) {
            return;
        }
        self.host_props_loading.insert(host_id.clone());
        self.host_props_error.remove(&host_id);
        cx.notify();

        let bg = cx.background_executor().clone();
        let hid = host_id.clone();
        cx.spawn(async move |this, cx| {
            let res = bg
                .spawn(async move { fetch_host_properties(&host).map_err(|e| format!("{e:#}")) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.host_props_loading.remove(&hid);
                match res {
                    Ok(props) => {
                        if let Ok(json_str) = serde_json::to_string(&props) {
                            let _ = this.storage.save_host_properties(&hid, &json_str);
                        }
                        this.host_props_cache.insert(hid.clone(), props);
                        this.host_props_error.remove(&hid);
                    }
                    Err(err) => {
                        this.host_props_error.insert(hid.clone(), err.clone());
                        this.push_toast(ToastLevel::Error, "获取主机属性失败", err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn probe_all_hosts_reachability(&mut self, cx: &mut Context<Self>) {
        use std::net::{TcpStream, ToSocketAddrs};
        use std::time::Duration;

        let hosts: Vec<(String, String, u16)> = self
            .ssh_hosts
            .iter()
            .map(|h| (h.id.clone(), h.hostname.clone(), h.port))
            .collect();
        for (id, _, _) in &hosts {
            self.host_reachability.entry(id.clone()).or_insert(None);
        }
        let bg = cx.background_executor().clone();
        for (id, hostname, port) in hosts {
            let bg_c = bg.clone();
            cx.spawn(async move |this, cx| {
                let rtt_ms = bg_c
                    .spawn(async move {
                        let addr_str = format!("{hostname}:{port}");
                        let Ok(addrs) = addr_str.to_socket_addrs() else {
                            return None;
                        };
                        for addr in addrs {
                            let t0 = std::time::Instant::now();
                            if TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok() {
                                return Some(t0.elapsed().as_millis().max(1) as u64);
                            }
                        }
                        None
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    match rtt_ms {
                        Some(ms) => {
                            this.host_reachability.insert(id.clone(), Some(true));
                            this.host_latency_ms.insert(id, ms);
                        }
                        None => {
                            this.host_reachability.insert(id.clone(), Some(false));
                            this.host_latency_ms.remove(&id);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub(super) fn start_clock_timer(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    if this
                        .tabs
                        .iter()
                        .any(|t| matches!(t.body, TabBody::Terminal { .. }))
                    {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn export_dir() -> PathBuf {
        dirs::download_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub(crate) fn export_hosts_as_json(&mut self, cx: &mut Context<Self>) {
        let out = Self::export_dir().join("hypershell-hosts.json");
        match serde_json::to_string_pretty(&self.ssh_hosts)
            .map_err(|e| format!("{e}"))
            .and_then(|s| fs::write(&out, s).map_err(|e| format!("{e}")))
        {
            Ok(()) => self.push_toast(
                ToastLevel::Success,
                "导出 JSON 成功",
                format!("已导出 {} 台主机到 {}", self.ssh_hosts.len(), out.display()),
                cx,
            ),
            Err(e) => self.push_toast(ToastLevel::Error, "导出 JSON 失败", e, cx),
        }
    }

    pub(crate) fn export_hosts_as_csv(&mut self, cx: &mut Context<Self>) {
        let out = Self::export_dir().join("hypershell-hosts.csv");
        let mut buf = String::from("name,hostname,port,username,group_name,identity_file\n");
        for h in &self.ssh_hosts {
            buf.push_str(&format!(
                "\"{}\",\"{}\",{},\"{}\",\"{}\",\"{}\"\n",
                h.name.replace('"', "\"\""),
                h.hostname.replace('"', "\"\""),
                h.port,
                h.username.replace('"', "\"\""),
                h.group_name.replace('"', "\"\""),
                h.identity_file.as_deref().unwrap_or("").replace('"', "\"\""),
            ));
        }
        match fs::write(&out, buf) {
            Ok(()) => self.push_toast(
                ToastLevel::Success,
                "导出 CSV 成功",
                format!("已导出 {} 台主机到 {}", self.ssh_hosts.len(), out.display()),
                cx,
            ),
            Err(e) => self.push_toast(ToastLevel::Error, "导出 CSV 失败", format!("{e}"), cx),
        }
    }

    pub(crate) fn export_hosts_as_ssh_config(&mut self, cx: &mut Context<Self>) {
        let out = Self::export_dir().join("hypershell-ssh-config");
        let mut buf = String::new();
        for h in &self.ssh_hosts {
            let alias = h.name.replace(' ', "_");
            buf.push_str(&format!("Host {alias}\n"));
            buf.push_str(&format!("    HostName {}\n", h.hostname));
            buf.push_str(&format!("    User {}\n", h.username));
            buf.push_str(&format!("    Port {}\n", h.port));
            if let Some(ref idf) = h.identity_file {
                if !idf.is_empty() {
                    buf.push_str(&format!("    IdentityFile {idf}\n"));
                }
            }
            buf.push('\n');
        }
        match fs::write(&out, buf) {
            Ok(()) => self.push_toast(
                ToastLevel::Success,
                "导出 SSH Config 成功",
                format!("已导出 {} 台主机到 {}", self.ssh_hosts.len(), out.display()),
                cx,
            ),
            Err(e) => self.push_toast(ToastLevel::Error, "导出 SSH Config 失败", format!("{e}"), cx),
        }
    }

    pub(crate) fn import_ssh_hosts_from_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择要导入的 SSH 主机文件 (.json / .csv / ssh config)".into()),
        });
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(mut paths))) => paths.pop(),
                _ => None,
            };
            let Some(path) = picked else {
                return;
            };
            let content = match fs::read_to_string(&path) {
                Ok(c) => c,
                Err(e) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_toast(ToastLevel::Error, "读取导入文件失败", format!("{e}"), cx);
                    });
                    return;
                }
            };
            let mut parsed: Vec<SshHostEntry> = Vec::new();
            let trimmed = content.trim();
            if trimmed.starts_with('[') {
                if let Ok(list) = serde_json::from_str::<Vec<SshHostEntry>>(trimmed) {
                    parsed = list;
                }
            } else if trimmed.lines().next().map(|l| l.contains("hostname")).unwrap_or(false) {
                for line in trimmed.lines().skip(1) {
                    let cols: Vec<String> = line
                        .split(',')
                        .map(|c| c.trim().trim_matches('"').to_string())
                        .collect();
                    if cols.len() >= 2 && !cols[1].is_empty() {
                        parsed.push(SshHostEntry {
                            id: Uuid::new_v4().to_string(),
                            name: if cols[0].is_empty() { cols[1].clone() } else { cols[0].clone() },
                            hostname: cols[1].clone(),
                            port: cols.get(2).and_then(|p| p.parse().ok()).unwrap_or(22),
                            username: cols.get(3).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "root".into()),
                            group_name: cols.get(4).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "UNGROUPED".into()),
                            color: String::new(),
                            password: None,
                            identity_file: cols.get(5).filter(|s| !s.is_empty()).cloned(),
                            passphrase: None,
                        });
                    }
                }
            } else {
                // Parse OpenSSH config format
                let mut cur_name: Option<String> = None;
                let mut cur_host = String::new();
                let mut cur_user = "root".to_string();
                let mut cur_port: u16 = 22;
                let mut cur_id: Option<String> = None;
                let flush = |name: &mut Option<String>,
                             host: &mut String,
                             user: &mut String,
                             port: &mut u16,
                             idf: &mut Option<String>,
                             out: &mut Vec<SshHostEntry>| {
                    if let Some(n) = name.take() {
                        if !host.is_empty() && n != "*" {
                            out.push(SshHostEntry {
                                id: Uuid::new_v4().to_string(),
                                name: n,
                                hostname: std::mem::take(host),
                                port: *port,
                                username: std::mem::replace(user, "root".into()),
                                group_name: "UNGROUPED".into(),
                                color: String::new(),
                                password: None,
                                identity_file: idf.take(),
                                passphrase: None,
                            });
                        } else {
                            host.clear();
                            *user = "root".into();
                            *idf = None;
                        }
                        *port = 22;
                    }
                };
                for line in trimmed.lines() {
                    let l = line.trim();
                    if l.is_empty() || l.starts_with('#') {
                        continue;
                    }
                    let mut parts = l.split_whitespace();
                    let Some(key) = parts.next() else { continue };
                    let val = parts.collect::<Vec<_>>().join(" ");
                    match key.to_ascii_lowercase().as_str() {
                        "host" => {
                            flush(&mut cur_name, &mut cur_host, &mut cur_user, &mut cur_port, &mut cur_id, &mut parsed);
                            cur_name = Some(val);
                        }
                        "hostname" => cur_host = val,
                        "user" => cur_user = val,
                        "port" => cur_port = val.parse().unwrap_or(22),
                        "identityfile" => cur_id = Some(val),
                        _ => {}
                    }
                }
                flush(&mut cur_name, &mut cur_host, &mut cur_user, &mut cur_port, &mut cur_id, &mut parsed);
            }

            let _ = this.update(cx, |this, cx| {
                if parsed.is_empty() {
                    this.push_toast(
                        ToastLevel::Warning,
                        "未解析到主机",
                        "请检查文件格式（支持 JSON / CSV / OpenSSH config）",
                        cx,
                    );
                    return;
                }
                let count = parsed.len();
                for mut h in parsed {
                    if h.id.is_empty() {
                        h.id = Uuid::new_v4().to_string();
                    }
                    let _ = this.storage.upsert_host(&h);
                }
                this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                this.probe_all_hosts_reachability(cx);
                this.push_toast(
                    ToastLevel::Success,
                    "导入 SSH 主机成功",
                    format!("已导入 {count} 台主机"),
                    cx,
                );
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn rescan_local_shells(&mut self, cx: &mut Context<Self>) {
        let mut shells = detect_local_shells();
        for cp in &self.settings.custom_local_profiles {
            if !shells.iter().any(|s| s.id == cp.id) {
                shells.push(LocalShellProfile {
                    id: cp.id.clone(),
                    label: cp.name.clone(),
                    program: cp.executable.clone(),
                    args: cp
                        .args
                        .split_whitespace()
                        .map(|s| s.to_string())
                        .collect(),
                });
            }
        }
        self.local_shells = shells;
        self.status_message = format!(
            "{} ({})",
            t(self.settings.locale, "Local"),
            self.local_shells.len()
        )
        .into();
        cx.notify();
    }

    pub(crate) fn apply_theme_to_terminals(&mut self, cx: &mut Context<Self>) {
        let active_theme = theme_by_id(self.settings.theme);
        crate::text_input::set_global_input_theme(active_theme);
        let palette = self.active_terminal_palette();
        for tab in &self.tabs {
            if let TabBody::Terminal { ref view, .. } = tab.body {
                view.update(cx, |v, cx| v.set_palette(palette, cx));
            }
        }
    }

    pub(crate) fn set_terminal_theme(&mut self, id: String, cx: &mut Context<Self>) {
        self.settings.terminal_theme = id.clone();
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        let label = builtin_terminal_themes()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.label.to_string())
            .or_else(|| {
                self.settings
                    .custom_terminal_themes
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| t.name.clone())
            })
            .unwrap_or(id);
        self.status_message = format!("终端主题: {label}").into();
        cx.notify();
    }

    pub(crate) fn open_custom_theme_draft(&mut self, base_id: &str, cx: &mut Context<Self>) {
        let p = resolve_terminal_palette(base_id, &self.settings.custom_terminal_themes);
        let hex = |c: hypershell_core::theme::RgbColor| format!("#{:06x}", c.to_u32());
        let mk = |val: String, cx: &mut Context<Self>| {
            cx.new(|cx| TextInput::new("#000000", cx).with_value(val).with_compact_height(26.0))
        };
        let existing_name = self
            .custom_theme_draft
            .as_ref()
            .map(|d| d.name.read(cx).value().to_string())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "My Theme".to_string());
        self.custom_theme_draft = Some(CustomThemeDraft {
            base_id: base_id.to_string(),
            name: cx.new(|cx| {
                TextInput::new("My Theme", cx)
                    .with_value(existing_name)
                    .with_compact_height(28.0)
            }),
            background: mk(hex(p.background), cx),
            foreground: mk(hex(p.foreground), cx),
            cursor: mk(hex(p.cursor), cx),
            cursor_accent: mk(hex(p.cursor_accent), cx),
            selection_bg: mk(hex(p.selection_bg), cx),
            black: mk(hex(p.ansi[0]), cx),
            red: mk(hex(p.ansi[1]), cx),
            green: mk(hex(p.ansi[2]), cx),
            yellow: mk(hex(p.ansi[3]), cx),
            blue: mk(hex(p.ansi[4]), cx),
            magenta: mk(hex(p.ansi[5]), cx),
            cyan: mk(hex(p.ansi[6]), cx),
            white: mk(hex(p.ansi[7]), cx),
            bright_black: mk(hex(p.ansi[8]), cx),
            bright_red: mk(hex(p.ansi[9]), cx),
            bright_green: mk(hex(p.ansi[10]), cx),
            bright_yellow: mk(hex(p.ansi[11]), cx),
            bright_blue: mk(hex(p.ansi[12]), cx),
            bright_magenta: mk(hex(p.ansi[13]), cx),
            bright_cyan: mk(hex(p.ansi[14]), cx),
            bright_white: mk(hex(p.ansi[15]), cx),
        });
        cx.notify();
    }

    pub(crate) fn save_custom_theme_draft(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.custom_theme_draft.take() else {
            return;
        };
        let name = draft.name.read(cx).value().trim().to_string();
        let name = if name.is_empty() {
            "Custom Theme".to_string()
        } else {
            name
        };
        let id = format!("custom-{}", Uuid::new_v4().simple());
        let ct = CustomTerminalTheme {
            id: id.clone(),
            name: name.clone(),
            background: draft.background.read(cx).value().trim().to_string(),
            foreground: draft.foreground.read(cx).value().trim().to_string(),
            cursor: draft.cursor.read(cx).value().trim().to_string(),
            cursor_accent: draft.cursor_accent.read(cx).value().trim().to_string(),
            selection_bg: draft.selection_bg.read(cx).value().trim().to_string(),
            black: draft.black.read(cx).value().trim().to_string(),
            red: draft.red.read(cx).value().trim().to_string(),
            green: draft.green.read(cx).value().trim().to_string(),
            yellow: draft.yellow.read(cx).value().trim().to_string(),
            blue: draft.blue.read(cx).value().trim().to_string(),
            magenta: draft.magenta.read(cx).value().trim().to_string(),
            cyan: draft.cyan.read(cx).value().trim().to_string(),
            white: draft.white.read(cx).value().trim().to_string(),
            bright_black: draft.bright_black.read(cx).value().trim().to_string(),
            bright_red: draft.bright_red.read(cx).value().trim().to_string(),
            bright_green: draft.bright_green.read(cx).value().trim().to_string(),
            bright_yellow: draft.bright_yellow.read(cx).value().trim().to_string(),
            bright_blue: draft.bright_blue.read(cx).value().trim().to_string(),
            bright_magenta: draft.bright_magenta.read(cx).value().trim().to_string(),
            bright_cyan: draft.bright_cyan.read(cx).value().trim().to_string(),
            bright_white: draft.bright_white.read(cx).value().trim().to_string(),
        };
        self.settings.custom_terminal_themes.push(ct);
        self.set_terminal_theme(id, cx);
        self.push_toast(ToastLevel::Success, "自定义主题已保存", format!("已应用终端主题: {name}"), cx);
    }

    pub(crate) fn delete_custom_terminal_theme(&mut self, id: &str, cx: &mut Context<Self>) {
        self.settings.custom_terminal_themes.retain(|t| t.id != id);
        if self.settings.terminal_theme == id {
            self.settings.terminal_theme = "default".to_string();
        }
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        cx.notify();
    }

    pub(crate) fn refresh_ssh_keys_cache(&mut self, cx: &mut Context<Self>) {
        if self.ssh_keys_loading {
            return;
        }
        self.ssh_keys_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let items = cx
                .background_executor()
                .spawn(async move { scan_ssh_keys_with_fingerprints() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.ssh_keys_loading = false;
                this.ssh_keys_cache = items;
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_dark_light(&mut self, cx: &mut Context<Self>) {
        let current = theme_by_id(self.settings.theme);
        self.settings.theme = match current.variant {
            ThemeVariant::Dark => self.settings.preferred_light_theme,
            ThemeVariant::Light => self.settings.preferred_dark_theme,
        };
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        cx.notify();
    }

    pub(crate) fn set_theme(&mut self, id: hypershell_core::ThemeId, cx: &mut Context<Self>) {
        let next = theme_by_id(id);
        self.settings.theme = next.id;
        match next.variant {
            ThemeVariant::Dark => self.settings.preferred_dark_theme = next.id,
            ThemeVariant::Light => self.settings.preferred_light_theme = next.id,
        }
        self.persist_settings();
        self.apply_theme_to_terminals(cx);
        self.status_message =
            format!("{}: {}", t(self.settings.locale, "Theme"), next.label).into();
        cx.notify();
    }

    pub(crate) fn toggle_locale(&mut self, cx: &mut Context<Self>) {
        self.settings.locale = match self.settings.locale {
            Locale::ZhCn => Locale::En,
            Locale::En => Locale::ZhCn,
        };
        self.persist_settings();
        let label = match self.settings.locale {
            Locale::ZhCn => "已切换语言：简体中文",
            Locale::En => "Language switched: English",
        };
        self.push_toast(ToastLevel::Info, "语言设置", label, cx);
        cx.notify();
    }

    pub(crate) fn open_external_url(&self, url: &str) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", url])
                .creation_flags(0x0800_0000)
                .spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        }
    }

    pub(crate) fn check_for_updates(&mut self, silent: bool, cx: &mut Context<Self>) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        if !silent {
            self.status_message = "正在检查 GitHub 最新版本...".into();
        }
        cx.notify();

        let current_ver = env!("CARGO_PKG_VERSION").to_string();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_latest_github_release() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.update_checking = false;
                match res {
                    Ok((tag, html_url)) => {
                        if is_newer_semver(&tag, &current_ver) {
                            this.update_available_version = Some(tag.clone());
                            this.update_release_url = Some(html_url);
                            this.status_message = format!("发现新版本 {tag}").into();
                            if !silent {
                                this.push_toast(
                                    ToastLevel::Info,
                                    "发现新版本",
                                    format!("最新版本 {tag} 已发布（当前 v{current_ver}）"),
                                    cx,
                                );
                            }
                        } else {
                            this.update_available_version = None;
                            this.update_release_url = None;
                            if !silent {
                                this.status_message =
                                    format!("当前已是最新版本 v{current_ver}").into();
                                this.push_toast(
                                    ToastLevel::Success,
                                    "已是最新版本",
                                    format!("当前版本 v{current_ver} 无需更新"),
                                    cx,
                                );
                            }
                        }
                    }
                    Err(e) => {
                        if !silent {
                            let msg = format!("检查更新失败: {e}");
                            this.status_message = msg.clone().into();
                            this.push_toast(ToastLevel::Warning, "检查更新失败", msg, cx);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(dead_code)]
    pub(crate) fn reload_ssh_hosts(&mut self, cx: &mut Context<Self>) {
        self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
        self.status_message = format!(
            "{} ({})",
            t(self.settings.locale, "Hosts"),
            self.ssh_hosts.len()
        )
        .into();
        cx.notify();
    }

    pub(crate) fn refresh_logs(&mut self, cx: &mut Context<Self>) {
        self.logs = self.storage.list_logs(200).unwrap_or_default();
        cx.notify();
    }

    pub(crate) fn clear_logs(&mut self, cx: &mut Context<Self>) {
        let _ = self.storage.clear_logs();
        self.logs.clear();
        self.global_sftp_logs.clear();
        cx.notify();
    }

    pub(crate) fn open_host_form(
        &mut self,
        existing: Option<&SshHostEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let extra = existing
            .and_then(|h| self.settings.host_extras.get(&h.id).cloned())
            .unwrap_or_default();
        let default_method = if !extra.auth_method.is_empty() {
            extra.auth_method.clone()
        } else if existing
            .and_then(|h| h.identity_file.as_ref())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
        {
            "key".to_string()
        } else {
            "password".to_string()
        };
        let name = cx.new(|cx| {
            TextInput::new("Production Server", cx)
                .with_value(existing.map(|h| h.name.clone()).unwrap_or_default())
        });
        let hostname = cx.new(|cx| {
            TextInput::new("192.168.1.10", cx)
                .with_value(existing.map(|h| h.hostname.clone()).unwrap_or_default())
        });
        let port = cx.new(|cx| {
            TextInput::new("22", cx)
                .with_value(existing.map(|h| h.port.to_string()).unwrap_or_else(|| "22".into()))
        });
        let username = cx.new(|cx| {
            TextInput::new("root", cx)
                .with_value(existing.map(|h| h.username.clone()).unwrap_or_else(|| "root".into()))
        });
        let group = cx.new(|cx| {
            TextInput::new("UNGROUPED", cx).with_value(
                existing
                    .map(|h| {
                        if h.group_name == "UNGROUPED" {
                            String::new()
                        } else {
                            h.group_name.clone()
                        }
                    })
                    .unwrap_or_default(),
            )
        });
        let password = cx.new(|cx| {
            TextInput::new("密码", cx)
                .password()
                .with_value(
                    existing
                        .and_then(|h| h.password.clone())
                        .unwrap_or_default(),
                )
        });
        let identity_file = cx.new(|cx| {
            TextInput::new("~/.ssh/id_ed25519", cx).with_value(
                existing
                    .and_then(|h| h.identity_file.clone())
                    .unwrap_or_default(),
            )
        });
        let passphrase = cx.new(|cx| {
            TextInput::new("可选私钥口令", cx)
                .password()
                .with_value(
                    existing
                        .and_then(|h| h.passphrase.clone())
                        .unwrap_or_default(),
                )
        });
        let tag_input = cx.new(|cx| TextInput::new("输入新标签名...", cx));
        let env_vars: Vec<(Entity<TextInput>, Entity<TextInput>)> = extra
            .env_vars
            .iter()
            .map(|(k, v)| {
                let k_val = k.clone();
                let v_val = v.clone();
                (
                    cx.new(|cx| TextInput::new("KEY", cx).with_value(k_val)),
                    cx.new(|cx| TextInput::new("VALUE", cx).with_value(v_val)),
                )
            })
            .collect();
        let proxy_val = extra.proxy_jump.clone();
        let proxy_jump = cx.new(|cx| TextInput::new("user@bastion:22", cx).with_value(proxy_val));
        let ka_val = extra
            .keepalive_secs
            .map(|v| v.to_string())
            .unwrap_or_default();
        let keepalive_secs = cx.new(|cx| TextInput::new("30", cx).with_value(ka_val));
        name.read(cx).focus_handle().clone().focus(window, cx);
        self.modal = ActiveModal::HostForm(HostFormState {
            editing_id: existing.map(|h| h.id.clone()),
            name,
            hostname,
            port,
            username,
            group,
            auth_method: default_method,
            password,
            identity_file,
            passphrase,
            color: existing.map(|h| h.color.clone()).unwrap_or_default(),
            tags: extra.tags,
            tag_input,
            managing_tags: false,
            env_expanded: !env_vars.is_empty(),
            env_vars,
            proxy_jump,
            keepalive_secs,
            auto_reconnect: extra.auto_reconnect,
            detect_tmux: extra.detect_tmux,
            show_running_cmd: extra.show_running_cmd,
        });
        cx.notify();
    }

    pub(crate) fn save_host_form(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::HostForm(ref form) = self.modal {
            let name = form.name.read(cx).value().trim().to_string();
            let hostname = form.hostname.read(cx).value().trim().to_string();
            if name.is_empty() || hostname.is_empty() {
                self.push_toast(ToastLevel::Warning, "信息不完整", "名称和主机名不能为空", cx);
                cx.notify();
                return;
            }
            let port = form.port.read(cx).value().trim().parse::<u16>().unwrap_or(22);
            let username = {
                let u = form.username.read(cx).value().trim().to_string();
                if u.is_empty() { "root".into() } else { u }
            };
            let group_name = {
                let g = form.group.read(cx).value().trim().to_string();
                if g.is_empty() { "UNGROUPED".into() } else { g }
            };
            let (password, identity_file, passphrase) = match form.auth_method.as_str() {
                "password" => {
                    let p = form.password.read(cx).value().to_string();
                    (if p.is_empty() { None } else { Some(p) }, None, None)
                }
                "key" => {
                    let f = form.identity_file.read(cx).value().trim().to_string();
                    let pp = form.passphrase.read(cx).value().to_string();
                    (
                        None,
                        if f.is_empty() { None } else { Some(f) },
                        if pp.is_empty() { None } else { Some(pp) },
                    )
                }
                _ => (None, None, None),
            };
            let host_id = form
                .editing_id
                .clone()
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let env_vars: Vec<(String, String)> = form
                .env_vars
                .iter()
                .filter_map(|(k, v)| {
                    let ks = k.read(cx).value().trim().to_string();
                    if ks.is_empty() {
                        None
                    } else {
                        Some((ks, v.read(cx).value().to_string()))
                    }
                })
                .collect();
            let proxy_jump = form.proxy_jump.read(cx).value().trim().to_string();
            let keepalive_secs = form
                .keepalive_secs
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .ok();
            let extra = HostExtraConfig {
                auth_method: form.auth_method.clone(),
                tags: form.tags.clone(),
                env_vars,
                proxy_jump,
                keepalive_secs,
                auto_reconnect: form.auto_reconnect,
                detect_tmux: form.detect_tmux,
                show_running_cmd: form.show_running_cmd,
            };
            let entry = SshHostEntry {
                id: host_id.clone(),
                name: name.clone(),
                hostname,
                port,
                username,
                group_name,
                color: form.color.clone(),
                password,
                identity_file,
                passphrase,
            };
            let _ = self.storage.upsert_host(&entry);
            let _ = self
                .storage
                .append_log("INFO", "ssh", &format!("Saved host: {name}"), None);
            self.settings.host_extras.insert(host_id.clone(), extra);
            self.persist_settings();
            self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
            if self.ops_state.host_id.is_none() {
                self.ops_state.host_id = Some(entry.id);
            }
            self.modal = ActiveModal::None;
            self.push_toast(ToastLevel::Success, "已保存主机", name.clone(), cx);
            self.status_message = format!("Saved host: {name}").into();
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn open_local_profile_form(
        &mut self,
        existing_id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let custom = existing_id.and_then(|id| {
            self.settings
                .custom_local_profiles
                .iter()
                .find(|p| p.id == id)
                .cloned()
        });
        let builtin = if custom.is_none() {
            existing_id.and_then(|id| self.local_shells.iter().find(|s| s.id == id).cloned())
        } else {
            None
        };
        let is_custom = custom.is_some() || existing_id.is_none();
        let init_name = custom
            .as_ref()
            .map(|p| p.name.clone())
            .or_else(|| builtin.as_ref().map(|b| b.label.clone()))
            .unwrap_or_default();
        let init_exe = custom
            .as_ref()
            .map(|p| p.executable.clone())
            .or_else(|| builtin.as_ref().map(|b| b.program.clone()))
            .unwrap_or_default();
        let init_args = custom
            .as_ref()
            .map(|p| p.args.clone())
            .or_else(|| builtin.as_ref().map(|b| b.args.join(" ")))
            .unwrap_or_default();
        let init_dir = custom
            .as_ref()
            .map(|p| p.starting_dir.clone())
            .unwrap_or_default();
        let init_icon = custom
            .as_ref()
            .map(|p| p.icon.clone())
            .unwrap_or_else(|| "terminal".to_string());
        let init_color = custom
            .as_ref()
            .map(|p| p.color.clone())
            .unwrap_or_default();
        let init_claude = custom
            .as_ref()
            .map(|p| p.claude_code_session)
            .unwrap_or(false);
        let env_vars: Vec<(Entity<TextInput>, Entity<TextInput>)> = custom
            .as_ref()
            .map(|p| {
                p.env_vars
                    .iter()
                    .map(|(k, v)| {
                        let kv = k.clone();
                        let vv = v.clone();
                        (
                            cx.new(|cx| TextInput::new("KEY", cx).with_value(kv)),
                            cx.new(|cx| TextInput::new("VALUE", cx).with_value(vv)),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let name = cx.new(|cx| TextInput::new("如 PowerShell 7", cx).with_value(init_name));
        let executable = cx.new(|cx| TextInput::new("pwsh.exe", cx).with_value(init_exe));
        let args = cx.new(|cx| TextInput::new("-NoLogo", cx).with_value(init_args));
        let starting_dir =
            cx.new(|cx| TextInput::new("留空则继承默认目录", cx).with_value(init_dir));
        name.read(cx).focus_handle().clone().focus(window, cx);
        self.modal = ActiveModal::LocalProfileForm(LocalProfileFormState {
            editing_id: existing_id.map(|s| s.to_string()),
            is_custom,
            name,
            executable,
            args,
            starting_dir,
            claude_code_session: init_claude,
            icon: init_icon,
            color: init_color,
            env_expanded: !env_vars.is_empty(),
            env_vars,
        });
        cx.notify();
    }

    pub(crate) fn save_local_profile_form(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::LocalProfileForm(ref form) = self.modal {
            let name = form.name.read(cx).value().trim().to_string();
            let executable = form.executable.read(cx).value().trim().to_string();
            if name.is_empty() || executable.is_empty() {
                self.push_toast(
                    ToastLevel::Warning,
                    "信息不完整",
                    "名称和可执行文件不能为空",
                    cx,
                );
                cx.notify();
                return;
            }
            let args = form.args.read(cx).value().trim().to_string();
            let starting_dir = form.starting_dir.read(cx).value().trim().to_string();
            let env_vars: Vec<(String, String)> = form
                .env_vars
                .iter()
                .filter_map(|(k, v)| {
                    let ks = k.read(cx).value().trim().to_string();
                    if ks.is_empty() {
                        None
                    } else {
                        Some((ks, v.read(cx).value().to_string()))
                    }
                })
                .collect();
            let id = form
                .editing_id
                .clone()
                .unwrap_or_else(|| format!("custom-{}", Uuid::new_v4()));
            let profile = CustomLocalProfile {
                id: id.clone(),
                name: name.clone(),
                executable: executable.clone(),
                args: args.clone(),
                starting_dir,
                claude_code_session: form.claude_code_session,
                icon: form.icon.clone(),
                color: form.color.clone(),
                env_vars,
            };
            if let Some(pos) = self
                .settings
                .custom_local_profiles
                .iter()
                .position(|p| p.id == id)
            {
                self.settings.custom_local_profiles[pos] = profile;
            } else {
                self.settings.custom_local_profiles.push(profile);
            }
            self.persist_settings();
            let shell_entry = LocalShellProfile {
                id: id.clone(),
                label: name.clone(),
                program: executable,
                args: args.split_whitespace().map(|s| s.to_string()).collect(),
            };
            if let Some(pos) = self.local_shells.iter().position(|s| s.id == id) {
                self.local_shells[pos] = shell_entry;
            } else {
                self.local_shells.push(shell_entry);
            }
            self.modal = ActiveModal::None;
            self.push_toast(ToastLevel::Success, "已保存本地配置", name, cx);
            cx.notify();
        }
    }

    pub(crate) fn delete_local_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        self.settings
            .custom_local_profiles
            .retain(|p| p.id != id);
        self.local_shells.retain(|s| s.id != id);
        self.persist_settings();
        self.modal = ActiveModal::None;
        self.push_toast(ToastLevel::Info, "已删除本地配置", id.to_string(), cx);
        cx.notify();
    }

    pub(crate) fn restart_mcp_server(&mut self, cx: &mut Context<Self>) {
        if let Some(mut handle) = self.mcp_handle.take() {
            handle.stop();
        }
        if self.settings.mcp.enabled {
            self.mcp_handle = Some(spawn_mcp_server_background(
                self.storage.clone(),
                self.settings.mcp.clone(),
            ));
        }
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn reset_mcp_token(&mut self, cx: &mut Context<Self>) {
        let new_tok = format!("hs_{}", Uuid::new_v4().simple());
        self.settings.mcp.token = new_tok;
        self.restart_mcp_server(cx);
        self.push_toast(
            ToastLevel::Success,
            "已重置访问令牌",
            "新令牌已生效并重启 MCP 服务",
            cx,
        );
    }

    pub(crate) fn delete_editing_host(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::HostForm(ref form) = self.modal {
            if let Some(ref id) = form.editing_id {
                let _ = self.storage.delete_host(id);
                let _ = self
                    .storage
                    .append_log("WARN", "ssh", &format!("Deleted host id={id}"), None);
                self.ssh_hosts = self.storage.list_hosts().unwrap_or_default();
            }
            self.modal = ActiveModal::None;
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn toggle_mcp_server(&mut self, cx: &mut Context<Self>) {
        if let Some(mut handle) = self.mcp_handle.take() {
            handle.stop();
            self.settings.mcp.enabled = false;
            let _ = self.storage.append_log("INFO", "mcp", "MCP server stopped", None);
        } else {
            self.settings.mcp.enabled = true;
            self.mcp_handle = Some(spawn_mcp_server_background(
                self.storage.clone(),
                self.settings.mcp.clone(),
            ));
        }
        self.persist_settings();
        cx.notify();
    }


    pub(crate) fn on_global_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        if ks.key == "escape" {
            if self.context_menu.is_some() {
                self.context_menu = None;
                cx.notify();
                return;
            }
            if !matches!(self.modal, ActiveModal::None) {
                self.modal = ActiveModal::None;
                cx.notify();
                return;
            }
        }
        if let ActiveModal::QuickSearch { ref input, ref mut selected_idx } = self.modal {
            let query = input.read(cx).value().trim().to_ascii_lowercase();
            let matching_tabs: Vec<usize> = self
                .tabs
                .iter()
                .filter(|tab| {
                    matches!(tab.kind, SessionKind::Local | SessionKind::Ssh)
                        && (query.is_empty() || tab.title.to_ascii_lowercase().contains(&query))
                })
                .map(|tab| tab.id)
                .collect();
            let matching_hosts: Vec<SshHostEntry> = self
                .ssh_hosts
                .iter()
                .filter(|host| {
                    query.is_empty()
                        || host.name.to_ascii_lowercase().contains(&query)
                        || host.hostname.to_ascii_lowercase().contains(&query)
                        || host.group_name.to_ascii_lowercase().contains(&query)
                        || host.username.to_ascii_lowercase().contains(&query)
                })
                .cloned()
                .collect();
            let matching_shells: Vec<LocalShellProfile> = self
                .local_shells
                .iter()
                .filter(|s| query.is_empty() || s.label.to_ascii_lowercase().contains(&query))
                .cloned()
                .collect();
            let total = matching_tabs.len() + matching_hosts.len() + matching_shells.len();
            if ks.key == "down" {
                if total > 0 {
                    *selected_idx = (*selected_idx + 1) % total;
                }
                cx.notify();
                return;
            } else if ks.key == "up" {
                if total > 0 {
                    *selected_idx = if *selected_idx == 0 { total - 1 } else { *selected_idx - 1 };
                }
                cx.notify();
                return;
            } else if ks.key == "enter" {
                let idx = (*selected_idx).min(total.saturating_sub(1));
                if idx < matching_tabs.len() {
                    let tab_id = matching_tabs[idx];
                    self.select_tab(tab_id, window, cx);
                    self.modal = ActiveModal::None;
                    cx.notify();
                } else if idx < matching_tabs.len() + matching_hosts.len() {
                    let host = matching_hosts[idx - matching_tabs.len()].clone();
                    self.modal = ActiveModal::None;
                    self.open_ssh_tab(host, window, cx);
                } else if idx < total {
                    let shell = matching_shells[idx - matching_tabs.len() - matching_hosts.len()].clone();
                    self.modal = ActiveModal::None;
                    self.open_local_tab(shell, false, window, cx);
                }
                return;
            }
        }

        let control = ks.modifiers.control || ks.modifiers.platform;
        if control && ks.modifiers.shift && ks.key.eq_ignore_ascii_case("p") {
            let input = cx.new(|cx| TextInput::new("Search terminals, hosts, groups...", cx));
            input.read(cx).focus_handle().clone().focus(window, cx);
            self.modal = ActiveModal::QuickSearch {
                input,
                selected_idx: 0,
            };
            cx.notify();
            return;
        }
        if control && !ks.modifiers.shift && ks.key.eq_ignore_ascii_case("t") {
            if let Some(shell) = self.local_shells.first().cloned() {
                self.open_local_tab(shell, false, window, cx);
            }
            return;
        }
        if control && !ks.modifiers.shift && ks.key.eq_ignore_ascii_case("w") {
            if let Some(tab_id) = self.active_tab_id {
                self.close_tab(tab_id, window, cx);
            }
        }
    }

}

pub(super) fn parse_semver_tuple(s: &str) -> (u32, u32, u32) {
    let clean = s.trim().trim_start_matches('v').trim_start_matches('V');
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub(super) fn is_newer_semver(remote: &str, current: &str) -> bool {
    parse_semver_tuple(remote) > parse_semver_tuple(current)
}

pub(super) fn scan_ssh_keys_with_fingerprints() -> Vec<SshKeyCacheItem> {
    let ssh_dir = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ssh");
    let mut keys = Vec::new();
    if let Ok(rd) = fs::read_dir(&ssh_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.ends_with(".pub")
                    && name != "known_hosts"
                    && name != "known_hosts.old"
                    && name != "config"
                    && name != "authorized_keys"
                {
                    let public_path = path.with_file_name(format!("{name}.pub"));
                    let inspect_path = if public_path.exists() {
                        &public_path
                    } else {
                        &path
                    };
                    let mut cmd = std::process::Command::new("ssh-keygen");
                    cmd.arg("-lf").arg(inspect_path);
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        cmd.creation_flags(0x0800_0000);
                    }
                    let fingerprint = cmd
                        .output()
                        .ok()
                        .filter(|output| output.status.success())
                        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
                        .unwrap_or_else(|| "无法读取指纹".to_string());
                    keys.push(SshKeyCacheItem {
                        name,
                        full_path: path.display().to_string(),
                        has_public: public_path.exists(),
                        fingerprint,
                    });
                }
            }
        }
    }
    keys.sort_by(|a, b| a.name.cmp(&b.name));
    keys
}

pub(super) fn fetch_latest_github_release() -> Result<(String, String), String> {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args([
        "-fsSL",
        "-m",
        "8",
        "-H",
        "User-Agent: HyperShell",
        "-H",
        "Accept: application/vnd.github+json",
        "https://api.github.com/repos/watersupis/HyperShell/releases/latest",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("HTTP exit {}", out.status)
        } else {
            err
        });
    }
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "missing tag_name".to_string())?
        .to_string();
    let html_url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .unwrap_or("https://github.com/watersupis/HyperShell/releases")
        .to_string();
    Ok((tag, html_url))
}


