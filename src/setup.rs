//! Wizard pemasangan mandiri: satu exe, tanpa admin, tanpa unduh tambahan.

use std::path::PathBuf;
use std::process::Command;

use eframe::egui;

use crate::install;

const PANEL: egui::Color32 = egui::Color32::from_rgb(29, 36, 45);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(42, 53, 66);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(44, 104, 166);
const ACCENT_BG: egui::Color32 = egui::Color32::from_rgb(38, 72, 106);
const TEXT: egui::Color32 = egui::Color32::from_rgb(232, 238, 245);
const MUTED: egui::Color32 = egui::Color32::from_rgb(180, 193, 207);
const DANGER: egui::Color32 = egui::Color32::from_rgb(255, 147, 138);

pub struct SetupApp {
    directory: String,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
    error: Option<String>,
    installed: Option<PathBuf>,
    launch_error: Option<String>,
}

impl SetupApp {
    pub fn new(ctx: &egui::Context) -> Self {
        apply_style(ctx);
        Self {
            directory: install::default_directory()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            desktop_shortcut: false,
            start_menu_shortcut: true,
            error: None,
            installed: None,
            launch_error: None,
        }
    }

    fn install(&mut self) {
        let directory = PathBuf::from(self.directory.trim());
        if directory.as_os_str().is_empty() {
            self.error = Some("Pilih folder instalasi dulu.".to_owned());
            return;
        }
        let options = install::Options {
            directory,
            desktop_shortcut: self.desktop_shortcut,
            start_menu_shortcut: self.start_menu_shortcut,
        };
        match install::install_to(&options) {
            Ok(destination) => {
                self.error = None;
                self.installed = Some(destination);
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn launch(&mut self, ctx: &egui::Context) {
        let Some(destination) = &self.installed else {
            return;
        };
        match Command::new(destination).spawn() {
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(error) => {
                self.launch_error = Some(format!("Aplikasi gagal dijalankan: {error}"));
            }
        }
    }

    fn success(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(destination) = self.installed.clone() else {
            return;
        };
        ui.add_space(4.0);
        ui.heading("Selesai");
        ui.label("Crosshair Studio sudah terpasang.");
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(destination.display().to_string())
                .small()
                .color(MUTED),
        );
        ui.label(
            egui::RichText::new("Buka lewat Start Menu kapan saja. Pengaturan tersimpan di profil Windows-mu.")
                .small()
                .color(MUTED),
        );
        if let Some(error) = &self.launch_error {
            ui.label(egui::RichText::new(error).small().color(DANGER));
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [170.0, 38.0],
                    egui::Button::new(egui::RichText::new("Jalankan sekarang").color(egui::Color32::WHITE))
                        .fill(ACCENT),
                )
                .clicked()
            {
                self.launch(ctx);
            }
            if ui.add_sized([110.0, 38.0], egui::Button::new("Tutup")).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}

impl eframe::App for SetupApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::same(24)),
            )
            .show(ui, |ui| {
                if self.installed.is_some() {
                    self.success(ui, &ctx);
                    return;
                }

                ui.heading("Pasang Crosshair Studio");
                ui.label(
                    egui::RichText::new(
                        "Installer ini menyalin aplikasi ke folder pilihanmu, tanpa hak administrator dan tanpa unduh tambahan.",
                    )
                    .small()
                    .color(MUTED),
                );
                ui.add_space(14.0);

                ui.label(egui::RichText::new("FOLDER INSTALASI").small().strong().color(MUTED));
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let picker_width = 110.0;
                    let field_width = (ui.available_width() - picker_width - 8.0).max(160.0);
                    ui.add_sized(
                        [field_width, 26.0],
                        egui::TextEdit::singleline(&mut self.directory),
                    );
                    if ui
                        .add_sized([picker_width, 26.0], egui::Button::new("Pilih folder"))
                        .clicked()
                    {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            self.directory = folder.display().to_string();
                        }
                    }
                });

                ui.add_space(14.0);
                ui.label(egui::RichText::new("SHORTCUT").small().strong().color(MUTED));
                ui.checkbox(&mut self.start_menu_shortcut, "Start Menu");
                ui.checkbox(&mut self.desktop_shortcut, "Desktop");

                if let Some(error) = &self.error {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(error).small().color(DANGER));
                }

                ui.add_space(18.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 40.0],
                        egui::Button::new(
                            egui::RichText::new("Pasang").strong().color(egui::Color32::WHITE),
                        )
                        .fill(ACCENT_BG),
                    )
                    .clicked()
                {
                    self.install();
                }

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(
                        "Setelah terpasang, jalankan dari shortcut. Aplikasi menutup panel ke system tray, crosshair tetap jalan.",
                    )
                    .small()
                    .color(MUTED),
                );
            });
    }
}

fn apply_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 7.0);
    style.visuals.panel_fill = PANEL;
    style.visuals.window_fill = PANEL;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.widgets.inactive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.fg_stroke.color = TEXT;
    style.visuals.widgets.hovered.bg_fill = ACCENT;
    style.visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
    style.visuals.widgets.active.bg_fill = ACCENT;
    style.visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
    style.visuals.selection.bg_fill = ACCENT;
    ctx.set_style_of(egui::Theme::Dark, style);
}
