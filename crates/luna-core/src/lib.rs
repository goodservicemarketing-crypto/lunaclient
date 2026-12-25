pub mod auth;
pub mod config;
pub mod error;
pub mod minecraft;
pub mod mods;
pub mod performance;
pub mod profiles;
pub mod resource_packs;
pub mod servers;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LauncherSettings, PerformancePreset};
    use crate::mods::{detect_conflicts, list_installed_mods, toggle_mod};
    use crate::performance::apply_preset_to_options_txt;
    use crate::profiles::{ModLoader, Profile, ProfileManager};
    use crate::servers::{LocalServerConfig, LocalServerManager, ServerSoftware};
    use tempfile::tempdir;

    #[test]
    fn settings_persist_and_reset() {
        let dir = tempdir().unwrap();
        let mut settings = LauncherSettings::load_or_create(dir.path()).unwrap();
        settings.default_ram_mb = 6144;
        settings.performance_preset = PerformancePreset::HighPerformance;
        settings.save(dir.path()).unwrap();

        let reloaded = LauncherSettings::load_or_create(dir.path()).unwrap();
        assert_eq!(reloaded.default_ram_mb, 6144);
        assert_eq!(reloaded.performance_preset, PerformancePreset::HighPerformance);

        let reset = LauncherSettings::reset(dir.path()).unwrap();
        assert_eq!(reset.default_ram_mb, 4096);
    }

    #[test]
    fn profile_crud_duplicate_and_export_import() {
        let dir = tempdir().unwrap();
        let mgr = ProfileManager::new(dir.path());
        let p = mgr
            .create(Profile::new("PvP Main", "1.21.4", ModLoader::Fabric))
            .unwrap();
        assert_eq!(mgr.list().unwrap().len(), 1);

        let dup = mgr.duplicate(&p.id, None).unwrap();
        assert_eq!(mgr.list().unwrap().len(), 2);
        assert!(dup.name.contains("Copy"));

        let renamed = mgr.rename(&dup.id, "Competitive").unwrap();
        assert_eq!(renamed.name, "Competitive");

        let export_path = dir.path().join("exported.lunaprofile.json");
        mgr.export_json(&p.id, &export_path).unwrap();
        let imported = mgr.import_json(&export_path).unwrap();
        assert_ne!(imported.id, p.id);
        assert_eq!(mgr.list().unwrap().len(), 3);

        mgr.delete(&imported.id).unwrap();
        assert_eq!(mgr.list().unwrap().len(), 2);
    }

    #[test]
    fn performance_preset_writes_options_txt() {
        let dir = tempdir().unwrap();
        let cfg = apply_preset_to_options_txt(dir.path(), &PerformancePreset::Potato).unwrap();
        assert_eq!(cfg.render_distance, 4);
        let text = std::fs::read_to_string(dir.path().join("options.txt")).unwrap();
        assert!(text.contains("renderDistance:4"));
        assert!(text.contains("particles:2"));
        assert!(text.contains("entityShadows:false"));
    }

    #[test]
    fn mod_toggle_and_conflict_detection() {
        let dir = tempdir().unwrap();
        let mods_dir = dir.path().join("mods");
        std::fs::create_dir_all(&mods_dir).unwrap();
        std::fs::write(mods_dir.join("sodium-fabric-0.6.jar"), b"fake").unwrap();
        std::fs::write(mods_dir.join("optifine-hd.jar"), b"fake").unwrap();

        let mods = list_installed_mods(dir.path()).unwrap();
        assert_eq!(mods.len(), 2);
        let conflicts = detect_conflicts(&mods);
        assert!(!conflicts.is_empty());

        let disabled = toggle_mod(dir.path(), "optifine-hd.jar", false).unwrap();
        assert_eq!(disabled, "optifine-hd.jar.disabled");
        let after = list_installed_mods(dir.path()).unwrap();
        assert!(detect_conflicts(&after).is_empty());
    }

    #[test]
    fn java_version_parser_handles_modern_and_legacy() {
        assert_eq!(
            minecraft::java::parse_java_major(r#"openjdk version "21.0.5" 2024-10-15"#),
            Some(21)
        );
        assert_eq!(
            minecraft::java::parse_java_major(r#"java version "1.8.0_401""#),
            Some(8)
        );
        assert_eq!(minecraft::java::required_java_major_for_mc("1.21.4"), 21);
        assert_eq!(minecraft::java::required_java_major_for_mc("1.20.1"), 17);
        assert_eq!(minecraft::java::required_java_major_for_mc("1.8.9"), 8);
    }

    #[test]
    fn local_server_creation_writes_properties_and_eula() {
        let dir = tempdir().unwrap();
        let mgr = LocalServerManager::new(dir.path());
        let srv = mgr
            .create(
                LocalServerConfig {
                    id: String::new(),
                    name: "Friends SMP".into(),
                    mc_version: "1.21.4".into(),
                    software: ServerSoftware::Paper,
                    port: 25565,
                    ram_mb: 4096,
                    max_players: 10,
                    world_type: "minecraft:normal".into(),
                    difficulty: "normal".into(),
                    gamemode: "survival".into(),
                    pvp: true,
                    whitelist: false,
                    motd: "Hosted with LunaClient".into(),
                    created_at: chrono::Utc::now(),
                },
                true,
            )
            .unwrap();

        let props = std::fs::read_to_string(srv.server_dir(dir.path()).join("server.properties")).unwrap();
        assert!(props.contains("server-port=25565"));
        assert!(props.contains("motd=Hosted with LunaClient"));
        let eula = std::fs::read_to_string(srv.server_dir(dir.path()).join("eula.txt")).unwrap();
        assert!(eula.contains("eula=true"));
    }
}
