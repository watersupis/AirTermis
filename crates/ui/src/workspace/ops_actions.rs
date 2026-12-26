//! 监控/进程/容器后台定时器刷新、进程终止、容器操作、隧道启停与全局快捷键处理。

use super::*;

impl HyperShellWorkspace {
    pub(crate) fn start_monitor_timer(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let (interval, should_poll) = this
                    .read_with(cx, |this, _cx| {
                        let has_target = this.monitor_state.selected_host_id.is_some()
                            || !this.monitor_state.watched_host_ids.is_empty();
                        (
                            this.monitor_state.interval_secs.max(2),
                            has_target && !this.monitor_state.paused,
                        )
                    })
                    .unwrap_or((5, false));

                cx.background_executor()
                    .timer(std::time::Duration::from_secs(interval))
                    .await;

                if should_poll {
                    let ok = this.update(cx, |this, cx| {
                        let has_target = this.monitor_state.selected_host_id.is_some()
                            || !this.monitor_state.watched_host_ids.is_empty();
                        if !this.monitor_state.paused && has_target {
                            this.monitor_refresh_all(cx);
                        }
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn start_ops_timer(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let (interval, should_poll) = this
                    .read_with(cx, |this, _cx| {
                        let secs = this.ops_state.auto_refresh_secs;
                        let has_ops = this.tabs.iter().any(|t| t.kind == SessionKind::Ops);
                        (
                            if secs == 0 { 2 } else { secs },
                            secs > 0 && has_ops && this.ops_state.host_id.is_some() && !this.ops_state.is_loading,
                        )
                    })
                    .unwrap_or((2, false));

                cx.background_executor()
                    .timer(std::time::Duration::from_secs(interval))
                    .await;

                if should_poll {
                    let ok = this.update(cx, |this, cx| {
                        if this.ops_state.auto_refresh_secs > 0 {
                            this.ops_refresh(cx);
                        }
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn monitor_refresh_all(&mut self, cx: &mut Context<Self>) {
        if self.monitor_state.is_refreshing {
            self.monitor_state.refresh_pending = true;
            self.monitor_state.status = "正在采集，请稍候...".into();
            cx.notify();
            return;
        }
        if self.monitor_state.selected_host_id.is_none() {
            self.monitor_state.selected_host_id = self.ssh_hosts.first().map(|host| host.id.clone());
        }
        let mut target_ids: Vec<String> = Vec::new();
        if let Some(ref sel) = self.monitor_state.selected_host_id {
            target_ids.push(sel.clone());
        }
        for id in &self.monitor_state.watched_host_ids {
            if !target_ids.contains(id) {
                target_ids.push(id.clone());
            }
        }
        let targets: Vec<SshHostEntry> = target_ids
            .iter()
            .filter_map(|id| self.ssh_hosts.iter().find(|h| &h.id == id).cloned())
            .collect();
        if targets.is_empty() {
            self.monitor_state.status = "请先添加或选择 SSH 主机".into();
            self.push_toast(ToastLevel::Info, "无法刷新", "请先添加或选择 SSH 主机", cx);
            return;
        }
        self.monitor_state.is_refreshing = true;
        self.monitor_state.status = format!("正在采集 {} 台主机...", targets.len());
        cx.notify();

        cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move {
                    let mut out = Vec::new();
                    for host in targets {
                        let snap = match fetch_host_metrics(&host) {
                            Ok(m) => MonitorHostSnapshot {
                                host_name: host.name.clone(),
                                metrics: Some(m),
                                error: None,
                            },
                            Err(e) => MonitorHostSnapshot {
                                host_name: host.name.clone(),
                                metrics: None,
                                error: Some(format!("{e:#}")),
                            },
                        };
                        out.push((host.id.clone(), snap));
                    }
                    out
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let now_ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                this.monitor_state.is_refreshing = false;
                let mut snaps = Vec::new();
                for (hid, snap) in results {
                    if let Some(ref m) = snap.metrics {
                        let mem_pct = if m.mem_total_mb > 0 {
                            (m.mem_used_mb as f32 / m.mem_total_mb as f32 * 100.0).clamp(0.0, 100.0)
                        } else {
                            0.0
                        };
                        let (dr, dw, ntx, nrx) = if let Some(&(prev_ts, pr, pw, pnrx, pntx)) =
                            this.monitor_state.last_io_counters.get(&hid)
                        {
                            let dt = now_ts.saturating_sub(prev_ts).max(1) as f32;
                            (
                                m.disk_read_kb.saturating_sub(pr) as f32 / dt,
                                m.disk_write_kb.saturating_sub(pw) as f32 / dt,
                                m.net_tx_kb.saturating_sub(pntx) as f32 / dt,
                                m.net_rx_kb.saturating_sub(pnrx) as f32 / dt,
                            )
                        } else {
                            (0.0, 0.0, 0.0, 0.0)
                        };
                        this.monitor_state.last_io_counters.insert(
                            hid.clone(),
                            (now_ts, m.disk_read_kb, m.disk_write_kb, m.net_rx_kb, m.net_tx_kb),
                        );
                        let series = this.monitor_state.history.entry(hid.clone()).or_default();
                        series.push(MonitorSample {
                            ts: now_ts,
                            load1: m.load1,
                            load5: m.load5,
                            load15: m.load15,
                            cpu_pct: m.cpu_percent.clamp(0.0, 100.0),
                            mem_pct,
                            disk_read_kbs: dr,
                            disk_write_kbs: dw,
                            net_tx_kbs: ntx,
                            net_rx_kbs: nrx,
                        });
                        let cutoff = now_ts.saturating_sub(7 * 86_400);
                        series.retain(|s| s.ts >= cutoff);
                        if series.len() > 2400 {
                            let excess = series.len() - 2400;
                            series.drain(0..excess);
                        }
                    }
                    this.monitor_state.latest_by_host.insert(hid, snap.clone());
                    snaps.push(snap);
                }
                save_monitor_history(&this.monitor_state.history);
                this.monitor_state.status = format!(
                    "已更新 {} 台主机 · {}",
                    snaps.len(),
                    chrono::Local::now().format("%H:%M:%S")
                );
                this.monitor_state.snapshots = snaps;
                if std::mem::take(&mut this.monitor_state.refresh_pending) {
                    this.monitor_refresh_all(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn ops_refresh(&mut self, cx: &mut Context<Self>) {
        if self.ops_state.host_id.is_none() {
            self.ops_state.host_id = self.ssh_hosts.first().map(|host| host.id.clone());
        }
        let Some(host_id) = self.ops_state.host_id.clone() else {
            self.ops_state.status = "请先添加或选择 SSH 主机".into();
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let sub_tab = self.ops_state.sub_tab;
        self.ops_state.is_loading = true;
        self.ops_state.status = "正在加载...".into();
        cx.notify();

        self.ops_state.refresh_generation += 1;
        let generation = self.ops_state.refresh_generation;
        cx.spawn(async move |this, cx| match sub_tab {
            OpsSubTab::Processes => {
                let res = cx
                    .background_executor()
                    .spawn(async move { fetch_processes(&host) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.ops_state.refresh_generation != generation { return; }
                    this.ops_state.is_loading = false;
                    match res {
                        Ok(list) => {
                            this.ops_state.status = format!("{} 个进程 · {}", list.len(), chrono::Local::now().format("%H:%M:%S"));
                            this.ops_state.processes = list;
                        }
                        Err(e) => {
                            let emsg = format!("{e:#}");
                            this.ops_state.status = format!("Error: {emsg}");
                            this.push_toast(ToastLevel::Error, "获取进程列表失败", emsg, cx);
                        }
                    }
                    cx.notify();
                });
            }
            OpsSubTab::Ports => {
                let res = cx
                    .background_executor()
                    .spawn(async move { fetch_ports(&host) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.ops_state.refresh_generation != generation { return; }
                    this.ops_state.is_loading = false;
                    match res {
                        Ok(list) => {
                            this.ops_state.status = format!("{} 个监听端口 · {}", list.len(), chrono::Local::now().format("%H:%M:%S"));
                            this.ops_state.ports = list;
                        }
                        Err(e) => {
                            let emsg = format!("{e:#}");
                            this.ops_state.status = format!("Error: {emsg}");
                            this.push_toast(ToastLevel::Error, "获取端口列表失败", emsg, cx);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn containers_refresh(&mut self, cx: &mut Context<Self>) {
        if self.container_state.host_id.is_none() {
            self.container_state.host_id = self.ssh_hosts.first().map(|host| host.id.clone());
        }
        let Some(host_id) = self.container_state.host_id.clone() else {
            self.container_state.status = "请先选择 SSH 主机".into();
            cx.notify();
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let runtime = self.container_state.runtime;
        self.container_state.is_loading = true;
        self.container_state.status = format!("正在通过 {} 获取容器列表...", runtime.label());
        cx.notify();

        self.container_state.refresh_generation += 1;
        let generation = self.container_state.refresh_generation;
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_containers(&host, runtime) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.container_state.refresh_generation != generation { return; }
                this.container_state.is_loading = false;
                match res {
                    Ok(list) => {
                        this.container_state.status =
                            format!("{} 个 {} 容器 · {}", list.len(), runtime.label(), chrono::Local::now().format("%H:%M:%S"));
                        this.container_state.containers = list;
                    }
                    Err(e) => {
                        let emsg = format!("{e:#}");
                        this.container_state.status =
                            format!("{} 错误: {emsg}", runtime.label());
                        this.push_toast(
                            ToastLevel::Error,
                            format!("获取 {} 容器失败", runtime.label()),
                            emsg,
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn container_open_logs(
        &mut self,
        container_id: String,
        container_name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(host_id) = self.container_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let runtime = self.container_state.runtime;
        self.modal = ActiveModal::OpsDetail {
            title: format!("容器日志 · {} ({})", container_name, runtime.label()),
            rows: vec![("状态".into(), "正在拉取最近 100 行日志...".into())],
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_container_logs(&host, runtime, &container_id, 100) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let rows = match res {
                    Ok(logs) => {
                        let lines: Vec<(String, String)> = logs
                            .lines()
                            .enumerate()
                            .map(|(i, l)| (format!("{:>3}", i + 1), l.to_string()))
                            .collect();
                        if lines.is_empty() {
                            vec![("提示".into(), "该容器暂无日志输出".into())]
                        } else {
                            lines
                        }
                    }
                    Err(e) => vec![("错误".into(), format!("{e:#}"))],
                };
                if let ActiveModal::OpsDetail {
                    rows: ref mut modal_rows,
                    ..
                } = this.modal
                {
                    *modal_rows = rows;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn ops_open_pid_detail_modal(&mut self, pid: u32, cx: &mut Context<Self>) {
        let proc_opt = self
            .ops_state
            .processes
            .iter()
            .find(|p| p.pid == pid)
            .cloned();
        let mut rows = Vec::new();
        rows.push(("PID".to_string(), pid.to_string()));
        if let Some(p) = proc_opt {
            rows.push(("用户".to_string(), p.user));
            rows.push(("CPU %".to_string(), format!("{}%", p.cpu)));
            rows.push(("内存 %".to_string(), format!("{}%", p.mem)));
            rows.push(("运行时长".to_string(), p.elapsed));
            rows.push(("工作目录".to_string(), "正在获取...".to_string()));
            rows.push(("完整命令行".to_string(), p.command));
        } else {
            rows.push(("工作目录".to_string(), "正在获取...".to_string()));
        }

        self.modal = ActiveModal::OpsDetail {
            title: format!("进程详情 · PID {pid}"),
            rows,
        };
        cx.notify();

        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_process_cwd(&host, pid) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let cwd_str = match res {
                    Ok(info) => info,
                    Err(e) => format!("获取失败: {e:#}"),
                };
                this.ops_state.selected_pid_detail = Some(format!("PID {pid}: {cwd_str}"));
                if let ActiveModal::OpsDetail { ref mut rows, .. } = this.modal {
                    if let Some(row) = rows.iter_mut().find(|(k, _)| k == "工作目录") {
                        row.1 = cwd_str;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ops_open_port_detail_modal(
        &mut self,
        pid: Option<u32>,
        proto: String,
        local_addr: String,
        port: String,
        program: String,
        pid_str: String,
        state: String,
        cx: &mut Context<Self>,
    ) {
        let rows = vec![
            ("协议".to_string(), proto),
            ("监听地址".to_string(), local_addr),
            ("端口".to_string(), port.clone()),
            ("占用程序".to_string(), program),
            ("PID".to_string(), pid_str),
            ("状态".to_string(), state),
            (
                "程序目录".to_string(),
                if pid.is_some() {
                    "正在获取...".to_string()
                } else {
                    "—".to_string()
                },
            ),
        ];

        self.modal = ActiveModal::OpsDetail {
            title: format!("端口详情 · :{port}"),
            rows,
        };
        cx.notify();

        let Some(pid_num) = pid else {
            return;
        };
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_process_cwd(&host, pid_num) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let cwd_str = match res {
                    Ok(info) => info,
                    Err(e) => format!("获取失败: {e:#}"),
                };
                this.ops_state.selected_pid_detail = Some(format!("PID {pid_num}: {cwd_str}"));
                if let ActiveModal::OpsDetail { ref mut rows, .. } = this.modal {
                    if let Some(row) = rows.iter_mut().find(|(k, _)| k == "程序目录") {
                        row.1 = cwd_str;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn ops_inspect_pid(&mut self, pid: u32, cx: &mut Context<Self>) {
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        self.ops_state.selected_pid_detail = Some(format!("Inspecting PID {pid}..."));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { fetch_process_cwd(&host, pid) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.ops_state.selected_pid_detail = Some(match res {
                    Ok(info) => format!("PID {pid}: {info}"),
                    Err(e) => format!("PID {pid}: {e:#}"),
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn ops_kill_pid(&mut self, pid: u32, force: bool, cx: &mut Context<Self>) {
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        self.ops_state.status = format!("Sending signal to PID {pid}...");
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { kill_remote_process(&host, pid, force) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(msg) => {
                    this.ops_state.status = msg;
                    this.ops_refresh(cx);
                }
                Err(e) => {
                    let emsg = format!("{e:#}");
                    this.ops_state.status = format!("Kill failed: {emsg}");
                    this.push_toast(ToastLevel::Error, "结束进程失败", format!("PID {pid}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn ops_docker_action(
        &mut self,
        container_id: String,
        action: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(host_id) = self.container_state.host_id.clone() else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let runtime = self.container_state.runtime;
        self.container_state.status = format!("正在执行 {} {action}...", runtime.cli());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { container_action(&host, runtime, &container_id, action) })
                .await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(msg) => {
                    this.container_state.status = msg;
                    this.containers_refresh(cx);
                }
                Err(e) => {
                    let emsg = format!("{e:#}");
                    this.container_state.status = format!("{} {action} 失败: {emsg}", runtime.label());
                    this.push_toast(ToastLevel::Error, "容器操作失败", format!("{action}: {emsg}"), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn toggle_tunnel(&mut self, profile: TunnelProfile, cx: &mut Context<Self>) {
        if let Some(mut handle) = self.active_tunnels.remove(&profile.id) {
            handle.stop();
            self.ops_state.status = format!("Stopped tunnel {}", profile.name);
            let _ = self
                .storage
                .append_log("INFO", "tunnel", &self.ops_state.status, None);
            cx.notify();
            return;
        }
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == profile.host_id).cloned() else {
            self.ops_state.status = "Tunnel host not found".into();
            cx.notify();
            return;
        };
        match start_local_tunnel(host, profile.clone()) {
            Ok(handle) => {
                self.ops_state.status = format!(
                    "Tunnel {} active: {}:{} -> {}:{}",
                    profile.name,
                    profile.local_host,
                    profile.local_port,
                    profile.remote_host,
                    profile.remote_port
                );
                let _ = self
                    .storage
                    .append_log("INFO", "tunnel", &self.ops_state.status, None);
                self.active_tunnels.insert(profile.id, handle);
            }
            Err(e) => {
                self.ops_state.status = format!("Tunnel start failed: {e:#}");
            }
        }
        cx.notify();
    }

    pub(crate) fn create_sample_tunnel(&mut self, cx: &mut Context<Self>) {
        let Some(host_id) = self.ops_state.host_id.clone() else {
            return;
        };
        let next_port = 18080 + (self.tunnels.len() as u16);
        let profile = TunnelProfile {
            id: Uuid::new_v4().to_string(),
            host_id,
            name: format!("Local Forward :{next_port}"),
            local_host: "127.0.0.1".into(),
            local_port: next_port,
            remote_host: "127.0.0.1".into(),
            remote_port: 80,
        };
        let _ = self.storage.upsert_tunnel(&profile);
        self.tunnels = self.storage.list_tunnels().unwrap_or_default();
        self.ops_state.status = format!("Added tunnel {}", profile.name);
        cx.notify();
    }
}

pub(super) fn monitor_history_path() -> PathBuf {
    hypershell_data_dir().join("monitor_history.json")
}

pub(super) fn load_monitor_history() -> HashMap<String, Vec<MonitorSample>> {
    let p = monitor_history_path();
    let Ok(raw) = fs::read_to_string(&p) else {
        return HashMap::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub(super) fn save_monitor_history(history: &HashMap<String, Vec<MonitorSample>>) {
    let p = monitor_history_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(history) {
        let _ = fs::write(&p, json);
    }
}

