//! The picture. Size tells the squares apart as well as colour: walls fill
//! theirs, squares waiting to be searched are big dots, searched ones small.
//! In the ramp mode, where a square is only a few characters, brightness
//! does that: `+` is searched, `*` waiting, `#` a wall and `@` the way.

use super::AStar;
use super::map::{NX, NY, Square, at};
use ascii_render::{Raster, Rgb, View};

pub const WALL: Rgb = Rgb::new(125, 130, 145);
pub const SEARCHED: Rgb = Rgb::new(80, 160, 255);
pub const WAITING: Rgb = Rgb::new(130, 240, 240);
pub const WAY: Rgb = Rgb::new(255, 215, 70);
pub const START: Rgb = Rgb::new(90, 230, 120);
pub const GOAL: Rgb = Rgb::new(255, 100, 90);

pub fn draw(world: &AStar, raster: &mut Raster, view: &View) {
    walls(world, raster, view);
    for y in 0..NY {
        for x in 0..NX {
            if world.search.is_searched((x, y)) {
                dot(raster, view, (x, y), 0.15, 0.5, SEARCHED);
            }
        }
    }
    for &square in world.search.waiting() {
        dot(raster, view, square, 0.35, 0.65, WAITING);
    }
    for pair in world.traced().windows(2) {
        let ((x0, y0), (x1, y1)) = (middle(view, pair[0]), middle(view, pair[1]));
        raster.stroke(x0, y0, x1, y1, 1.0, Some(WAY));
    }
    dot(raster, view, world.map.start, 0.9, 1.0, START);
    dot(raster, view, world.map.goal, 0.9, 1.0, GOAL);
}

/// Every pixel whose middle is in a wall, so that walls join without gaps.
fn walls(world: &AStar, raster: &mut Raster, view: &View) {
    let (left, top) = view.to_px(0.0, NY as f64);
    for py in 0..raster.height() {
        for px in 0..raster.width() {
            let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
            let (x, y) = ((cx - left) / view.scale_x(), (cy - top) / view.scale_y());
            if (0.0..NX as f64).contains(&x)
                && (0.0..NY as f64).contains(&y)
                && world.map.walls[at((x as usize, y as usize))]
            {
                raster.plot(cx, cy, 0.75, Some(WALL));
            }
        }
    }
}

/// The middle of a square in pixels. Rows count down, but the world's y goes up.
fn middle(view: &View, (x, y): Square) -> (f64, f64) {
    view.to_px(x as f64 + 0.5, NY as f64 - y as f64 - 0.5)
}

/// A dot in the middle of a square, `size` squares in radius; at least a pixel.
fn dot(raster: &mut Raster, view: &View, square: Square, size: f64, brightness: f32, colour: Rgb) {
    let (x, y) = middle(view, square);
    raster.ellipse(x, y, size * view.scale_x(), size * view.scale_y(), brightness, 1.0, Some(colour));
}
