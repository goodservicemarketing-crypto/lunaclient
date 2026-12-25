use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstallation {
    pub path: PathBuf,
    pub version: String,
    pub major: u32,
}

pub fn parse_java_major(version_output: &str) -> Option<u32> {
    let start = version_output.find('"')?;
    let rest = &version_output[start + 1..];
    let end = rest.find('"')?;
    let ver = &rest[..end];
    let first = ver.split('.').next()?;
    let n: u32 = first.parse().ok()?;
    if n == 1 {
        ver.split('.').nth(1)?.parse().ok()
    } else {
        Some(n)
    }
}

pub fn probe_java(java_bin: PathBuf) -> Option<JavaInstallation> {
    let out = Command::new(&java_bin).arg("-version").output().ok()?;
    let text = String::from_utf8_lossy(&out.stderr).to_string()
        + &String::from_utf8_lossy(&out.stdout);
    let major = parse_java_major(&text)?;
    let version = text
        .lines()
        .next()
        .unwrap_or("unknown")
        .trim()
        .to_string();
    Some(JavaInstallation {
        path: java_bin,
        version,
        major,
    })
}

pub fn detect_system_java() -> Vec<JavaInstallation> {
    let mut candidates = Vec::new();
    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        let bin = if cfg!(windows) {
            PathBuf::from(java_home).join("bin").join("java.exe")
        } else {
            PathBuf::from(java_home).join("bin").join("java")
        };
        if bin.exists() {
            candidates.push(bin);
        }
    }
    candidates.push(PathBuf::from(if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }));

    let mut found = Vec::new();
    for path in candidates {
        if let Some(info) = probe_java(path) {
            if !found.iter().any(|existing: &JavaInstallation| existing.version == info.version) {
                found.push(info);
            }
        }
    }
    found
}

pub fn required_java_major_for_mc(mc_version: &str) -> u32 {
    let parts: Vec<u32> = mc_version
        .split('.')
        .filter_map(|p| p.parse().ok())
        .collect();
    if parts.len() >= 2 && parts[0] == 1 {
        if parts[1] >= 21 || (parts[1] == 20 && parts.get(2).copied().unwrap_or(0) >= 5) {
            return 21;
        }
        if parts[1] >= 18 {
            return 17;
        }
        if parts[1] == 17 {
            return 16;
        }
    }
    8
}
