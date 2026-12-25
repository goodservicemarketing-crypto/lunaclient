use crate::config::PerformancePreset;
use crate::error::LunaResult;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub os_name: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub cpu_usage_percent: f32,
    pub total_ram_mb: u64,
    pub used_ram_mb: u64,
    pub available_ram_mb: u64,
}

impl SystemSnapshot {
    pub fn capture() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        let total = sys.total_memory() / (1024 * 1024);
        let used = sys.used_memory() / (1024 * 1024);
        let available = sys.available_memory() / (1024 * 1024);
        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());
        let cpu_usage = sys.global_cpu_usage();

        Self {
            os_name: System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_string()),
            cpu_brand,
            cpu_cores: sys.cpus().len(),
            cpu_usage_percent: cpu_usage,
            total_ram_mb: total,
            used_ram_mb: used,
            available_ram_mb: available,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetConfig {
    pub render_distance: u32,
    pub simulation_distance: u32,
    pub entity_distance_scaling: f32,
    pub particles: u32, // 0=All, 1=Decreased, 2=Minimal
    pub graphics_mode: u32, // 0=Fast, 1=Fancy, 2=Fabulous
    pub clouds: String,
    pub biome_blend_radius: u32,
    pub max_fps: u32,
    pub enable_vsync: bool,
    pub entity_shadows: bool,
    pub recommended_ram_mb: u32,
}

pub fn preset_config(preset: &PerformancePreset) -> PresetConfig {
    match preset {
        PerformancePreset::Potato => PresetConfig {
            render_distance: 4,
            simulation_distance: 4,
            entity_distance_scaling: 0.5,
            particles: 2,
            graphics_mode: 0,
            clouds: "false".into(),
            biome_blend_radius: 0,
            max_fps: 260,
            enable_vsync: false,
            entity_shadows: false,
            recommended_ram_mb: 2048,
        },
        PerformancePreset::LowEnd => PresetConfig {
            render_distance: 6,
            simulation_distance: 5,
            entity_distance_scaling: 0.75,
            particles: 2,
            graphics_mode: 0,
            clouds: "fast".into(),
            biome_blend_radius: 1,
            max_fps: 260,
            enable_vsync: false,
            entity_shadows: false,
            recommended_ram_mb: 3072,
        },
        PerformancePreset::Balanced => PresetConfig {
            render_distance: 10,
            simulation_distance: 8,
            entity_distance_scaling: 1.0,
            particles: 1,
            graphics_mode: 1,
            clouds: "fast".into(),
            biome_blend_radius: 2,
            max_fps: 260,
            enable_vsync: false,
            entity_shadows: true,
            recommended_ram_mb: 4096,
        },
        PerformancePreset::HighPerformance => PresetConfig {
            render_distance: 12,
            simulation_distance: 8,
            entity_distance_scaling: 1.0,
            particles: 1,
            graphics_mode: 0,
            clouds: "false".into(),
            biome_blend_radius: 1,
            max_fps: 260,
            enable_vsync: false,
            entity_shadows: false,
            recommended_ram_mb: 4096,
        },
        PerformancePreset::Custom => PresetConfig {
            render_distance: 12,
            simulation_distance: 10,
            entity_distance_scaling: 1.0,
            particles: 0,
            graphics_mode: 1,
            clouds: "true".into(),
            biome_blend_radius: 2,
            max_fps: 260,
            enable_vsync: false,
            entity_shadows: true,
            recommended_ram_mb: 4096,
        },
    }
}

pub fn apply_preset_to_options_txt(instance_dir: &Path, preset: &PerformancePreset) -> LunaResult<PresetConfig> {
    std::fs::create_dir_all(instance_dir)?;
    let path = instance_dir.join("options.txt");
    let mut map: BTreeMap<String, String> = BTreeMap::new();

    if path.exists() {
        let existing = std::fs::read_to_string(&path)?;
        for line in existing.lines() {
            if let Some((k, v)) = line.split_once(':') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }

    let cfg = preset_config(preset);
    map.insert("renderDistance".into(), cfg.render_distance.to_string());
    map.insert("simulationDistance".into(), cfg.simulation_distance.to_string());
    map.insert("entityDistanceScaling".into(), cfg.entity_distance_scaling.to_string());
    map.insert("particles".into(), cfg.particles.to_string());
    map.insert("graphicsMode".into(), cfg.graphics_mode.to_string());
    map.insert("renderClouds".into(), cfg.clouds.clone());
    map.insert("biomeBlendRadius".into(), cfg.biome_blend_radius.to_string());
    map.insert("maxFps".into(), cfg.max_fps.to_string());
    map.insert("enableVsync".into(), cfg.enable_vsync.to_string());
    map.insert("entityShadows".into(), cfg.entity_shadows.to_string());

    let content = map
        .iter()
        .map(|(k, v)| format!("{k}:{v}"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    std::fs::write(path, content)?;
    Ok(cfg)
}
