//! Template SVG bawaan. Semua disimpan sebagai teks SVG, bukan gambar raster.

pub struct Template {
    pub name: &'static str,
    pub svg: &'static str,
}

pub const TEMPLATES: &[Template] = &[
    Template {
        name: "Classic Green",
        svg: include_str!("../assets/templates/classic_green.svg"),
    },
    Template {
        name: "Dot Cross",
        svg: include_str!("../assets/templates/dot_cross.svg"),
    },
    Template {
        name: "Circle Dot",
        svg: include_str!("../assets/templates/circle_dot.svg"),
    },
    Template {
        name: "T Cross",
        svg: include_str!("../assets/templates/t_cross.svg"),
    },
    Template {
        name: "Chevron",
        svg: include_str!("../assets/templates/chevron.svg"),
    },
    Template {
        name: "Diamond",
        svg: include_str!("../assets/templates/diamond.svg"),
    },
    Template {
        name: "Thin White",
        svg: include_str!("../assets/templates/thin_white.svg"),
    },
    Template {
        name: "X Cross",
        svg: include_str!("../assets/templates/x_cross.svg"),
    },
];
