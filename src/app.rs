use std::time::{Duration, Instant};

use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::config::{Config, Profile, ThemeMode};
use crate::install;
use crate::instance::{Instance, Signal};
use crate::monitor::{self, MonitorInfo};
use crate::render;
use crate::share::{self, SharePayload};
use crate::svg_ops;
use crate::templates::{Template, TEMPLATES};
use crate::tray;
use crate::{autostart, update};

const OVERLAY_VIEWPORT: &str = "crosshair_overlay";
const SVG_MAX_BYTES: u64 = 1_000_000;

#[derive(Clone, Copy, Debug)]
enum HotkeyAction {
    ToggleOverlay,
    ToggleEdit,
    NextProfile,
}

enum UpdateState {
    Idle,
    Checking(std::sync::mpsc::Receiver<Result<update::Release, String>>),
    Done(Result<update::Release, String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Crosshair,
    Arrange,
    Settings,
}

#[derive(Clone, Copy)]
struct ThemePalette {
    panel: egui::Color32,
    surface: egui::Color32,
    canvas: egui::Color32,
    border: egui::Color32,
    text: egui::Color32,
    muted: egui::Color32,
    accent: egui::Color32,
    accent_hover: egui::Color32,
    accent_bg: egui::Color32,
    danger: egui::Color32,
    danger_fill: egui::Color32,
    warning: egui::Color32,
}

impl ThemeMode {
    fn egui_theme(self) -> egui::Theme {
        match self {
            Self::Dark => egui::Theme::Dark,
            Self::Light => egui::Theme::Light,
        }
    }

    fn palette(self) -> ThemePalette {
        match self {
            Self::Dark => ThemePalette {
                panel: egui::Color32::from_rgb(29, 36, 45),
                surface: egui::Color32::from_rgb(42, 53, 66),
                canvas: egui::Color32::from_rgb(21, 28, 37),
                border: egui::Color32::from_rgb(124, 137, 151),
                text: egui::Color32::from_rgb(232, 238, 245),
                muted: egui::Color32::from_rgb(180, 193, 207),
                accent: egui::Color32::from_rgb(44, 104, 166),
                accent_hover: egui::Color32::from_rgb(46, 111, 175),
                accent_bg: egui::Color32::from_rgb(38, 72, 106),
                danger: egui::Color32::from_rgb(255, 147, 138),
                danger_fill: egui::Color32::from_rgb(180, 62, 58),
                warning: egui::Color32::from_rgb(255, 190, 130),
            },
            Self::Light => ThemePalette {
                panel: egui::Color32::from_rgb(245, 248, 251),
                surface: egui::Color32::from_rgb(229, 236, 243),
                canvas: egui::Color32::from_rgb(237, 242, 247),
                border: egui::Color32::from_rgb(123, 137, 152),
                text: egui::Color32::from_rgb(28, 40, 54),
                muted: egui::Color32::from_rgb(78, 94, 112),
                accent: egui::Color32::from_rgb(37, 107, 184),
                accent_hover: egui::Color32::from_rgb(29, 89, 155),
                accent_bg: egui::Color32::from_rgb(218, 234, 249),
                danger: egui::Color32::from_rgb(166, 43, 36),
                danger_fill: egui::Color32::from_rgb(166, 43, 36),
                warning: egui::Color32::from_rgb(123, 78, 8),
            },
        }
    }
}

pub struct CrosshairApp {
    svg_text: String,
    svg_draft: String,
    svg_draft_error: Option<String>,
    svg_modal_open: bool,
    profiles: Vec<Profile>,
    active_profile: usize,
    size: f32,
    opacity: f32,
    offset: egui::Vec2,
    stroke_color: [u8; 3],
    fill_color: [u8; 3],
    share_modal_open: bool,
    share_code: String,
    share_paste: String,
    share_error: Option<String>,
    show_overlay: bool,
    theme: ThemeMode,
    edit_mode: bool,
    active_tab: Tab,
    monitors: Vec<MonitorInfo>,
    monitor_index: usize,
    autostart_enabled: bool,
    autostart_error: Option<String>,
    update_state: UpdateState,
    start_hidden: bool,
    overlay_ppp: f32,
    remove_user_settings: bool,
    uninstall_modal_open: bool,
    uninstall_error: Option<String>,
    should_quit: bool,
    overlay_tex: Option<egui::TextureHandle>,
    thumbs: Vec<Option<egui::TextureHandle>>,
    selected_template: Option<usize>,
    status: String,
    status_is_error: bool,
    needs_render: bool,
    last_ppp: f32,

    last_sent_pos: Option<egui::Pos2>,
    last_sent_size: Option<f32>,
    last_passthrough: Option<bool>,
    overlay_shadow_disabled: bool,
    overlay_region_size: Option<(u32, u32)>,

