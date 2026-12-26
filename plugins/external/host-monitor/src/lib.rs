//! 外置主机性能监控插件：SSH 采样 CPU/内存/磁盘/网络指标与历史曲线数据。

use anyhow::Result;
use hypershell_core::SshHostEntry;
use hypershell_plugin_api::{HyperShellPlugin, PluginDescriptor};
use hypershell_ssh::exec_ssh_command;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostMetrics {
    pub hostname: String,
    pub cpu_percent: f32,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
    pub disk_percent: f32,
    pub load_avg: String,
    pub uptime: String,
    #[serde(default)]
    pub load1: f32,
    #[serde(default)]
    pub load5: f32,
    #[serde(default)]
    pub load15: f32,
    #[serde(default)]
    pub cpu_cores: u32,
    #[serde(default)]
    pub disk_read_kb: u64,
    #[serde(default)]
    pub disk_write_kb: u64,
    #[serde(default)]
    pub net_rx_kb: u64,
    #[serde(default)]
    pub net_tx_kb: u64,
}

pub fn fetch_host_metrics(host: &SshHostEntry) -> Result<HostMetrics> {
    let script = r#"
echo "HOST:$(hostname)"
echo "LOAD:$(cat /proc/loadavg 2>/dev/null | awk '{print $1" "$2" "$3}')"
echo "CORES:$(nproc 2>/dev/null || echo 1)"
echo "UP:$(uptime -p 2>/dev/null || uptime | sed 's/.*up //' | sed 's/,.*//')"
echo "MEM:$(free -m 2>/dev/null | awk '/Mem:/ {print $3" "$2}')"
echo "DISK:$(df -P / 2>/dev/null | awk 'NR==2 {gsub("%","",$5); print $5}')"
echo "CPU:$(top -bn1 2>/dev/null | awk -F'[, ]+' '/Cpu\(s\)/ {for(i=1;i<=NF;i++) if($i=="id") print 100-$(i-1)}' | head -n1)"
echo "DISKIO:$(awk '$3 ~ /^(sd[a-z]|vd[a-z]|xvd[a-z]|nvme[0-9]+n[0-9]+)$/ {r+=$6; w+=$10} END {printf "%u %u", r/2, w/2}' /proc/diskstats 2>/dev/null)"
echo "NETIO:$(awk 'NR>2 && $1 !~ /^lo:/ {gsub(":","",$1); rx+=$2; tx+=$10} END {printf "%u %u", rx/1024, tx/1024}' /proc/net/dev 2>/dev/null)"
"#;
    let out = exec_ssh_command(host, script, 15)?;
    let mut metrics = HostMetrics {
        hostname: host.name.clone(),
        cpu_percent: 0.0,
        mem_used_mb: 0,
        mem_total_mb: 0,
        disk_percent: 0.0,
        load_avg: "—".into(),
        uptime: "—".into(),
        load1: 0.0,
        load5: 0.0,
        load15: 0.0,
        cpu_cores: 1,
        disk_read_kb: 0,
        disk_write_kb: 0,
        net_rx_kb: 0,
        net_tx_kb: 0,
    };
    for line in out.stdout.lines() {
        if let Some(v) = line.strip_prefix("HOST:") {
            if !v.trim().is_empty() {
                metrics.hostname = v.trim().to_string();
            }
        } else if let Some(v) = line.strip_prefix("LOAD:") {
            if !v.trim().is_empty() {
                metrics.load_avg = v.trim().to_string();
                let parts: Vec<&str> = v.split_whitespace().collect();
                if parts.len() >= 3 {
                    metrics.load1 = parts[0].parse().unwrap_or(0.0);
                    metrics.load5 = parts[1].parse().unwrap_or(0.0);
                    metrics.load15 = parts[2].parse().unwrap_or(0.0);
                }
            }
        } else if let Some(v) = line.strip_prefix("CORES:") {
            metrics.cpu_cores = v.trim().parse().unwrap_or(1).max(1);
        } else if let Some(v) = line.strip_prefix("UP:") {
            if !v.trim().is_empty() {
                metrics.uptime = v.trim().to_string();
            }
        } else if let Some(v) = line.strip_prefix("MEM:") {
            let parts: Vec<&str> = v.split_whitespace().collect();
            if parts.len() >= 2 {
                metrics.mem_used_mb = parts[0].parse().unwrap_or(0);
                metrics.mem_total_mb = parts[1].parse().unwrap_or(0);
            }
        } else if let Some(v) = line.strip_prefix("DISK:") {
            metrics.disk_percent = v.trim().parse().unwrap_or(0.0);
        } else if let Some(v) = line.strip_prefix("CPU:") {
            metrics.cpu_percent = v.trim().parse().unwrap_or(0.0);
        } else if let Some(v) = line.strip_prefix("DISKIO:") {
            let parts: Vec<&str> = v.split_whitespace().collect();
            if parts.len() >= 2 {
                metrics.disk_read_kb = parts[0].parse().unwrap_or(0);
                metrics.disk_write_kb = parts[1].parse().unwrap_or(0);
            }
        } else if let Some(v) = line.strip_prefix("NETIO:") {
            let parts: Vec<&str> = v.split_whitespace().collect();
            if parts.len() >= 2 {
                metrics.net_rx_kb = parts[0].parse().unwrap_or(0);
                metrics.net_tx_kb = parts[1].parse().unwrap_or(0);
            }
        }
    }
    Ok(metrics)
}

pub struct HostMonitorPlugin;

impl HyperShellPlugin for HostMonitorPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor = serde_json::from_str(include_str!("../plugin.json"))
            .expect("valid host-monitor plugin.json");
        desc.builtin = false;
        desc
    }
}
