//! How the water, the walls and the sources look.

use super::{BARRIER, HEIGHT, WIDTH, Waves};
use ascii_render::{Raster, Rgb, View};

pub const WALL: Rgb = Rgb::new(200, 160, 110);
pub const SOURCE: Rgb = Rgb::new(255, 120, 90);

/// Water colour for a height squashed to −1 (deep trough) … 1 (high crest).
pub fn water_color(s: f64) -> Rgb {
    let x = (s.clamp(-1.0, 1.0) + 1.0) / 2.0;
    Rgb::new((20.0 + 190.0 * x * x) as u8, (50.0 + 190.0 * x) as u8, (130.0 + 125.0 * x) as u8)
}

/// Squashes a height to −1 … 1 so faint far waves still show.
fn squash(u: f64) -> f64 {
    u / (u.abs() + 0.2)
}

pub(super) fn draw(waves: &Waves, raster: &mut Raster, view: &View) {
    let (left, top) = view.to_px(0.0, HEIGHT);
    for py in 0..raster.height() {
        for px in 0..raster.width() {
            let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
            let (x, y) = ((cx - left) / view.scale_x(), HEIGHT - (cy - top) / view.scale_y());
            if !(0.0..=WIDTH).contains(&x) || !(0.0..=HEIGHT).contains(&y) {
                continue;
            }
            if waves.is_wall(x, y) {
                raster.plot(cx, cy, 1.0, Some(WALL));
                continue;
            }
            // Still water is a faint 0.2; only crests pass the 0.5 that
            // braille and half-block show.
            let s = squash(waves.height(x, y));
            let v = if s > 0.0 { 0.2 + 0.8 * s } else { 0.2 * (1.0 + s) };
            raster.plot(cx, cy, v as f32, Some(water_color(s)));
        }
    }
    // The wall can be thinner than a pixel, so it is also drawn as a line.
    for (y0, y1) in waves.barrier() {
        let (a, b) = (view.to_px(BARRIER, y0.max(0.0)), view.to_px(BARRIER, y1.min(HEIGHT)));
        raster.stroke(a.0, a.1, b.0, b.1, 1.0, Some(WALL));
    }
    for (x, y) in waves.sources() {
        let (cx, cy) = view.to_px(x, y);
        let r = |scale: f64| (0.5 * scale).max(0.75);
        raster.ellipse(cx, cy, r(view.scale_x()), r(view.scale_y()), 1.0, 1.0, Some(SOURCE));
    }
}
