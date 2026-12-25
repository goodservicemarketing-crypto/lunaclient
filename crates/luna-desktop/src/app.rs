use crate::modrinth::{download_project_to_dir, search_projects, ModrinthHit};
use crate::skin3d::{draw_luna_logo, render_skin_viewer, SkinPreviewState};
use crate::theme::{
    BORDER, BORDER_ACCENT, DIM, ERROR, MIDNIGHT, MUTED, PURPLE, PURPLE_SOFT, SUCCESS, SURFACE,
    SURFACE_2, VIOLET, WARNING, WHITE,
};
use chrono::Utc;
use egui::{Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke, Vec2};
use luna_core::config::{LauncherSettings, PerformancePreset};
use luna_core::minecraft::java::{detect_system_java, JavaInstallation};
use luna_core::mods::{detect_conflicts, list_installed_mods, remove_mod, toggle_mod};
use luna_core::performance::{apply_preset_to_options_txt, SystemSnapshot};
use luna_core::profiles::{ModLoader, Profile, ProfileManager};
use luna_core::resource_packs::{list_resource_packs, remove_resource_pack};
use luna_core::servers::{LocalServerConfig, LocalServerManager, ServerSoftware};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Page {
    Play,
    Profiles,
    Mods,
    ResourcePacks,
    Cosmetics,
    Friends,
    Chat,
    Servers,
    Explore,
    Store,
    Settings,
}

enum BgMessage {
    McVersions(Result<Vec<String>, String>),
    ModsResults(Result<Vec<ModrinthHit>, String>),
    PacksResults(Result<Vec<ModrinthHit>, String>),
    DownloadDone(Result<String, String>),
    BackendHealth(bool),
}

pub struct LunaApp {
    base_dir: PathBuf,
    settings: LauncherSettings,
    profiles: Vec<Profile>,
    servers: Vec<LocalServerConfig>,
    system: SystemSnapshot,
    java_list: Vec<JavaInstallation>,
    page: Page,
    skin: SkinPreviewState,
    status_banner: Option<(String, bool)>,

    // Live network data
    mc_versions: Vec<String>,
    selected_mc_version: String,
    selected_loader: ModLoader,
    backend_online: bool,

    // Profile form
    new_profile_name: String,
    new_profile_version: String,
    new_profile_loader: ModLoader,

    // Mods & Resource Packs
    mod_query: String,
    mod_category: String,
    mod_results: Vec<ModrinthHit>,
    mods_loading: bool,
    pack_query: String,
    pack_category: String,
    pack_results: Vec<ModrinthHit>,
    packs_loading: bool,

    // LunaServers form
    srv_name: String,
    srv_version: String,
    srv_software: ServerSoftware,
    srv_port: String,
    srv_ram: String,
    srv_max_players: String,
    srv_gamemode: String,
    srv_difficulty: String,
    srv_pvp: bool,
    srv_whitelist: bool,
    srv_accept_eula: bool,

    // Async channel
    rx: Receiver<BgMessage>,
    tx: std::sync::mpsc::Sender<BgMessage>,
}