    dirty: bool,
    last_save: Instant,
    hotkey_rx: Option<std::sync::mpsc::Receiver<HotkeyAction>>,
    _hotkey_manager: Option<GlobalHotKeyManager>,
    hotkey_error: Option<String>,
    instance_rx: Option<std::sync::mpsc::Receiver<Signal>>,
    tray: Option<tray::Tray>,
    tray_error: Option<String>,
    install_status: Option<install::Status>,
    install_error: Option<String>,
}

impl CrosshairApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        instance: Instance,
        uninstall_requested: bool,
        start_hidden: bool,
    ) -> Self {
        let config = Config::load();
        let theme = config.theme;
        let stroke_color = svg_ops::preferred_color(&config.svg, "stroke").unwrap_or([57, 255, 20]);
        let fill_color = svg_ops::preferred_color(&config.svg, "fill").unwrap_or(stroke_color);
        let monitors = monitor::list();
        let monitor_index = config.monitor.min(monitors.len().saturating_sub(1));
        let (autostart_enabled, autostart_error) = match autostart::is_enabled() {
            Ok(enabled) => (enabled, None),
            Err(error) => (false, Some(error)),
        };
        cc.egui_ctx.set_theme(theme.egui_theme());
        Self::apply_style(&cc.egui_ctx, theme);

        let thumbs: Vec<Option<egui::TextureHandle>> = TEMPLATES
            .iter()
            .map(|template| {
                render::rasterize(template.svg, 128, 1.0)
                    .ok()
                    .map(|raster| {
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
        let (hotkey_manager, hotkey_rx, hotkey_error) = match Self::setup_hotkeys(&cc.egui_ctx) {
            Ok((manager, rx, warning)) => (Some(manager), Some(rx), warning),
            Err(error) => {
                eprintln!("Global hotkeys unavailable: {error}");
                (None, None, Some(error))
            }
        };
        let (instance_rx, instance_error) = match instance.listen(cc.egui_ctx.clone()) {
            Ok(rx) => (Some(rx), None),
            Err(error) => {
                eprintln!("Single-instance signal listener unavailable: {error}");
                (None, Some(format!("Peringatan single-instance: {error}")))
            }
        };
        let (tray, tray_error) = match tray::Tray::new(&cc.egui_ctx, config.show_overlay) {
            Ok(tray) => (Some(tray), None),
            Err(error) => {
                eprintln!("System tray unavailable: {error}");
                (None, Some(format!("Ikon tray gagal dibuat: {error}")))
            }
        };
        // Tanpa tray, panel yang tersembunyi tidak bisa dibuka lagi; jangan sembunyikan.
        let start_hidden = start_hidden && tray.is_some();

        Self {
            svg_text: config.svg,
            svg_draft: String::new(),
            svg_draft_error: None,
            svg_modal_open: false,
            profiles: config.profiles,
            active_profile: config.active_profile,
            size: config.size.clamp(32.0, 320.0),
            opacity: config.opacity.clamp(0.05, 1.0),
            offset: egui::vec2(config.offset[0], config.offset[1]),
            stroke_color,
            fill_color,
            share_modal_open: false,
            share_code: String::new(),
            share_paste: String::new(),
            share_error: None,
            show_overlay: config.show_overlay,
            theme,
            edit_mode: false,
            active_tab: if uninstall_requested {
                Tab::Settings
            } else {
                Tab::Crosshair
            },
            monitors,
            monitor_index,
            autostart_enabled,
            autostart_error,
            update_state: UpdateState::Idle,
            start_hidden,
            overlay_ppp: 0.0,
            remove_user_settings: false,
            uninstall_modal_open: uninstall_requested,
            uninstall_error: None,
            should_quit: false,
            overlay_tex: None,
            thumbs,
            selected_template,
            status: if first_run {
                "Pilih crosshair, lalu atur ukuran dan posisinya.".to_owned()
            } else {
                "Pengaturan terakhir dipulihkan.".to_owned()
            },
            status_is_error: false,
            needs_render: true,
            last_ppp: 0.0,
            last_sent_pos: None,
            last_sent_size: None,
            last_passthrough: None,
            overlay_shadow_disabled: false,
            overlay_region_size: None,
            dirty: first_run,
            last_save: Instant::now(),
            hotkey_rx,
            _hotkey_manager: hotkey_manager,
            hotkey_error,
            instance_rx,
            tray,
            tray_error: tray_error.or(instance_error),
            install_status: None,
            install_error: None,
        }
    }

    fn apply_style(ctx: &egui::Context, theme: ThemeMode) {
        let palette = theme.palette();
        let egui_theme = theme.egui_theme();
        let mut style = (*ctx.style_of(egui_theme)).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 7.0);
        style.visuals.window_fill = palette.panel;
        style.visuals.panel_fill = palette.panel;
        style.visuals.override_text_color = Some(palette.text);
        style.visuals.weak_text_color = Some(palette.muted);
        style.visuals.hyperlink_color = palette.accent;
        style.visuals.warn_fg_color = palette.warning;
        style.visuals.error_fg_color = palette.danger;
        style.visuals.faint_bg_color = palette.surface;
        style.visuals.extreme_bg_color = palette.canvas;
        style.visuals.text_edit_bg_color = Some(palette.canvas);
        style.visuals.widgets.noninteractive.bg_fill = palette.panel;
        style.visuals.widgets.noninteractive.fg_stroke.color = palette.text;
        style.visuals.widgets.noninteractive.bg_stroke.color = palette.border;
        style.visuals.widgets.inactive.bg_fill = palette.surface;
        style.visuals.widgets.inactive.fg_stroke.color = palette.text;
        style.visuals.widgets.inactive.bg_stroke.color = palette.border;
        style.visuals.widgets.hovered.bg_fill = palette.accent_hover;
        style.visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
        style.visuals.widgets.hovered.bg_stroke.color = palette.accent;
        style.visuals.widgets.active.bg_fill = palette.accent;
        style.visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
        style.visuals.selection.bg_fill = palette.accent;
        style.visuals.selection.stroke.color = egui::Color32::WHITE;
        ctx.set_style_of(egui_theme, style);
    }

    fn set_theme(&mut self, ctx: &egui::Context, theme: ThemeMode) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        ctx.set_theme(theme.egui_theme());
        Self::apply_style(ctx, theme);
        self.dirty = true;
        self.set_status(match theme {
            ThemeMode::Dark => "Tema gelap aktif.",
            ThemeMode::Light => "Tema terang aktif.",
        });
    }

    fn setup_hotkeys(
        ctx: &egui::Context,
    ) -> Result<
        (
            GlobalHotKeyManager,
            std::sync::mpsc::Receiver<HotkeyAction>,
            Option<String>,
        ),
        String,
    > {
        let manager = GlobalHotKeyManager::new().map_err(|error| error.to_string())?;
        // Shift dipakai supaya tidak bentrok dengan tombol F7/F8/F9 milik game.
        let toggle = HotKey::new(Some(Modifiers::SHIFT), Code::F7);
        let edit = HotKey::new(Some(Modifiers::SHIFT), Code::F8);
        let profile = HotKey::new(Some(Modifiers::SHIFT), Code::F9);
        let mut failures = Vec::new();
        for (hotkey, label) in [
            (toggle, "Shift+F7"),
            (edit, "Shift+F8"),
            (profile, "Shift+F9"),
        ] {
            if let Err(error) = manager.register(hotkey) {
                eprintln!("Hotkey {label} gagal didaftarkan: {error}");
                failures.push(format!("{label}: {error}"));
            }
        }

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
                    } else if event.id == profile.id() {
                        Some(HotkeyAction::NextProfile)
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
            .map_err(|error| error.to_string())?;
        let warning = if failures.is_empty() {
            None
        } else {
            Some(format!(
                "Sebagian hotkey gagal didaftarkan ({})",
                failures.join("; ")
            ))
        };
        Ok((manager, rx, warning))
    }

    fn set_status(&mut self, text: impl Into<String>) {
        self.status = text.into();
        self.status_is_error = false;
    }

    fn set_error(&mut self, text: impl Into<String>) {
        self.status = text.into();
        self.status_is_error = true;
    }

    fn handle_hotkeys(&mut self) {
        let actions: Vec<_> = self
            .hotkey_rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for action in actions {
            match action {
                HotkeyAction::ToggleOverlay => self.set_overlay_visible(!self.show_overlay),
                HotkeyAction::ToggleEdit if self.show_overlay => self.toggle_edit_mode(),
                HotkeyAction::ToggleEdit => {}
                HotkeyAction::NextProfile => self.cycle_profile(),
            }
        }
    }

    fn handle_tray_actions(&mut self, ctx: &egui::Context) {
        let actions: Vec<_> = self
            .tray
            .as_ref()
            .map(|tray| std::iter::from_fn(|| tray.try_recv()).collect())
            .unwrap_or_default();
        for action in actions {
            match action {
                tray::Action::ShowPanel => self.show_panel(ctx),
                tray::Action::ToggleOverlay => self.set_overlay_visible(!self.show_overlay),
                tray::Action::Quit => self.request_quit(ctx),
            }
        }
    }

    fn handle_instance_signals(&mut self, ctx: &egui::Context) {
        let signals: Vec<_> = self
            .instance_rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for signal in signals {
            match signal {
                Signal::ShowPanel => self.show_panel(ctx),
                Signal::RequestUninstall => {
                    self.active_tab = Tab::Settings;
                    self.uninstall_modal_open = true;
                    self.show_panel(ctx);
                }
            }
        }
    }

    fn show_panel(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn request_quit(&mut self, ctx: &egui::Context) {
        self.should_quit = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn set_overlay_visible(&mut self, visible: bool) {
        self.show_overlay = visible;
        self.dirty = true;
        if let Some(tray) = &self.tray {
            tray.set_overlay_visible(visible);
        }
        self.set_status(if visible {
            "Crosshair ditampilkan (Shift+F7)."
        } else {
            "Crosshair disembunyikan (Shift+F7)."
        });
    }

    fn toggle_edit_mode(&mut self) {
        self.edit_mode = !self.edit_mode;
        self.last_passthrough = None;
        self.set_status(if self.edit_mode {
            "Atur posisi aktif. Seret crosshair; Esc untuk mengunci."
        } else {
            "Posisi dikunci."
        });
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
            }
            Err(error) => eprintln!("Crosshair SVG render failed: {error}"),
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
        self.set_offset(self.offset + delta);
    }

    fn center(&mut self) {
        self.set_offset(egui::Vec2::ZERO);
        self.set_status("Crosshair diposisikan di tengah layar.");
    }

    fn sync_active_profile(&mut self) {
        if let Some(profile) = self.profiles.get_mut(self.active_profile) {
            profile.svg.clone_from(&self.svg_text);
            profile.size = self.size;
            profile.opacity = self.opacity;
            profile.offset = [self.offset.x, self.offset.y];
        }
    }

    fn load_profile(&mut self, profile: &Profile) {
        self.svg_text.clone_from(&profile.svg);
        self.size = profile.size.clamp(32.0, 320.0);
        self.opacity = profile.opacity.clamp(0.05, 1.0);
        self.offset = egui::vec2(profile.offset[0], profile.offset[1]);
        self.selected_template = TEMPLATES
            .iter()
            .position(|template| template.svg == self.svg_text);
        self.stroke_color =
            svg_ops::preferred_color(&self.svg_text, "stroke").unwrap_or(self.stroke_color);
        self.fill_color = svg_ops::preferred_color(&self.svg_text, "fill").unwrap_or(self.stroke_color);
        self.needs_render = true;
        self.dirty = true;
        self.last_sent_pos = None;
        self.last_sent_size = None;
        self.last_passthrough = None;
    }

    fn apply_profile(&mut self, index: usize) {
        if index >= self.profiles.len() || index == self.active_profile {
            return;
        }
        self.sync_active_profile();
        self.active_profile = index;
        let profile = self.profiles[index].clone();
        self.load_profile(&profile);
        self.set_status(format!("Profil: {}", profile.name));
    }

    fn cycle_profile(&mut self) {
        if self.profiles.len() < 2 {
            self.set_status("Baru ada satu profil. Tambahkan profil lain dulu.");
            return;
        }
        let next = (self.active_profile + 1) % self.profiles.len();
        self.apply_profile(next);
    }

    fn add_profile(&mut self) {
        self.sync_active_profile();
        let mut profile = self.profiles[self.active_profile].clone();
        profile.name = format!("Profil {}", self.profiles.len() + 1);
        let name = profile.name.clone();
        self.profiles.push(profile);
        self.active_profile = self.profiles.len() - 1;
        self.dirty = true;
        self.set_status(format!("{name} dibuat dari setelan saat ini."));
    }

    fn remove_profile(&mut self) {
        if self.profiles.len() <= 1 {
            self.set_error("Minimal satu profil harus tetap ada.");
            return;
        }
        self.sync_active_profile();
        let removed = self.profiles.remove(self.active_profile);
        if self.active_profile >= self.profiles.len() {
            self.active_profile = self.profiles.len() - 1;
        }
        let profile = self.profiles[self.active_profile].clone();
        self.load_profile(&profile);
        self.set_status(format!(
            "{} dihapus. Profil aktif: {}.",
            removed.name, profile.name
        ));
    }

    fn apply_colors(&mut self) {
        let svg = svg_ops::recolor(&self.svg_text, Some(self.stroke_color), Some(self.fill_color));
        if svg == self.svg_text {
            return;
        }
        self.svg_text = svg;
        self.selected_template = None;
        self.needs_render = true;
        self.dirty = true;
        self.set_status("Warna crosshair diperbarui.");
    }

    fn share_payload(&self) -> SharePayload {
        SharePayload {
            svg: self.svg_text.clone(),
            size: self.size,
            opacity: self.opacity,
            offset: [self.offset.x, self.offset.y],
        }
    }

    fn open_share_modal(&mut self) {
        self.share_code = share::encode(&self.share_payload());
        self.share_paste.clear();
        self.share_error = None;
        self.share_modal_open = true;
    }

    fn start_update_check(&mut self) {
        if matches!(self.update_state, UpdateState::Checking(_)) {
            return;
        }
        self.set_status("Memeriksa pembaruan ke GitHub...");
        self.update_state = UpdateState::Checking(update::check_async());
    }

    fn poll_update(&mut self) {
        let received = match &self.update_state {
            UpdateState::Checking(receiver) => match receiver.try_recv() {
                Ok(result) => Some(result),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Pemeriksaan pembaruan berhenti.".to_owned()))
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
            },
            _ => None,
        };
        if let Some(result) = received {
            let message = match &result {
                Ok(release) if update::is_newer(env!("CARGO_PKG_VERSION"), &release.tag) => {
                    format!("Versi baru {} tersedia.", release.tag)
                }
                Ok(release) => format!("Sudah versi terbaru ({}).", release.tag),
                Err(_) => "Cek pembaruan gagal. Mungkin sedang offline.".to_owned(),
            };
            self.update_state = UpdateState::Done(result);
            self.set_status(message);
        }
    }

    fn apply_shared(&mut self, payload: SharePayload) {
        match self.apply_svg(payload.svg) {
            Ok(()) => {
                self.size = payload.size.clamp(32.0, 320.0);
                self.opacity = payload.opacity.clamp(0.05, 1.0);
                self.offset = egui::vec2(payload.offset[0], payload.offset[1]);
                self.stroke_color =
                    svg_ops::preferred_color(&self.svg_text, "stroke").unwrap_or(self.stroke_color);
                self.fill_color =
                    svg_ops::preferred_color(&self.svg_text, "fill").unwrap_or(self.stroke_color);
                self.needs_render = true;
                self.last_sent_pos = None;
                self.share_modal_open = false;
                self.set_status("Setelan dari kode berhasil dipakai.");
            }
            Err(error) => self.share_error = Some(format!("SVG tidak valid: {error}")),
        }
    }

    fn reset_all(&mut self) {
        self.svg_text = TEMPLATES[0].svg.to_owned();
        self.selected_template = Some(0);
        self.size = 120.0;
        self.opacity = 1.0;
        self.set_offset(egui::Vec2::ZERO);
        self.needs_render = true;
        self.dirty = true;
        self.set_status("Diatur ulang ke template Classic Green.");
    }

    fn apply_svg(&mut self, svg: String) -> Result<(), String> {
        rasterize_safe(&svg, 64, 1.0)?;
        self.selected_template = TEMPLATES.iter().position(|template| template.svg == svg);
        self.svg_text = svg;
        self.needs_render = true;
        self.dirty = true;
        Ok(())
    }

    fn load_svg_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG", &["svg"])
            .pick_file()
        else {
            return;
        };
        match read_svg(&path) {
            Ok(svg) => match self.apply_svg(svg) {
                Ok(()) => self.set_status(format!("SVG dimuat: {}", path.display())),
                Err(error) => self.set_error(format!("SVG tidak valid: {error}")),
            },
            Err(error) => self.set_error(error),
        }
    }

    fn save_svg_file(&mut self, svg: &str) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG", &["svg"])
            .set_file_name("crosshair.svg")
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, svg.as_bytes()) {
            Ok(()) => self.set_status(format!("SVG disimpan: {}", path.display())),
            Err(error) => self.set_error(format!("Gagal menyimpan SVG: {error}")),
        }
    }

    fn open_svg_editor(&mut self) {
        self.svg_draft.clone_from(&self.svg_text);
        self.svg_draft_error = None;
        self.svg_modal_open = true;
    }

    fn crosshair_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if let Some(texture) = &self.overlay_tex {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(104.0, 104.0), egui::Sense::hover());
                ui.painter().image(
                    texture.id(),
                    rect.shrink(5.0),
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::from_white_alpha(
                        (self.opacity.clamp(0.05, 1.0) * 255.0).round() as u8,
                    ),
                );
            }
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("SEDANG DIPAKAI")
                        .small()
                        .strong()
                        .weak(),
                );
                let name = self
                    .selected_template
                    .map(|index| TEMPLATES[index].name)
                    .unwrap_or("SVG khusus");
                ui.heading(name);
                ui.label(
                    egui::RichText::new("Pilih bentuk yang mudah terlihat di layar game.")
                        .small()
                        .weak(),
                );
            });
        });

        ui.add_space(10.0);
        section_title(ui, "PROFIL CROSSHAIR", self.theme);
        let mut selected_profile = None;
        ui.horizontal(|ui| {
            let active_name = self
                .profiles
                .get(self.active_profile)
                .map(|profile| profile.name.clone())
                .unwrap_or_else(|| "Profil".to_owned());
            egui::ComboBox::from_id_salt("profile_combo")
                .selected_text(active_name)
                .width(150.0)
                .show_ui(ui, |ui| {
                    for (index, profile) in self.profiles.iter().enumerate() {
                        if ui
                            .selectable_label(index == self.active_profile, &profile.name)
                            .clicked()
                        {
                            selected_profile = Some(index);
                        }
                    }
                });

            if let Some(profile) = self.profiles.get_mut(self.active_profile) {
                let mut name = profile.name.clone();
                if ui
                    .add_sized([150.0, 26.0], egui::TextEdit::singleline(&mut name))
                    .on_hover_text("Nama profil")
                    .changed()
                {
                    let trimmed: String = name.trim().chars().take(24).collect();
                    profile.name = if trimmed.is_empty() {
                        "Profil".to_owned()
                    } else {
                        trimmed
                    };
                    self.dirty = true;
                }
            }

            if ui
                .button("Baru")
                .on_hover_text("Duplikat profil ini")
                .clicked()
            {
                self.add_profile();
            }
            if ui
                .add_enabled(
                    self.profiles.len() > 1,
                    egui::Button::new("Hapus"),
                )
                .on_hover_text("Hapus profil aktif")
                .clicked()
            {
                self.remove_profile();
            }
        });
        if let Some(index) = selected_profile {
            self.apply_profile(index);
        }
        ui.label(
            egui::RichText::new("Shift+F9 berganti ke profil berikutnya, walau panel sedang tertutup.")
                .small()
                .weak(),
        );

        ui.add_space(8.0);
        section_title(ui, "TEMPLATE", self.theme);
        let available_width = ui.available_width();
        let tile_width = ((available_width - 24.0) / 4.0).max(68.0);
        for (row, chunk) in TEMPLATES.chunks(4).enumerate() {
            ui.horizontal(|ui| {
                for (column, template) in chunk.iter().enumerate() {
                    let index = row * 4 + column;
                    self.template_tile(ui, index, template, tile_width);
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Muat file SVG").clicked() {
                self.load_svg_file();
            }
            if ui.button("Tempel / edit SVG").clicked() {
                self.open_svg_editor();
            }
            if ui.button("Reset").clicked() {
                self.reset_all();
            }
        });
    }

    fn template_tile(&mut self, ui: &mut egui::Ui, index: usize, template: &Template, width: f32) {
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.add_space(1.0);
            if let Some(Some(texture)) = self.thumbs.get(index) {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, 38.0), egui::Sense::hover());
                ui.painter().image(
                    texture.id(),
                    egui::Rect::from_center_size(rect.center(), egui::vec2(38.0, 38.0)),
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }
            if ui
                .add_sized(
                    [width, 28.0],
                    egui::Button::selectable(self.selected_template == Some(index), template.name),
                )
                .clicked()
            {
                self.svg_text = template.svg.to_owned();
                self.selected_template = Some(index);
                self.needs_render = true;
                self.dirty = true;
                self.set_status(format!("Template: {}", template.name));
            }
        });
    }

    fn arrange_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        section_title(ui, "UKURAN", self.theme);
        ui.horizontal(|ui| {
            if ui
                .add(egui::Slider::new(&mut self.size, 32.0..=320.0).show_value(false))
                .changed()
            {
                self.needs_render = true;
                self.dirty = true;
            }
            ui.label(format!("{:.0} px", self.size));
        });

        section_title(ui, "OPASITAS", self.theme);
        ui.horizontal(|ui| {
            if ui
                .add(egui::Slider::new(&mut self.opacity, 0.05..=1.0).show_value(false))
                .changed()
            {
                self.dirty = true;
            }
            ui.label(format!("{:.0}%", self.opacity * 100.0));
        });

        section_title(ui, "WARNA", self.theme);
        ui.horizontal(|ui| {
            ui.label("Garis");
            if ui.color_edit_button_srgb(&mut self.stroke_color).changed() {
                self.apply_colors();
            }
            ui.add_space(10.0);
            ui.label("Isi");
            if ui.color_edit_button_srgb(&mut self.fill_color).changed() {
                self.apply_colors();
            }
            ui.label(
                egui::RichText::new("Berlaku untuk semua elemen SVG ini.")
                    .small()
                    .weak(),
            );
        });

        ui.add_space(10.0);
        let edit_label = if self.edit_mode {
            "Kunci posisi (Shift+F8)"
        } else {
            "Atur posisi (Shift+F8)"
        };
        let palette = self.theme.palette();
        let edit_text = if self.edit_mode {
            egui::Color32::WHITE
        } else {
            palette.text
        };
        let edit_button =
            egui::Button::new(egui::RichText::new(edit_label).strong().color(edit_text))
                .fill(if self.edit_mode {
                    palette.accent
                } else {
                    palette.accent_bg
                })
                .min_size(egui::vec2(ui.available_width(), 42.0));
        if ui.add(edit_button).clicked() {
            self.toggle_edit_mode();
        }
        ui.label(
            egui::RichText::new("Seret crosshair di layar. Esc juga mengunci posisinya.")
                .small()
                .weak(),
        );

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label("Offset");
            ui.label(format!("X  {:+.0} px", self.offset.x));
            ui.label(format!("Y  {:+.0} px", self.offset.y));
        });

        ui.horizontal(|ui| {
            if ui.button("Kiri").clicked() {
                self.nudge(egui::vec2(-1.0, 0.0));
            }
            if ui.button("Kanan").clicked() {
                self.nudge(egui::vec2(1.0, 0.0));
            }
            if ui.button("Atas").clicked() {
                self.nudge(egui::vec2(0.0, -1.0));
            }
            if ui.button("Bawah").clicked() {
                self.nudge(egui::vec2(0.0, 1.0));
            }
            if ui.button("Tengah").clicked() {
                self.center();
            }
        });

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Panah menggeser 1 px; Shift + panah menggeser 10 px.")
                .small()
                .weak(),
        );

        ui.add_space(6.0);
        section_title(ui, "LAYAR", self.theme);
        ui.horizontal(|ui| {
            let selected_text = self
                .monitors
                .get(self.monitor_index)
                .map(|monitor| monitor::label(self.monitor_index, monitor))
                .unwrap_or_else(|| "Layar utama".to_owned());
            let mut selected = None;
            egui::ComboBox::from_id_salt("monitor_combo")
                .selected_text(selected_text)
                .width(215.0)
                .show_ui(ui, |ui| {
                    for (index, monitor) in self.monitors.iter().enumerate() {
                        if ui
                            .selectable_label(
                                index == self.monitor_index,
                                monitor::label(index, monitor),
                            )
                            .on_hover_text(&monitor.name)
                            .clicked()
                        {
                            selected = Some(index);
                        }
                    }
                });
            if let Some(index) = selected {
                self.monitor_index = index;
                self.offset = egui::Vec2::ZERO;
                self.dirty = true;
                self.last_sent_pos = None;
                let label = monitor::label(index, &self.monitors[index]);
                self.set_status(format!("Crosshair dipindah ke {label}."));
            }
            if ui
                .button("Muat ulang")
                .on_hover_text("Periksa daftar layar lagi")
                .clicked()
            {
                self.monitors = monitor::list();
                if self.monitor_index >= self.monitors.len() {
                    self.monitor_index = self.monitors.len().saturating_sub(1);
                }
                self.last_sent_pos = None;
                self.set_status(format!("{} layar terdeteksi.", self.monitors.len()));
            }
        });

        ui.add_space(6.0);
        if ui
            .add_sized(
                [ui.available_width(), 30.0],
                egui::Button::new("Bagikan / tempel setelan"),
            )
            .on_hover_text("Tukar kode crosshair dengan orang lain")
            .clicked()
        {
            self.open_share_modal();
        }

        ui.add_space(6.0);
        if ui
            .checkbox(&mut self.show_overlay, "Tampilkan crosshair (Shift+F7)")
            .changed()
        {
            self.dirty = true;
            if let Some(tray) = &self.tray {
                tray.set_overlay_visible(self.show_overlay);
            }
        }
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let item_spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_space(4.0);
        section_title(ui, "TEMA", self.theme);
        let mut selected_theme = self.theme;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut selected_theme, ThemeMode::Dark, "Gelap");
            ui.selectable_value(&mut selected_theme, ThemeMode::Light, "Terang");
            ui.label(
                egui::RichText::new("Pilihan disimpan otomatis.")
                    .small()
                    .weak(),
            );
        });
        self.set_theme(ctx, selected_theme);

        ui.add_space(4.0);
        section_title(ui, "INSTALASI", self.theme);
        if self.install_status.is_none() && self.install_error.is_none() {
            self.refresh_install_status();
        }
        let palette = self.theme.palette();
        if let Some(error) = &self.install_error {
            ui.colored_label(palette.danger, error);
        } else if let Some(status) = &self.install_status {
            if status.is_installed {
                ui.add(
                    egui::Label::new(format!(
                        "Terpasang di {}",
                        status.executable.display()
                    ))
                    .truncate(),
                )
                .on_hover_text(status.executable.display().to_string());
                if status.running_from_install {
                    ui.label("Aplikasi ini berjalan dari folder instalasi.");
                } else {
                    ui.label("Salinan terpasang terpisah dari aplikasi ini.");
                    if ui.button("Perbarui install").clicked() {
                        self.run_install();
                    }
                }
                if ui.button("Uninstall").clicked() {
                    self.remove_user_settings = false;
                    self.uninstall_error = None;
                    self.uninstall_modal_open = true;
                }
            } else {
                ui.label("Pasang untuk menambah shortcut Start Menu.");
                if ui.button("Install ke sistem").clicked() {
                    self.run_install();
                }
            }
        }

        ui.add_space(6.0);
        section_title(ui, "MULAI OTOMATIS", self.theme);
        let mut autostart_choice = self.autostart_enabled;
        if ui
            .checkbox(&mut autostart_choice, "Jalankan saat Windows menyala")
            .changed()
        {
            match autostart::set_enabled(autostart_choice) {
                Ok(()) => {
                    self.autostart_enabled = autostart_choice;
                    self.autostart_error = None;
                    self.set_status(if autostart_choice {
                        "Crosshair Studio akan mulai otomatis di background."
                    } else {
                        "Autostart dimatikan."
                    });
                }
                Err(error) => {
                    self.autostart_enabled = autostart::is_enabled().unwrap_or(false);
                    self.autostart_error = Some(format!("Autostart gagal diubah: {error}"));
                }
            }
        }
        if let Some(error) = &self.autostart_error {
            ui.colored_label(palette.warning, error);
        }

        ui.add_space(8.0);
        section_title(ui, "HOTKEY", self.theme);
        ui.label("Shift+F7  Tampilkan / sembunyikan crosshair");
        ui.label("Shift+F8  Atur posisi / kunci posisi");
        ui.label("Shift+F9  Ganti ke profil berikutnya");
        if let Some(error) = &self.hotkey_error {
            ui.colored_label(
                palette.warning,
                format!("Hotkey global tidak aktif: {error}"),
            );
        }

        ui.add_space(6.0);
        section_title(ui, "PEMBARUAN", self.theme);
        let checking = matches!(self.update_state, UpdateState::Checking(_));
        let update_summary = match &self.update_state {
            UpdateState::Done(Ok(release)) => Some((
                update::is_newer(env!("CARGO_PKG_VERSION"), &release.tag),
                release.tag.clone(),
            )),
            _ => None,
        };
        let update_error = match &self.update_state {
            UpdateState::Done(Err(error)) => Some(error.clone()),
            _ => None,
        };
        let mut start_check = false;
        let mut open_releases = false;

        ui.horizontal(|ui| {
            ui.label(format!("Versi {}", env!("CARGO_PKG_VERSION")));
            if checking {
                ui.spinner();
                ui.label("Memeriksa GitHub...");
            } else if update_summary.is_none() && update_error.is_none() {
                if ui.button("Cek pembaruan").clicked() {
                    start_check = true;
                }
            }
        });
        if let Some((newer, tag)) = &update_summary {
            if *newer {
                ui.colored_label(palette.warning, format!("Versi baru {tag} tersedia."));
                ui.horizontal(|ui| {
                    if ui.button("Buka halaman rilis").clicked() {
                        open_releases = true;
                    }
                    if ui.button("Cek lagi").clicked() {
                        start_check = true;
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label("Sudah versi terbaru.");
                    if ui.small_button("Cek lagi").clicked() {
                        start_check = true;
                    }
                });
            }
        }
        if let Some(error) = &update_error {
            ui.label(
                egui::RichText::new(format!("Gagal memeriksa: {error}"))
                    .small()
                    .weak(),
            );
            if ui.small_button("Coba lagi").clicked() {
                start_check = true;
            }
        }
        if start_check {
            self.start_update_check();
        }
        if open_releases {
            if let Err(error) = update::open_releases_page() {
                self.set_error(error);
            }
        }

        ui.add_space(6.0);
        section_title(ui, "TENTANG", self.theme);
        ui.label("Menutup panel menyimpan aplikasi di system tray.");
        ui.label("Crosshair Studio dibuat dengan Rust dan egui.");
        if let Some(error) = &self.tray_error {
            ui.colored_label(palette.warning, error);
        }
        if ui.button("Keluar sepenuhnya").clicked() {
            self.request_quit(ctx);
        }
        ui.spacing_mut().item_spacing = item_spacing;
    }

    fn refresh_install_status(&mut self) {
        match install::status() {
            Ok(status) => {
                self.install_status = Some(status);
                self.install_error = None;
            }
            Err(error) => self.install_error = Some(error),
        }
    }

    fn run_install(&mut self) {
        match install::install() {
            Ok(()) => {
                self.refresh_install_status();
                self.set_status("Install berhasil. Jalankan dari Start Menu lain kali.");
            }
            Err(error) => self.set_error(format!("Install gagal: {error}")),
        }
    }

    fn svg_editor_modal(&mut self, ctx: &egui::Context) {
        if !self.svg_modal_open {
            return;
        }
        let mut close = false;
        let mut apply = false;
        let palette = self.theme.palette();
        egui::Modal::new(egui::Id::unique("svg_editor"))
            .frame(
                egui::Frame::window(&ctx.style_of(self.theme.egui_theme()))
                    .fill(palette.panel)
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_min_width(440.0);
                ui.heading("Edit SVG");
                ui.label(
                    egui::RichText::new("Gunakan bentuk dan path. Teks SVG belum didukung.")
                        .small()
                        .weak(),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::multiline(&mut self.svg_draft)
                        .code_editor()
                        .desired_rows(10)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
                if let Some(error) = &self.svg_draft_error {
                    ui.colored_label(palette.danger, error);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Muat file").clicked() {
                        self.load_svg_draft();
                    }
                    if ui.button("Simpan file").clicked() {
                        self.save_svg_file(&self.svg_draft.clone());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Batal").clicked() {
                            close = true;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("Pakai").color(egui::Color32::WHITE),
                                )
                                .fill(palette.accent),
                            )
                            .clicked()
                        {
                            apply = true;
                        }
                    });
                });
            });

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            close = true;
        }
        if apply {
            match self.apply_svg(self.svg_draft.clone()) {
                Ok(()) => {
                    self.svg_modal_open = false;
                    self.svg_draft_error = None;
                    self.set_status("SVG diterapkan.");
                }
                Err(error) => {
                    self.svg_draft_error = Some(format!("SVG tidak valid: {error}"));
                }
            }
        } else if close {
            self.svg_modal_open = false;
        }
    }

    fn load_svg_draft(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG", &["svg"])
            .pick_file()
        else {
            return;
        };
        match read_svg(&path) {
            Ok(svg) => {
                self.svg_draft = svg;
                self.svg_draft_error = None;
                self.set_status(format!("Draft SVG dimuat: {}", path.display()));
            }
            Err(error) => self.svg_draft_error = Some(error),
        }
    }

    fn share_modal(&mut self, ctx: &egui::Context) {
        if !self.share_modal_open {
            return;
        }
        let mut close = false;
        let mut apply = false;
        let palette = self.theme.palette();
        egui::Modal::new(egui::Id::unique("share_settings"))
            .frame(
                egui::Frame::window(&ctx.style_of(self.theme.egui_theme()))
                    .fill(palette.panel)
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_min_width(470.0);
                ui.heading("Bagikan setelan");
                ui.label(
                    egui::RichText::new(
                        "Kirim kode ini ke teman. Mereka tinggal menempelkannya di aplikasi.",
                    )
                    .small()
                    .weak(),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.share_code)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
                ui.horizontal(|ui| {
                    if ui.button("Salin kode").clicked() {
                        ui.ctx().copy_text(self.share_code.clone());
                        self.set_status("Kode setelan disalin.");
                    }
                    if ui.button("Segarkan").clicked() {
                        self.share_code = share::encode(&self.share_payload());
                        self.share_error = None;
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label("Tempel kode dari orang lain");
                ui.add(
                    egui::TextEdit::singleline(&mut self.share_paste)
                        .hint_text("cs1:...")
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
                if let Some(error) = &self.share_error {
                    ui.colored_label(palette.danger, error);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Tutup").clicked() {
                        close = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Terapkan").color(egui::Color32::WHITE),
                            )
                            .fill(palette.accent),
                        )
                        .clicked()
                    {
                        apply = true;
                    }
                });
            });

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            close = true;
        }
        if apply {
            match share::decode(&self.share_paste) {
                Ok(payload) => self.apply_shared(payload),
                Err(error) => self.share_error = Some(error),
            }
        } else if close {
            self.share_modal_open = false;
            self.share_error = None;
        }
    }

    fn uninstall_modal(&mut self, ctx: &egui::Context) {
        if !self.uninstall_modal_open {
            return;
        }
        let mut cancel = false;
        let mut confirm = false;
        let palette = self.theme.palette();
        egui::Modal::new(egui::Id::unique("confirm_uninstall"))
            .frame(
                egui::Frame::window(&ctx.style_of(self.theme.egui_theme()))
                    .fill(palette.panel)
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.heading("Uninstall Crosshair Studio?");
                ui.label("Shortcut dan entri uninstall akan dihapus.");
                ui.label("Aplikasi akan menutup sebelum file instalasi dihapus.");
                ui.checkbox(&mut self.remove_user_settings, "Hapus juga pengaturan saya");
                if let Some(error) = &self.uninstall_error {
                    ui.colored_label(palette.danger, error);
                }
                ui.horizontal(|ui| {
                    if ui.button("Batal").clicked() {
                        cancel = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Uninstall").color(egui::Color32::WHITE),
                            )
                            .fill(palette.danger_fill),
                        )
                        .clicked()
                    {
                        confirm = true;
                    }
                });
            });
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            cancel = true;
        }
        if cancel {
            self.uninstall_modal_open = false;
            self.uninstall_error = None;
        }
        if confirm {
            match install::uninstall(self.remove_user_settings) {
                Ok(()) => {
                    self.uninstall_modal_open = false;
                    self.uninstall_error = None;
                    self.request_quit(ctx);
                }
                Err(error) => {
                    self.uninstall_error = Some(format!("Uninstall gagal: {error}"));
                    self.set_error(format!("Uninstall gagal: {error}"));
                }
            }
        }
    }

    fn panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let palette = self.theme.palette();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.heading("Crosshair Studio");
                        ui.label(
                            egui::RichText::new(if self.show_overlay {
                                "Crosshair aktif"
                            } else {
                                "Crosshair disembunyikan"
                            })
                            .small()
                            .weak(),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut visible = self.show_overlay;
                        if ui.checkbox(&mut visible, "Tampilkan").changed() {
                            self.set_overlay_visible(visible);
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let button_width = ((ui.available_width() - 16.0) / 3.0).max(100.0);
                    self.tab_button(ui, Tab::Crosshair, "Crosshair", button_width);
                    self.tab_button(ui, Tab::Arrange, "Atur", button_width);
                    self.tab_button(ui, Tab::Settings, "Pengaturan", button_width);
                });
                ui.separator();

                match self.active_tab {
                    Tab::Crosshair => self.crosshair_tab(ui),
                    Tab::Arrange => self.arrange_tab(ui),
                    Tab::Settings => self.settings_tab(ui, ctx),
                }
                let footer_space = (ui.available_height() - 36.0).max(0.0);
                ui.add_space(footer_space);
                ui.separator();
                ui.label(egui::RichText::new(self.status.as_str()).small().color(
                    if self.status_is_error {
                        palette.danger
                    } else {
                        palette.muted
                    },
                ));
            });
    }

    fn tab_button(&mut self, ui: &mut egui::Ui, tab: Tab, label: &str, width: f32) {
        let selected = self.active_tab == tab;
        if ui
            .add_sized([width, 34.0], egui::Button::selectable(selected, label))
            .clicked()
        {
            self.active_tab = tab;
        }
    }

    fn target_rect(&self, ppp: f32, fallback_size: egui::Vec2) -> (f32, f32, f32, f32) {
        match self.monitors.get(self.monitor_index) {
            Some(monitor) => (
                monitor.x as f32,
                monitor.y as f32,
                monitor.width as f32,
                monitor.height as f32,
            ),
            None => (0.0, 0.0, fallback_size.x * ppp, fallback_size.y * ppp),
        }
    }

    fn update_overlay(&mut self, ctx: &egui::Context) {
        if self.should_quit {
            ctx.send_viewport_cmd_to(
                egui::ViewportId::from_hash_of(OVERLAY_VIEWPORT),
                egui::ViewportCommand::Close,
            );
            return;
        }
        if !self.show_overlay {
            self.last_sent_pos = None;
            self.last_sent_size = None;
            self.last_passthrough = None;
            self.overlay_shadow_disabled = false;
            self.overlay_region_size = None;
            return;
        }

        let size = self.size.clamp(32.0, 320.0).round();
        let panel_ppp = ctx.pixels_per_point().max(0.5);
        let fallback_size = ctx
            .input(|input| input.viewport().monitor_size)
            .unwrap_or(egui::vec2(1920.0, 1080.0));
        let target = self.target_rect(panel_ppp, fallback_size);
        let initial_pos = egui::pos2(
            (target.0 + (target.2 - size * panel_ppp) * 0.5) / panel_ppp + self.offset.x,
            (target.1 + (target.3 - size * panel_ppp) * 0.5) / panel_ppp + self.offset.y,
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
                if vctx.input(|input| input.viewport().close_requested()) {
                    self.show_overlay = false;
                }

                if self.edit_mode {
                    let rect = ui.max_rect();
                    let drag = ui.interact(
                        rect,
                        ui.scope_id().with("crosshair_move"),
                        egui::Sense::drag(),
                    );
                    if drag.dragged() {
                        self.offset += drag.drag_delta();
                        moved = true;
                    }

                    if vctx.input(|input| input.key_pressed(egui::Key::Escape)) {
                        self.edit_mode = false;
                        self.last_passthrough = None;
                        self.set_status("Posisi dikunci.");
                    }

                    let step = if vctx.input(|input| input.modifiers.shift) {
                        10.0
                    } else {
                        1.0
                    };
                    let mut keys = egui::Vec2::ZERO;
                    vctx.input(|input| {
                        if input.key_pressed(egui::Key::ArrowLeft) {
                            keys.x -= step;
                        }
                        if input.key_pressed(egui::Key::ArrowRight) {
                            keys.x += step;
                        }
                        if input.key_pressed(egui::Key::ArrowUp) {
                            keys.y -= step;
                        }
                        if input.key_pressed(egui::Key::ArrowDown) {
                            keys.y += step;
                        }
                    });
                    if keys != egui::Vec2::ZERO {
                        self.offset += keys;
                        moved = true;
                    }
                }

                let ppp = vctx.pixels_per_point().max(0.5);
                self.overlay_ppp = ppp;
                let half_x = ((target.2 / ppp - size) * 0.5).max(0.0);
                let half_y = ((target.3 / ppp - size) * 0.5).max(0.0);
                let clamped = egui::vec2(
                    self.offset.x.clamp(-half_x, half_x),
                    self.offset.y.clamp(-half_y, half_y),
                );
                if (clamped - self.offset).length() > 0.01 {
                    self.offset = clamped;
                    self.dirty = true;
                    self.last_sent_pos = None;
                }
                let want = egui::pos2(
                    (target.0 + (target.2 - size * ppp) * 0.5) / ppp + self.offset.x,
                    (target.1 + (target.3 - size * ppp) * 0.5) / ppp + self.offset.y,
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
                    vctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        size, size,
                    )));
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
                    ui.painter().image(
                        texture.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::from_white_alpha(
                            (self.opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
                        ),
                    );
                }
                if moved {
                    self.dirty = true;
                    self.last_sent_pos = None;
                    vctx.request_repaint();
                }
            },
        );
        let ppp = if self.overlay_ppp > 0.0 {
            self.overlay_ppp
        } else {
            ctx.pixels_per_point()
        };
        let physical = ((size * ppp).round() as u32).max(1);
        if self.show_overlay
            && (!self.overlay_shadow_disabled
                || self.overlay_region_size != Some((physical, physical)))
        {
            match disable_overlay_shadow(physical, physical) {
                Ok(()) => {
                    self.overlay_shadow_disabled = true;
                    self.overlay_region_size = Some((physical, physical));
                }
                Err(error) => {
                    eprintln!("Failed to disable crosshair overlay shadow: {error}");
                    self.set_error(format!("Bayangan overlay gagal dihapus: {error}"));
                    self.overlay_shadow_disabled = true;
                    self.overlay_region_size = Some((physical, physical));
                }
            }
            ctx.request_repaint();
        }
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
        let config = self.config();
        match config.save() {
            Ok(()) => {
                self.dirty = false;
                self.last_save = Instant::now();
            }
            Err(error) => {
                self.set_error(format!("Gagal menyimpan pengaturan: {error}"));
                self.last_save = Instant::now();
                ctx.request_repaint_after(Duration::from_secs(2));
            }
        }
    }

    fn config(&mut self) -> Config {
        self.sync_active_profile();
        Config {
            svg: self.svg_text.clone(),
            size: self.size,
            opacity: self.opacity,
            offset: [self.offset.x, self.offset.y],
            show_overlay: self.show_overlay,
            theme: self.theme,
            profiles: self.profiles.clone(),
            active_profile: self.active_profile,
            monitor: self.monitor_index,
        }
    }
}

