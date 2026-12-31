//! 会话生命周期管理：本地/SSH/单实例页签打开、分屏编排、会话恢复、欢迎页快速连接与录制。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn snapshot_open_sessions(&mut self) {
        let mut saved = Vec::new();
        for tab in &self.tabs {
            match &tab.body {
                TabBody::Terminal {
                    host_id: Some(hid), ..
                } => saved.push(SavedSessionTab {
                    kind: "ssh".into(),
                    target_id: hid.clone(),
                    label: tab.title.to_string(),
                }),
                TabBody::Terminal { host_id: None, .. } => {
                    if let Some(shell) = self
                        .local_shells
                        .iter()
                        .find(|s| s.label == tab.title.as_ref())
                    {
                        saved.push(SavedSessionTab {
                            kind: "local".into(),
                            target_id: shell.id.clone(),
                            label: shell.label.clone(),
                        });
                    }
                }
                TabBody::Sftp(state) => {
                    if let Some(ref hid) = state.host_id {
                        saved.push(SavedSessionTab {
                            kind: "sftp".into(),
                            target_id: hid.clone(),
                            label: tab.title.to_string(),
                        });
                    }
                }
                _ => {}
            }
        }
        self.settings.saved_sessions = saved;
        self.persist_settings();
    }

    pub(crate) fn restore_saved_sessions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let to_restore = std::mem::take(&mut self.recoverable_sessions);
        for item in to_restore {
            match item.kind.as_str() {
                "local" => {
                    if let Some(shell) = self
                        .local_shells
                        .iter()
                        .find(|s| s.id == item.target_id)
                        .cloned()
                    {
                        self.open_local_tab(shell, false, window, cx);
                    }
                }
                "ssh" => {
                    if let Some(host) = self
                        .ssh_hosts
                        .iter()
                        .find(|h| h.id == item.target_id)
                        .cloned()
                    {
                        self.open_ssh_tab(host, window, cx);
                    }
                }
                "sftp" => {
                    self.open_sftp_tab(Some(item.target_id), cx);
                }
                _ => {}
            }
        }
        cx.notify();
    }

    pub(crate) fn dismiss_saved_sessions(&mut self, cx: &mut Context<Self>) {
        self.recoverable_sessions.clear();
        self.settings.saved_sessions.clear();
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn active_terminal_palette(&self) -> airtermis_core::theme::TerminalPalette {
        resolve_terminal_palette(
            &self.settings.terminal_theme,
            &self.settings.custom_terminal_themes,
        )
    }

    #[cfg(feature = "full")]
    pub(crate) fn current_terminal_options(&self) -> TerminalOptions {
        let palette = self.active_terminal_palette();
        let mut opts = TerminalOptions::with_palette(palette);
        opts.font_size = self.settings.font_size;
        opts.font_family = self.settings.font_family.clone();
        opts.line_height_multiplier = self.settings.line_height.clamp(1.0, 2.2);
        opts.scrollback = self.settings.scrollback_lines.max(1000);
        opts.cursor_blink = self.settings.cursor_blink;
        opts.auto_highlight = self.settings.terminal_auto_highlight;
        opts.copy_on_select = self.settings.copy_on_select;
        opts
    }

    #[cfg(feature = "full")]
    fn attach_auto_recording_if_enabled(
        &self,
        base_title: &str,
        view: &Entity<NativeTerminalView>,
        cx: &mut Context<Self>,
    ) {
        if !self.settings.auto_record_sessions {
            return;
        }
        let dir = airtermis_data_dir().join("recordings");
        let _ = fs::create_dir_all(&dir);
        let safe_title: String = base_title
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let path = dir.join(format!("{safe_title}-{ts}.rec"));
        if let Ok(file) = fs::File::create(&path) {
            view.read(cx).set_recording_file(Some(file));
        }
    }

    pub(crate) fn persist_settings(&self) {
        let _ = self.storage.save_settings(&self.settings);
    }

    pub(crate) fn local_shell_color(&self, profile_id: &str) -> Option<u32> {
        self.settings
            .custom_local_profiles
            .iter()
            .find(|p| p.id == profile_id && !p.color.trim().is_empty())
            .map(|p| parse_hex_color(&p.color, 0x0284c7))
    }

    #[cfg(feature = "full")]
    pub(crate) fn open_local_tab(
        &mut self,
        profile: LocalShellProfile,
        as_split: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_local_tab_in_dir(profile, None, as_split, window, cx);
    }

    #[cfg(feature = "full")]
    pub(crate) fn open_local_tab_in_dir(
        &mut self,
        profile: LocalShellProfile,
        cwd: Option<std::path::PathBuf>,
        as_split: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_plugin_enabled("local-terminal") {
            self.push_toast(
                ToastLevel::Warning,
                "本地终端插件已停用",
                "请在「插件管理」中启用「本地终端」插件后再打开",
                cx,
            );
            cx.notify();
            return;
        }
        let options = self.current_terminal_options();
        let cols = options.cols as u16;
        let rows = options.rows as u16;

        match airtermis_terminal::spawn_local_pty_in_dir(&profile, cols, rows, cwd.as_deref()) {
            Ok(streams) => {
                let pty_master = streams.master;
                let resize_cb = move |new_cols: usize, new_rows: usize| {
                    let _ = pty_master.lock().resize(PtySize {
                        cols: new_cols.max(2) as u16,
                        rows: new_rows.max(2) as u16,
                        pixel_width: 0,
                        pixel_height: 0,
                    });
                };

                let tab_id = self.next_tab_id;
                self.next_tab_id += 1;

                let bcast_router_cb = self.broadcast_router.clone();
                let ws_weak = cx.entity().downgrade();
                let base_label_for_title = profile.label.clone();
                let view = cx.new(|cx| {
                    NativeTerminalView::new(streams.writer, streams.reader, options, cx)
                        .with_resize_callback(resize_cb)
                        .with_title_callback(move |osc_title, _w, cx| {
                            let osc_trimmed = osc_title.trim().to_string();
                            let _ = ws_weak.update(cx, |ws, cx| {
                                if !ws.settings.show_running_program_in_tab {
                                    return;
                                }
                                if let Some(tab) = ws.tabs.iter_mut().find(|t| t.id == tab_id) {
                                    tab.title = if osc_trimmed.is_empty()
                                        || osc_trimmed == base_label_for_title
                                    {
                                        base_label_for_title.clone().into()
                                    } else {
                                        format!(
                                            "{} · {}",
                                            base_label_for_title,
                                            truncate_ellipsis(&osc_trimmed, 24)
                                        )
                                        .into()
                                    };
                                    cx.notify();
                                }
                            });
                        })
                        .with_input_callback(move |bytes| {
                            let targets: Vec<std::sync::Arc<dyn Fn(&[u8]) + Send + Sync>> = {
                                let Ok(guard) = bcast_router_cb.lock() else {
                                    return;
                                };
                                if !guard.enabled || !guard.target_tabs.contains(&tab_id) {
                                    return;
                                }
                                guard
                                    .target_tabs
                                    .iter()
                                    .filter(|&&tid| tid != tab_id)
                                    .filter_map(|tid| guard.writers.get(tid).cloned())
                                    .collect()
                            };
                            for w in targets {
                                w(bytes);
                            }
                        })
                });
                let writer_handle = view.read(cx).clone_writer();
                if let Ok(mut guard) = self.broadcast_router.lock() {
                    guard.writers.insert(tab_id, writer_handle);
                }
                view.read(cx).focus_handle().clone().focus(window, cx);
                self.attach_auto_recording_if_enabled(&profile.label, &view, cx);

                let local_accent = self.local_shell_color(&profile.id);
                self.tab_opened_at.insert(tab_id, std::time::Instant::now());
                self.tabs.push(WorkspaceTab {
                    id: tab_id,
                    title: profile.label.clone().into(),
                    kind: SessionKind::Local,
                    icon_path: shell_icon(&profile.id),
                    accent_override: local_accent,
                    body: TabBody::Terminal {
                        view,
                        child: Some(streams.child),
                        host_id: None,
                    },
                });
                if self.broadcast_enabled {
                    self.broadcast_target_tabs.push(tab_id);
                    self.sync_broadcast_router();
                }
                if as_split && !self.tabs.is_empty() && self.panes.len() < 4 {
                    let target_pane = self.active_pane_id;
                    let new_pane_id = self.next_pane_id;
                    self.next_pane_id += 1;
                    self.split_root.split_leaf(target_pane, new_pane_id, self.split_vertical);
                    self.panes.push(PaneGroup {
                        id: new_pane_id,
                        tab_ids: vec![tab_id],
                        active_tab_id: Some(tab_id),
                    });
                    self.active_pane_id = new_pane_id;
                    self.active_tab_id = Some(tab_id);
                } else {
                    self.register_tab_in_pane(self.active_pane_id, tab_id);
                }
                let _ = self
                    .storage
                    .record_connection(None, &profile.label, &profile.program, "local");
                self.status_message = profile.label.into();
                self.snapshot_open_sessions();
                self.scroll_tabs_to_end(cx);
                cx.notify();
            }
            Err(err) => {
                let msg = format!("{}: {}", profile.label, err);
                let _ = self.storage.append_log("ERROR", "app", &msg, None);
                self.status_message = msg.clone().into();
                self.push_toast(ToastLevel::Error, "启动本地终端失败", msg, cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn submit_welcome_quick_connect(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let hostname = self.welcome_qc_host.read(cx).value().trim().to_string();
        if hostname.is_empty() {
            self.push_toast(
                ToastLevel::Warning,
                "信息不完整",
                "请输入主机名或 IP 地址",
                cx,
            );
            cx.notify();
            return;
        }
        let port = self
            .welcome_qc_port
            .read(cx)
            .value()
            .trim()
            .parse::<u16>()
            .unwrap_or(22);
        let username = {
            let u = self.welcome_qc_user.read(cx).value().trim().to_string();
            if u.is_empty() {
                "root".to_string()
            } else {
                u
            }
        };
        let password = {
            let p = self.welcome_qc_pass.read(cx).value().to_string();
            if p.is_empty() { None } else { Some(p) }
        };
        let entry = SshHostEntry {
            id: format!("quick-{}", Uuid::new_v4()),
            name: hostname.clone(),
            hostname,
            port,
            username,
            group_name: "QUICK".into(),
            color: String::new(),
            password,
            identity_file: None,
            passphrase: None,
        };
        self.welcome_quick_connect = false;
        self.welcome_qc_pass
            .update(cx, |inp, cx| inp.set_value(String::new(), cx));
        self.open_ssh_tab(entry, window, cx);
    }

    #[cfg(feature = "full")]
    pub(crate) fn open_ssh_tab(
        &mut self,
        host: SshHostEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_plugin_enabled("ssh") {
            self.push_toast(
                ToastLevel::Warning,
                "SSH 客户端插件已停用",
                "请在「插件管理」中启用「SSH 客户端」插件后再连接主机",
                cx,
            );
            cx.notify();
            return;
        }
        let options = self.current_terminal_options();
        let cols = options.cols as u16;
        let rows = options.rows as u16;
        let extra = self
            .settings
            .host_extras
            .get(&host.id)
            .cloned()
            .unwrap_or_default();
        let idle_secs = (self.settings.idle_disconnect_minutes > 0)
            .then_some(self.settings.idle_disconnect_minutes as u64 * 60);
        let ssh_opts = airtermis_ssh::SshSessionOptions {
            keepalive_secs: extra.keepalive_secs,
            idle_timeout_secs: idle_secs,
            env_vars: extra.env_vars.clone(),
            auto_reconnect: extra.auto_reconnect,
        };
        let streams =
            airtermis_ssh::spawn_ssh_session_with_options(host.clone(), cols, rows, ssh_opts);

        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;

        let resizer = streams.resizer;
        let bcast_router_cb = self.broadcast_router.clone();
        let ws_weak = cx.entity().downgrade();
        let base_ssh_title = format!("{}@{}", host.username, host.name);
        let host_show_cmd = extra.show_running_cmd;
        let view = cx.new(|cx| {
            NativeTerminalView::new(streams.writer, streams.reader, options, cx)
                .with_resize_callback(move |c, r| resizer(c, r))
                .with_title_callback(move |osc_title, _w, cx| {
                    let osc_trimmed = osc_title.trim().to_string();
                    let _ = ws_weak.update(cx, |ws, cx| {
                        if !ws.settings.show_running_program_in_tab || !host_show_cmd {
                            return;
                        }
                        if let Some(tab) = ws.tabs.iter_mut().find(|t| t.id == tab_id) {
                            tab.title = if osc_trimmed.is_empty() || osc_trimmed == base_ssh_title {
                                base_ssh_title.clone().into()
                            } else {
                                format!(
                                    "{} · {}",
                                    base_ssh_title,
                                    truncate_ellipsis(&osc_trimmed, 24)
                                )
                                .into()
                            };
                            cx.notify();
                        }
                    });
                })
                .with_input_callback(move |bytes| {
                    let targets: Vec<std::sync::Arc<dyn Fn(&[u8]) + Send + Sync>> = {
                        let Ok(guard) = bcast_router_cb.lock() else {
                            return;
                        };
                        if !guard.enabled || !guard.target_tabs.contains(&tab_id) {
                            return;
                        }
                        guard
                            .target_tabs
                            .iter()
                            .filter(|&&tid| tid != tab_id)
                            .filter_map(|tid| guard.writers.get(tid).cloned())
                            .collect()
                    };
                    for w in targets {
                        w(bytes);
                    }
                })
        });
        let writer_handle = view.read(cx).clone_writer();
        if let Ok(mut guard) = self.broadcast_router.lock() {
            guard.writers.insert(tab_id, writer_handle);
        }
        view.read(cx).focus_handle().clone().focus(window, cx);
        let safe_label_for_rec = format!("{}@{}", host.username, host.name);
        self.attach_auto_recording_if_enabled(&safe_label_for_rec, &view, cx);
        if extra.detect_tmux {
            let v_tmux = view.clone();
            cx.spawn(async move |_this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(1100))
                    .await;
                let _ = v_tmux.update(cx, |term, _cx| {
                    term.send_text(
                        "if command -v tmux >/dev/null 2>&1; then tmux ls 2>/dev/null || true; fi\n",
                    );
                });
            })
            .detach();
        }

        let host_accent = parse_hex_color(&host.color, 0x059669);
        self.tab_opened_at.insert(tab_id, std::time::Instant::now());
        self.tabs.push(WorkspaceTab {
            id: tab_id,
            title: format!("{}@{}", host.username, host.name).into(),
            kind: SessionKind::Ssh,
            icon_path: ICON_SERVER,
            accent_override: Some(host_accent),
            body: TabBody::Terminal {
                view,
                child: None,
                host_id: Some(host.id.clone()),
            },
        });
        if self.broadcast_enabled {
            self.broadcast_target_tabs.push(tab_id);
            self.sync_broadcast_router();
        }
        self.register_tab_in_pane(self.active_pane_id, tab_id);
        self.scroll_tabs_to_end(cx);
        let safe_label = format!("{}@{}", host.username, host.name);
        let _ = self
            .storage
            .record_connection(Some(&host.id), &host.name, &safe_label, "ssh");
        let _ = self
            .storage
            .append_log("INFO", "ssh", &format!("Opened SSH session: {safe_label}"), None);
        self.status_message = safe_label.into();
        self.snapshot_open_sessions();
        self.refresh_host_properties(host.id.clone(), cx);
        cx.notify();
    }

    pub(crate) fn open_singleton_tab(
        &mut self,
        kind: SessionKind,
        title: &'static str,
        icon_path: &'static str,
        cx: &mut Context<Self>,
    ) {
        if kind == SessionKind::Sftp {
            self.open_sftp_tab(None, cx);
            return;
        }
        if let Some(existing) = self.tabs.iter().find(|t| t.kind == kind) {
            self.active_tab_id = Some(existing.id);
            if kind == SessionKind::Logs {
                self.refresh_logs(cx);
            }
            cx.notify();
            return;
        }
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;
        let body = match kind {
            SessionKind::Monitor => TabBody::Monitor,
            SessionKind::Ops => TabBody::Ops,
            SessionKind::Containers => TabBody::Containers,
            SessionKind::Tunnels => TabBody::Tunnels,
            SessionKind::Plugins => TabBody::Plugins,
            SessionKind::Logs => TabBody::Logs,
            _ => return,
        };
        self.tabs.push(WorkspaceTab {
            id: tab_id,
            title: t(self.settings.locale, title).into(),
            kind,
            icon_path,
            accent_override: None,
            body,
        });
        self.register_tab_in_pane(self.active_pane_id, tab_id);
        self.scroll_tabs_to_end(cx);
        if kind == SessionKind::Logs {
            self.refresh_logs(cx);
        }
        cx.notify();
    }

    pub(crate) fn scroll_tabs_to_end(&self, cx: &mut Context<Self>) {
        let pane_id = self.active_pane_id;
        let handle = self.tab_scroll_for_pane(pane_id);
        handle.set_offset(gpui::point(px(-1_000_000.0), px(0.0)));
        cx.spawn(async move |this, cx| {
            // Pass 0 always notifies after layout so `<` / `>` chevrons appear/disappear;
            // subsequent passes snap to the updated final max_offset().x after chevron width settles.
            for (pass, delay_ms) in [16u64, 48, 96, 180].into_iter().enumerate() {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(delay_ms))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    let max_x: f32 = this.tab_scroll_for_pane(pane_id).max_offset().x.into();
                    let cur_x: f32 = (-f32::from(this.tab_scroll_for_pane(pane_id).offset().x)).max(0.0);
                    if max_x > 0.0 && (pass == 0 || (max_x - cur_x).abs() > 0.5) {
                        this.tab_scroll_for_pane(pane_id)
                            .set_offset(gpui::point(px(-max_x), px(0.0)));
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn scroll_sftp_bc_to_end(handle: gpui::ScrollHandle, cx: &mut Context<Self>) {
        handle.set_offset(gpui::point(px(-1_000_000.0), px(0.0)));
        cx.spawn(async move |this, cx| {
            // Pass 0 always notifies after layout so `<` / `>` chevrons update;
            // subsequent passes snap to the exact final max_offset().x once chevron width settles.
            for (pass, delay_ms) in [16u64, 48, 96, 180].into_iter().enumerate() {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(delay_ms))
                    .await;
                let _ = this.update(cx, |_this, cx| {
                    let max_x: f32 = handle.max_offset().x.into();
                    let cur_x: f32 = (-f32::from(handle.offset().x)).max(0.0);
                    if max_x > 0.0 && (pass == 0 || (max_x - cur_x).abs() > 0.5) {
                        handle.set_offset(gpui::point(px(-max_x), px(0.0)));
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn register_tab_in_pane(&mut self, pane_id: usize, tab_id: usize) {
        if let Some(pane) = self.panes.iter_mut().find(|p| p.id == pane_id) {
            if !pane.tab_ids.contains(&tab_id) {
                pane.tab_ids.push(tab_id);
            }
            pane.active_tab_id = Some(tab_id);
            self.active_pane_id = pane_id;
        } else if let Some(pane) = self.panes.first_mut() {
            if !pane.tab_ids.contains(&tab_id) {
                pane.tab_ids.push(tab_id);
            }
            pane.active_tab_id = Some(tab_id);
            self.active_pane_id = pane.id;
        }
        self.active_tab_id = Some(tab_id);
    }

    pub(crate) fn pane_for_tab(&self, tab_id: usize) -> Option<usize> {
        self.panes
            .iter()
            .find(|p| p.tab_ids.contains(&tab_id))
            .map(|p| p.id)
    }

    pub(crate) fn focus_pane(&mut self, pane_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.panes.iter().find(|p| p.id == pane_id) {
            self.active_pane_id = pane_id;
            self.active_tab_id = pane.active_tab_id;
            if let Some(tid) = pane.active_tab_id {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == tid) {
                    if let TabBody::Terminal { ref view, .. } = tab.body {
                        view.read(cx).focus_handle().clone().focus(window, cx);
                    }
                }
            }
            cx.notify();
        }
    }

    pub(crate) fn prune_empty_panes(&mut self) {
        while self.panes.len() > 1 {
            let empty_id = self
                .panes
                .iter()
                .find(|p| p.tab_ids.is_empty())
                .map(|p| p.id);
            let Some(eid) = empty_id else {
                break;
            };
            self.panes.retain(|p| p.id != eid);
            let root = self.split_root.clone();
            if let Some(next_root) = root.remove_leaf(eid) {
                self.split_root = next_root;
            }
            if self.active_pane_id == eid {
                if let Some(first) = self.panes.first() {
                    self.active_pane_id = first.id;
                    self.active_tab_id = first.active_tab_id;
                }
            }
        }
        if self.panes.len() == 1 {
            let only_id = self.panes[0].id;
            self.split_root = SplitNode::Leaf(only_id);
            self.active_pane_id = only_id;
            self.active_tab_id = self.panes[0].active_tab_id;
        }
    }

    pub(crate) fn split_pane_with_tab(
        &mut self,
        source_tab_id: usize,
        vertical: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.panes.len() >= 4 {
            self.status_message = "最多支持同时拆分 4 个窗格".into();
            cx.notify();
            return;
        }
        let source_pane_id = self
            .pane_for_tab(source_tab_id)
            .unwrap_or(self.active_pane_id);
        let source_has_multiple = self
            .panes
            .iter()
            .find(|p| p.id == source_pane_id)
            .is_some_and(|p| p.tab_ids.len() > 1);

        let new_pane_id = self.next_pane_id;
        self.next_pane_id += 1;
        self.split_root
            .split_leaf(source_pane_id, new_pane_id, vertical);

        if source_has_multiple {
            if let Some(src) = self.panes.iter_mut().find(|p| p.id == source_pane_id) {
                src.tab_ids.retain(|&id| id != source_tab_id);
                if src.active_tab_id == Some(source_tab_id) {
                    src.active_tab_id = src.tab_ids.last().copied();
                }
            }
            self.panes.push(PaneGroup {
                id: new_pane_id,
                tab_ids: vec![source_tab_id],
                active_tab_id: Some(source_tab_id),
            });
            self.active_pane_id = new_pane_id;
            self.active_tab_id = Some(source_tab_id);
            if let Some(tab) = self.tabs.iter().find(|t| t.id == source_tab_id) {
                if let TabBody::Terminal { ref view, .. } = tab.body {
                    view.read(cx).focus_handle().clone().focus(window, cx);
                }
            }
            cx.notify();
        } else {
            self.panes.push(PaneGroup {
                id: new_pane_id,
                tab_ids: Vec::new(),
                active_tab_id: None,
            });
            self.active_pane_id = new_pane_id;
            if let Some(default_shell) = self.local_shells.first().cloned() {
                self.open_local_tab(default_shell, false, window, cx);
            } else {
                cx.notify();
            }
        }
    }

    pub(crate) fn move_tab_to_pane(
        &mut self,
        tab_id: usize,
        target_pane_id: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(src_pane_id) = self.pane_for_tab(tab_id) else {
            return;
        };
        if src_pane_id == target_pane_id {
            return;
        }
        if let Some(src) = self.panes.iter_mut().find(|p| p.id == src_pane_id) {
            src.tab_ids.retain(|&id| id != tab_id);
            if src.active_tab_id == Some(tab_id) {
                src.active_tab_id = src.tab_ids.last().copied();
            }
        }
        self.register_tab_in_pane(target_pane_id, tab_id);
        self.prune_empty_panes();
        self.focus_pane(target_pane_id, window, cx);
    }

    pub(crate) fn launch_workspace_preset(
        &mut self,
        preset: &SavedWorkspacePreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before_ids: HashSet<usize> = self.tabs.iter().map(|t| t.id).collect();
        for sid in &preset.local_shell_ids {
            if let Some(sh) = self.local_shells.iter().find(|s| &s.id == sid).cloned() {
                self.open_local_tab(sh, false, window, cx);
            }
        }
        for hid in &preset.host_ids {
            if let Some(h) = self.ssh_hosts.iter().find(|x| &x.id == hid).cloned() {
                self.open_ssh_tab(h, window, cx);
            }
        }
        let opened: Vec<usize> = self
            .tabs
            .iter()
            .map(|t| t.id)
            .filter(|id| !before_ids.contains(id))
            .collect();

        if opened.len() >= 2 && preset.layout != "1col" && preset.layout != "tabs" {
            // Reset layout to distribute opened tabs across panes according to preset.layout
            let p1 = self.next_pane_id;
            self.next_pane_id += 1;
            let p2 = self.next_pane_id;
            self.next_pane_id += 1;

            // Keep pre-existing tabs in p1 along with opened[0]
            let mut p1_tabs: Vec<usize> = self
                .tabs
                .iter()
                .map(|t| t.id)
                .filter(|id| before_ids.contains(id))
                .collect();
            p1_tabs.push(opened[0]);

            match preset.layout.as_str() {
                "3col" if opened.len() >= 3 => {
                    let p3 = self.next_pane_id;
                    self.next_pane_id += 1;
                    let p3_tabs: Vec<usize> = opened[2..].to_vec();
                    self.panes = vec![
                        PaneGroup {
                            id: p1,
                            active_tab_id: Some(opened[0]),
                            tab_ids: p1_tabs,
                        },
                        PaneGroup {
                            id: p2,
                            active_tab_id: Some(opened[1]),
                            tab_ids: vec![opened[1]],
                        },
                        PaneGroup {
                            id: p3,
                            active_tab_id: p3_tabs.first().copied(),
                            tab_ids: p3_tabs,
                        },
                    ];
                    self.split_root = SplitNode::Split {
                        vertical: false,
                        ratio: 1.0 / 3.0,
                        first: Box::new(SplitNode::Leaf(p1)),
                        second: Box::new(SplitNode::Split {
                            vertical: false,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p2)),
                            second: Box::new(SplitNode::Leaf(p3)),
                        }),
                    };
                }
                "main_right" if opened.len() >= 3 => {
                    let p3 = self.next_pane_id;
                    self.next_pane_id += 1;
                    let p3_tabs: Vec<usize> = opened[2..].to_vec();
                    self.panes = vec![
                        PaneGroup {
                            id: p1,
                            active_tab_id: Some(opened[0]),
                            tab_ids: p1_tabs,
                        },
                        PaneGroup {
                            id: p2,
                            active_tab_id: Some(opened[1]),
                            tab_ids: vec![opened[1]],
                        },
                        PaneGroup {
                            id: p3,
                            active_tab_id: p3_tabs.first().copied(),
                            tab_ids: p3_tabs,
                        },
                    ];
                    self.split_root = SplitNode::Split {
                        vertical: false,
                        ratio: 0.5,
                        first: Box::new(SplitNode::Leaf(p1)),
                        second: Box::new(SplitNode::Split {
                            vertical: true,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p2)),
                            second: Box::new(SplitNode::Leaf(p3)),
                        }),
                    };
                }
                "main_bottom" => {
                    let vertical_top_bottom = true;
                    if opened.len() >= 3 {
                        let p3 = self.next_pane_id;
                        self.next_pane_id += 1;
                        let p3_tabs: Vec<usize> = opened[2..].to_vec();
                        self.panes = vec![
                            PaneGroup {
                                id: p1,
                                active_tab_id: Some(opened[0]),
                                tab_ids: p1_tabs,
                            },
                            PaneGroup {
                                id: p2,
                                active_tab_id: Some(opened[1]),
                                tab_ids: vec![opened[1]],
                            },
                            PaneGroup {
                                id: p3,
                                active_tab_id: p3_tabs.first().copied(),
                                tab_ids: p3_tabs,
                            },
                        ];
                        self.split_root = SplitNode::Split {
                            vertical: vertical_top_bottom,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p1)),
                            second: Box::new(SplitNode::Split {
                                vertical: false,
                                ratio: 0.5,
                                first: Box::new(SplitNode::Leaf(p2)),
                                second: Box::new(SplitNode::Leaf(p3)),
                            }),
                        };
                    } else {
                        self.panes = vec![
                            PaneGroup {
                                id: p1,
                                active_tab_id: Some(opened[0]),
                                tab_ids: p1_tabs,
                            },
                            PaneGroup {
                                id: p2,
                                active_tab_id: Some(opened[1]),
                                tab_ids: vec![opened[1]],
                            },
                        ];
                        self.split_root = SplitNode::Split {
                            vertical: vertical_top_bottom,
                            ratio: 0.5,
                            first: Box::new(SplitNode::Leaf(p1)),
                            second: Box::new(SplitNode::Leaf(p2)),
                        };
                    }
                }
                _ => {
                    // "2col" or fallback
                    let p2_tabs: Vec<usize> = opened[1..].to_vec();
                    self.panes = vec![
                        PaneGroup {
                            id: p1,
                            active_tab_id: Some(opened[0]),
                            tab_ids: p1_tabs,
                        },
                        PaneGroup {
                            id: p2,
                            active_tab_id: p2_tabs.first().copied(),
                            tab_ids: p2_tabs,
                        },
                    ];
                    self.split_root = SplitNode::Split {
                        vertical: false,
                        ratio: 0.5,
                        first: Box::new(SplitNode::Leaf(p1)),
                        second: Box::new(SplitNode::Leaf(p2)),
                    };
                }
            }
            self.active_pane_id = p1;
            self.active_tab_id = Some(opened[0]);
        }

        self.modal = ActiveModal::None;
        self.status_message = format!("已进入工作区: {}", preset.name).into();
        cx.notify();
    }

    pub(crate) fn select_tab(&mut self, tab_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) {
            if let Some(pid) = self.pane_for_tab(tab_id) {
                self.active_pane_id = pid;
                if let Some(pane) = self.panes.iter_mut().find(|p| p.id == pid) {
                    pane.active_tab_id = Some(tab_id);
                }
            }
            self.active_tab_id = Some(tab_id);
            if let TabBody::Terminal { ref view, .. } = tab.body {
                view.read(cx).focus_handle().clone().focus(window, cx);
            }
            if tab.kind == SessionKind::Logs {
                self.logs = self.storage.list_logs(200).unwrap_or_default();
            }
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn close_tab(&mut self, tab_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.id == tab_id) {
            if self.tabs[idx].kind == SessionKind::Plugins && self.plugins_pending_restart {
                self.modal = ActiveModal::PluginRestartRequired {
                    force_mandatory: true,
                };
                cx.notify();
                return;
            }
            let mut removed = self.tabs.remove(idx);
            self.broadcast_target_tabs.retain(|&id| id != tab_id);
            if let Ok(mut guard) = self.broadcast_router.lock() {
                guard.writers.remove(&tab_id);
            }
            self.sync_broadcast_router();
            if let TabBody::Terminal { ref mut child, .. } = removed.body {
                if let Some(mut proc_handle) = child.take() {
                    std::thread::spawn(move || {
                        let _ = proc_handle.kill();
                    });
                }
            }
            for pane in &mut self.panes {
                if let Some(pos) = pane.tab_ids.iter().position(|&id| id == tab_id) {
                    pane.tab_ids.remove(pos);
                    if pane.active_tab_id == Some(tab_id) {
                        pane.active_tab_id = pane
                            .tab_ids
                            .get(pos)
                            .copied()
                            .or_else(|| pos.checked_sub(1).and_then(|i| pane.tab_ids.get(i).copied()));
                    }
                }
            }
            self.prune_empty_panes();
            if self.split_tab_id == Some(tab_id) {
                self.split_tab_id = None;
            }
            if let Some(active_pane) = self.panes.iter().find(|p| p.id == self.active_pane_id) {
                self.active_tab_id = active_pane.active_tab_id;
            } else {
                self.active_tab_id = self.tabs.last().map(|t| t.id);
            }
            if let Some(tid) = self.active_tab_id {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == tid) {
                    if let TabBody::Terminal { ref view, .. } = tab.body {
                        view.read(cx).focus_handle().clone().focus(window, cx);
                    }
                }
            }
            self.snapshot_open_sessions();
            cx.notify();
        }
    }

    pub(crate) fn toggle_active_transcript(&mut self, cx: &mut Context<Self>) {
        let Some(active_id) = self.active_tab_id else {
            return;
        };
        let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) else {
            return;
        };
        if let TabBody::Terminal { view, .. } = &tab.body {
            let term = view.read(cx);
            if term.is_logging_transcript() {
                term.set_transcript_file(None);
                self.status_message = "已停止文本记录".into();
            } else {
                let dir = airtermis_data_dir().join("transcripts");
                let _ = fs::create_dir_all(&dir);
                let safe_title: String = tab
                    .title
                    .chars()
                    .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                    .collect();
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let path = dir.join(format!("{safe_title}-{ts}.log"));
                if let Ok(file) = fs::File::create(&path) {
                    term.set_transcript_file(Some(file));
                    self.status_message = format!("开始文本记录: {}", path.display()).into();
                }
            }
            cx.notify();
        }
    }

    pub(crate) fn toggle_active_recording(&mut self, cx: &mut Context<Self>) {
        let Some(active_id) = self.active_tab_id else {
            return;
        };
        let Some(tab) = self.tabs.iter().find(|t| t.id == active_id) else {
            return;
        };
        if let TabBody::Terminal { view, .. } = &tab.body {
            let term = view.read(cx);
            if term.is_recording() {
                term.set_recording_file(None);
                self.status_message = "已停止会话录制，可在右上角「浏览录制」中查看".into();
            } else {
                let dir = airtermis_data_dir().join("recordings");
                let _ = fs::create_dir_all(&dir);
                let safe_title: String = tab
                    .title
                    .chars()
                    .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                    .collect();
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let path = dir.join(format!("{safe_title}-{ts}.rec"));
                if let Ok(file) = fs::File::create(&path) {
                    term.set_recording_file(Some(file));
                    self.status_message = format!("正在录制会话: {}", path.display()).into();
                }
            }
            cx.notify();
        }
    }
}
