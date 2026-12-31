//! SQLite 嵌入式本地存储引擎：主机凭据、连接历史、隧道配置、系统日志、全局 SFTP 操作记录与 Electron 历史库迁移。

use anyhow::{Context, Result};
use chrono::Local;
use airtermis_core::{
    AppSettings, SshHostEntry, SystemLogEntry, TunnelProfile, config_dir, db_path, load_settings,
    load_ssh_hosts,
};
use parking_lot::Mutex;
use rusqlite::{Connection, OpenFlags, params};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use uuid::Uuid;

const ENC_PREFIX: &str = "enc:v1:";
const MAX_SYSTEM_LOGS: i64 = 5_000;
const MAX_CONNECTION_HISTORY: i64 = 2_000;

fn local_vault_key() -> &'static [u8; 32] {
    static KEY: OnceLock<[u8; 32]> = OnceLock::new();
    KEY.get_or_init(|| {
        let key_path = config_dir().join(".vault.key");
        if let Ok(raw) = fs::read(&key_path) {
            if raw.len() == 32 {
                let mut arr = [0u8; 32];
                arr.copy_from_slice(&raw);
                return arr;
            }
        }
        let seed_a = Uuid::new_v4();
        let seed_b = Uuid::new_v4();
        let mut hasher = Sha256::new();
        hasher.update(seed_a.as_bytes());
        hasher.update(seed_b.as_bytes());
        let generated: [u8; 32] = hasher.finalize().into();
        if let Some(parent) = key_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&key_path, generated);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
        }
        generated
    })
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for i in (0..s.len()).step_by(2) {
        out.push(u8::from_str_radix(&s[i..i + 2], 16).ok()?);
    }
    Some(out)
}

fn xor_keystream(key: &[u8; 32], nonce: &[u8; 16], data: &[u8], domain: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (counter, chunk) in data.chunks(32).enumerate() {
        let mut h = Sha256::new();
        h.update(domain);
        h.update(key);
        h.update(nonce);
        h.update((counter as u64).to_le_bytes());
        let block = h.finalize();
        for (b, k) in chunk.iter().zip(block.iter()) {
            out.push(b ^ k);
        }
    }
    out
}

fn compute_mac(key: &[u8; 32], nonce: &[u8; 16], ciphertext: &[u8], domain: &[u8]) -> [u8; 16] {
    let mut h = Sha256::new();
    h.update(domain);
    h.update(key);
    h.update(nonce);
    h.update(ciphertext);
    let full = h.finalize();
    let mut tag = [0u8; 16];
    tag.copy_from_slice(&full[..16]);
    tag
}

fn seal_secret(plain: &Option<String>) -> Option<String> {
    let text = plain.as_deref()?;
    if text.is_empty() {
        return Some(String::new());
    }
    if text.starts_with(ENC_PREFIX) {
        return Some(text.to_string());
    }
    let key = local_vault_key();
    let nonce = *Uuid::new_v4().as_bytes();
    let cipher = xor_keystream(key, &nonce, text.as_bytes(), b"airtermis-ctr-v1");
    let mac = compute_mac(key, &nonce, &cipher, b"airtermis-mac-v1");
    Some(format!(
        "{ENC_PREFIX}{}:{}:{}",
        hex_encode(&nonce),
        hex_encode(&cipher),
        hex_encode(&mac)
    ))
}

