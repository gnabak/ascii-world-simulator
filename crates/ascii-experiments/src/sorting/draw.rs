//! The picture: a row of bars. Those being compared or moved are lit up,
//! and all turn green once the algorithm is done.
//! In the ramp mode brightness does that: `*` is a bar at rest, `%` one being
//! compared and `@` one being moved, or any once it is done.

use super::Sorting;
use super::params::META;
use super::sorts::Step;
use ascii_render::{Raster, Rgb, View};

pub const RESTING: Rgb = Rgb::new(80, 160, 255);
pub const COMPARED: Rgb = Rgb::new(255, 215, 70);
pub const MOVED: Rgb = Rgb::new(255, 100, 90);
pub const SORTED: Rgb = Rgb::new(90, 230, 120);

pub fn draw(world: &Sorting, raster: &mut Raster, view: &View) {
    let count = world.bars.len() as f64;
    // Whole pixels, so that no bar falls between two and none overlap.
    let edge = |place: usize| view.to_px(place as f64 / count * META.world.x_max, 0.0).0.round() as usize;
    let bottom = view.to_px(0.0, 0.0).1.round() as usize;
    // Where a bar has the room, its last column stays dark to part it from the next.
    let gap = usize::from(META.world.x_max * view.scale_x() / count >= 3.0);
    for (place, &bar) in world.bars.iter().enumerate() {
        let top = view.to_px(0.0, bar as f64 / count * META.world.y_max).1.round() as usize;
        let (brightness, colour) = look(world, place);
        for y in top.min(bottom.saturating_sub(1))..bottom {
            for x in edge(place)..edge(place + 1) - gap {
                raster.plot(x as f64, y as f64, brightness, Some(colour));
            }
        }
    }
}

/// Brightness and colour of the bar in a place, by the step just played.
fn look(world: &Sorting, place: usize) -> (f32, Rgb) {
    match world.played().last() {
        _ if world.is_done() => (1.0, SORTED),
        Some(&Step::Compare(a, b)) if place == a || place == b => (0.85, COMPARED),
        Some(&Step::Swap(a, b)) if place == a || place == b => (1.0, MOVED),
        Some(&Step::Write(a, _)) if place == a => (1.0, MOVED),
        _ => (0.65, RESTING),
    }
}
