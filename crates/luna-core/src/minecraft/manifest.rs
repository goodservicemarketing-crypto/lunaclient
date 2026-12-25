use crate::error::LunaResult;
use serde::{Deserialize, Serialize};

pub const MOJANG_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
    pub time: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
    pub sha1: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionEntry>,
}

impl VersionManifest {
    pub async fn fetch() -> LunaResult<Self> {
        let client = reqwest::Client::builder()
            .user_agent("LunaClient/0.1.0")
            .build()?;
        let manifest = client.get(MOJANG_MANIFEST_URL).send().await?.error_for_status()?.json::<Self>().await?;
        Ok(manifest)
    }

    pub fn releases(&self) -> Vec<&VersionEntry> {
        self.versions
            .iter()
            .filter(|v| v.version_type == "release")
            .collect()
    }

    pub fn snapshots(&self) -> Vec<&VersionEntry> {
        self.versions
            .iter()
            .filter(|v| v.version_type == "snapshot")
            .collect()
    }

    pub fn find(&self, version_id: &str) -> Option<&VersionEntry> {
        self.versions.iter().find(|v| v.id == version_id)
    }
}
