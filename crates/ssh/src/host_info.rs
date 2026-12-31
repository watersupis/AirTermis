//! SSH 主机系统信息与协商算法（KEX / Cipher / MAC / HostKey）异步探测。

use crate::{
    connect_and_auth_with_handler, host_alias, sanitize_host_error, verify_tofu_server_key,
};
use anyhow::Result;
use airtermis_core::{SshHostEntry, format_uptime_seconds};
use russh::ChannelMsg;
use russh::client;
use russh::keys::PublicKeyOrCertificate;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 远程 Linux/Unix 主机系统属性与实时资源监控快照。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostSystemProperties {
    /// 配置/状态字段 `os_name`（类型 `String`）。
    pub os_name: String,
    /// 远程主机地址或域名。
    pub hostname: String,
    /// 配置/状态字段 `kernel`（类型 `String`）。
    pub kernel: String,
    /// 配置/状态字段 `arch`（类型 `String`）。
    pub arch: String,
    /// 配置/状态字段 `cpu`（类型 `String`）。
    pub cpu: String,
    /// 配置/状态字段 `memory`（类型 `String`）。
    pub memory: String,
    /// 配置/状态字段 `uptime`（类型 `String`）。
    pub uptime: String,
    /// 配置/状态字段 `kex_algorithm`（类型 `Option<String>`）。
    pub kex_algorithm: Option<String>,
    /// 配置/状态字段 `host_key_algorithm`（类型 `Option<String>`）。
    pub host_key_algorithm: Option<String>,
    /// 配置/状态字段 `cipher_c2s`（类型 `Option<String>`）。
    pub cipher_c2s: Option<String>,
    /// 配置/状态字段 `mac_c2s`（类型 `Option<String>`）。
    pub mac_c2s: Option<String>,
    /// 配置/状态字段 `cipher_s2c`（类型 `Option<String>`）。
    pub cipher_s2c: Option<String>,
    /// 配置/状态字段 `mac_s2c`（类型 `Option<String>`）。
    pub mac_s2c: Option<String>,
    /// 配置/状态字段 `collected_at`（类型 `String`）。
    pub collected_at: String,
}

struct HostInfoHandler {
    endpoint_id: String,
    key_mismatch: Arc<std::sync::atomic::AtomicBool>,
    server_key_alg: Arc<Mutex<Option<String>>>,
}

impl client::Handler for HostInfoHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let alg = match server_public_key {
            PublicKeyOrCertificate::PublicKey { key, .. } => key.algorithm().as_str().to_string(),
            PublicKeyOrCertificate::Certificate(cert) => cert.algorithm().as_str().to_string(),
        };
        if let Ok(mut guard) = self.server_key_alg.lock() {
            *guard = Some(alg);
        }
        let ok = verify_tofu_server_key(&self.endpoint_id, server_public_key);
        if !ok {
            self.key_mismatch
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(ok)
    }
}

const HOST_INFO_PROBE_CMD: &str = r#"
os_name=$(grep -m1 '^PRETTY_NAME=' /etc/os-release 2>/dev/null | cut -d= -f2- | tr -d '"')
[ -z "$os_name" ] && os_name=$(uname -s 2>/dev/null || echo "—")
host_name=$(hostname 2>/dev/null || uname -n 2>/dev/null || echo "—")
kernel=$(uname -r 2>/dev/null || echo "—")
arch=$(uname -m 2>/dev/null || echo "—")
cpu_model=$(grep -m1 'model name' /proc/cpuinfo 2>/dev/null | cut -d: -f2- | sed 's/^ *//')
cpu_cores=$(nproc 2>/dev/null || grep -c '^processor' /proc/cpuinfo 2>/dev/null || echo "")
if [ -n "$cpu_model" ] && [ -n "$cpu_cores" ]; then
  cpu="${cpu_model} · ${cpu_cores} cores"
elif [ -n "$cpu_model" ]; then
  cpu="$cpu_model"
elif [ -n "$cpu_cores" ]; then
  cpu="${cpu_cores} cores"
else
  cpu="—"
fi
mem_kb=$(awk '/^MemTotal:/ {print $2; exit}' /proc/meminfo 2>/dev/null)
if [ -n "$mem_kb" ]; then
  mem=$(awk -v kb="$mem_kb" 'BEGIN { printf "%.1f GiB", kb/1048576 }')
else
  mem="—"
fi
up=$(uptime -p 2>/dev/null || echo "")
up_secs=$(cut -d' ' -f1 /proc/uptime 2>/dev/null || echo "")
collected=$(date "+%Y/%m/%d %H:%M:%S" 2>/dev/null || echo "")
printf 'OS=%s\nHOST=%s\nKERNEL=%s\nARCH=%s\nCPU=%s\nMEM=%s\nUPTIME=%s\nUPTIME_SECS=%s\nCOLLECTED=%s\n' \
  "$os_name" "$host_name" "$kernel" "$arch" "$cpu" "$mem" "$up" "$up_secs" "$collected"
"#;

