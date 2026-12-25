use crate::error::{LunaError, LunaResult};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledResourcePack {
    pub file_name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub pack_format: Option<i64>,
    pub description: Option<String>,
}

pub fn inspect_pack_zip(path: &Path) -> (Option<i64>, Option<String>) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return (None, None),
    };
    let mut archive = match ZipArchive::new(file) {
        Ok(a) => a,
        Err(_) => return (None, None),
    };
    let mut mcmeta = match archive.by_name("pack.mcmeta") {
        Ok(m) => m,
        Err(_) => return (None, None),
    };
    let mut buf = String::new();
    if std::io::Read::read_to_string(&mut mcmeta, &mut buf).is_err() {
        return (None, None);
    }
    let parsed: serde_json::Value = match serde_json::from_str(&buf) {
        Ok(v) => v,
        Err(_) => return (None, None),
    };
    let fmt = parsed["pack"]["pack_format"].as_i64();
    let desc = parsed["pack"]["description"].as_str().map(|s| s.to_string());
    (fmt, desc)
}

pub fn list_resource_packs(instance_dir: &Path) -> LunaResult<Vec<InstalledResourcePack>> {
    let dir = instance_dir.join("resourcepacks");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut packs = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        if path.is_file() && file_name.to_lowercase().ends_with(".zip") {
            let meta = entry.metadata()?;
            let (pack_format, description) = inspect_pack_zip(&path);
            packs.push(InstalledResourcePack {
                file_name,
                path,
                size_bytes: meta.len(),
                pack_format,
                description,
            });
        }
    }
    packs.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
    Ok(packs)
}

pub fn import_resource_pack(instance_dir: &Path, zip_src: &Path) -> LunaResult<InstalledResourcePack> {
    if !zip_src.exists() {
        return Err(LunaError::NotFound(zip_src.display().to_string()));
    }
    let file_name = zip_src
        .file_name()
        .ok_or_else(|| LunaError::Incompatible("Invalid resource pack file path".into()))?
        .to_string_lossy()
        .to_string();
    if !file_name.to_lowercase().ends_with(".zip") {
        return Err(LunaError::Incompatible(
            "Resource packs must be .zip archives".into(),
        ));
    }
    let dir = instance_dir.join("resourcepacks");
    std::fs::create_dir_all(&dir)?;
    let dst = dir.join(&file_name);
    std::fs::copy(zip_src, &dst)?;
    let meta = std::fs::metadata(&dst)?;
    let (pack_format, description) = inspect_pack_zip(&dst);
    Ok(InstalledResourcePack {
        file_name,
        path: dst,
        size_bytes: meta.len(),
        pack_format,
        description,
    })
}

pub fn remove_resource_pack(instance_dir: &Path, file_name: &str) -> LunaResult<()> {
    let target = instance_dir.join("resourcepacks").join(file_name);
    if !target.exists() {
        return Err(LunaError::NotFound(format!("Resource pack {file_name}")));
    }
    std::fs::remove_file(target)?;
    Ok(())
}
