use std::time::{Duration, Instant};

use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::config::Config;
use crate::render;
use crate::templates::{Template, TEMPLATES};

const OVERLAY_VIEWPORT: &str = "crosshair_overlay";

#[derive(Clone, Copy, Debug)]
enum HotkeyAction {
    ToggleOverlay,
    ToggleEdit,
}

pub struct CrosshairApp {
    svg_text: String,
    size: f32,
    opacity: f32,
    offset: egui::Vec2,
    show_overlay: bool,
    edit_mode: bool,

    overlay_tex: Option<egui::TextureHandle>,
    thumbs: Vec<Option<egui::TextureHandle>>,
    selected_template: Option<usize>,

    render_error: Option<String>,
    status: String,
    needs_render: bool,
    last_ppp: f32,

    last_sent_pos: Option<egui::Pos2>,
    last_sent_size: Option<f32>,
    last_passthrough: Option<bool>,

    dirty: bool,
    last_save: Instant,

    hotkey_rx: Option<std::sync::mpsc::Receiver<HotkeyAction>>,
    _hotkey_manager: Option<GlobalHotKeyManager>,
}

impl CrosshairApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load();
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        let thumbs: Vec<Option<egui::TextureHandle>> = TEMPLATES
            .iter()
            .map(|template| {
                render::rasterize(template.svg, 128, 1.0).ok().map(|raster| {
                    cc.egui_ctx.load_texture(
                        format!("thumb_{}", template.name),
                        raster.to_color_image(),
                        egui::TextureOptions::LINEAR,
                    )
                })
            })
            .collect();

        let selected_template = TEMPLATES.iter().position(|t| t.svg == config.svg);
        let first_run = !Config::exists();
        let (hotkey_manager, hotkey_rx) = match Self::setup_hotkeys(&cc.egui_ctx) {
            Some((manager, rx)) => (Some(manager), Some(rx)),
            None => (None, None),
        };

        Self {
            svg_text: config.svg,
            size: config.size.clamp(32.0, 320.0),
            opacity: config.opacity.clamp(0.05, 1.0),
            offset: egui::vec2(config.offset[0], config.offset[1]),
            show_overlay: config.show_overlay,
            edit_mode: false,
            overlay_tex: None,
            thumbs,
            selected_template,
            render_error: None,
            status: if first_run {
                "Selamat datang! Pilih template, lalu atur posisi.".to_owned()
            } else {
                "Siap. Pengaturan terakhir dipulihkan.".to_owned()
            },
            needs_render: true,
            last_ppp: 0.0,
            last_sent_pos: None,
            last_sent_size: None,
            last_passthrough: None,
            dirty: first_run,
            last_save: Instant::now(),
            hotkey_rx,
            _hotkey_manager: hotkey_manager,
        }
    }

    /// F7 = tampil/sembunyikan overlay, F8 = mode atur posisi.
    fn setup_hotkeys(
        ctx: &egui::Context,
    ) -> Option<(GlobalHotKeyManager, std::sync::mpsc::Receiver<HotkeyAction>)> {
        let manager = GlobalHotKeyManager::new().ok()?;
        let toggle = HotKey::new(None, Code::F7);
        let edit = HotKey::new(None, Code::F8);
        manager.register(toggle).ok()?;
        manager.register(edit).ok()?;

        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("global-hotkeys".to_owned())
            .spawn(move || {
                let receiver = GlobalHotKeyEvent::receiver();
                while let Ok(event) = receiver.recv() {
                    if event.state != HotKeyState::Pressed {
                        continue;
                    }
                    let action = if event.id == toggle.id() {
                        Some(HotkeyAction::ToggleOverlay)
                    } else if event.id == edit.id() {
                        Some(HotkeyAction::ToggleEdit)
                    } else {
                        None
                    };
                    if let Some(action) = action {
                        if tx.send(action).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                }
            })
            .ok()?;

        Some((manager, rx))
    }

    fn handle_hotkeys(&mut self) {
        let Some(rx) = &self.hotkey_rx else {
            return;
        };

        while let Ok(action) = rx.try_recv() {
            match action {
                HotkeyAction::ToggleOverlay => {
                    self.show_overlay = !self.show_overlay;
                    self.dirty = true;
                    self.status = if self.show_overlay {
                        "Overlay ditampilkan (F7).".to_owned()
                    } else {
                        "Overlay disembunyikan (F7).".to_owned()
                    };
                }
                HotkeyAction::ToggleEdit => {
                    if self.show_overlay {
                        self.edit_mode = !self.edit_mode;
                        self.last_passthrough = None;
                        self.status = if self.edit_mode {
                            "Mode atur posisi aktif (F8). Drag overlay, Esc untuk kunci.".to_owned()
                        } else {
                            "Posisi dikunci (F8).".to_owned()
                        };
                    }
                }
            }
        }
    }

    fn ensure_texture(&mut self, ctx: &egui::Context) {
        let ppp = ctx.pixels_per_point();
        if !self.needs_render && (ppp - self.last_ppp).abs() <= 0.01 {
            return;
        }

        let pixels = ((self.size.clamp(16.0, 480.0) * ppp).round() as u32).clamp(16, 1024);
        match rasterize_safe(&self.svg_text, pixels, 1.0) {
            Ok(raster) => {
                self.overlay_tex = Some(ctx.load_texture(
                    "crosshair_overlay_tex",
                    raster.to_color_image(),
                    egui::TextureOptions::LINEAR,
                ));
                self.render_error = None;
            }
            Err(err) => self.render_error = Some(err),
        }

        self.last_ppp = ppp;
        self.needs_render = false;
    }

    fn set_offset(&mut self, offset: egui::Vec2) {
        self.offset = offset;
        self.dirty = true;
        self.last_sent_pos = None;
    }

    fn nudge(&mut self, delta: egui::Vec2) {
        let offset = self.offset + delta;
        self.set_offset(offset);
    }

    fn center(&mut self) {
        self.set_offset(egui::Vec2::ZERO);
        self.status = "Crosshair diposisikan di tengah layar.".to_owned();
    }

    fn reset_all(&mut self) {
        self.svg_text = TEMPLATES[0].svg.to_owned();
        self.selected_template = Some(0);
        self.size = 120.0;
        self.opacity = 1.0;
        self.set_offset(egui::Vec2::ZERO);
        self.needs_render = true;
        self.dirty = true;
        self.status = "Diatur ulang ke template Classic Green.".to_owned();
    }

    fn open_svg_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG", &["svg"])
            .pick_file()
        else {
            return;
        };

        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.svg_text = text;
                self.selected_template = None;
                self.needs_render = true;
                self.dirty = true;
                self.status = format!("Dimuat: {}", path.display());
            }
            Err(err) => self.status = format!("Gagal membaca file: {err}"),
        }
    }

    fn save_svg_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG", &["svg"])
            .set_file_name("crosshair.svg")
            .save_file()
        else {
            return;
        };

        match std::fs::write(&path, self.svg_text.as_bytes()) {
            Ok(()) => self.status = format!("Disimpan: {}", path.display()),
            Err(err) => self.status = format!("Gagal menyimpan file: {err}"),
        }
    }

    fn panel(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(22, 23, 27)))
            .show(ui, |ui| {
                ui.add_space(10.0);
                ui.heading("Crosshair Studio");
                ui.label(
                    egui::RichText::new("Crosshair dari SVG, tanpa PNG. Posisi bebas diatur.")
                        .small()
                        .weak(),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let mut show_overlay = self.show_overlay;
                    if ui
                        .checkbox(&mut show_overlay, "Tampilkan overlay")
                        .changed()
                    {
                        self.show_overlay = show_overlay;
                        self.dirty = true;
                    }
                    ui.label(
                        egui::RichText::new("(F7)")
                            .small()
                            .weak(),
                    );
                });
                ui.add_space(4.0);
                ui.separator();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.templates_section(ui);
                        self.svg_section(ui);
                        self.look_section(ui);
                        self.position_section(ui);
                        self.footer(ui);
                    });
            });
    }

    fn templates_section(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        section_title(ui, "TEMPLATE BAWAAN");
        ui.add_space(2.0);

        let mut index = 0usize;
        for chunk in TEMPLATES.chunks(4) {
            ui.horizontal(|ui| {
                for template in chunk {
                    let current = index;
                    index += 1;
                    self.template_tile(ui, current, template);
                }
            });
        }
    }

    fn template_tile(&mut self, ui: &mut egui::Ui, index: usize, template: &Template) {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(105.0, 116.0), egui::Sense::click());
        let selected = self.selected_template == Some(index);

        let fill = if selected {
            egui::Color32::from_rgb(34, 60, 44)
        } else if response.hovered() {
            egui::Color32::from_rgb(40, 42, 48)
        } else {
            egui::Color32::from_rgb(29, 30, 36)
        };

        let corner = egui::CornerRadius::same(8);
        ui.painter().rect_filled(rect, corner, fill);
        if selected {
            ui.painter().rect_stroke(
                rect,
                corner,
                egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 200, 120)),
                egui::StrokeKind::Inside,
            );
        }

        let image_rect = egui::Rect::from_min_size(
            rect.min + egui::vec2(8.0, 6.0),
            egui::vec2(rect.width() - 16.0, rect.width() - 16.0),
        );
        if let Some(Some(texture)) = self.thumbs.get(index) {
            ui.painter().image(
                texture.id(),
                image_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }

        ui.painter().text(
            egui::pos2(rect.center().x, rect.max.y - 7.0),
            egui::Align2::CENTER_BOTTOM,
            template.name,
            egui::FontId::proportional(11.0),
            egui::Color32::from_gray(205),
        );

        if response.clicked() {
            self.svg_text = template.svg.to_owned();
            self.selected_template = Some(index);
            self.needs_render = true;
            self.dirty = true;
            self.status = format!("Template: {}", template.name);
        }
        response.on_hover_text(format!("Pakai template {}", template.name));
    }

    fn svg_section(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        section_title(ui, "SVG MILIKMU");
        ui.add_space(2.0);

        ui.horizontal(|ui| {
            if ui.button("Muat file SVG...").clicked() {
                self.open_svg_file();
            }
            if ui.button("Simpan SVG...").clicked() {
                self.save_svg_file();
            }
            if ui.button("Reset").clicked() {
                self.reset_all();
            }
        });

        let response = ui.add(
            egui::TextEdit::multiline(&mut self.svg_text)
                .code_editor()
                .desired_rows(11)
                .desired_width(f32::INFINITY)
                .hint_text("<svg xmlns=\"http://www.w3.org/2000/svg\" ...>...</svg>"),
        );
        if response.changed() {
            self.selected_template = None;
            self.needs_render = true;
            self.dirty = true;
        }

        if let Some(err) = &self.render_error {
            ui.colored_label(
                egui::Color32::from_rgb(255, 120, 120),
                format!("SVG tidak valid: {err}"),
            );
        }
        ui.label(egui::RichText::new(self.status.as_str()).small().weak());
    }

    fn look_section(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        section_title(ui, "TAMPILAN");
        ui.add_space(2.0);

        if ui
            .add(egui::Slider::new(&mut self.size, 32.0..=320.0).text("Ukuran"))
            .changed()
        {
            self.needs_render = true;
            self.dirty = true;
        }

        ui.horizontal(|ui| {
            ui.label("Cepat:");
            for (label, value) in [("Kecil", 64.0f32), ("Sedang", 120.0), ("Besar", 200.0)] {
                if ui
                    .selectable_label((self.size - value).abs() < 0.5, label)
                    .clicked()
                {
                    self.size = value;
                    self.needs_render = true;
                    self.dirty = true;
                }
            }
        });

        if ui
            .add(egui::Slider::new(&mut self.opacity, 0.15..=1.0).text("Opasitas"))
            .changed()
        {
            self.dirty = true;
        }

        ui.add_space(6.0);
        let mut edit_mode = self.edit_mode;
        if ui
            .checkbox(&mut edit_mode, "Atur posisi (drag di overlay)")
            .changed()
        {
            self.edit_mode = edit_mode;
            self.last_passthrough = None;
            if edit_mode {
                self.status = "Mode atur posisi: drag overlay, panah = 1 px, Shift+Panah = 10 px."
                    .to_owned();
            } else {
                self.status = "Posisi dikunci.".to_owned();
            }
        }

        ui.add_space(8.0);
        if let Some(texture) = &self.overlay_tex {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(132.0, 132.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::same(8), egui::Color32::from_gray(14));
            ui.painter().image(
                texture.id(),
                rect.shrink(6.0),
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::from_white_alpha((self.opacity * 255.0).round() as u8),
            );
        }
    }

    fn position_section(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        section_title(ui, "POSISI");
        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.label("X");
            let x = ui.add(
                egui::DragValue::new(&mut self.offset.x)
                    .speed(1.0)
                    .range(-3000.0..=3000.0),
            );
            ui.label("Y");
            let y = ui.add(
                egui::DragValue::new(&mut self.offset.y)
                    .speed(1.0)
                    .range(-3000.0..=3000.0),
            );
            if x.changed() || y.changed() {
                self.dirty = true;
                self.last_sent_pos = None;
            }
        });

        ui.horizontal(|ui| {
            if ui.button("◀").clicked() {
                self.nudge(egui::vec2(-1.0, 0.0));
            }
            if ui.button("▶").clicked() {
                self.nudge(egui::vec2(1.0, 0.0));
            }
            if ui.button("▲").clicked() {
                self.nudge(egui::vec2(0.0, -1.0));
            }
            if ui.button("▼").clicked() {
                self.nudge(egui::vec2(0.0, 1.0));
            }
            if ui.button("Tengah").clicked() {
                self.center();
            }
        });

        ui.label(
            egui::RichText::new(
                "Offset dihitung dari tengah layar. Aktifkan \"Atur posisi\" untuk drag langsung.",
            )
            .small()
            .weak(),
        );
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        ui.add_space(14.0);
        ui.separator();
        egui::CollapsingHeader::new("Cara pakai").show(ui, |ui| {
            ui.label("1. Pilih template, atau tempel/muat SVG sendiri.");
            ui.label("2. Atur ukuran dan opasitas sampai nyaman.");
            ui.label("3. Centang \"Atur posisi\", drag overlay ke tempatnya, lalu matikan lagi.");
            ui.label("4. Panah = geser 1 px, Shift+Panah = 10 px, Esc = kunci posisi.");
            ui.label("Hotkey: F7 = tampil/sembunyikan overlay, F8 = mode atur posisi.");
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(
                "Catatan: overlay tampil di atas game mode borderless/windowed. \
                 Mode exclusive fullscreen tidak bisa ditimpa oleh jendela biasa.",
            )
            .small()
            .weak(),
        );
        ui.label(egui::RichText::new("Pengaturan tersimpan otomatis.").small().weak());
    }

    fn update_overlay(&mut self, ctx: &egui::Context) {
        if !self.show_overlay {
            self.last_sent_pos = None;
            self.last_sent_size = None;
            self.last_passthrough = None;
            return;
        }

        let monitor = ctx
            .input(|i| i.viewport().monitor_size)
            .unwrap_or(egui::vec2(1920.0, 1080.0));
        let size = self.size.clamp(32.0, 320.0).round();

        // Jaga crosshair tetap terlihat: jangan biarkan jendela keluar monitor.
        let max_x = ((monitor.x - size) * 0.5).max(0.0);
        let max_y = ((monitor.y - size) * 0.5).max(0.0);
        let clamped = egui::vec2(
            self.offset.x.clamp(-max_x, max_x),
            self.offset.y.clamp(-max_y, max_y),
        );
        if (clamped - self.offset).length() > 0.01 {
            self.offset = clamped;
            self.dirty = true;
            self.last_sent_pos = None;
        }

        let initial_pos = egui::pos2(
            (monitor.x - size) * 0.5 + self.offset.x,
            (monitor.y - size) * 0.5 + self.offset.y,
        );

        let builder = egui::ViewportBuilder::default()
            .with_title("Crosshair")
            .with_inner_size([size, size])
            .with_position(initial_pos)
            .with_decorations(false)
            .with_has_shadow(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_mouse_passthrough(!self.edit_mode);

        let mut moved = false;

        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of(OVERLAY_VIEWPORT),
            builder,
            |ui, _class| {
                let vctx = ui.ctx().clone();

                if vctx.input(|i| i.viewport().close_requested()) {
                    self.show_overlay = false;
                }

                if self.edit_mode {
                    let rect = ui.max_rect();
                    let drag = ui.interact(rect, ui.scope_id().with("crosshair_move"), egui::Sense::drag());
                    if drag.dragged() {
                        self.offset += drag.drag_delta();
                        moved = true;
                    }

                    if vctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.edit_mode = false;
                        self.last_passthrough = None;
                        self.status = "Posisi dikunci.".to_owned();
                    }

                    let step = if vctx.input(|i| i.modifiers.shift) {
                        10.0
                    } else {
                        1.0
                    };
                    let mut keys = egui::Vec2::ZERO;
                    vctx.input(|i| {
                        if i.key_pressed(egui::Key::ArrowLeft) {
                            keys.x -= step;
                        }
                        if i.key_pressed(egui::Key::ArrowRight) {
                            keys.x += step;
                        }
                        if i.key_pressed(egui::Key::ArrowUp) {
                            keys.y -= step;
                        }
                        if i.key_pressed(egui::Key::ArrowDown) {
                            keys.y += step;
                        }
                    });
                    if keys != egui::Vec2::ZERO {
                        self.offset += keys;
                        moved = true;
                    }
                }

                let want = egui::pos2(
                    (monitor.x - size) * 0.5 + self.offset.x,
                    (monitor.y - size) * 0.5 + self.offset.y,
                );

                if self.last_passthrough != Some(!self.edit_mode) {
                    vctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(
                        !self.edit_mode,
                    ));
                    self.last_passthrough = Some(!self.edit_mode);
                }
                if self
                    .last_sent_size
                    .map_or(true, |sent| (sent - size).abs() > 0.01)
                {
                    vctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(size, size)));
                    self.last_sent_size = Some(size);
                }
                if self
                    .last_sent_pos
                    .map_or(true, |sent| (sent - want).length() > 0.01)
                {
                    vctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(want));
                    self.last_sent_pos = Some(want);
                }

                let rect = ui.max_rect();
                if let Some(texture) = &self.overlay_tex {
                    let tint = egui::Color32::from_white_alpha(
                        (self.opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
                    );
                    ui.painter().image(
                        texture.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        tint,
                    );
                }

                if self.edit_mode {
                    let border = rect.shrink(0.5);
                    let stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(90, 170, 255));
                    let corners = [
                        border.left_top(),
                        border.right_top(),
                        border.right_bottom(),
                        border.left_bottom(),
                    ];
                    for i in 0..4 {
                        ui.painter()
                            .line_segment([corners[i], corners[(i + 1) % 4]], stroke);
                    }
                }

                if moved {
                    self.dirty = true;
                    self.last_sent_pos = None;
                    vctx.request_repaint();
                }
            },
        );

        if moved {
            ctx.request_repaint();
        }
    }

    fn autosave(&mut self, ctx: &egui::Context) {
        if !self.dirty {
            return;
        }

        let delay = Duration::from_millis(400);
        if self.last_save.elapsed() < delay {
            ctx.request_repaint_after(delay);
            return;
        }

        let config = Config {
            svg: self.svg_text.clone(),
            size: self.size,
            opacity: self.opacity,
            offset: [self.offset.x, self.offset.y],
            show_overlay: self.show_overlay,
        };

        if let Err(err) = config.save() {
            self.status = format!("Gagal menyimpan pengaturan: {err}");
        }

        self.dirty = false;
        self.last_save = Instant::now();
    }
}

impl eframe::App for CrosshairApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_hotkeys();
        self.panel(ui);
        self.ensure_texture(&ctx);
        self.update_overlay(&ctx);
        self.autosave(&ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .small()
            .strong()
            .color(egui::Color32::from_gray(150)),
    );
}

/// Bungkus rasterisasi supaya SVG yang bermasalah tidak mematikan aplikasi.
fn rasterize_safe(svg: &str, size: u32, opacity: f32) -> Result<render::Raster, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        render::rasterize(svg, size, opacity)
    }))
    .unwrap_or_else(|_| Err("Renderer gagal memproses SVG ini".to_owned()))
}
