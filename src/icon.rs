use std::sync::Arc;

pub const SVG: &str = include_str!("../assets/icon.svg");

pub fn window_icon() -> Result<Arc<eframe::egui::IconData>, String> {
    let raster = crate::render::rasterize(SVG, 64, 1.0)?;
    Ok(Arc::new(eframe::egui::IconData {
        rgba: unpremultiply(raster.pixels),
        width: raster.size,
        height: raster.size,
    }))
}

pub fn tray_icon() -> Result<tray_icon::Icon, String> {
    let raster = crate::render::rasterize(SVG, 32, 1.0)?;
    tray_icon::Icon::from_rgba(unpremultiply(raster.pixels), raster.size, raster.size)
        .map_err(|error| error.to_string())
}

fn unpremultiply(mut rgba: Vec<u8>) -> Vec<u8> {
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = pixel[3] as u16;
        if alpha == 0 {
            pixel[..3].fill(0);
        } else {
            for channel in &mut pixel[..3] {
                *channel = ((*channel as u16 * 255 / alpha).min(255)) as u8;
            }
        }
    }
    rgba
}
