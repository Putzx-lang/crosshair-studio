#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod render;
mod templates;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Crosshair Studio")
            .with_inner_size([560.0, 800.0])
            .with_min_inner_size([480.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Crosshair Studio",
        options,
        Box::new(|cc| Ok(Box::new(app::CrosshairApp::new(cc)))),
    )
}
