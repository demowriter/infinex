//! Render the button SVGs from the original index.html as native GPUI assets.
use gpui::*;
pub fn glyph(name: &str, sz: f32, color: Rgba) -> Svg {
    svg()
        .data(crate::design::svg_source(name).as_bytes())
        .size(px(sz))
        .text_color(color)
}
