use crate::error::LunaResult;
use serde::{Deserialize, Serialize};

pub const FABRIC_META_URL: &str = "https://meta.fabricmc.net/v2/versions";
pub const QUILT_META_URL: &str = "https://meta.quiltmc.org/v3/versions";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FabricLoaderEntry {
    pub loader: LoaderVersionInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoaderVersionInfo {
    pub version: String,
    pub stable: bool,
}

pub async fn fetch_fabric_loader_versions(mc_version: &str) -> LunaResult<Vec<LoaderVersionInfo>> {
    let url = format!("{FABRIC_META_URL}/loader/{mc_version}");
    let client = reqwest::Client::builder()
        .user_agent("LunaClient/0.1.0")
        .build()?;
    let entries: Vec<FabricLoaderEntry> = client
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(entries.into_iter().map(|e| e.loader).collect())
}

pub async fn fetch_quilt_loader_versions(mc_version: &str) -> LunaResult<Vec<LoaderVersionInfo>> {
    let url = format!("{QUILT_META_URL}/loader/{mc_version}");
    let client = reqwest::Client::builder()
        .user_agent("LunaClient/0.1.0")
        .build()?;
    let entries: Vec<FabricLoaderEntry> = client
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(entries.into_iter().map(|e| e.loader).collect())
}

pub fn forge_promotions_url() -> &'static str {
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json"
}

pub fn neoforge_versions_url() -> &'static str {
    "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml"
}
