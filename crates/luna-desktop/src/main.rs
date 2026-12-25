#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod modrinth;
mod skin3d;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("LunaClient — Beyond the Frame Limit.")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 620.0])
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "LunaClient",
        options,
        Box::new(|cc| Ok(Box::new(app::LunaApp::new(cc)))),
    )
}
