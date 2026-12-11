use std::sync::{mpsc, Arc};

use eframe::egui;
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

#[derive(Clone, Copy, Debug)]
pub enum Action {
    ShowPanel,
    ToggleOverlay,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    overlay_item: CheckMenuItem,
    action_rx: mpsc::Receiver<Action>,
}

impl Tray {
    pub fn new(ctx: &egui::Context, overlay_visible: bool) -> Result<Self, String> {
        let open_item = MenuItem::new("Buka panel", true, None);
        let overlay_item = CheckMenuItem::new("Tampilkan crosshair", true, overlay_visible, None);
        let quit_item = MenuItem::new("Keluar", true, None);
        let menu = Menu::with_items(&[&open_item, &overlay_item, &quit_item])
            .map_err(|error| error.to_string())?;
        let icon = crate::icon::tray_icon()?;
        let tray_icon = TrayIconBuilder::new()
            .with_tooltip("Crosshair Studio")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|error| error.to_string())?;

        let (action_tx, action_rx) = mpsc::channel();
        let tray_action_tx = action_tx.clone();
        let menu_open_id = open_item.id().clone();
        let menu_overlay_id = overlay_item.id().clone();
        let menu_quit_id = quit_item.id().clone();
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            let action = if event.id == menu_open_id {
                Some(Action::ShowPanel)
            } else if event.id == menu_overlay_id {
                Some(Action::ToggleOverlay)
            } else if event.id == menu_quit_id {
                Some(Action::Quit)
            } else {
                None
            };
            if let Some(action) = action {
                let _ = action_tx.send(action);
                menu_ctx.request_repaint();
            }
        })));

        let tray_ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                let _ = tray_action_tx.send(Action::ShowPanel);
                tray_ctx.request_repaint();
            }
        }));

        Ok(Self {
            _icon: tray_icon,
            overlay_item,
            action_rx,
        })
    }

    pub fn set_overlay_visible(&self, visible: bool) {
        self.overlay_item.set_checked(visible);
    }

    pub fn try_recv(&self) -> Option<Action> {
        self.action_rx.try_recv().ok()
    }
}