impl eframe::App for CrosshairApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_update();
        if self.start_hidden {
            self.start_hidden = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        self.handle_hotkeys();
        self.handle_tray_actions(&ctx);
        self.handle_instance_signals(&ctx);

        if ctx.input(|input| input.viewport().close_requested()) {
            if self.should_quit {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.set_error("Ikon tray tidak tersedia; panel dibiarkan terbuka.");
            }
        }

        self.panel(ui, &ctx);
        self.svg_editor_modal(&ctx);
        self.share_modal(&ctx);
        self.uninstall_modal(&ctx);
        self.ensure_texture(&ctx);
        self.update_overlay(&ctx);
        self.autosave(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            if let Err(error) = self.config().save() {
                eprintln!("Failed to save settings during shutdown: {error}");
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn read_svg(path: &std::path::Path) -> Result<String, String> {
    let metadata =
        std::fs::metadata(path).map_err(|error| format!("Gagal membaca file: {error}"))?;
    if metadata.len() > SVG_MAX_BYTES {
        return Err("File SVG terlalu besar (maksimum 1 MB).".to_owned());
    }
    std::fs::read_to_string(path).map_err(|error| format!("Gagal membaca file: {error}"))
}

fn disable_overlay_shadow(client_width_px: u32, client_height_px: u32) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMNCRP_DISABLED, DWMWA_NCRENDERING_POLICY,
    };
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};

    let title: Vec<u16> = "Crosshair\0".encode_utf16().collect();
    let hwnd = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) }
        .map_err(|error| format!("Jendela overlay tidak ditemukan: {error}"))?;
    let mut process_id = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut process_id));
    }
    if process_id != unsafe { GetCurrentProcessId() } {
        return Err("Jendela dengan judul overlay bukan milik aplikasi ini.".to_owned());
    }

    let policy = DWMNCRP_DISABLED;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            &policy as *const _ as *const std::ffi::c_void,
            std::mem::size_of_val(&policy) as u32,
        )
    }
    .map_err(|error| format!("DWM menolak penghapusan bayangan: {error}"))?;

    // winit menyisakan strip non-client 1px di atas jendela undecorated untuk
    // drop shadow, dan DWM menggambar border abu di strip itu. Potong baris
    // teratas dari window region; client area dimulai 1px di bawah tepi atas.
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
    let rgn = unsafe {
        CreateRectRgn(
            0,
            1,
            client_width_px as i32,
            client_height_px as i32 + 1,
        )
    };
    if rgn.0.is_null() {
        return Err("Gagal membuat window region overlay.".to_owned());
    }
    let applied = unsafe { SetWindowRgn(hwnd, Some(rgn), true) };
    if applied == 0 {
        return Err("Gagal menerapkan window region overlay.".to_owned());
    }
    Ok(())
}

fn section_title(ui: &mut egui::Ui, text: &str, theme: ThemeMode) {
    ui.label(
        egui::RichText::new(text)
            .small()
            .strong()
            .color(theme.palette().muted),
    );
}

fn rasterize_safe(svg: &str, size: u32, opacity: f32) -> Result<render::Raster, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        render::rasterize(svg, size, opacity)
    }))
    .unwrap_or_else(|_| Err("Renderer gagal memproses SVG ini".to_owned()))
}
