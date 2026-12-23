//! How the trail and the dots look. Where a point lands on the screen is
//! [`Lorenz::project`].

use super::{Lorenz, Point};
use ascii_render::{Raster, Rgb, View};

/// Colour of the main run's dot.
pub const HEAD: Rgb = Rgb::new(240, 240, 240);
pub(crate) const GHOSTS: [Rgb; 4] =
    [Rgb::new(110, 170, 255), Rgb::new(230, 120, 200), Rgb::new(120, 220, 170), Rgb::new(240, 220, 110)];

impl Lorenz {
    /// Trail colour at age `age` (0 oldest, 1 newest).
    fn color(&self, q: &Point, age: f64) -> Rgb {
        let x = if self.params.choice("color") == 1 { q.speed / 150.0 } else { q.p[2] / 50.0 }.clamp(0.0, 1.0);
        let fade = 0.35 + 0.65 * age;
        let (r, g, b) = (60.0 + 195.0 * x, 120.0 + 60.0 * x, 255.0 - 175.0 * x);
        Rgb::new((r * fade) as u8, (g * fade) as u8, (b * fade) as u8)
    }

    pub(super) fn paint(&self, raster: &mut Raster, view: &View) {
        let px = |p: [f64; 3]| {
            let (u, v) = self.project(p);
            view.to_px(u, v)
        };
        // Trail: all above the 0.5 threshold so braille and half-block show
        // it; age shows in the colour.
        let n = self.trail.len().max(1) as f64;
        for (i, (a, b)) in self.trail.iter().zip(self.trail.iter().skip(1)).enumerate() {
            let age = (i + 1) as f64 / n;
            let (pa, pb) = (px(a.p), px(b.p));
            raster.stroke(pa.0, pa.1, pb.0, pb.1, (0.55 + 0.45 * age) as f32, Some(self.color(b, age)));
        }
        // At least 0.75 px across each way, so a dot always lights its own
        // pixel even where a cell is several world units tall (ramp mode).
        let dot = |raster: &mut Raster, p: [f64; 3], r: f64, c: Rgb| {
            let (x, y) = px(p);
            raster.ellipse(x, y, (r * view.scale_x()).max(0.75), (r * view.scale_y()).max(0.75), 1.0, 0.8, Some(c));
        };
        for (i, r) in self.runs[1..].iter().enumerate() {
            dot(raster, r.p, 0.6, GHOSTS[i % GHOSTS.len()]);
        }
        dot(raster, self.main(), 0.8, HEAD);
    }
}
