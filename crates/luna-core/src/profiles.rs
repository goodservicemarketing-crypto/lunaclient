use crate::error::{LunaError, LunaResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ModLoader {
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
    Quilt,
}

impl std::fmt::Display for ModLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModLoader::Vanilla => write!(f, "Vanilla"),
            ModLoader::Fabric => write!(f, "Fabric"),
            ModLoader::Forge => write!(f, "Forge"),
            ModLoader::NeoForge => write!(f, "NeoForge"),
            ModLoader::Quilt => write!(f, "Quilt"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub mc_version: String,
    pub loader: ModLoader,
    pub loader_version: Option<String>,
    pub ram_mb: u32,
    pub jvm_args: String,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub fullscreen: bool,
    pub account_uuid: Option<String>,
    pub cosmetic_loadout_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_played: Option<DateTime<Utc>>,
    pub play_time_seconds: u64,
}

impl Profile {
    pub fn new(name: impl Into<String>, mc_version: impl Into<String>, loader: ModLoader) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            mc_version: mc_version.into(),
            loader,
            loader_version: None,
            ram_mb: 4096,
            jvm_args: "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200".to_string(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: false,
            account_uuid: None,
            cosmetic_loadout_id: None,
            created_at: Utc::now(),
            last_played: None,
            play_time_seconds: 0,
        }
    }

    pub fn instance_dir(&self, base_dir: &Path) -> PathBuf {
        base_dir.join("instances").join(&self.id)
    }
}

pub struct ProfileManager {
    base_dir: PathBuf,
}

impl ProfileManager {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    fn profiles_file(&self) -> PathBuf {
        self.base_dir.join("profiles.json")
    }

    pub fn list(&self) -> LunaResult<Vec<Profile>> {
        let path = self.profiles_file();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(path)?;
        let profiles: Vec<Profile> = serde_json::from_str(&raw)?;
        Ok(profiles)
    }

    fn save_all(&self, profiles: &[Profile]) -> LunaResult<()> {
        std::fs::create_dir_all(&self.base_dir)?;
        let json = serde_json::to_string_pretty(profiles)?;
        std::fs::write(self.profiles_file(), json)?;
        Ok(())
    }

    pub fn create(&self, mut profile: Profile) -> LunaResult<Profile> {
        if profile.name.trim().is_empty() {
            return Err(LunaError::Profile("Profile name cannot be empty".into()));
        }
        if profile.id.is_empty() {
            profile.id = Uuid::new_v4().to_string();
        }
        let instance_dir = profile.instance_dir(&self.base_dir);
        std::fs::create_dir_all(instance_dir.join("mods"))?;
        std::fs::create_dir_all(instance_dir.join("resourcepacks"))?;
        std::fs::create_dir_all(instance_dir.join("saves"))?;
        std::fs::create_dir_all(instance_dir.join("config"))?;

        let mut all = self.list()?;
        all.push(profile.clone());
        self.save_all(&all)?;
        Ok(profile)
    }

    pub fn update(&self, updated: Profile) -> LunaResult<Profile> {
        let mut all = self.list()?;
        let idx = all
            .iter()
            .position(|p| p.id == updated.id)
            .ok_or_else(|| LunaError::NotFound(format!("Profile {}", updated.id)))?;
        all[idx] = updated.clone();
        self.save_all(&all)?;
        Ok(updated)
    }

    pub fn rename(&self, id: &str, new_name: &str) -> LunaResult<Profile> {
        if new_name.trim().is_empty() {
            return Err(LunaError::Profile("Profile name cannot be empty".into()));
        }
        let mut all = self.list()?;
        let profile = all
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| LunaError::NotFound(format!("Profile {id}")))?;
        profile.name = new_name.trim().to_string();
        let out = profile.clone();
        self.save_all(&all)?;
        Ok(out)
    }

    pub fn duplicate(&self, id: &str, new_name: Option<String>) -> LunaResult<Profile> {
        let all = self.list()?;
        let orig = all
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| LunaError::NotFound(format!("Profile {id}")))?
            .clone();

        let mut copy = orig.clone();
        copy.id = Uuid::new_v4().to_string();
        copy.name = new_name.unwrap_or_else(|| format!("{} (Copy)", orig.name));
        copy.created_at = Utc::now();
        copy.last_played = None;
        copy.play_time_seconds = 0;

        let created = self.create(copy)?;
        let src_mods = orig.instance_dir(&self.base_dir).join("mods");
        let dst_mods = created.instance_dir(&self.base_dir).join("mods");
        if src_mods.exists() {
            for entry in std::fs::read_dir(src_mods)? {
                let entry = entry?;
                if entry.file_type()?.is_file() {
                    std::fs::copy(entry.path(), dst_mods.join(entry.file_name()))?;
                }
            }
        }
        Ok(created)
    }

    pub fn delete(&self, id: &str) -> LunaResult<()> {
        let mut all = self.list()?;
        let before = all.len();
        all.retain(|p| p.id != id);
        if all.len() == before {
            return Err(LunaError::NotFound(format!("Profile {id}")));
        }
        let dir = self.base_dir.join("instances").join(id);
        if dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        self.save_all(&all)?;
        Ok(())
    }

    pub fn export_json(&self, id: &str, dest: &Path) -> LunaResult<PathBuf> {
        let all = self.list()?;
        let profile = all
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| LunaError::NotFound(format!("Profile {id}")))?;
        let json = serde_json::to_string_pretty(profile)?;
        std::fs::write(dest, json)?;
        Ok(dest.to_path_buf())
    }

    pub fn import_json(&self, src: &Path) -> LunaResult<Profile> {
        let raw = std::fs::read_to_string(src)?;
        let mut profile: Profile = serde_json::from_str(&raw)?;
        profile.id = Uuid::new_v4().to_string();
        profile.created_at = Utc::now();
        self.create(profile)
    }
}