impl LunaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::apply_luna_theme(&cc.egui_ctx);
        let base_dir = LauncherSettings::default_data_dir();
        let settings = LauncherSettings::load_or_create(&base_dir)
            .unwrap_or_else(|_| LauncherSettings::default_for_dir(base_dir.clone()));
        let profiles = ProfileManager::new(&base_dir).list().unwrap_or_default();
        let servers = LocalServerManager::new(&base_dir).list().unwrap_or_default();
        let system = SystemSnapshot::capture();
        let java_list = detect_system_java();
        let (tx, rx) = channel();

        let default_ver = settings.default_mc_version.clone();
        let backend_url = settings.backend_url.clone();

        // Background fetch: Mojang versions
        let tx_ver = tx.clone();
        std::thread::spawn(move || {
            let res = reqwest::blocking::get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
                .and_then(|r| r.json::<serde_json::Value>())
                .map(|v| {
                    v["versions"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter(|e| e["type"].as_str() == Some("release"))
                                .filter_map(|e| e["id"].as_str().map(|s| s.to_string()))
                                .take(40)
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default()
                })
                .map_err(|e| e.to_string());
            let _ = tx_ver.send(BgMessage::McVersions(res));
        });

        // Background fetch: backend health
        let tx_health = tx.clone();
        std::thread::spawn(move || {
            let url = format!("{}/health", backend_url.trim_end_matches('/'));
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(2))
                .build();
            let ok = client
                .ok()
                .and_then(|c| c.get(url).send().ok())
                .map(|r| r.status().is_success())
                .unwrap_or(false);
            let _ = tx_health.send(BgMessage::BackendHealth(ok));
        });

        Self {
            base_dir,
            selected_mc_version: default_ver.clone(),
            selected_loader: ModLoader::Fabric,
            new_profile_version: default_ver,
            new_profile_loader: ModLoader::Fabric,
            settings,
            profiles,
            servers,
            system,
            java_list,
            page: Page::Play,
            skin: SkinPreviewState::default(),
            status_banner: None,
            mc_versions: Vec::new(),
            backend_online: false,
            new_profile_name: String::new(),
            mod_query: String::new(),
            mod_category: "optimization".to_string(),
            mod_results: Vec::new(),
            mods_loading: false,
            pack_query: String::new(),
            pack_category: "all".to_string(),
            pack_results: Vec::new(),
            packs_loading: false,
            srv_name: String::new(),
            srv_version: "1.21.4".to_string(),
            srv_software: ServerSoftware::Paper,
            srv_port: "25565".to_string(),
            srv_ram: "4096".to_string(),
            srv_max_players: "10".to_string(),
            srv_gamemode: "survival".to_string(),
            srv_difficulty: "normal".to_string(),
            srv_pvp: true,
            srv_whitelist: false,
            srv_accept_eula: false,
            rx,
            tx,
        }
    }

    fn active_profile(&self) -> Option<&Profile> {
        if let Some(id) = &self.settings.active_profile_id {
            if let Some(p) = self.profiles.iter().find(|p| &p.id == id) {
                return Some(p);
            }
        }
        self.profiles.first()
    }

    fn poll_bg(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                BgMessage::McVersions(Ok(list)) => {
                    if !list.is_empty() {
                        self.mc_versions = list;
                    }
                }
                BgMessage::McVersions(Err(_)) => {}
                BgMessage::ModsResults(Ok(hits)) => {
                    self.mod_results = hits;
                    self.mods_loading = false;
                }
                BgMessage::ModsResults(Err(e)) => {
                    self.mods_loading = false;
                    self.status_banner = Some((format!("Modrinth search failed: {e}"), true));
                }
                BgMessage::PacksResults(Ok(hits)) => {
                    self.pack_results = hits;
                    self.packs_loading = false;
                }
                BgMessage::PacksResults(Err(e)) => {
                    self.packs_loading = false;
                    self.status_banner = Some((format!("Resource pack search failed: {e}"), true));
                }
                BgMessage::DownloadDone(Ok(msg)) => {
                    self.status_banner = Some((msg, false));
                }
                BgMessage::DownloadDone(Err(e)) => {
                    self.status_banner = Some((format!("Install failed: {e}"), true));
                }
                BgMessage::BackendHealth(ok) => {
                    self.backend_online = ok;
                }
            }
        }
    }

    fn trigger_mod_search(&mut self) {
        self.mods_loading = true;
        let query = self.mod_query.clone();
        let cat = self.mod_category.clone();
        let loader = self
            .active_profile()
            .map(|p| format!("{}", p.loader).to_lowercase())
            .unwrap_or_else(|| "fabric".to_string());
        let ver = self
            .active_profile()
            .map(|p| p.mc_version.clone())
            .unwrap_or_else(|| self.selected_mc_version.clone());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let res = search_projects(&query, "mod", Some(&cat), Some(&loader), Some(&ver));
            let _ = tx.send(BgMessage::ModsResults(res));
        });
    }

    fn trigger_pack_search(&mut self) {
        self.packs_loading = true;
        let query = self.pack_query.clone();
        let cat = self.pack_category.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let res = search_projects(&query, "resourcepack", Some(&cat), None, None);
            let _ = tx.send(BgMessage::PacksResults(res));
        });
    }

    fn card_frame() -> Frame {
        Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(14))
    }

    fn render_topbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("topbar")
            .exact_height(54.0)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .inner_margin(Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::hover());
                    draw_luna_logo(ui.painter(), logo_rect.min, 30.0);

                    ui.label(RichText::new("Luna").strong().size(17.0).color(WHITE));
                    ui.label(RichText::new("Client").strong().size(17.0).color(VIOLET));
                    ui.add_space(6.0);
                    Frame::new()
                        .fill(PURPLE_SOFT)
                        .stroke(Stroke::new(1.0, BORDER_ACCENT))
                        .corner_radius(CornerRadius::same(99))
                        .inner_margin(Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(RichText::new("NATIVE v0.1.0").size(10.0).strong().color(VIOLET));
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if ui.button("▢").clicked() {
                            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                        }
                        if ui.button("—").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        ui.add_space(8.0);
                        if ui.button("Microsoft Sign-In").clicked() {
                            self.page = Page::Settings;
                        }
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .exact_width(210.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(13, 12, 21))
                    .stroke(Stroke::new(1.0, BORDER))
                    .inner_margin(Margin::symmetric(10, 12)),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("CLIENT").size(10.0).strong().color(DIM));
                let client_items = [
                    (Page::Play, "Play"),
                    (Page::Profiles, "Profiles"),
                    (Page::Mods, "Mods"),
                    (Page::ResourcePacks, "Resource Packs"),
                    (Page::Cosmetics, "Cosmetics"),
                ];
                for (target, label) in client_items {
                    self.nav_button(ui, target, label);
                }

                ui.add_space(10.0);
                ui.label(RichText::new("ECOSYSTEM").size(10.0).strong().color(DIM));
                let eco_items = [
                    (Page::Friends, "Friends"),
                    (Page::Chat, "Chat"),
                    (Page::Servers, "Servers"),
                    (Page::Explore, "Explore"),
                    (Page::Store, "Store"),
                ];
                for (target, label) in eco_items {
                    self.nav_button(ui, target, label);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    Frame::new()
                        .fill(SURFACE_2)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let dot = if self.backend_online { SUCCESS } else { WARNING };
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                                ui.painter().circle_filled(r.center(), 4.0, dot);
                                ui.label(
                                    RichText::new(if self.backend_online {
                                        "Backend Connected"
                                    } else {
                                        "Offline / Local Mode"
                                    })
                                    .size(11.0)
                                    .color(MUTED),
                                );
                            });
                        });
                    ui.add_space(6.0);
                    self.nav_button(ui, Page::Settings, "Settings");
                });
            });
    }

    fn nav_button(&mut self, ui: &mut egui::Ui, target: Page, label: &str) {
        let active = self.page == target;
        let fill = if active { PURPLE_SOFT } else { Color32::TRANSPARENT };
        let stroke = if active { Stroke::new(1.0, BORDER_ACCENT) } else { Stroke::NONE };
        let text_color = if active { WHITE } else { MUTED };
        let btn = egui::Button::new(RichText::new(label).size(13.5).color(text_color))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(ui.available_width(), 34.0));
        if ui.add(btn).clicked() {
            self.page = target;
            if target == Page::Mods && self.mod_results.is_empty() && !self.mods_loading {
                self.trigger_mod_search();
            }
            if target == Page::ResourcePacks && self.pack_results.is_empty() && !self.packs_loading {
                self.trigger_pack_search();
            }
        }
    }

    fn render_right_rail(&mut self, ctx: &egui::Context) {
        if self.page != Page::Play && self.page != Page::Explore {
            return;
        }
        egui::SidePanel::right("right_rail")
            .exact_width(270.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(13, 12, 21))
                    .stroke(Stroke::new(1.0, BORDER))
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| {
                Self::card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Friends").strong().color(WHITE));
                    ui.label(
                        RichText::new(if self.backend_online {
                            "No friends added yet."
                        } else {
                            "Connect the backend to view live friends and presence. No fake data shown."
                        })
                        .size(12.0)
                        .color(MUTED),
                    );
                });
                ui.add_space(10.0);
                Self::card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Local Servers").strong().color(WHITE));
                    if self.servers.is_empty() {
                        ui.label(RichText::new("No servers created yet.").size(12.0).color(MUTED));
                    } else {
                        for s in self.servers.iter().take(4) {
                            ui.label(RichText::new(format!("{} (:{})", s.name, s.port)).size(12.5).color(WHITE));
                        }
                    }
                });
                ui.add_space(10.0);
                Self::card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Latest News").strong().color(WHITE));
                    ui.label(
                        RichText::new("Connect the LunaClient backend to sync official updates and announcements.")
                            .size(12.0)
                            .color(MUTED),
                    );
                });
            });
    }

    fn render_play(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Play Minecraft").size(24.0).strong().color(WHITE));
        ui.label(RichText::new("Beyond the Frame Limit. Pure native desktop launcher.").color(MUTED));
        ui.add_space(14.0);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                render_skin_viewer(ui, &mut self.skin, "Not Signed In", Vec2::new(280.0, 320.0));
                ui.horizontal(|ui| {
                    if ui.button("Front").clicked() {
                        self.skin.yaw = 0.2;
                        self.skin.pitch = -0.08;
                    }
                    if ui.button("Back").clicked() {
                        self.skin.yaw = std::f32::consts::PI - 0.2;
                        self.skin.pitch = -0.08;
                    }
                    if ui.button("Reset").clicked() {
                        self.skin.yaw = 0.42;
                        self.skin.pitch = -0.10;
                        self.skin.zoom = 1.0;
                    }
                });
            });

            ui.add_space(12.0);
            ui.vertical(|ui| {
                Self::card_frame().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    let inst_label = match self.active_profile() {
                        Some(p) => format!("{}  ({} – {})", p.name, p.mc_version, p.loader),
                        None => format!("{} – {}", self.selected_mc_version, self.selected_loader),
                    };
                    ui.label(RichText::new("SELECTED INSTALLATION").size(10.0).strong().color(DIM));
                    ui.label(RichText::new(inst_label).size(19.0).strong().color(WHITE));
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Version:").color(MUTED));
                        egui::ComboBox::from_id_salt("play_mc_ver")
                            .selected_text(&self.selected_mc_version)
                            .show_ui(ui, |ui| {
                                let fallback = vec![self.settings.default_mc_version.clone()];
                                let list = if self.mc_versions.is_empty() {
                                    &fallback
                                } else {
                                    &self.mc_versions
                                };
                                for v in list {
                                    ui.selectable_value(&mut self.selected_mc_version, v.clone(), v);
                                }
                            });

                        ui.add_space(12.0);
                        ui.label(RichText::new("Loader:").color(MUTED));
                        egui::ComboBox::from_id_salt("play_loader")
                            .selected_text(format!("{}", self.selected_loader))
                            .show_ui(ui, |ui| {
                                for l in [
                                    ModLoader::Fabric,
                                    ModLoader::Vanilla,
                                    ModLoader::Forge,
                                    ModLoader::NeoForge,
                                    ModLoader::Quilt,
                                ] {
                                    let label = format!("{l}");
                                    ui.selectable_value(&mut self.selected_loader, l, label);
                                }
                            });
                    });

                    ui.add_space(14.0);
                    let play_btn = egui::Button::new(RichText::new("  PLAY  ").size(17.0).strong().color(WHITE))
                        .fill(PURPLE)
                        .stroke(Stroke::new(1.5, VIOLET))
                        .corner_radius(CornerRadius::same(10))
                        .min_size(Vec2::new(180.0, 44.0));
                    if ui.add(play_btn).clicked() {
                        self.status_banner = Some((
                            "Sign in with Microsoft OAuth (Settings → Account) to verify game ownership and launch Minecraft: Java Edition.".to_string(),
                            true,
                        ));
                    }
                });

                ui.add_space(10.0);
                Self::card_frame().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new("System Telemetry (Live via sysinfo)").strong().color(WHITE));
                    ui.label(RichText::new(format!("CPU: {} ({} cores)", self.system.cpu_brand, self.system.cpu_cores)).size(12.0).color(MUTED));
                    ui.label(RichText::new(format!("RAM: {} MB used / {} MB total", self.system.used_ram_mb, self.system.total_ram_mb)).size(12.0).color(MUTED));
                    ui.label(RichText::new(format!("OS: {}", self.system.os_name)).size(12.0).color(MUTED));
                    if ui.button("Refresh Telemetry").clicked() {
                        self.system = SystemSnapshot::capture();
                    }
                });
            });
        });
    }

    fn render_profiles(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Profiles").size(24.0).strong().color(WHITE));
        ui.label(RichText::new("Create independent Minecraft installations stored in profiles.json.").color(MUTED));
        ui.add_space(12.0);

        Self::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_profile_name).hint_text("Profile name"));
                ui.add(egui::TextEdit::singleline(&mut self.new_profile_version).desired_width(80.0));
                egui::ComboBox::from_id_salt("new_prof_loader")
                    .selected_text(format!("{}", self.new_profile_loader))
                    .show_ui(ui, |ui| {
                        for l in [
                            ModLoader::Fabric,
                            ModLoader::Vanilla,
                            ModLoader::Forge,
                            ModLoader::NeoForge,
                            ModLoader::Quilt,
                        ] {
                            let label = format!("{l}");
                            ui.selectable_value(&mut self.new_profile_loader, l, label);
                        }
                    });
                if ui.button("Create Profile").clicked() {
                    let mgr = ProfileManager::new(&self.base_dir);
                    match mgr.create(Profile::new(
                        self.new_profile_name.trim(),
                        self.new_profile_version.trim(),
                        self.new_profile_loader.clone(),
                    )) {
                        Ok(created) => {
                            self.new_profile_name.clear();
                            self.profiles = mgr.list().unwrap_or_default();
                            if self.settings.active_profile_id.is_none() {
                                self.settings.active_profile_id = Some(created.id);
                                let _ = self.settings.save(&self.base_dir);
                            }
                            self.status_banner = Some(("Profile created and saved to disk.".into(), false));
                        }
                        Err(e) => self.status_banner = Some((e.to_string(), true)),
                    }
                }
            });
        });

        ui.add_space(12.0);
        let mgr = ProfileManager::new(&self.base_dir);
        let mut changed = false;
        for p in self.profiles.clone() {
            let is_active = self.settings.active_profile_id.as_deref() == Some(p.id.as_str());
            Self::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&p.name).size(15.0).strong().color(WHITE));
                        ui.label(RichText::new(format!("{} · {} · {} MB RAM", p.mc_version, p.loader, p.ram_mb)).size(12.0).color(MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Delete").clicked() {
                            let _ = mgr.delete(&p.id);
                            changed = true;
                        }
                        if ui.button("Duplicate").clicked() {
                            let _ = mgr.duplicate(&p.id, None);
                            changed = true;
                        }
                        if ui.button(if is_active { "Active" } else { "Select" }).clicked() {
                            self.settings.active_profile_id = Some(p.id.clone());
                            let _ = self.settings.save(&self.base_dir);
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
        if changed {
            self.profiles = mgr.list().unwrap_or_default();
        }
    }

    fn render_mods(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Mods Manager").size(24.0).strong().color(WHITE));
        ui.label(RichText::new("Real Modrinth v2 API search + direct JAR installation into your active profile.").color(MUTED));
        ui.add_space(10.0);

        // Installed mods for active profile
        if let Some(profile) = self.active_profile().cloned() {
            let inst_dir = profile.instance_dir(&self.base_dir);
            if let Ok(installed) = list_installed_mods(&inst_dir) {
                if !installed.is_empty() {
                    let warnings = detect_conflicts(&installed);
                    Self::card_frame().show(ui, |ui| {
                        ui.label(RichText::new(format!("Installed Mods ({})", installed.len())).strong());
                        for w in warnings {
                            ui.label(RichText::new(format!("Conflict: {w}")).size(12.0).color(ERROR));
                        }
                        for m in installed {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&m.file_name).size(12.0).color(if m.enabled { WHITE } else { DIM }));
                                if ui.button(if m.enabled { "Disable" } else { "Enable" }).clicked() {
                                    let _ = toggle_mod(&inst_dir, &m.file_name, !m.enabled);
                                }
                                if ui.button("Remove").clicked() {
                                    let _ = remove_mod(&inst_dir, &m.file_name);
                                }
                            });
                        }
                    });
                    ui.add_space(10.0);
                }
            }
        }

        Self::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.mod_query).hint_text("Search Sodium, Lithium, FerriteCore..."));
                if ui.button(if self.mods_loading { "Searching..." } else { "Search Modrinth" }).clicked() {
                    self.trigger_mod_search();
                }
            });
            ui.horizontal(|ui| {
                for (id, label) in [
                    ("all", "All"),
                    ("optimization", "Performance"),
                    ("utility", "Utility"),
                    ("game-mechanics", "World"),
                    ("equipment", "PvP"),
                ] {
                    if ui.selectable_label(self.mod_category == id, label).clicked() {
                        self.mod_category = id.to_string();
                        self.trigger_mod_search();
                    }
                }
            });
        });

        ui.add_space(10.0);
        for hit in self.mod_results.clone() {
            Self::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&hit.title).strong().size(15.0).color(WHITE));
                        ui.label(RichText::new(format!("by {} · {} downloads", hit.author, hit.downloads)).size(11.0).color(DIM));
                        ui.label(RichText::new(&hit.description).size(12.0).color(MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Install JAR").clicked() {
                            if let Some(p) = self.active_profile().cloned() {
                                let dest = p.instance_dir(&self.base_dir).join("mods");
                                let tx = self.tx.clone();
                                let pid = hit.project_id.clone();
                                let title = hit.title.clone();
                                let ldr = format!("{}", p.loader).to_lowercase();
                                let ver = p.mc_version.clone();
                                std::thread::spawn(move || {
                                    let res = download_project_to_dir(&pid, Some(&ldr), Some(&ver), &dest)
                                        .map(|path| format!("Installed {title} -> {}", path.display()));
                                    let _ = tx.send(BgMessage::DownloadDone(res));
                                });
                            } else {
                                self.status_banner = Some(("Create/select a profile first to install mods.".into(), true));
                            }
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

    fn render_packs(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Resource Packs").size(24.0).strong().color(WHITE));
        ui.label(RichText::new("Browse Modrinth resource packs and install ZIP archives directly into your profile.").color(MUTED));
        ui.add_space(10.0);

        if let Some(profile) = self.active_profile().cloned() {
            let inst_dir = profile.instance_dir(&self.base_dir);
            if let Ok(installed) = list_resource_packs(&inst_dir) {
                if !installed.is_empty() {
                    Self::card_frame().show(ui, |ui| {
                        ui.label(RichText::new(format!("Installed Packs ({})", installed.len())).strong());
                        for p in installed {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&p.file_name).size(12.0));
                                if ui.button("Remove").clicked() {
                                    let _ = remove_resource_pack(&inst_dir, &p.file_name);
                                }
                            });
                        }
                    });
                    ui.add_space(10.0);
                }
            }
        }

        Self::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.pack_query).hint_text("Search resource packs..."));
                if ui.button(if self.packs_loading { "Searching..." } else { "Search Modrinth" }).clicked() {
                    self.trigger_pack_search();
                }
            });
        });

        ui.add_space(10.0);
        for hit in self.pack_results.clone() {
            Self::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&hit.title).strong().color(WHITE));
                        ui.label(RichText::new(&hit.description).size(12.0).color(MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Install ZIP").clicked() {
                            if let Some(p) = self.active_profile().cloned() {
                                let dest = p.instance_dir(&self.base_dir).join("resourcepacks");
                                let tx = self.tx.clone();
                                let pid = hit.project_id.clone();
                                let title = hit.title.clone();
                                std::thread::spawn(move || {
                                    let res = download_project_to_dir(&pid, None, None, &dest)
                                        .map(|path| format!("Installed pack {title} -> {}", path.display()));
                                    let _ = tx.send(BgMessage::DownloadDone(res));
                                });
                            } else {
                                self.status_banner = Some(("Create/select a profile first to install resource packs.".into(), true));
                            }
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

    fn render_cosmetics(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Cosmetics").size(24.0).strong().color(WHITE));
        ui.label(RichText::new("Local preview cosmetics render on LunaClient only. Unmodified vanilla clients do not display them.").color(MUTED));
        ui.add_space(12.0);
        ui.horizontal_top(|ui| {
            render_skin_viewer(ui, &mut self.skin, "Preview", Vec2::new(300.0, 340.0));
            ui.add_space(12.0);
            Self::card_frame().show(ui, |ui| {
                ui.checkbox(&mut self.skin.cape_enabled, "Show Cape");
                ui.checkbox(&mut self.skin.wings_enabled, "Preview Wings");
                ui.checkbox(&mut self.skin.hat_enabled, "Preview Crown Hat");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Luna Purple").clicked() {
                        self.skin.cape_color = PURPLE;
                    }
                    if ui.button("Electric Violet").clicked() {
                        self.skin.cape_color = VIOLET;
                    }
                    if ui.button("Midnight").clicked() {
                        self.skin.cape_color = SURFACE_2;
                    }
                });
            });
        });
    }

    fn render_servers(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("LunaServers").size(24.0).strong().color(WHITE));
        ui.label(RichText::new("Local dedicated servers run on your PC: your machine must stay online, upload speed matters, and NAT/firewall rules apply.").color(WARNING));
        ui.add_space(10.0);

        Self::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.srv_name).hint_text("Server name"));
                ui.add(egui::TextEdit::singleline(&mut self.srv_version).desired_width(70.0));
                ui.add(egui::TextEdit::singleline(&mut self.srv_port).desired_width(60.0));
                ui.add(egui::TextEdit::singleline(&mut self.srv_ram).desired_width(60.0));
                egui::ComboBox::from_id_salt("srv_sw")
                    .selected_text(format!("{:?}", self.srv_software))
                    .show_ui(ui, |ui| {
                        for sw in [
                            ServerSoftware::Paper,
                            ServerSoftware::Purpur,
                            ServerSoftware::Vanilla,
                            ServerSoftware::Fabric,
                            ServerSoftware::Forge,
                            ServerSoftware::NeoForge,
                        ] {
                            ui.selectable_value(&mut self.srv_software, sw.clone(), format!("{sw:?}"));
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.srv_pvp, "PvP");
                ui.checkbox(&mut self.srv_whitelist, "Whitelist");
                ui.checkbox(&mut self.srv_accept_eula, "I accept the Minecraft EULA (aka.ms/MinecraftEULA)");
                if ui.button("Create Server").clicked() {
                    if !self.srv_accept_eula {
                        self.status_banner = Some(("Accept the Minecraft EULA first.".into(), true));
                    } else {
                        let mgr = LocalServerManager::new(&self.base_dir);
                        let cfg = LocalServerConfig {
                            id: String::new(),
                            name: self.srv_name.trim().to_string(),
                            mc_version: self.srv_version.trim().to_string(),
                            software: self.srv_software.clone(),
                            port: self.srv_port.parse().unwrap_or(25565),
                            ram_mb: self.srv_ram.parse().unwrap_or(4096),
                            max_players: self.srv_max_players.parse().unwrap_or(10),
                            world_type: "minecraft:normal".into(),
                            difficulty: self.srv_difficulty.clone(),
                            gamemode: self.srv_gamemode.clone(),
                            pvp: self.srv_pvp,
                            whitelist: self.srv_whitelist,
                            motd: format!("{} — LunaClient", self.srv_name.trim()),
                            created_at: Utc::now(),
                        };
                        match mgr.create(cfg, true) {
                            Ok(_) => {
                                self.srv_name.clear();
                                self.servers = mgr.list().unwrap_or_default();
                                self.status_banner = Some(("Server directory, server.properties, and eula.txt created.".into(), false));
                            }
                            Err(e) => self.status_banner = Some((e.to_string(), true)),
                        }
                    }
                }
            });
        });

        ui.add_space(10.0);
        let mgr = LocalServerManager::new(&self.base_dir);
        for s in self.servers.clone() {
            Self::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} — {:?} {} (:{}, {} MB)", s.name, s.software, s.mc_version, s.port, s.ram_mb)).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Delete").clicked() {
                            let _ = mgr.delete(&s.id);
                            self.servers = mgr.list().unwrap_or_default();
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

    fn render_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Settings").size(24.0).strong().color(WHITE));
        ui.label(RichText::new(format!("Persisted to: {}", LauncherSettings::settings_path(&self.base_dir).display())).size(12.0).color(MUTED));
        ui.add_space(12.0);

        Self::card_frame().show(ui, |ui| {
            ui.label(RichText::new("Performance Preset").strong());
            egui::ComboBox::from_id_salt("preset_cb")
                .selected_text(format!("{:?}", self.settings.performance_preset))
                .show_ui(ui, |ui| {
                    for p in [
                        PerformancePreset::Potato,
                        PerformancePreset::LowEnd,
                        PerformancePreset::Balanced,
                        PerformancePreset::HighPerformance,
                        PerformancePreset::Custom,
                    ] {
                        ui.selectable_value(&mut self.settings.performance_preset, p.clone(), format!("{p:?}"));
                    }
                });

            ui.add(egui::Slider::new(&mut self.settings.default_ram_mb, 1024..=16384).text("Default RAM (MB)"));
            ui.label(RichText::new("JVM Arguments").size(12.0).color(MUTED));
            ui.add(egui::TextEdit::multiline(&mut self.settings.jvm_args).desired_rows(2).desired_width(f32::INFINITY));
            ui.label(RichText::new("Backend URL").size(12.0).color(MUTED));
            ui.add(egui::TextEdit::singleline(&mut self.settings.backend_url).desired_width(f32::INFINITY));

            ui.add_space(6.0);
            ui.label(RichText::new("Detected Java Runtimes:").size(12.0).color(MUTED));
            if self.java_list.is_empty() {
                ui.label(RichText::new("No system Java detected in PATH / JAVA_HOME.").size(12.0).color(WARNING));
            } else {
                for j in &self.java_list {
                    ui.label(RichText::new(format!("Java {} — {}", j.major, j.path.display())).size(12.0).color(SUCCESS));
                }
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Save Settings").clicked() {
                    match self.settings.save(&self.base_dir) {
                        Ok(_) => self.status_banner = Some(("Settings saved to disk.".into(), false)),
                        Err(e) => self.status_banner = Some((e.to_string(), true)),
                    }
                }
                if ui.button("Apply Preset to Active Profile options.txt").clicked() {
                    if let Some(p) = self.active_profile().cloned() {
                        match apply_preset_to_options_txt(&p.instance_dir(&self.base_dir), &self.settings.performance_preset) {
                            Ok(_) => self.status_banner = Some(("Wrote real Minecraft options.txt for active profile.".into(), false)),
                            Err(e) => self.status_banner = Some((e.to_string(), true)),
                        }
                    } else {
                        self.status_banner = Some(("Select or create a profile first.".into(), true));
                    }
                }
                if ui.button("Reset").clicked() {
                    if let Ok(reset) = LauncherSettings::reset(&self.base_dir) {
                        self.settings = reset;
                        self.status_banner = Some(("Settings reset to defaults.".into(), false));
                    }
                }
            });
        });
    }
}

