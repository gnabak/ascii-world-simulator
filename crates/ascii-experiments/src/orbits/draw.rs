//! How the bodies and their trails look, and how much of space is in view. What
//! the view follows is [`Orbits::camera`].

use super::scenes::{BELT, BINARY, FIGURE_EIGHT};
use super::{Body, Kind, Orbits};
use ascii_render::{Raster, Rgb, View};

pub const STAR: Rgb = Rgb::new(255, 225, 120);
pub const COLOURS: [Rgb; 5] = [
    Rgb::new(200, 170, 150),
    Rgb::new(110, 190, 255),
    Rgb::new(240, 120, 90),
    Rgb::new(230, 180, 120),
    Rgb::new(130, 220, 200),
];
pub const ASTEROID: Rgb = Rgb::new(150, 150, 160);

impl Orbits {
    /// Half the height of the view (AU).
    pub fn view_radius(&self) -> f64 {
        match self.params.choice("scene") {
            FIGURE_EIGHT => 0.75,
            BINARY => 4.6,
            BELT => 4.0,
            _ => 6.0,
        }
    }

    /// Where a body is drawn: x and y from the middle of the view, whose
    /// height is 2.
    pub fn on_screen(&self, b: &Body) -> [f64; 2] {
        self.seen_from(self.camera(), b)
    }

    fn seen_from(&self, camera: [f64; 2], b: &Body) -> [f64; 2] {
        [0, 1].map(|k| (b.p[k] - camera[k]) / self.view_radius())
    }
}

fn fade(c: Rgb, k: f64) -> Rgb {
    Rgb::new((c.r as f64 * k) as u8, (c.g as f64 * k) as u8, (c.b as f64 * k) as u8)
}

pub(super) fn draw(orbits: &Orbits, raster: &mut Raster, view: &View) {
    let (size, camera) = (1.0 / orbits.view_radius(), orbits.camera());
    let at = |b: &Body| orbits.seen_from(camera, b);
    let px = |p: [f64; 2]| view.to_px(p[0], p[1]);
    // Bodies thrown out can be anywhere: skip what is far outside.
    let near = |p: [f64; 2]| p.iter().all(|c| c.abs() < 4.0);
    for b in orbits.bodies.iter().filter(|b| b.kind == Kind::Asteroid && near(at(b))) {
        let (x, y) = px(at(b));
        raster.plot(x, y, 0.6, Some(b.color));
    }
    for b in &orbits.bodies {
        let points = b.trail.iter().map(|q| q.1.map(|c| c * size)).chain([at(b)]);
        let n = b.trail.len().max(1) as f64;
        for (i, (p, q)) in points.clone().zip(points.skip(1)).enumerate() {
            if near(p) && near(q) {
                let age = (i + 1) as f64 / n;
                let (p, q) = (px(p), px(q));
                raster.stroke(p.0, p.1, q.0, q.1, (0.55 + 0.2 * age) as f32, Some(fade(b.color, 0.25 + 0.5 * age)));
            }
        }
    }
    for b in orbits.bodies.iter().filter(|b| b.kind != Kind::Asteroid && near(at(b))) {
        let r = match b.kind {
            Kind::Star => 0.045,
            _ if b.base > 1e-4 => 0.028,
            _ => 0.018,
        };
        let (x, y) = px(at(b));
        raster.ellipse(x, y, (r * view.scale_x()).max(0.75), (r * view.scale_y()).max(0.75), 1.0, 0.8, Some(b.color));
    }
}
