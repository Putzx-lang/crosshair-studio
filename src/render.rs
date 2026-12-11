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
    let tree =
        resvg::usvg::Tree::from_str(svg, &options, &resolvers).map_err(|err| err.to_string())?;

    let svg_size = tree.size();
    let (w, h) = (svg_size.width(), svg_size.height());
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return Err("SVG tidak punya ukuran yang valid".to_owned());
    }

    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size, size).ok_or("Gagal membuat kanvas render")?;

    let side = size as f32;
    let scale = side / w.max(h);
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale)
        .post_translate((side - w * scale) * 0.5, (side - h * scale) * 0.5);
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
    fn template_canvas_corners_remain_transparent() {
        for template in crate::templates::TEMPLATES {
            let raster = rasterize(template.svg, 64, 1.0).expect("template harus bisa dirender");
            let last = (raster.size as usize - 1) * raster.size as usize;
            let corners = [
                0,
                raster.size as usize - 1,
                last,
                last + raster.size as usize - 1,
            ];

            for corner in corners {
                assert_eq!(
                    raster.pixels[corner * 4 + 3],
                    0,
                    "sudut kanvas {} harus transparan",
                    template.name
                );
            }
        }
    }

    #[test]
    fn classic_green_has_no_outer_black_stroke() {
        let raster = rasterize(crate::templates::TEMPLATES[0].svg, 64, 1.0).unwrap();
        let pixel = (10 * raster.size as usize + 29) * 4;

        assert_eq!(&raster.pixels[pixel..pixel + 4], &[0, 0, 0, 0]);
    }

    #[test]
    fn classic_green_edges_are_transparent() {
        let raster = rasterize(crate::templates::TEMPLATES[0].svg, 120, 1.0).unwrap();
        let side = raster.size as usize;
        let alpha_at = |x: usize, y: usize| raster.pixels[(y * side + x) * 4 + 3];

        for x in 0..side {
            assert_eq!(alpha_at(x, 0), 0, "baris atas harus transparan di x={x}");
            assert_eq!(
                alpha_at(x, side - 1),
                0,
                "baris bawah harus transparan di x={x}"
            );
        }
        for y in 0..side {
            assert_eq!(alpha_at(0, y), 0, "kolom kiri harus transparan di y={y}");
            assert_eq!(
                alpha_at(side - 1, y),
                0,
                "kolom kanan harus transparan di y={y}"
            );
        }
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
