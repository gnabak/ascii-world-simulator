//! Details of reaction-diffusion that the acceptance checks leave open (from
//! the PR #30 review). Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValues};
use ascii_experiments::reaction::{COVERED, META, NX, NY, PARAMS, Reaction};
use ascii_render::{Raster, View};

/// The starting drops hold half the food of the rest of the dish.
#[test]
fn a_starting_drop_is_half_food() {
    let e = Reaction::new(&ParamValues::defaults(PARAMS), 0);
    let mut drops = 0;
    for (x, y) in (0..NY).flat_map(|y| (0..NX).map(move |x| (x, y))) {
        let (u, v) = e.cell(x, y);
        assert_eq!(u, if v > 0.0 { 0.5 } else { 1.0 }, "cell ({x}, {y}) with v {v}");
        drops += usize::from(v > 0.0);
    }
    assert!(drops > 200, "only {drops} cells in drops");
}

/// Brightness follows v in proportion, up to full at twice the level that
/// counts as covered.
#[test]
fn brightness_is_proportional_to_v() {
    let mut e = Reaction::new(&ParamValues::defaults(PARAMS), 0);
    for _ in 0..500 {
        e.step(META.dt);
    }
    // One pixel per cell; row 0 is at the top.
    let mut r = Raster::new(NX, NY);
    e.draw(&mut r, &View::fit(0.0, NX as f64, 0.0, NY as f64, NX, NY, 1.0));
    let mut shades = [0; 3];
    for (x, y) in (0..NY).flat_map(|y| (0..NX).map(move |x| (x, y))) {
        let want = (e.cell(x, y).1 / (2.0 * COVERED)).min(1.0) as f32;
        let got = r.get(x, NY - 1 - y);
        assert!((got - want).abs() < 1e-6, "cell ({x}, {y}): brightness {got}, not {want}");
        shades[(want * 2.99) as usize] += 1;
    }
    assert!(shades.iter().all(|n| *n > 500), "dark, middle and bright cells: {shades:?}");
}
