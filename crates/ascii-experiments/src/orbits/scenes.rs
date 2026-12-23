//! The scenes: which bodies there are at the start, and their first velocities.

use super::draw::{ASTEROID, COLOURS, STAR};
use super::{Body, Kind};
use ascii_core::math::sqrt;
use ascii_core::{ParamValues, Pcg32};
use std::f64::consts::TAU;

/// Asteroids in the belt.
pub const ASTEROIDS: usize = 300;

/// Scenes, by the `scene` parameter.
pub const PLANETS: usize = 0;
pub const FIGURE_EIGHT: usize = 1;
pub const BINARY: usize = 2;
pub const BELT: usize = 3;

/// Orbits of the `planets` scene: semi-major axis (AU), eccentricity,
/// direction of the closest point (rad), mass (suns).
pub const ORBITS: [(f64, f64, f64, f64); 5] = [
    (0.8, 0.10, 0.5, 2e-6),
    (1.4, 0.05, 2.5, 3e-6),
    (2.0, 0.12, 4.4, 1e-6),
    (3.4, 0.05, 1.2, 1e-3),
    (5.0, 0.08, 3.6, 3e-4),
];

/// The bodies a scene starts with, heaviest kinds first.
pub(super) fn bodies(params: &ParamValues, seed: u64) -> Vec<Body> {
    let planet = |i: usize, m: f64, around: f64, orbit: (f64, f64, f64)| {
        Body::orbiting(Kind::Planet, m, around, orbit, COLOURS[i])
    };
    let sun = |m: f64, p: [f64; 2], v: [f64; 2]| Body::new(Kind::Star, m, p, v, STAR);
    match params.choice("scene") {
        // Three equal stars chase each other along one figure eight (found
        // by Moore in 1993; start values computed by Simó, from Chenciner
        // and Montgomery, 2000, in units where G = 1, hence the 2π).
        FIGURE_EIGHT => {
            let (p, v) = ([-0.97000436, 0.24308753], [TAU * 0.4662036850, TAU * 0.4323657300]);
            let mut b =
                vec![sun(1.0, p, v), sun(1.0, [-p[0], -p[1]], v), sun(1.0, [0.0, 0.0], [-2.0 * v[0], -2.0 * v[1]])];
            for (b, c) in b.iter_mut().zip([STAR, COLOURS[1], COLOURS[2]]) {
                b.color = c;
            }
            b
        }
        // Suns of 1 and 0.6 a unit apart, and planets round both.
        BINARY => {
            let (m1, m2) = (1.0, 0.6);
            let (m, w) = (m1 + m2, TAU * sqrt(m1 + m2));
            let (r1, r2) = (m2 / m, m1 / m);
            let mut b = vec![
                sun(m1, [-r1, 0.0], [0.0, -r1 * w]),
                sun(m2, [r2, 0.0], [0.0, r2 * w]),
                planet(1, 3e-6, m, (2.8, 0.0, 1.0)),
                planet(4, 3e-4, m, (4.1, 0.0, 4.0)),
            ];
            b[1].color = COLOURS[2];
            b
        }
        // Asteroids between the sun and a giant planet.
        BELT => {
            let mut rng = Pcg32::new(seed);
            let mut b = vec![sun(1.0, [0.0; 2], [0.0; 2]), planet(3, 1e-3, 1.0, (3.6, 0.0, 0.0))];
            b.extend((0..ASTEROIDS).map(|_| {
                let orbit = (rng.range(1.2, 2.9), rng.range(0.0, 0.08), rng.range(0.0, TAU));
                Body::orbiting(Kind::Asteroid, 0.0, 1.0, orbit, ASTEROID)
            }));
            b
        }
        _ => {
            let mut b = vec![sun(1.0, [0.0; 2], [0.0; 2])];
            b.extend(ORBITS.iter().enumerate().map(|(i, o)| planet(i, o.3, 1.0, (o.0, o.1, o.2))));
            b
        }
    }
}
