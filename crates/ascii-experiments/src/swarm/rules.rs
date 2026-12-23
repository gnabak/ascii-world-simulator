//! The rules a bird follows, one function each.
//!
//! Every rule looks at what one bird can see and answers with a push: the
//! direction the rule wants the bird to speed up in, and how much. `mod.rs`
//! adds the pushes together. The first three are Craig Reynolds' "boids"
//! rules from 1987, and they alone make the flock.

use super::params::META;
use ascii_contracts::ensures;
use ascii_core::math::sqrt;

/// A position, a velocity or a push: x and y.
pub type Vec2 = [f64; 2];

/// How far a bird sees others.
pub const SIGHT: f64 = 0.45;
/// How much room a bird wants around itself.
pub const ROOM: f64 = 0.2;
/// How far away a bird notices the hawk.
pub const FEAR: f64 = 0.5;
/// The speed a bird returns to when nothing pushes it.
pub const CRUISE: f64 = 0.5;
/// How close to the edge of the view a bird starts turning back.
pub const EDGE: f64 = 0.25;

/// **Separation**: do not crowd. Each neighbour inside the bird's room pushes
/// it directly away: not at all at the rim of the room, fully when touching.
///
/// `offsets` lead from the bird to each neighbour.
#[ensures(|p: &Vec2| p.iter().all(|v| v.is_finite()))]
pub fn separation(offsets: &[Vec2]) -> Vec2 {
    let mut push = [0.0; 2];
    for &to in offsets {
        let distance = length(to);
        // Two birds on the same spot have no direction to part in.
        if distance > 0.0 && distance < ROOM {
            push = plus(push, times(to, -(1.0 - distance / ROOM) / distance));
        }
    }
    push
}

/// **Alignment**: fly the way the others fly. The push is the difference
/// between the neighbours' average velocity and the bird's own.
#[ensures(|p: &Vec2| p.iter().all(|v| v.is_finite()))]
pub fn alignment(own: Vec2, velocities: &[Vec2]) -> Vec2 {
    if velocities.is_empty() { [0.0; 2] } else { minus(average(velocities), own) }
}

/// **Cohesion**: stay with the group. The push leads to the middle of the
/// neighbours, and is stronger the further away that is.
#[ensures(|p: &Vec2| p.iter().all(|v| v.is_finite()))]
pub fn cohesion(offsets: &[Vec2]) -> Vec2 {
    average(offsets)
}

/// Flee: straight away from the hawk, harder the nearer it is.
#[ensures(|p: &Vec2| length(*p) <= 1.0 + 1e-9)]
pub fn flee(to_hawk: Vec2) -> Vec2 {
    let distance = length(to_hawk);
    if distance > 0.0 && distance < FEAR { times(to_hawk, -(1.0 - distance / FEAR) / distance) } else { [0.0; 2] }
}

/// Keep the pace: speed up when slower than cruising, slow down when faster.
#[ensures(|p: &Vec2| p.iter().all(|v| v.is_finite()))]
pub fn pace(velocity: Vec2, cruise: f64) -> Vec2 {
    let speed = length(velocity);
    if speed > 0.0 { times(velocity, (cruise - speed) / speed) } else { [0.0; 2] }
}

/// Stay in view: near an edge, turn back inwards; 0 at `EDGE` from it, 1 on it.
#[ensures(|p: &Vec2| p.iter().all(|v| v.is_finite()))]
pub fn turn_back(position: Vec2) -> Vec2 {
    let one_axis = |x: f64, min: f64, max: f64| {
        let too_low = (min + EDGE - x).max(0.0);
        let too_high = (x - (max - EDGE)).max(0.0);
        (too_low - too_high) / EDGE
    };
    let w = META.world;
    [one_axis(position[0], w.x_min, w.x_max), one_axis(position[1], w.y_min, w.y_max)]
}

pub fn plus(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn minus(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn times(a: Vec2, k: f64) -> Vec2 {
    [a[0] * k, a[1] * k]
}

pub fn length(a: Vec2) -> f64 {
    sqrt(a[0] * a[0] + a[1] * a[1])
}

/// The average of some vectors, or zero if there are none.
pub fn average(all: &[Vec2]) -> Vec2 {
    times(all.iter().fold([0.0; 2], |sum, &v| plus(sum, v)), 1.0 / all.len().max(1) as f64)
}

/// The same direction, but no longer than `max`.
#[ensures(|v: &Vec2| length(*v) <= max * (1.0 + 1e-9))]
pub fn at_most(a: Vec2, max: f64) -> Vec2 {
    let len = length(a);
    if len > max { times(a, max / len) } else { a }
}