impl eframe::App for LunaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_bg();
        self.render_topbar(ctx);
        self.render_sidebar(ctx);
        self.render_right_rail(ctx);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(MIDNIGHT).inner_margin(Margin::same(20)))
            .show(ctx, |ui| {
                if let Some((msg, is_err)) = self.status_banner.clone() {
                    Frame::new()
                        .fill(if is_err { Color32::from_rgba_premultiplied(239, 83, 80, 32) } else { Color32::from_rgba_premultiplied(67, 201, 137, 32) })
                        .stroke(Stroke::new(1.0, if is_err { ERROR } else { SUCCESS }))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(msg).size(12.0).color(if is_err { ERROR } else { SUCCESS }));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Dismiss").clicked() {
                                        self.status_banner = None;
                                    }
                                });
                            });
                        });
                    ui.add_space(10.0);
                }

                ScrollArea::vertical().show(ui, |ui| match self.page {
                    Page::Play => self.render_play(ui),
                    Page::Profiles => self.render_profiles(ui),
                    Page::Mods => self.render_mods(ui),
                    Page::ResourcePacks => self.render_packs(ui),
                    Page::Cosmetics => self.render_cosmetics(ui),
                    Page::Friends => {
                        ui.heading(RichText::new("Friends & Parties").size(24.0).strong().color(WHITE));
                        ui.label(RichText::new("Requires the PostgreSQL-backed LunaClient backend. Zero fake friends are shown.").color(MUTED));
                    }
                    Page::Chat => {
                        ui.heading(RichText::new("Chat").size(24.0).strong().color(WHITE));
                        ui.label(RichText::new("Real-time WebSocket messaging requires the LunaClient backend.").color(MUTED));
                    }
                    Page::Servers => self.render_servers(ui),
                    Page::Explore => {
                        ui.heading(RichText::new("Explore").size(24.0).strong().color(WHITE));
                        ui.label(RichText::new("Discover live mods, resource packs, and create local dedicated servers.").color(MUTED));
                    }
                    Page::Store => {
                        ui.heading(RichText::new("Store").size(24.0).strong().color(WHITE));
                        ui.label(RichText::new("Server-verified entitlements only. No fake coin balances or simulated purchases.").color(MUTED));
                    }
                    Page::Settings => self.render_settings(ui),
                });
            });
    }
}
