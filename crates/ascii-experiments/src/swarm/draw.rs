//! The picture: every bird is a short dash along its flight, brighter at the
//! head, so that you can see how the flock streams.

use super::rules::{Vec2, length, minus, times};
use super::{Bird, Swarm};
use ascii_render::{Raster, Rgb, View};

/// One colour per flock.
pub const FLOCK_COLOURS: [Rgb; 2] = [Rgb::new(130, 210, 255), Rgb::new(255, 190, 90)];
pub const HAWK_COLOUR: Rgb = Rgb::new(255, 100, 90);

/// Length of a bird, but never less than `MIN_DOTS` dots: on a phone the whole
/// view is only 100 or so dots wide, and a single dot has no direction.
const BIRD: f64 = 0.06;
const MIN_DOTS: f64 = 3.0;

pub fn draw(swarm: &Swarm, raster: &mut Raster, view: &View) {
    for bird in &swarm.birds {
        dash(raster, view, bird, BIRD, FLOCK_COLOURS[bird.flock]);
    }
    if let Some(hawk) = &swarm.hawk {
        dash(raster, view, hawk, 3.0 * BIRD, HAWK_COLOUR);
        let (x, y) = view.to_px(hawk.position[0], hawk.position[1]);
        let radius = |scale: f64| (0.6 * BIRD * scale).max(1.5);
        raster.ellipse(x, y, radius(view.scale_x()), radius(view.scale_y()), 1.0, 1.0, Some(HAWK_COLOUR));
    }
}

/// A line from the tail to the head, which is where the bird is.
fn dash(raster: &mut Raster, view: &View, bird: &Bird, size: f64, colour: Rgb) {
    let size = size.max(MIN_DOTS / view.scale_x());
    let tail: Vec2 = minus(bird.position, times(bird.velocity, size / length(bird.velocity).max(1e-9)));
    let (x0, y0) = view.to_px(tail[0], tail[1]);
    let (x1, y1) = view.to_px(bird.position[0], bird.position[1]);
    let body = Rgb::new(colour.r / 3 * 2, colour.g / 3 * 2, colour.b / 3 * 2);
    raster.stroke(x0, y0, x1, y1, 0.7, Some(body));
    raster.plot(x1, y1, 1.0, Some(colour));
}
