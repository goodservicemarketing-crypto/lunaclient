use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const MODRINTH_API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    #[serde(default)]
    pub categories: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<ModrinthHit>,
}

#[derive(Debug, Deserialize)]
struct ModrinthVersion {
    files: Vec<ModrinthFile>,
}

#[derive(Debug, Deserialize)]
struct ModrinthFile {
    url: String,
    filename: String,
    primary: bool,
}

pub fn search_projects(
    query: &str,
    project_type: &str,
    category: Option<&str>,
    loader: Option<&str>,
    mc_version: Option<&str>,
) -> Result<Vec<ModrinthHit>, String> {
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    if let Some(cat) = category {
        if cat != "all" {
            facets.push(vec![format!("categories:{cat}")]);
        }
    }
    if project_type == "mod" {
        if let Some(ldr) = loader {
            if ldr != "vanilla" {
                facets.push(vec![format!("categories:{ldr}")]);
            }
        }
    }
    if let Some(ver) = mc_version {
        if !ver.is_empty() {
            facets.push(vec![format!("versions:{ver}")]);
        }
    }

    let facets_json = serde_json::to_string(&facets).map_err(|e| e.to_string())?;
    let client = reqwest::blocking::Client::builder()
        .user_agent("LunaClient/0.1.0 (native-desktop)")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(format!("{MODRINTH_API}/search"))
        .query(&[
            ("query", query),
            ("facets", facets_json.as_str()),
            ("index", "downloads"),
            ("limit", "16"),
        ])
        .send()
        .map_err(|e| format!("Modrinth request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Modrinth returned HTTP {}", resp.status()));
    }

    let parsed: SearchResponse = resp.json().map_err(|e| e.to_string())?;
    Ok(parsed.hits)
}

pub fn download_project_to_dir(
    project_id: &str,
    loader: Option<&str>,
    mc_version: Option<&str>,
    dest_dir: &Path,
) -> Result<PathBuf, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("LunaClient/0.1.0 (native-desktop)")
        .build()
        .map_err(|e| e.to_string())?;

    let mut req = client.get(format!("{MODRINTH_API}/project/{project_id}/version"));
    if let Some(ldr) = loader {
        let loaders_json = format!("[\"{ldr}\"]");
        req = req.query(&[("loaders", loaders_json)]);
    }
    if let Some(ver) = mc_version {
        let versions_json = format!("[\"{ver}\"]");
        req = req.query(&[("game_versions", versions_json)]);
    }

    let versions: Vec<ModrinthVersion> = req
        .send()
        .map_err(|e| format!("Failed to fetch versions: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    let ver = versions
        .into_iter()
        .next()
        .ok_or_else(|| "No compatible file found for this Minecraft version/loader.".to_string())?;

    let file = ver
        .files
        .iter()
        .find(|f| f.primary)
        .or_else(|| ver.files.first())
        .ok_or_else(|| "No downloadable file attached to this version.".to_string())?;

    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let bytes = client
        .get(&file.url)
        .send()
        .map_err(|e| format!("Download failed: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .map_err(|e| e.to_string())?;

    let out_path = dest_dir.join(&file.filename);
    std::fs::write(&out_path, &bytes).map_err(|e| e.to_string())?;
    Ok(out_path)
}
