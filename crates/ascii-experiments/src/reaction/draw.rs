//! How the dish looks.

use super::{COVERED, NX, NY, Reaction, at};
use ascii_core::math::sqrt;
use ascii_render::{Raster, Rgb, View};

/// Colour from no v (dark blue-green) through orange to a lot (cream).
pub fn color(s: f64) -> Rgb {
    let s = s.clamp(0.0, 1.0);
    Rgb::new((25.0 + 230.0 * sqrt(s)) as u8, (60.0 + 160.0 * s) as u8, (75.0 + 90.0 * s * s) as u8)
}

pub(super) fn draw(reaction: &Reaction, raster: &mut Raster, view: &View) {
    let (left, top) = view.to_px(0.0, NY as f64);
    for py in 0..raster.height() {
        for px in 0..raster.width() {
            let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
            let (x, y) = ((cx - left) / view.scale_x(), (cy - top) / view.scale_y());
            if !(0.0..NX as f64).contains(&x) || !(0.0..NY as f64).contains(&y) {
                continue;
            }
            // v at `COVERED` gives 0.5, the level that braille and half-block show.
            let s = reaction.v[at(x as usize, NY - 1 - y as usize)] / (2.0 * COVERED);
            raster.plot(cx, cy, s.min(1.0) as f32, Some(color(s)));
        }
    }
}
