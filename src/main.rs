#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod render;
mod templates;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        // Intel HD 520 (driver lama) crash dengan backend wgpu/DX12, jadi pakai OpenGL.
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("Crosshair Studio")
            .with_inner_size([540.0, 680.0])
            .with_min_inner_size([460.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Crosshair Studio",
        options,
        Box::new(|cc| Ok(Box::new(app::CrosshairApp::new(cc)))),
    )
}
