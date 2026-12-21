//! The pendulum's parts are told apart by colour alone. Protected by
//! `contracts.lock`.

use ascii_experiments::pendulum::{BOB1, BOB2, GHOSTS, ROD, trail_color};
use ascii_render::Rgb;

fn distance(a: Rgb, b: Rgb) -> f64 {
    let d = |x: u8, y: u8| (x as f64 - y as f64).powi(2);
    (d(a.r, b.r) + d(a.g, b.g) + d(a.b, b.b)).sqrt()
}

/// Rods, bobs, the trail at every age and the ghosts differ from one another
/// by at least 60 in RGB (the lower bob and the fresh trail used to be 15
/// apart). The ghosts are not compared with each other.
#[test]
fn every_part_has_its_own_colour() {
    let mut parts = vec![("rod", ROD), ("upper bob", BOB1), ("lower bob", BOB2)];
    for (i, (a, ca)) in parts.iter().enumerate() {
        for (b, cb) in &parts[i + 1..] {
            assert!(distance(*ca, *cb) >= 60.0, "{a} and {b} are {:.0} apart", distance(*ca, *cb));
        }
        for (k, g) in GHOSTS.iter().enumerate() {
            assert!(distance(*ca, *g) >= 60.0, "{a} and ghost {} are {:.0} apart", k + 1, distance(*ca, *g));
        }
    }
    parts.extend(GHOSTS.iter().map(|g| ("ghost", *g)));
    for age in (0..=100).map(|i| i as f32 / 100.0) {
        let t = trail_color(age);
        for (a, c) in &parts {
            assert!(distance(t, *c) >= 60.0, "the trail at age {age} and a {a} are {:.0} apart", distance(t, *c));
        }
    }
}
