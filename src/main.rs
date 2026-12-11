#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod config;
#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod install;
#[cfg(windows)]
mod instance;
#[cfg(windows)]
mod render;
#[cfg(windows)]
mod templates;
#[cfg(windows)]
mod tray;

#[cfg(windows)]
use eframe::egui;

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let uninstall_requested = std::env::args().any(|arg| arg == "--uninstall");
    let Some(instance) = instance::Instance::acquire(uninstall_requested)? else {
        return Ok(());
    };
    let icon = icon::window_icon().map_err(|error| {
        std::io::Error::new(std::io::ErrorKind::Other, format!("App icon: {error}"))
    })?;
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("Crosshair Studio")
            .with_inner_size([620.0, 640.0])
            .with_min_inner_size([560.0, 540.0])
            .with_transparent(true)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Crosshair Studio",
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::CrosshairApp::new(
                cc,
                instance,
                uninstall_requested,
            )))
        }),
    )?;
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Crosshair Studio is currently supported on Windows 10 and 11.");
}
