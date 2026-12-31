//! 外置容器管理插件：支持 Docker 与 Podman 容器列表、启停重启与日志拉取。

use anyhow::Result;
use airtermis_core::SshHostEntry;
use airtermis_plugin_api::{AirTermisPlugin, PluginDescriptor};
use airtermis_ssh::exec_ssh_command;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ContainerRuntime {
    #[default]
    Docker,
    Podman,
}

impl ContainerRuntime {
    pub fn cli(&self) -> &'static str {
        match self {
            ContainerRuntime::Docker => "docker",
            ContainerRuntime::Podman => "podman",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ContainerRuntime::Docker => "Docker",
            ContainerRuntime::Podman => "Podman",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerContainer {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub ports: String,
    #[serde(default)]
    pub runtime: ContainerRuntime,
}

pub fn fetch_containers(
    host: &SshHostEntry,
    runtime: ContainerRuntime,
) -> Result<Vec<DockerContainer>> {
    let cli = runtime.cli();
    let cmd = format!(
        "{cli} ps -a --format '{{{{.ID}}}}||{{{{.Names}}}}||{{{{.Image}}}}||{{{{.Status}}}}||{{{{.State}}}}||{{{{.Ports}}}}' 2>&1"
    );
    let out = exec_ssh_command(host, &cmd, 15)?;
    if out.exit_code != 0 {
        anyhow::bail!("{}", out.stdout.trim());
    }
    let mut list = Vec::new();
    for line in out.stdout.lines() {
        let parts: Vec<&str> = line.split("||").collect();
        if parts.len() >= 6 {
            list.push(DockerContainer {
                id: parts[0].to_string(),
                name: parts[1].to_string(),
                image: parts[2].to_string(),
                status: parts[3].to_string(),
                state: parts[4].to_string(),
                ports: parts[5].to_string(),
                runtime,
            });
        }
    }
    Ok(list)
}

fn validate_container_id(container_id: &str) -> Result<&str> {
    let trimmed = container_id.trim();
    if trimmed.is_empty()
        || trimmed.len() > 128
        || trimmed.starts_with('-')
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    {
        anyhow::bail!("Invalid container identifier: {container_id}");
    }
    Ok(trimmed)
}

pub fn container_action(
    host: &SshHostEntry,
    runtime: ContainerRuntime,
    container_id: &str,
    action: &str,
) -> Result<String> {
    let safe_id = validate_container_id(container_id)?;
    let safe_action = match action {
        "start" | "stop" | "restart" => action,
        _ => anyhow::bail!("Unsupported container action: {}", action),
    };
    let cli = runtime.cli();
    let out = exec_ssh_command(host, &format!("{cli} {safe_action} -- {safe_id}"), 20)?;
    if out.exit_code == 0 {
        Ok(format!("{cli} {safe_action} {safe_id} ok"))
    } else {
        anyhow::bail!("{}", out.stderr.trim())
    }
}

pub fn fetch_container_logs(
    host: &SshHostEntry,
    runtime: ContainerRuntime,
    container_id: &str,
    tail: usize,
) -> Result<String> {
    let safe_id = validate_container_id(container_id)?;
    let cli = runtime.cli();
    let out = exec_ssh_command(
        host,
        &format!("{cli} logs --tail {tail} -- {safe_id} 2>&1"),
        15,
    )?;
    if out.exit_code == 0 {
        Ok(out.stdout)
    } else {
        anyhow::bail!("{}", out.stdout.trim())
    }
}

pub struct DockerManagerPlugin;

impl AirTermisPlugin for DockerManagerPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor = serde_json::from_str(include_str!("../plugin.json"))
            .expect("valid docker-manager plugin.json");
        desc.builtin = false;
        desc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_shell_metacharacters_and_flag_injection_in_container_id() {
        assert!(validate_container_id("nginx_prod-1.0").is_ok());
        assert!(validate_container_id("a1b2c3d4e5f6").is_ok());
        assert!(validate_container_id("").is_err());
        assert!(validate_container_id("--privileged").is_err());
        assert!(validate_container_id("web; rm -rf /").is_err());
        assert!(validate_container_id("$(whoami)").is_err());
    }
}
