#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod config;
#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod install;
#[cfg(windows)]
mod instance;
#[cfg(windows)]
mod monitor;
#[cfg(windows)]
mod render;
#[cfg(windows)]
mod setup;
#[cfg(windows)]
mod share;
#[cfg(windows)]
mod svg_ops;
#[cfg(windows)]
mod templates;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod update;

#[cfg(windows)]
use eframe::egui;

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let has_flag = |flag: &str| args.iter().any(|arg| arg == flag);

    if has_flag("--list-monitors") {
        for (index, monitor) in monitor::list().iter().enumerate() {
            println!(
                "{index}: {} · {}x{} at {},{} · skala {:.2}{}",
                monitor.name,
                monitor.width,
                monitor.height,
                monitor.x,
                monitor.y,
                monitor.scale,
                if monitor.primary { " (utama)" } else { "" }
            );
        }
        return Ok(());
    }
    if has_flag("--check-update") {
        match update::check() {
            Ok(release) => println!("Rilis terbaru: {}", release.tag),
            Err(error) => {
                eprintln!("Gagal cek pembaruan: {error}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    if has_flag("--setup") || named_as_setup() {
        return run_setup();
    }

    let uninstall_requested = has_flag("--uninstall");
    let start_hidden = has_flag("--background");
    let Some(instance) = instance::Instance::acquire(uninstall_requested)? else {
        return Ok(());
    };
    let icon = icon::window_icon().map_err(|error| {
        std::io::Error::new(std::io::ErrorKind::Other, format!("App icon: {error}"))
    })?;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Crosshair Studio")
        .with_inner_size([620.0, 640.0])
        .with_min_inner_size([560.0, 540.0])
        .with_transparent(true)
        .with_icon(icon);
    if let Some(position) = centered_panel_position(620.0, 640.0) {
        viewport = viewport.with_position(position);
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport,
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
                start_hidden,
            )))
        }),
    )?;
    Ok(())
}

/// Letakkan panel di tengah layar utama supaya bagian bawah tidak tertutup taskbar.
#[cfg(windows)]
fn centered_panel_position(width: f32, height: f32) -> Option<egui::Pos2> {
    let monitors = monitor::list();
    let monitor = monitors
        .iter()
        .find(|monitor| monitor.primary)
        .or_else(|| monitors.first())?;
    let scale = monitor.scale.max(0.5);
    let outer_width = width * scale;
    let outer_height = (height + 32.0) * scale;
    Some(egui::pos2(
        (monitor.x as f32 + (monitor.width as f32 - outer_width) * 0.5) / scale,
        (monitor.y as f32 + (monitor.height as f32 - outer_height) * 0.5) / scale,
    ))
}

/// Rilis GitHub menyertakan `crosshair-studio-setup.exe` sebagai penanda wizard.
#[cfg(windows)]
fn named_as_setup() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().to_ascii_lowercase())
        })
        .is_some_and(|stem| stem == "crosshair-studio-setup")
}

#[cfg(windows)]
fn run_setup() -> Result<(), Box<dyn std::error::Error>> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Pemasangan Crosshair Studio")
        .with_inner_size([560.0, 470.0])
        .with_resizable(false);
    if let Ok(icon) = icon::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Pemasangan Crosshair Studio",
        options,
        Box::new(|cc| Ok(Box::new(setup::SetupApp::new(&cc.egui_ctx)))),
    )?;
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Crosshair Studio is currently supported on Windows 10 and 11.");
}
