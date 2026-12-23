//! How the box and the balls look.

use super::{Ball, HEIGHT, WIDTH};
use ascii_render::{Raster, Rgb, View};

const PALETTE: [Rgb; 6] = [
    Rgb::new(120, 220, 170),
    Rgb::new(110, 170, 255),
    Rgb::new(255, 170, 90),
    Rgb::new(230, 120, 200),
    Rgb::new(240, 220, 110),
    Rgb::new(150, 230, 240),
];

impl Ball {
    pub(super) fn paint(&self, raster: &mut Raster, view: &View) {
        let wall = Some(Rgb::new(110, 118, 129));
        let corners = [(0.0, 0.0), (WIDTH, 0.0), (WIDTH, HEIGHT), (0.0, HEIGHT)];
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let (x0, y0) = view.to_px(a.0, a.1);
            let (x1, y1) = view.to_px(b.0, b.1);
            // Snap the outline to pixel centres so it is one pixel thick and
            // never clipped at the raster edge.
            let snap = |v: f64, max: f64| (v.floor() + 0.5).clamp(0.5, max - 0.5);
            let (w, h) = (raster.width() as f64, raster.height() as f64);
            raster.line(snap(x0, w), snap(y0, h), snap(x1, w), snap(y1, h), 1.0, wall);
        }
        for (i, b) in self.bodies.iter().enumerate() {
            let (cx, cy) = view.to_px(b.x, b.y);
            let c = Some(PALETTE[i % PALETTE.len()]);
            raster.ellipse(cx, cy, self.r * view.scale_x(), self.r * view.scale_y(), 1.0, 0.35, c);
        }
    }
}
