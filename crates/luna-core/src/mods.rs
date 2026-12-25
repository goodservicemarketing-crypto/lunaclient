use crate::error::{LunaError, LunaResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    pub file_name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub enabled: bool,
}

const KNOWN_CONFLICTS: &[(&str, &str, &str)] = &[
    ("optifine", "sodium", "OptiFine conflicts directly with Sodium rendering."),
    ("optifabric", "sodium", "OptiFabric conflicts directly with Sodium."),
    ("rubidium", "sodium", "Rubidium and Sodium cannot both be installed."),
    ("embeddium", "sodium", "Embeddium and Sodium cannot both be installed."),
];

pub fn list_installed_mods(instance_dir: &Path) -> LunaResult<Vec<InstalledMod>> {
    let mods_dir = instance_dir.join("mods");
    if !mods_dir.exists() {
        return Ok(Vec::new());
    }
    let mut mods = Vec::new();
    for entry in std::fs::read_dir(mods_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().to_string();
        let enabled = file_name.ends_with(".jar");
        let disabled = file_name.ends_with(".jar.disabled");
        if enabled || disabled {
            let meta = entry.metadata()?;
            mods.push(InstalledMod {
                file_name,
                path,
                size_bytes: meta.len(),
                enabled,
            });
        }
    }
    mods.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
    Ok(mods)
}

pub fn toggle_mod(instance_dir: &Path, file_name: &str, enable: bool) -> LunaResult<String> {
    let mods_dir = instance_dir.join("mods");
    let src = mods_dir.join(file_name);
    if !src.exists() {
        return Err(LunaError::NotFound(format!("Mod {file_name}")));
    }

    let new_name = if enable {
        file_name.trim_end_matches(".disabled").to_string()
    } else if file_name.ends_with(".disabled") {
        file_name.to_string()
    } else {
        format!("{file_name}.disabled")
    };

    let dst = mods_dir.join(&new_name);
    if src != dst {
        std::fs::rename(src, dst)?;
    }
    Ok(new_name)
}

pub fn remove_mod(instance_dir: &Path, file_name: &str) -> LunaResult<()> {
    let target = instance_dir.join("mods").join(file_name);
    if !target.exists() {
        return Err(LunaError::NotFound(format!("Mod {file_name}")));
    }
    std::fs::remove_file(target)?;
    Ok(())
}

pub fn detect_conflicts(mods: &[InstalledMod]) -> Vec<String> {
    let active_names: Vec<String> = mods
        .iter()
        .filter(|m| m.enabled)
        .map(|m| m.file_name.to_lowercase())
        .collect();

    let mut warnings = Vec::new();
    for (a, b, msg) in KNOWN_CONFLICTS {
        let has_a = active_names.iter().any(|n| n.contains(a));
        let has_b = active_names.iter().any(|n| n.contains(b));
        if has_a && has_b {
            warnings.push((*msg).to_string());
        }
    }
    warnings
}
