//! How the rods, bobs, ghosts and trails look, and the split screen of the
//! comparison mode.

use super::{META, Pendulum, State};
use ascii_render::{Raster, Rgb, View};
use std::collections::VecDeque;

/// Rods and pivot of the main run.
pub const ROD: Rgb = Rgb::new(200, 205, 214);
/// Upper bob of the main run.
pub const BOB1: Rgb = Rgb::new(120, 220, 170);
/// Lower bob of the main run: yellow, so it stands out on the muted
/// trail it draws.
pub const BOB2: Rgb = Rgb::new(255, 225, 90);
/// Line between the two halves in comparison mode.
const DIVIDER: Rgb = Rgb::new(42, 47, 54);
/// Ghost colours, in order.
pub const GHOSTS: [Rgb; 4] =
    [Rgb::new(110, 140, 200), Rgb::new(170, 120, 190), Rgb::new(110, 160, 160), Rgb::new(160, 150, 110)];

/// Trail colour at age `age` (0 oldest, 1 newest): a muted clay that fades to
/// a dim warm grey, so the trail stays behind the rods and bobs.
pub fn trail_color(age: f32) -> Rgb {
    Rgb::new((52.0 + 113.0 * age) as u8, (46.0 + 49.0 * age) as u8, (45.0 + 27.0 * age) as u8)
}

impl Pendulum {
    /// Both bobs in world units (fractions of the total rod length).
    pub fn bob_positions(&self, s: &State) -> ((f64, f64), (f64, f64)) {
        let k = 1.0 / (self.sys.l1 + self.sys.l2);
        let ((x1, y1), (x2, y2)) = self.sys.positions(s);
        ((x1 * k, y1 * k), (x2 * k, y2 * k))
    }

    fn draw_bob(&self, raster: &mut Raster, view: &View, at: (f64, f64), mass: f64, value: f32, c: Rgb) {
        let r = 0.035 * mass.sqrt();
        raster.ellipse(at.0, at.1, r * view.scale_x(), r * view.scale_y(), value, 0.6, Some(c));
    }

    /// A ghost: dimmer than the main run, and drawn underneath it.
    fn draw_ghost(&self, raster: &mut Raster, view: &View, s: &State, c: Rgb) {
        let (b1, b2) = self.bob_positions(s);
        let (pivot, b1, b2) = (view.to_px(0.0, 0.0), view.to_px(b1.0, b1.1), view.to_px(b2.0, b2.1));
        raster.stroke(pivot.0, pivot.1, b1.0, b1.1, 0.6, Some(c));
        raster.stroke(b1.0, b1.1, b2.0, b2.1, 0.6, Some(c));
        self.draw_bob(raster, view, b2, self.sys.m2, 0.7, c);
    }

    /// One pendulum with its trail, `shift` pixels to the right of where
    /// `view` puts it.
    fn draw_run(&self, raster: &mut Raster, view: &View, shift: f64, s: &State, trail: &VecDeque<(f64, f64)>) {
        let k = 1.0 / (self.sys.l1 + self.sys.l2);
        let px = |(x, y): (f64, f64)| {
            let (px, py) = view.to_px(x, y);
            (px + shift, py)
        };
        // Newer is brighter (colour), all above the 0.5 threshold so braille
        // and half-block modes show it too.
        let n = trail.len();
        for (i, (a, b)) in trail.iter().zip(trail.iter().skip(1)).enumerate() {
            let age = (i + 1) as f32 / n.max(1) as f32;
            let (a, b) = (px((a.0 * k, a.1 * k)), px((b.0 * k, b.1 * k)));
            raster.stroke(a.0, a.1, b.0, b.1, 0.55 + 0.35 * age, Some(trail_color(age)));
        }
        let (b1, b2) = self.bob_positions(s);
        let (pivot, b1, b2) = (px((0.0, 0.0)), px(b1), px(b2));
        raster.line(pivot.0, pivot.1, b1.0, b1.1, 1.0, Some(ROD));
        raster.line(b1.0, b1.1, b2.0, b2.1, 1.0, Some(ROD));
        self.draw_bob(raster, view, b1, self.sys.m1, 1.0, BOB1);
        self.draw_bob(raster, view, b2, self.sys.m2, 1.0, BOB2);
        raster.ellipse(pivot.0, pivot.1, 0.015 * view.scale_x(), 0.015 * view.scale_y(), 1.0, 1.0, Some(ROD));
    }
}

pub(super) fn draw(pendulum: &Pendulum, raster: &mut Raster, view: &View) {
    if pendulum.versus.is_none() {
        for (i, r) in pendulum.runs[1..].iter().enumerate() {
            pendulum.draw_ghost(raster, view, &r.s, GHOSTS[i % GHOSTS.len()]);
        }
        pendulum.draw_run(raster, view, 0.0, &pendulum.main(), &pendulum.trail);
        return;
    }
    // Each side gets the whole world rectangle, fitted into its half.
    let (w, h) = (raster.width(), raster.height());
    let half = (w / 2).max(1);
    let world = META.world;
    let aspect = view.scale_y() / view.scale_x();
    let side = View::fit(world.x_min, world.x_max, world.y_min, world.y_max, half, h, aspect);
    let right = (w - half) as f64;
    for y in 0..h {
        raster.plot(right, y as f64 + 0.5, 0.6, Some(DIVIDER));
    }
    pendulum.draw_run(raster, &side, 0.0, &pendulum.runs[0].s, &pendulum.trail);
    pendulum.draw_run(raster, &side, right, &pendulum.runs[1].s, &pendulum.right_trail);
}
