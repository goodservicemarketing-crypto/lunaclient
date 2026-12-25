use crate::error::LunaResult;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PerformancePreset {
    Potato,
    LowEnd,
    Balanced,
    HighPerformance,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherSettings {
    pub language: String,
    pub theme: String,
    pub start_on_boot: bool,
    pub notifications_enabled: bool,
    pub default_mc_version: String,
    pub game_directory: PathBuf,
    pub download_directory: PathBuf,
    pub java_path: Option<PathBuf>,
    pub default_ram_mb: u32,
    pub jvm_args: String,
    pub fullscreen: bool,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub auto_update: bool,
    pub animations_enabled: bool,
    pub performance_preset: PerformancePreset,
    pub background_monitoring: bool,
    pub backend_url: String,
    pub active_profile_id: Option<String>,
    pub active_account_uuid: Option<String>,
    pub privacy_share_server: bool,
    pub privacy_online_status: bool,
}

impl LauncherSettings {
    pub fn default_data_dir() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("LunaClient")
    }

    pub fn default_for_dir(base_dir: PathBuf) -> Self {
        Self {
            language: "en".to_string(),
            theme: "midnight-purple".to_string(),
            start_on_boot: false,
            notifications_enabled: true,
            default_mc_version: "1.21.4".to_string(),
            download_directory: base_dir.join("downloads"),
            game_directory: base_dir,
            java_path: None,
            default_ram_mb: 4096,
            jvm_args: "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC".to_string(),
            fullscreen: false,
            resolution_width: 1280,
            resolution_height: 720,
            auto_update: true,
            animations_enabled: true,
            performance_preset: PerformancePreset::Balanced,
            background_monitoring: true,
            backend_url: "http://localhost:8787".to_string(),
            active_profile_id: None,
            active_account_uuid: None,
            privacy_share_server: true,
            privacy_online_status: true,
        }
    }

    pub fn settings_path(base_dir: &Path) -> PathBuf {
        base_dir.join("settings.json")
    }

    pub fn load_or_create(base_dir: &Path) -> LunaResult<Self> {
        std::fs::create_dir_all(base_dir)?;
        let path = Self::settings_path(base_dir);
        if path.exists() {
            let raw = std::fs::read_to_string(&path)?;
            let settings: Self = serde_json::from_str(&raw)?;
            Ok(settings)
        } else {
            let settings = Self::default_for_dir(base_dir.to_path_buf());
            settings.save(base_dir)?;
            Ok(settings)
        }
    }

    pub fn save(&self, base_dir: &Path) -> LunaResult<()> {
        std::fs::create_dir_all(base_dir)?;
        let path = Self::settings_path(base_dir);
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn reset(base_dir: &Path) -> LunaResult<Self> {
        let settings = Self::default_for_dir(base_dir.to_path_buf());
        settings.save(base_dir)?;
        Ok(settings)
    }
}
