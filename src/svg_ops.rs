//! Operasi teks SVG untuk override warna cepat tanpa menyentuh kode mentah.

/// Ganti semua nilai atribut `stroke` / `fill` yang berupa warna.
/// `none`, `transparent`, `currentColor`, dan `url(...)` dibiarkan.
pub fn recolor(svg: &str, stroke: Option<[u8; 3]>, fill: Option<[u8; 3]>) -> String {
    let mut result = svg.to_owned();
    if let Some(color) = stroke {
        result = replace_attribute(&result, "stroke", color);
    }
    if let Some(color) = fill {
        result = replace_attribute(&result, "fill", color);
    }
    result
}

/// Warna yang paling masuk akal untuk pemilih warna: warna terakhir yang
/// bukan hitam/putih murni, atau warna terakhir bila semuanya netral.
pub fn preferred_color(svg: &str, attribute: &str) -> Option<[u8; 3]> {
    let mut last = None;
    let mut colored = None;
    for value in attribute_values(svg, attribute) {
        if let Some(color) = parse_hex(value) {
            last = Some(color);
            if color != [0, 0, 0] && color != [255, 255, 255] {
                colored = Some(color);
            }
        }
    }
    colored.or(last)
}

fn replace_attribute(svg: &str, attribute: &str, color: [u8; 3]) -> String {
    let hex = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
    let needle = format!("{attribute}=\"");
    let mut out = String::with_capacity(svg.len() + 8);
    let mut rest = svg;

    while let Some(position) = rest.find(&needle) {
        out.push_str(&rest[..position + needle.len()]);
        let after = &rest[position + needle.len()..];
        let Some(end) = after.find('"') else {
            out.push_str(after);
            return out;
        };
        let value = &after[..end];
        if is_replaceable(value) {
            out.push_str(&hex);
        } else {
            out.push_str(value);
        }
        rest = &after[end..];
    }

    out.push_str(rest);
    out
}

fn attribute_values<'a>(svg: &'a str, attribute: &str) -> impl Iterator<Item = &'a str> {
    let needle = format!("{attribute}=\"");
    let mut rest = svg;
    std::iter::from_fn(move || {
        let position = rest.find(&needle)?;
        let after = &rest[position + needle.len()..];
        let end = after.find('"')?;
        rest = &after[end..];
        Some(&after[..end])
    })
}

fn is_replaceable(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && !value.eq_ignore_ascii_case("none")
        && !value.eq_ignore_ascii_case("transparent")
        && !value.eq_ignore_ascii_case("currentcolor")
        && !value.starts_with("url(")
}

fn parse_hex(value: &str) -> Option<[u8; 3]> {
    let digits = value.trim().strip_prefix('#')?;
    let digit = |index: usize| -> Option<u8> {
        let ch = digits.as_bytes().get(index).copied()? as char;
        ch.to_digit(16).map(|value| value as u8)
    };

    match digits.len() {
        3 => Some([
            digit(0)? * 17,
            digit(1)? * 17,
            digit(2)? * 17,
        ]),
        6 => Some([
            digit(0)? * 16 + digit(1)?,
            digit(2)? * 16 + digit(3)?,
            digit(4)? * 16 + digit(5)?,
        ]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" fill="none">
  <g stroke="#39ff14" stroke-width="2.4" stroke-linecap="round">
    <path d="M32 6 V25"/>
  </g>
  <circle cx="32" cy="32" r="2" fill="#39ff14"/>
</svg>"##;

    #[test]
    fn recolor_rewrites_stroke_and_fill() {
        let result = recolor(SVG, Some([255, 0, 0]), Some([0, 0, 255]));

        assert!(result.contains("stroke=\"#ff0000\""));
        assert!(result.contains("fill=\"#0000ff\""));
        assert!(result.contains("stroke-width=\"2.4\""));
        assert!(result.contains("stroke-linecap=\"round\""));
    }

    #[test]
    fn recolor_skips_none_and_width() {
        let result = recolor(SVG, Some([1, 2, 3]), None);

        assert!(result.contains("fill=\"none\""), "fill=none harus tetap");
        assert!(
            result.contains("stroke-width=\"2.4\""),
            "stroke-width tidak boleh ikut berubah"
        );
        assert!(result.contains("stroke=\"#010203\""));
    }

    #[test]
    fn preferred_color_skips_black_outline() {
        let classic = crate::templates::TEMPLATES[0].svg;
        assert_eq!(preferred_color(classic, "stroke"), Some([0x39, 0xff, 0x14]));
        assert_eq!(preferred_color(SVG, "stroke"), Some([0x39, 0xff, 0x14]));
        assert_eq!(preferred_color(SVG, "fill"), Some([0x39, 0xff, 0x14]));
        assert_eq!(preferred_color(SVG, "stroke-width"), None);
    }

    #[test]
    fn recolored_template_still_renders() {
        let recolored = recolor(
            crate::templates::TEMPLATES[0].svg,
            Some([255, 0, 0]),
            Some([255, 0, 0]),
        );

        crate::render::rasterize(&recolored, 64, 1.0).expect("SVG hasil recolor harus valid");
    }
}