fn unseal_secret(stored: Option<String>) -> Option<String> {
    let raw = stored?;
    let Some(rest) = raw.strip_prefix(ENC_PREFIX) else {
        // 透明兼容旧版明文凭据
        return Some(raw);
    };
    let mut parts = rest.splitn(3, ':');
    let nonce_vec = hex_decode(parts.next()?)?;
    let cipher_vec = hex_decode(parts.next()?)?;
    let mac_vec = hex_decode(parts.next()?)?;
    if nonce_vec.len() != 16 || mac_vec.len() != 16 {
        return None;
    }
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&nonce_vec);
    let key = local_vault_key();
    for (mac_domain, ctr_domain) in [
        (b"airtermis-mac-v1".as_slice(), b"airtermis-ctr-v1".as_slice()),
        // 向后兼容旧版 OxTermis 加密凭据
        (b"oxtermis-mac-v1".as_slice(), b"oxtermis-ctr-v1".as_slice()),
    ] {
        let expected_mac = compute_mac(key, &nonce, &cipher_vec, mac_domain);
        let mut diff = 0u8;
        for (&a, &b) in mac_vec.iter().zip(expected_mac.iter()) {
            diff |= a ^ b;
        }
        if diff == 0 {
            let plain = xor_keystream(key, &nonce, &cipher_vec, ctr_domain);
            return String::from_utf8(plain).ok();
        }
    }
    None
}

/// 单次 SSH 主机连接历史记录条目。
#[derive(Debug, Clone)]
pub struct ConnectionHistoryEntry {
    /// 唯一标识符。
    pub id: i64,
    /// 配置/状态字段 `host_id`（类型 `Option<String>`）。
    pub host_id: Option<String>,
    /// 配置/状态字段 `host_name`（类型 `String`）。
    pub host_name: String,
    /// 配置/状态字段 `target`（类型 `String`）。
    pub target: String,
    /// 配置/状态字段 `kind`（类型 `String`）。
    pub kind: String,
    /// 配置/状态字段 `connected_at`（类型 `String`）。
    pub connected_at: String,
}

/// 基于 SQLite（WAL 模式）的线程安全本地持久化存储封装。
#[derive(Clone)]
pub struct Storage {
    conn: Arc<Mutex<Connection>>,
}

