//! Rasterisasi SVG ke piksel RGBA (premultiplied), tanpa file PNG.

use eframe::egui::ColorImage;

pub struct Raster {
    pub size: u32,
    /// RGBA premultiplied, baris demi baris.
    pub pixels: Vec<u8>,
}

impl Raster {
    pub fn to_color_image(&self) -> ColorImage {
        let side = self.size as usize;
        ColorImage::from_rgba_premultiplied([side, side], &self.pixels)
    }
}

/// Render `svg` ke kanvas persegi `size`x`size`, diskalakan agar muat
/// dan diletakkan di tengah.
pub fn rasterize(svg: &str, size: u32, opacity: f32) -> Result<Raster, String> {
    let options = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_str(svg, &options, &resolvers)
        .map_err(|err| err.to_string())?;

    let svg_size = tree.size();
    let (w, h) = (svg_size.width(), svg_size.height());
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return Err("SVG tidak punya ukuran yang valid".to_owned());
    }

    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size, size).ok_or("Gagal membuat kanvas render")?;

    let side = size as f32;
    let scale = side / w.max(h);
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(
        (side - w * scale) * 0.5,
        (side - h * scale) * 0.5,
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let mut pixels = pixmap.take();
    let alpha = opacity.clamp(0.0, 1.0);
    if alpha < 1.0 {
        for px in pixels.chunks_exact_mut(4) {
            px[0] = (px[0] as f32 * alpha).round() as u8;
            px[1] = (px[1] as f32 * alpha).round() as u8;
            px[2] = (px[2] as f32 * alpha).round() as u8;
            px[3] = (px[3] as f32 * alpha).round() as u8;
        }
    }

    Ok(Raster { size, pixels })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_builtin_template() {
        let svg = crate::templates::TEMPLATES[0].svg;
        let raster = rasterize(svg, 64, 1.0).expect("template harus bisa dirender");
        assert_eq!(raster.pixels.len(), 64 * 64 * 4);
        assert!(
            raster.pixels.chunks_exact(4).any(|px| px[3] > 0),
            "hasil render harus punya piksel yang tidak transparan"
        );
    }

    #[test]
    fn rejects_invalid_svg() {
        assert!(rasterize("<svg><bukan", 32, 1.0).is_err());
    }

    #[test]
    fn opacity_is_applied() {
        let svg = crate::templates::TEMPLATES[0].svg;
        let full = rasterize(svg, 64, 1.0).unwrap();
        let half = rasterize(svg, 64, 0.5).unwrap();
        let max_full = full.pixels.chunks_exact(4).map(|px| px[3]).max().unwrap();
        let max_half = half.pixels.chunks_exact(4).map(|px| px[3]).max().unwrap();
        assert!(max_half <= max_full / 2 + 1);
    }
}
