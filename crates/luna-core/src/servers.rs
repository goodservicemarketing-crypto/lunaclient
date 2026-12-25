use crate::error::{LunaError, LunaResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServerSoftware {
    Vanilla,
    Paper,
    Purpur,
    Fabric,
    Forge,
    NeoForge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalServerConfig {
    pub id: String,
    pub name: String,
    pub mc_version: String,
    pub software: ServerSoftware,
    pub port: u16,
    pub ram_mb: u32,
    pub max_players: u32,
    pub world_type: String,
    pub difficulty: String,
    pub gamemode: String,
    pub pvp: bool,
    pub whitelist: bool,
    pub motd: String,
    pub created_at: DateTime<Utc>,
}

impl LocalServerConfig {
    pub fn server_dir(&self, base_dir: &Path) -> PathBuf {
        base_dir.join("servers").join(&self.id)
    }

    pub fn render_server_properties(&self) -> String {
        format!(
            "server-port={}\nmax-players={}\nlevel-type={}\ndifficulty={}\ngamemode={}\npvp={}\nwhite-list={}\nmotd={}\nenable-status=true\nonline-mode=true\n",
            self.port,
            self.max_players,
            self.world_type,
            self.difficulty,
            self.gamemode,
            self.pvp,
            self.whitelist,
            self.motd
        )
    }
}

pub struct LocalServerManager {
    base_dir: PathBuf,
}

impl LocalServerManager {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    fn registry_file(&self) -> PathBuf {
        self.base_dir.join("servers.json")
    }

    pub fn list(&self) -> LunaResult<Vec<LocalServerConfig>> {
        let path = self.registry_file();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn save_all(&self, servers: &[LocalServerConfig]) -> LunaResult<()> {
        std::fs::create_dir_all(&self.base_dir)?;
        std::fs::write(self.registry_file(), serde_json::to_string_pretty(servers)?)?;
        Ok(())
    }

    pub fn create(&self, mut cfg: LocalServerConfig, accept_eula: bool) -> LunaResult<LocalServerConfig> {
        if cfg.name.trim().is_empty() {
            return Err(LunaError::Server("Server name cannot be empty".into()));
        }
        if cfg.id.is_empty() {
            cfg.id = Uuid::new_v4().to_string();
        }
        cfg.created_at = Utc::now();

        let dir = cfg.server_dir(&self.base_dir);
        std::fs::create_dir_all(dir.join("world"))?;
        std::fs::create_dir_all(dir.join("plugins"))?;
        std::fs::create_dir_all(dir.join("mods"))?;
        std::fs::create_dir_all(dir.join("logs"))?;
        std::fs::create_dir_all(dir.join("backups"))?;

        std::fs::write(dir.join("server.properties"), cfg.render_server_properties())?;
        std::fs::write(
            dir.join("eula.txt"),
            format!("eula={}\n", if accept_eula { "true" } else { "false" }),
        )?;

        let mut all = self.list()?;
        all.push(cfg.clone());
        self.save_all(&all)?;
        Ok(cfg)
    }

    pub fn delete(&self, id: &str) -> LunaResult<()> {
        let mut all = self.list()?;
        let before = all.len();
        all.retain(|s| s.id != id);
        if all.len() == before {
            return Err(LunaError::NotFound(format!("Server {id}")));
        }
        let dir = self.base_dir.join("servers").join(id);
        if dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        self.save_all(&all)?;
        Ok(())
    }

    pub fn backup_world_metadata(&self, id: &str) -> LunaResult<PathBuf> {
        let dir = self.base_dir.join("servers").join(id);
        if !dir.exists() {
            return Err(LunaError::NotFound(format!("Server {id}")));
        }
        let backups_dir = dir.join("backups");
        std::fs::create_dir_all(&backups_dir)?;
        let stamp = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        let target = backups_dir.join(format!("backup_{stamp}.properties"));
        let props = dir.join("server.properties");
        if props.exists() {
            std::fs::copy(props, &target)?;
        }
        Ok(target)
    }
}