impl Storage {
    /// 使用 SQLite 在线备份 API 将当前数据库完整热备到目标路径。
    ///
    /// # 参数
    /// - `path` (`&Path`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn backup_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = self.conn.lock();
        conn.backup(rusqlite::MAIN_DB, path, None::<fn(rusqlite::backup::Progress)>)
            .with_context(|| format!("Failed to back up database to {:?}", path))
    }

    /// 从指定备份文件恢复当前 SQLite 数据库内容。
    ///
    /// # 参数
    /// - `path` (`&Path`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn restore_from(&self, path: &Path) -> Result<()> {
        let mut conn = self.conn.lock();
        conn.restore(rusqlite::MAIN_DB, path, None::<fn(rusqlite::backup::Progress)>)
            .with_context(|| format!("Failed to restore database from {:?}", path))
    }

    /// 打开默认路径下的 SQLite 存储实例，并自动建表与迁移旧数据。
    ///
    /// # 返回
    /// - `Result<Self>`
    pub fn open_default() -> Result<Self> {
        let path = db_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config dir {:?}", parent))?;
        }
        Self::open_at(&path)
    }

    /// 在指定路径打开或初始化 SQLite 存储实例。
    ///
    /// # 参数
    /// - `path` (`&Path`)
    ///
    /// # 返回
    /// - `Result<Self>`
    pub fn open_at(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)
            .with_context(|| format!("Failed to open SQLite database at {:?}", path))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS hosts (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                hostname TEXT NOT NULL,
                port INTEGER NOT NULL DEFAULT 22,
                username TEXT NOT NULL,
                group_name TEXT NOT NULL DEFAULT 'UNGROUPED',
                color TEXT NOT NULL DEFAULT '',
                password TEXT,
                identity_file TEXT,
                passphrase TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS tunnels (
                id TEXT PRIMARY KEY,
                host_id TEXT NOT NULL,
                name TEXT NOT NULL,
                local_host TEXT NOT NULL DEFAULT '127.0.0.1',
                local_port INTEGER NOT NULL,
                remote_host TEXT NOT NULL DEFAULT '127.0.0.1',
                remote_port INTEGER NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS system_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                level TEXT NOT NULL,
                source TEXT NOT NULL,
                message TEXT NOT NULL,
                detail TEXT
            );
            CREATE TABLE IF NOT EXISTS connection_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                host_id TEXT,
                host_name TEXT NOT NULL,
                target TEXT NOT NULL,
                kind TEXT NOT NULL,
                connected_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS host_properties (
                host_id TEXT PRIMARY KEY,
                json_data TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );",
        )?;

        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        storage.migrate_legacy_files_if_needed()?;
        Ok(storage)
    }

    /// 探测旧版 Electron HyperShell 的数据库路径（用于首次自动导入主机）。
    ///
    /// # 返回
    /// - `Option<PathBuf>`
    pub fn electron_hypershell_db_path() -> Option<PathBuf> {
        let base = dirs::config_dir()?;
        let self_db = db_path();
        let candidates = [
            base.join("@hypershell").join("desktop").join("hypershell.db"),
            base.join("HyperShell").join("hypershell.db"),
            base.join("OxTermis").join("oxtermis.db"),
            base.join("AirTermis").join("airtermis.db"),
        ];
        candidates
            .into_iter()
            .find(|p| p != &self_db && p.exists())
    }

    fn map_electron_color(raw: Option<&str>) -> String {
        match raw.unwrap_or("").trim().to_ascii_lowercase().as_str() {
            "red" => "#ef4444",
            "orange" => "#f97316",
            "yellow" => "#d97706",
            "green" => "#059669",
            "blue" => "#2563eb",
            "cyan" => "#0891b2",
            "purple" => "#7c3aed",
            "pink" => "#db2777",
            hex if hex.starts_with('#') => return hex.to_string(),
            _ => "",
        }
        .to_string()
    }

    /// 从旧版 Electron AirTermis 数据库导入主机与分组记录。
    ///
    /// # 返回
    /// - `Result<usize>`
    pub fn import_from_electron_hypershell(&self) -> Result<usize> {
        let Some(src_path) = Self::electron_hypershell_db_path() else {
            return Ok(0);
        };
        let src = Connection::open_with_flags(
            &src_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .with_context(|| format!("Failed to open Electron AirTermis DB at {:?}", src_path))?;

        let mut group_names: HashMap<String, String> = HashMap::new();
        if let Ok(mut gstmt) = src.prepare("SELECT id, name FROM host_groups") {
            if let Ok(rows) = gstmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                for row in rows.flatten() {
                    group_names.insert(row.0, row.1);
                }
            }
        }

        let mut stmt = src.prepare(
            "SELECT id, name, hostname, port, username, identity_file, color, group_id FROM hosts",
        )?;
        let rows = stmt.query_map([], |r| {
            let group_id: Option<String> = r.get(7)?;
            let group_name = group_id
                .as_deref()
                .and_then(|gid| group_names.get(gid))
                .cloned()
                .unwrap_or_else(|| "UNGROUPED".to_string());
            let color: Option<String> = r.get(6)?;
            Ok(SshHostEntry {
                id: r.get(0)?,
                name: r.get(1)?,
                hostname: r.get(2)?,
                port: r.get::<_, Option<i64>>(3)?.unwrap_or(22) as u16,
                username: r.get::<_, Option<String>>(4)?.unwrap_or_else(|| "root".to_string()),
                group_name,
                color: Self::map_electron_color(color.as_deref()),
                password: None,
                identity_file: r.get(5)?,
                passphrase: None,
            })
        })?;

        let mut imported = 0usize;
        for row in rows.flatten() {
            if self.upsert_host(&row).is_ok() {
                imported += 1;
            }
        }

        if imported > 0 {
            let _ = self.conn.lock().execute(
                "DELETE FROM hosts WHERE hostname = '127.0.0.1' AND name LIKE 'example-server%'",
                [],
            );
            let _ = self.append_log(
                "INFO",
                "app",
                &format!("Imported {imported} host(s) from Electron AirTermis DB"),
                Some(&src_path.display().to_string()),
            );
        }
        Ok(imported)
    }

    /// 从外部 SSHManager SQLite 数据库导入主机列表。
    ///
    /// # 参数
    /// - `path` (`&Path`)
    ///
    /// # 返回
    /// - `Result<usize>`
    pub fn import_sshmanager_database(&self, path: &Path) -> Result<usize> {
        let source = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let mut table_stmt = source.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;
        let tables = table_stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(table_stmt);

        let mut imported = 0;
        for table in tables {
            let escaped = table.replace('"', "\"\"");
            let pragma = format!("PRAGMA table_info(\"{escaped}\")");
            let mut columns_stmt = source.prepare(&pragma)?;
            let columns = columns_stmt
                .query_map([], |row| row.get::<_, String>(1))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            drop(columns_stmt);
            let normalized: Vec<String> = columns
                .iter()
                .map(|name| name.to_ascii_lowercase().replace(['_', '-', ' '], ""))
                .collect();
            let find = |candidates: &[&str]| {
                normalized
                    .iter()
                    .position(|name| candidates.iter().any(|candidate| name == candidate))
            };
            let Some(host_col) = find(&["hostname", "host", "address", "ip", "serveraddress"]) else {
                continue;
            };
            let name_col = find(&["name", "title", "alias", "servername"]);
            let port_col = find(&["port", "portnumber"]);
            let user_col = find(&["username", "user", "login"]);
            let group_col = find(&["group", "groupname", "folder"]);
            let key_col = find(&["identityfile", "privatekey", "keyfile"]);
            let query = format!("SELECT * FROM \"{escaped}\"");
            let mut stmt = source.prepare(&query)?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let read = |index: Option<usize>| -> Option<String> {
                    let value = row.get_ref(index?).ok()?;
                    match value {
                        rusqlite::types::ValueRef::Null => None,
                        rusqlite::types::ValueRef::Text(text) => Some(String::from_utf8_lossy(text).trim().to_string()),
                        rusqlite::types::ValueRef::Integer(number) => Some(number.to_string()),
                        rusqlite::types::ValueRef::Real(number) => Some(number.to_string()),
                        rusqlite::types::ValueRef::Blob(_) => None,
                    }
                };
                let Some(hostname) = read(Some(host_col)).filter(|value| !value.is_empty()) else {
                    continue;
                };
                let name = read(name_col).filter(|value| !value.is_empty()).unwrap_or_else(|| hostname.clone());
                let port = read(port_col).and_then(|value| value.parse().ok()).unwrap_or(22);
                let username = read(user_col).filter(|value| !value.is_empty()).unwrap_or_else(|| "root".into());
                let host = SshHostEntry {
                    id: Uuid::new_v4().to_string(),
                    name,
                    hostname,
                    port,
                    username,
                    group_name: read(group_col).filter(|value| !value.is_empty()).unwrap_or_else(|| "UNGROUPED".into()),
                    color: String::new(),
                    password: None,
                    identity_file: read(key_col).filter(|value| !value.is_empty()),
                    passphrase: None,
                };
                self.upsert_host(&host)?;
                imported += 1;
            }
            if imported > 0 {
                break;
            }
        }
        Ok(imported)
    }

    fn migrate_legacy_files_if_needed(&self) -> Result<()> {
        let electron_done: i64 = self
            .conn
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM settings WHERE key = 'electron_migrated_v1'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if electron_done == 0 {
            let count_before: i64 = self
                .conn
                .lock()
                .query_row("SELECT COUNT(*) FROM hosts", [], |r| r.get(0))
                .unwrap_or(0);
            if count_before == 0 {
                let _ = self.import_from_electron_hypershell();
            }
            let _ = self.conn.lock().execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES ('electron_migrated_v1', '1')",
                [],
            );
        }

        let count: i64 = self
            .conn
            .lock()
            .query_row("SELECT COUNT(*) FROM hosts", [], |r| r.get(0))?;
        if count == 0 {
            let legacy = load_ssh_hosts();
            for mut h in legacy {
                if h.id.is_empty() {
                    h.id = Uuid::new_v4().to_string();
                }
                let _ = self.upsert_host(&h);
            }
        }

        let has_settings: i64 = self.conn.lock().query_row(
            "SELECT COUNT(*) FROM settings WHERE key = 'app_settings'",
            [],
            |r| r.get(0),
        )?;
        if has_settings == 0 {
            let legacy_settings = load_settings();
            let _ = self.save_settings(&legacy_settings);
        }
        Ok(())
    }

    /// 从 `settings` 表读取应用全局配置 `AppSettings`。
    ///
    /// # 返回
    /// - `AppSettings`
    pub fn load_settings(&self) -> AppSettings {
        let guard = self.conn.lock();
        let raw: Option<String> = guard
            .query_row(
                "SELECT value FROM settings WHERE key = 'app_settings'",
                [],
                |r| r.get(0),
            )
            .ok();
        raw.and_then(|s| serde_json::from_str::<AppSettings>(&s).ok())
            .unwrap_or_default()
    }

    /// 将应用全局配置 `AppSettings` 持久化到 `settings` 表。
    ///
    /// # 参数
    /// - `settings` (`&AppSettings`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        let json = serde_json::to_string(settings)?;
        self.conn.lock().execute(
            "INSERT INTO settings (key, value) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(())
    }

    /// 按分组与名称排序查询所有已保存的 SSH 主机。
    ///
    /// # 返回
    /// - `Result<Vec<SshHostEntry>>`
    pub fn list_hosts(&self) -> Result<Vec<SshHostEntry>> {
        let guard = self.conn.lock();
        let mut stmt = guard.prepare(
            "SELECT id, name, hostname, port, username, group_name, color, password, identity_file, passphrase
             FROM hosts ORDER BY group_name ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SshHostEntry {
                id: row.get(0)?,
                name: row.get(1)?,
                hostname: row.get(2)?,
                port: row.get::<_, i64>(3)? as u16,
                username: row.get(4)?,
                group_name: row.get(5)?,
                color: row.get(6)?,
                password: unseal_secret(row.get(7)?),
                identity_file: row.get(8)?,
                passphrase: unseal_secret(row.get(9)?),
            })
        })?;
        let mut hosts = Vec::new();
        for h in rows {
            hosts.push(h?);
        }
        Ok(hosts)
    }

    /// 按主键 `id` 查询单台 SSH 主机配置。
    ///
    /// # 参数
    /// - `id` (`&str`)
    ///
    /// # 返回
    /// - `Result<Option<SshHostEntry>>`
    pub fn get_host(&self, id: &str) -> Result<Option<SshHostEntry>> {
        let guard = self.conn.lock();
        let mut stmt = guard.prepare(
            "SELECT id, name, hostname, port, username, group_name, color, password, identity_file, passphrase
             FROM hosts WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map(params![id], |row| {
            Ok(SshHostEntry {
                id: row.get(0)?,
                name: row.get(1)?,
                hostname: row.get(2)?,
                port: row.get::<_, i64>(3)? as u16,
                username: row.get(4)?,
                group_name: row.get(5)?,
                color: row.get(6)?,
                password: unseal_secret(row.get(7)?),
                identity_file: row.get(8)?,
                passphrase: unseal_secret(row.get(9)?),
            })
        })?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    /// 新增或更新一台 SSH 主机配置并返回其主键 ID。
    ///
    /// # 参数
    /// - `host` (`&SshHostEntry`)
    ///
    /// # 返回
    /// - `Result<String>`
    pub fn upsert_host(&self, host: &SshHostEntry) -> Result<String> {
        let id = if host.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            host.id.clone()
        };
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let group = if host.group_name.trim().is_empty() {
            "UNGROUPED"
        } else {
            host.group_name.trim()
        };
        let color = host.color.trim();
        let sealed_password = seal_secret(&host.password);
        let sealed_passphrase = seal_secret(&host.passphrase);
        self.conn.lock().execute(
            "INSERT INTO hosts (id, name, hostname, port, username, group_name, color, password, identity_file, passphrase, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                hostname = excluded.hostname,
                port = excluded.port,
                username = excluded.username,
                group_name = excluded.group_name,
                color = excluded.color,
                password = excluded.password,
                identity_file = excluded.identity_file,
                passphrase = excluded.passphrase,
                updated_at = excluded.updated_at",
            params![
                id,
                host.name,
                host.hostname,
                host.port as i64,
                host.username,
                group,
                color,
                sealed_password,
                host.identity_file,
                sealed_passphrase,
                now
            ],
        )?;
        Ok(id)
    }

    /// 按主键 `id` 删除指定的 SSH 主机记录。
    ///
    /// # 参数
    /// - `id` (`&str`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn delete_host(&self, id: &str) -> Result<()> {
        self.conn
            .lock()
            .execute("DELETE FROM hosts WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// 查询所有已保存的 SSH 端口转发隧道配置。
    ///
    /// # 返回
    /// - `Result<Vec<TunnelProfile>>`
    pub fn list_tunnels(&self) -> Result<Vec<TunnelProfile>> {
        let guard = self.conn.lock();
        let mut stmt = guard.prepare(
            "SELECT id, host_id, name, local_host, local_port, remote_host, remote_port
             FROM tunnels ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(TunnelProfile {
                id: row.get(0)?,
                host_id: row.get(1)?,
                name: row.get(2)?,
                local_host: row.get(3)?,
                local_port: row.get::<_, i64>(4)? as u16,
                remote_host: row.get(5)?,
                remote_port: row.get::<_, i64>(6)? as u16,
            })
        })?;
        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    /// 新增或更新一条 SSH 端口转发隧道配置。
    ///
    /// # 参数
    /// - `nnel` (`&TunnelProfile`)
    ///
    /// # 返回
    /// - `Result<String>`
    pub fn upsert_tunnel(&self, tunnel: &TunnelProfile) -> Result<String> {
        let id = if tunnel.id.trim().is_empty() {
            Uuid::new_v4().to_string()
        } else {
            tunnel.id.clone()
        };
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        self.conn.lock().execute(
            "INSERT INTO tunnels (id, host_id, name, local_host, local_port, remote_host, remote_port, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                host_id = excluded.host_id,
                name = excluded.name,
                local_host = excluded.local_host,
                local_port = excluded.local_port,
                remote_host = excluded.remote_host,
                remote_port = excluded.remote_port",
            params![
                id,
                tunnel.host_id,
                tunnel.name,
                tunnel.local_host,
                tunnel.local_port as i64,
                tunnel.remote_host,
                tunnel.remote_port as i64,
                now
            ],
        )?;
        Ok(id)
    }

    /// 按主键 `id` 删除指定的隧道配置。
    ///
    /// # 参数
    /// - `id` (`&str`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn delete_tunnel(&self, id: &str) -> Result<()> {
        self.conn
            .lock()
            .execute("DELETE FROM tunnels WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// 向系统日志表追加一条带级别、分类与可选明细的日志记录。
    ///
    /// # 参数
    /// - `level` (`&str`)
    /// - `source` (`&str`)
    /// - `essage` (`&str`)
    /// - `detail` (`Option<&str>`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn append_log(
        &self,
        level: &str,
        source: &str,
        message: &str,
        detail: Option<&str>,
    ) -> Result<()> {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let guard = self.conn.lock();
        guard.execute(
            "INSERT INTO system_logs (timestamp, level, source, message, detail)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![now, level, source, message, detail],
        )?;
        let _ = guard.execute(
            "DELETE FROM system_logs WHERE id <= (SELECT COALESCE(MAX(id), 0) - ?1 FROM system_logs)",
            params![MAX_SYSTEM_LOGS],
        );
        Ok(())
    }

    /// 按时间倒序查询最近的 `limit` 条系统日志。
    ///
    /// # 参数
    /// - `limit` (`usize`)
    ///
    /// # 返回
    /// - `Result<Vec<SystemLogEntry>>`
    pub fn list_logs(&self, limit: usize) -> Result<Vec<SystemLogEntry>> {
        let guard = self.conn.lock();
        let mut stmt = guard.prepare(
            "SELECT id, timestamp, level, source, message, detail
             FROM system_logs ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(SystemLogEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                level: row.get(2)?,
                source: row.get(3)?,
                message: row.get(4)?,
                detail: row.get(5)?,
            })
        })?;
        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    /// 清空系统日志表中的所有记录。
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn clear_logs(&self) -> Result<()> {
        self.conn.lock().execute("DELETE FROM system_logs", [])?;
        Ok(())
    }

    /// 记录一次主机连接历史条目（用于最近连接时间与历史弹窗）。
    ///
    /// # 参数
    /// - `host_id` (`Option<&str>`)
    /// - `host_name` (`&str`)
    /// - `arget` (`&str`)
    /// - `kind` (`&str`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn record_connection(
        &self,
        host_id: Option<&str>,
        host_name: &str,
        target: &str,
        kind: &str,
    ) -> Result<()> {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let guard = self.conn.lock();
        guard.execute(
            "INSERT INTO connection_history (host_id, host_name, target, kind, connected_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![host_id, host_name, target, kind, now],
        )?;
        let _ = guard.execute(
            "DELETE FROM connection_history WHERE id <= (SELECT COALESCE(MAX(id), 0) - ?1 FROM connection_history)",
            params![MAX_CONNECTION_HISTORY],
        );
        Ok(())
    }

    /// 按时间倒序查询全部或指定主机的连接历史记录。
    ///
    /// # 参数
    /// - `host_id` (`Option<&str>`)
    /// - `limit` (`usize`)
    ///
    /// # 返回
    /// - `Result<Vec<ConnectionHistoryEntry>>`
    pub fn list_connection_history(
        &self,
        host_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<ConnectionHistoryEntry>> {
        let guard = self.conn.lock();
        let mut list = Vec::new();
        if let Some(hid) = host_id {
            let mut stmt = guard.prepare(
                "SELECT id, host_id, host_name, target, kind, connected_at
                 FROM connection_history WHERE host_id = ?1 ORDER BY id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![hid, limit as i64], |row| {
                Ok(ConnectionHistoryEntry {
                    id: row.get(0)?,
                    host_id: row.get(1)?,
                    host_name: row.get(2)?,
                    target: row.get(3)?,
                    kind: row.get(4)?,
                    connected_at: row.get(5)?,
                })
            })?;
            for item in rows {
                list.push(item?);
            }
        } else {
            let mut stmt = guard.prepare(
                "SELECT id, host_id, host_name, target, kind, connected_at
                 FROM connection_history ORDER BY id DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit as i64], |row| {
                Ok(ConnectionHistoryEntry {
                    id: row.get(0)?,
                    host_id: row.get(1)?,
                    host_name: row.get(2)?,
                    target: row.get(3)?,
                    kind: row.get(4)?,
                    connected_at: row.get(5)?,
                })
            })?;
            for item in rows {
                list.push(item?);
            }
        }
        Ok(list)
    }

    /// 清空全部连接历史记录。
    ///
    /// # 参数
    /// - `host_id` (`Option<&str>`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn clear_connection_history(&self, host_id: Option<&str>) -> Result<()> {
        let guard = self.conn.lock();
        if let Some(hid) = host_id {
            guard.execute("DELETE FROM connection_history WHERE host_id = ?1", params![hid])?;
        } else {
            guard.execute("DELETE FROM connection_history", [])?;
        }
        Ok(())
    }

    /// 缓存指定主机的系统信息与 SSH 协商算法 JSON。
    ///
    /// # 参数
    /// - `host_id` (`&str`)
    /// - `json_data` (`&str`)
    ///
    /// # 返回
    /// - `Result<()>`
    pub fn save_host_properties(&self, host_id: &str, json_data: &str) -> Result<()> {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        self.conn.lock().execute(
            "INSERT INTO host_properties (host_id, json_data, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(host_id) DO UPDATE SET
                json_data = excluded.json_data,
                updated_at = excluded.updated_at",
            params![host_id, json_data, now],
        )?;
        Ok(())
    }

    /// 读取指定主机缓存的系统属性 JSON。
    ///
    /// # 参数
    /// - `host_id` (`&str`)
    ///
    /// # 返回
    /// - `Result<Option<String>>`
    pub fn load_host_properties(&self, host_id: &str) -> Result<Option<String>> {
        let guard = self.conn.lock();
        let mut stmt = guard.prepare("SELECT json_data FROM host_properties WHERE host_id = ?1")?;
        let mut rows = stmt.query_map(params![host_id], |row| row.get::<_, String>(0))?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_credentials_at_rest_and_reads_legacy_plaintext() {
        let tmp_db = std::env::temp_dir().join(format!("airtermis-storage-test-{}.db", Uuid::new_v4()));
        let storage = Storage::open_at(&tmp_db).unwrap();
        let host = SshHostEntry {
            id: "h-enc-1".into(),
            name: "prod-web".into(),
            hostname: "10.0.0.8".into(),
            port: 2222,
            username: "deploy".into(),
            group_name: "PROD".into(),
            color: "#059669".into(),
            password: Some("S3cret!Pass#2026".into()),
            identity_file: Some("~/.ssh/id_ed25519".into()),
            passphrase: Some("KeyPassphrase!99".into()),
        };
        storage.upsert_host(&host).unwrap();

        // Raw SQLite column MUST be sealed (`enc:v1:...`), never plaintext
        let raw_pw: String = storage
            .conn
            .lock()
            .query_row("SELECT password FROM hosts WHERE id = 'h-enc-1'", [], |r| r.get(0))
            .unwrap();
        assert!(raw_pw.starts_with(ENC_PREFIX), "password was not encrypted at rest: {raw_pw}");
        assert!(!raw_pw.contains("S3cret"));

        // Round-trip read decrypts transparently
        let loaded = storage.get_host("h-enc-1").unwrap().unwrap();
        assert_eq!(loaded.password.as_deref(), Some("S3cret!Pass#2026"));
        assert_eq!(loaded.passphrase.as_deref(), Some("KeyPassphrase!99"));

        // Legacy plaintext rows remain readable
        storage
            .conn
            .lock()
            .execute("UPDATE hosts SET password = 'legacy-plain-pw' WHERE id = 'h-enc-1'", [])
            .unwrap();
        let legacy = storage.get_host("h-enc-1").unwrap().unwrap();
        assert_eq!(legacy.password.as_deref(), Some("legacy-plain-pw"));

        // Legacy OxTermis domain-separated sealed credentials remain readable
        let key = local_vault_key();
        let nonce = *Uuid::new_v4().as_bytes();
        let ox_cipher = xor_keystream(key, &nonce, b"LegacyOx!Pass#1", b"oxtermis-ctr-v1");
        let ox_mac = compute_mac(key, &nonce, &ox_cipher, b"oxtermis-mac-v1");
        let ox_sealed = format!(
            "{ENC_PREFIX}{}:{}:{}",
            hex_encode(&nonce),
            hex_encode(&ox_cipher),
            hex_encode(&ox_mac)
        );
        storage
            .conn
            .lock()
            .execute(
                "UPDATE hosts SET password = ?1 WHERE id = 'h-enc-1'",
                params![ox_sealed],
            )
            .unwrap();
        let legacy_ox = storage.get_host("h-enc-1").unwrap().unwrap();
        assert_eq!(legacy_ox.password.as_deref(), Some("LegacyOx!Pass#1"));

        let _ = fs::remove_file(&tmp_db);
        let _ = fs::remove_file(format!("{}-wal", tmp_db.display()));
        let _ = fs::remove_file(format!("{}-shm", tmp_db.display()));
    }
}
