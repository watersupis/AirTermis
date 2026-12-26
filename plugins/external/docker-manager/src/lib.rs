//! 外置容器管理插件：支持 Docker 与 Podman 容器列表、启停重启与日志拉取。

use anyhow::Result;
use hypershell_core::SshHostEntry;
use hypershell_plugin_api::{HyperShellPlugin, PluginDescriptor};
use hypershell_ssh::exec_ssh_command;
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

pub fn fetch_docker_containers(host: &SshHostEntry) -> Result<Vec<DockerContainer>> {
    fetch_containers(host, ContainerRuntime::Docker)
}

pub fn container_action(
    host: &SshHostEntry,
    runtime: ContainerRuntime,
    container_id: &str,
    action: &str,
) -> Result<String> {
    let safe_action = match action {
        "start" | "stop" | "restart" => action,
        _ => anyhow::bail!("Unsupported container action: {}", action),
    };
    let cli = runtime.cli();
    let out = exec_ssh_command(host, &format!("{cli} {safe_action} {container_id}"), 20)?;
    if out.exit_code == 0 {
        Ok(format!("{cli} {safe_action} {container_id} ok"))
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
    let cli = runtime.cli();
    let out = exec_ssh_command(
        host,
        &format!("{cli} logs --tail {tail} {container_id} 2>&1"),
        15,
    )?;
    if out.exit_code == 0 {
        Ok(out.stdout)
    } else {
        anyhow::bail!("{}", out.stdout.trim())
    }
}

pub fn docker_action(host: &SshHostEntry, container_id: &str, action: &str) -> Result<String> {
    container_action(host, ContainerRuntime::Docker, container_id, action)
}

pub struct DockerManagerPlugin;

impl HyperShellPlugin for DockerManagerPlugin {
    fn descriptor(&self) -> PluginDescriptor {
        let mut desc: PluginDescriptor = serde_json::from_str(include_str!("../plugin.json"))
            .expect("valid docker-manager plugin.json");
        desc.builtin = false;
        desc
    }
}
