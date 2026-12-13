//! Daftar monitor Windows dalam piksel fisik, plus skala DPI-nya.

use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

#[derive(Clone, Debug)]
pub struct MonitorInfo {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub primary: bool,
}

pub fn list() -> Vec<MonitorInfo> {
    let mut monitors: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut monitors as *mut Vec<MonitorInfo> as isize),
        );
    }
    monitors.sort_by_key(|monitor| !monitor.primary);
    monitors
}

pub fn label(index: usize, monitor: &MonitorInfo) -> String {
    let scale = (monitor.scale * 100.0).round() as i32;
    format!(
        "Layar {} · {}×{} · {}%",
        index + 1,
        monitor.width,
        monitor.height,
        scale
    )
}

unsafe extern "system" fn collect(
    monitor: HMONITOR,
    _dc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let monitors = &mut *(data.0 as *mut Vec<MonitorInfo>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;

    if GetMonitorInfoW(monitor, &mut info.monitorInfo).as_bool() {
        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        let scale = if dpi_x >= 48 {
            dpi_x as f32 / 96.0
        } else {
            1.0
        };
        let device = String::from_utf16_lossy(&info.szDevice);
        let rect = info.monitorInfo.rcMonitor;
        monitors.push(MonitorInfo {
            name: device.trim_end_matches('\0').to_owned(),
            x: rect.left,
            y: rect.top,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
            scale,
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        });
    }

    BOOL(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_includes_resolution_and_scale() {
        let monitor = MonitorInfo {
            name: "\\\\.\\DISPLAY1".to_owned(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
            primary: true,
        };

        assert_eq!(label(0, &monitor), "Layar 1 · 1920×1080 · 100%");
    }

    #[test]
    fn label_rounds_fractional_scale() {
        let monitor = MonitorInfo {
            name: String::new(),
            x: 0,
            y: 0,
            width: 2560,
            height: 1440,
            scale: 1.25,
            primary: false,
        };

        assert_eq!(label(1, &monitor), "Layar 2 · 2560×1440 · 125%");
    }
}