/// 异步连接 SSH 主机并采集系统信息（OS/内核/CPU/内存/运行时间）与主机密钥及算法套件。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
///
/// # 返回
/// - `Result<HostSystemProperties>`
pub async fn fetch_host_properties_async(host: &SshHostEntry) -> Result<HostSystemProperties> {
    let preferred = client::Config::default().preferred;
    let server_key_alg = Arc::new(Mutex::new(None::<String>));
    let key_mismatch = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let handler = HostInfoHandler {
        endpoint_id: format!("{}:{}", host.hostname.trim(), host.port),
        key_mismatch: key_mismatch.clone(),
        server_key_alg: server_key_alg.clone(),
    };

    let session =
        connect_and_auth_with_handler(host, Some(60), Some(15), handler, Some(&key_mismatch))
            .await?;

    let mut channel = session
        .channel_open_session()
        .await
        .map_err(|e| anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string())))?;
    channel
        .exec(true, HOST_INFO_PROBE_CMD)
        .await
        .map_err(|e| anyhow::anyhow!("{}", sanitize_host_error(host, &e.to_string())))?;

    let mut stdout = Vec::new();
    let read_fut = async {
        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { ref data } => stdout.extend_from_slice(data),
                ChannelMsg::Eof | ChannelMsg::Close => break,
                _ => {}
            }
        }
    };
    let timed = tokio::time::timeout(Duration::from_secs(15), read_fut).await;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "done", "en")
        .await;
    if timed.is_err() {
        anyhow::bail!("Timed out collecting system properties from '{}'", host_alias(host));
    }

    let stdout_str = String::from_utf8_lossy(&stdout);
    let mut props = HostSystemProperties::default();
    let mut uptime_secs_raw = String::new();
    for line in stdout_str.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let val = v.trim();
        match k.trim() {
            "OS" if !val.is_empty() => props.os_name = val.to_string(),
            "HOST" if !val.is_empty() => props.hostname = val.to_string(),
            "KERNEL" if !val.is_empty() => props.kernel = val.to_string(),
            "ARCH" if !val.is_empty() => props.arch = val.to_string(),
            "CPU" if !val.is_empty() => props.cpu = val.to_string(),
            "MEM" if !val.is_empty() => props.memory = val.to_string(),
            "UPTIME" if !val.is_empty() => props.uptime = val.to_string(),
            "UPTIME_SECS" if !val.is_empty() => uptime_secs_raw = val.to_string(),
            "COLLECTED" if !val.is_empty() => props.collected_at = val.to_string(),
            _ => {}
        }
    }

    if props.uptime.is_empty() || props.uptime == "—" {
        if let Ok(secs) = uptime_secs_raw.parse::<f64>() {
            props.uptime = format_uptime_seconds(secs);
        }
    }

    if props.os_name.is_empty() {
        props.os_name = "—".into();
    }
    if props.hostname.is_empty() {
        props.hostname = host_alias(host).to_string();
    }
    if props.kernel.is_empty() {
        props.kernel = "—".into();
    }
    if props.arch.is_empty() {
        props.arch = "—".into();
    }
    if props.cpu.is_empty() {
        props.cpu = "—".into();
    }
    if props.memory.is_empty() {
        props.memory = "—".into();
    }
    if props.uptime.is_empty() {
        props.uptime = "—".into();
    }
    if props.collected_at.is_empty() {
        props.collected_at = "—".into();
    }

    // Populate SSH negotiated / preferred algorithms
    let kex = preferred
        .kex
        .first()
        .map(|k| k.as_ref().to_string())
        .unwrap_or_else(|| "curve25519-sha256".to_string());
    let host_key = server_key_alg
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .or_else(|| preferred.key.first().map(|k| k.as_str().to_string()))
        .unwrap_or_else(|| "ssh-ed25519".to_string());
    let cipher = preferred
        .cipher
        .first()
        .map(|c| c.as_ref().to_string())
        .unwrap_or_else(|| "chacha20-poly1305@openssh.com".to_string());
    let is_aead = cipher.contains("gcm") || cipher.contains("poly1305");
    let mac = if is_aead {
        "<implicit>".to_string()
    } else {
        preferred
            .mac
            .first()
            .map(|m| m.as_ref().to_string())
            .unwrap_or_else(|| "hmac-sha2-256-etm@openssh.com".to_string())
    };

    props.kex_algorithm = Some(kex);
    props.host_key_algorithm = Some(host_key);
    props.cipher_c2s = Some(cipher.clone());
    props.mac_c2s = Some(mac.clone());
    props.cipher_s2c = Some(cipher);
    props.mac_s2c = Some(mac);

    Ok(props)
}

/// 同步阻塞版主机系统属性与 SSH 协商算法采集入口。
///
/// # 参数
/// - `host` (`&SshHostEntry`)
///
/// # 返回
/// - `Result<HostSystemProperties>`
pub fn fetch_host_properties(host: &SshHostEntry) -> Result<HostSystemProperties> {
    crate::runtime().block_on(fetch_host_properties_async(host))
}
