//! Pendulum details not pinned by `pendulum_physics.rs` or the acceptance
//! checks (follow-ups from the PR #12 and #13 reviews). Protected by
//! `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::pendulum::physics::{State, System};
use ascii_experiments::pendulum::{GHOSTS, META, PARAMS, Pendulum};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

fn pendulum(params: &[(&str, ParamValue)]) -> Pendulum {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).unwrap();
    }
    Pendulum::new(&p)
}

#[test]
fn equal_masses_and_lengths_have_mode_shapes_plus_and_minus_root_2() {
    let sys = System { m1: 1.0, m2: 1.0, l1: 1.0, l2: 1.0, g: 9.81, damping: 0.0 };
    let [(_, slow), (_, fast)] = sys.normal_modes();
    assert!((slow - 2f64.sqrt()).abs() < 1e-12, "slow mode θ2/θ1 = {slow}");
    assert!((fast + 2f64.sqrt()).abs() < 1e-12, "fast mode θ2/θ1 = {fast}");
}

/// Energy must equal ½Σm|v|² + Σm·g·height with v taken from the bob
/// positions themselves, so a slip in the Hamiltonian that keeps it
/// self-consistent still fails.
#[test]
fn energy_matches_kinetic_and_potential_energy_of_the_bobs() {
    let sys = System { m1: 1.3, m2: 0.7, l1: 0.9, l2: 1.4, g: 9.81, damping: 0.0 };
    for s in [
        State { theta1: 0.7, theta2: -1.9, p1: 0.8, p2: -0.35 },
        State { theta1: 2.5, theta2: 2.4, p1: -1.2, p2: 0.4 },
        State { theta1: -0.1, theta2: 3.0, p1: 0.05, p2: 0.9 },
    ] {
        let w = sys.dh_dp(&s);
        let h = 1e-6;
        let at = |k: f64| sys.positions(&State { theta1: s.theta1 + k * w[0], theta2: s.theta2 + k * w[1], ..s });
        let ((a1, b1), (a2, b2)) = at(h);
        let ((c1, d1), (c2, d2)) = at(-h);
        let v1 = ((a1 - c1) / (2.0 * h), (b1 - d1) / (2.0 * h));
        let v2 = ((a2 - c2) / (2.0 * h), (b2 - d2) / (2.0 * h));
        let kinetic = 0.5 * sys.m1 * (v1.0 * v1.0 + v1.1 * v1.1) + 0.5 * sys.m2 * (v2.0 * v2.0 + v2.1 * v2.1);
        let ((_, y1), (_, y2)) = sys.positions(&s);
        // Heights above each bob's lowest point.
        let potential = sys.m1 * sys.g * (y1 + sys.l1) + sys.m2 * sys.g * (y2 + sys.l1 + sys.l2);
        let e = sys.energy(&s);
        assert!(
            (kinetic + potential - e).abs() < 1e-6 * (1.0 + e.abs()),
            "{s:?}: T + V = {} vs energy {e}",
            kinetic + potential
        );
    }
}

#[test]
fn the_hud_shows_substeps_from_two_up() {
    let shown = |g: f64| {
        let e = pendulum(&[("g", ParamValue::Float(g))]);
        let m = e.metrics().iter().find(|m| m.name == "substeps").map(|m| m.value);
        (e.substeps(), m)
    };
    assert_eq!(shown(9.81), (1, None), "defaults");
    let (n, m) = shown(9.86);
    assert_eq!((n, m), (2, Some(2.0)), "g 9.86 takes 2 substeps and shows them");
}

#[test]
fn ghosts_are_drawn_after_they_separate() {
    let mut e = pendulum(&[("ghosts", ParamValue::Int(2))]);
    for _ in 0..(20.0 / META.dt) as usize {
        e.step(META.dt);
    }
    assert!(e.gap() > 0.5, "ghosts still together after 20 s");
    // Ramp mode: one pixel per cell, so a cell keeps the last colour drawn.
    let (pw, ph) = pixels_per_cell(Mode::Ramp);
    let w = META.world;
    let mut raster = Raster::new(80 * pw, 24 * ph);
    e.draw(
        &mut raster,
        &View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 80 * pw, 24 * ph, pixel_aspect(Mode::Ramp, 0.5)),
    );
    let mut grid = CellGrid::new(80, 24);
    encode(&raster, Mode::Ramp, 0.5, &mut grid);
    for (i, c) in GHOSTS.iter().take(2).enumerate() {
        assert!(grid.cells().iter().any(|cell| cell.fg == Some(*c)), "ghost {} not drawn", i + 1);
    }
}

#[test]
fn changing_a_rod_length_clears_the_trail_and_other_constants_do_not() {
    let mut e = pendulum(&[]);
    for _ in 0..600 {
        e.step(META.dt);
    }
    let full = e.trail_len();
    assert!(full > 0);
    for (key, v) in [
        ("g", ParamValue::Float(5.0)),
        ("m1", ParamValue::Float(2.0)),
        ("m2", ParamValue::Float(2.0)),
        ("d", ParamValue::Float(0.2)),
        ("method", ParamValue::Choice(2)),
    ] {
        e.set_param(key, v).unwrap();
        assert_eq!(e.trail_len(), full, "{key} cleared the trail");
    }
    for key in ["l1", "l2"] {
        for _ in 0..10 {
            e.step(META.dt);
        }
        e.set_param(key, ParamValue::Float(1.5)).unwrap();
        assert_eq!(e.trail_len(), 0, "{key} kept a trail drawn at the old length");
    }
}

/// g, damping and the integrator do not enter the mass matrix, so changing
/// them live must keep every angle and momentum bit for bit. Checked after
/// every tick, toggling between two values, since at some states a
/// recomputation of the momenta happens to round-trip to the same bits.
#[test]
fn live_changes_of_gravity_damping_or_integrator_keep_the_momenta_exactly() {
    let floats = |a, b| [ParamValue::Float(a), ParamValue::Float(b)];
    for (key, values) in
        [("g", floats(3.0, 9.81)), ("d", floats(0.2, 0.0)), ("method", [ParamValue::Choice(2), ParamValue::Choice(0)])]
    {
        let mut e = pendulum(&[]);
        let bits = |s: State| [s.theta1, s.theta2, s.p1, s.p2].map(f64::to_bits);
        for tick in 0..300 {
            e.step(META.dt);
            let before: Vec<_> = e.runs().map(bits).collect();
            e.set_param(key, values[tick % 2]).unwrap();
            let after: Vec<_> = e.runs().map(bits).collect();
            assert_eq!(before, after, "{key} at tick {tick}");
        }
    }
}

/// Over the experiment's slider ranges (g from 0.01, since `normal_modes`
/// needs g > 0) both modes are real oscillations:
/// finite, positive frequencies with finite shapes, slow mode first. (Not a
/// contract on `normal_modes`, since extreme valid inputs, such as tiny
/// masses or gravity, break any simple promise there.)
#[test]
fn normal_modes_are_sane_over_the_slider_ranges() {
    for m1 in [0.5, 1.0, 3.0] {
        for m2 in [0.5, 1.0, 3.0] {
            for l1 in [0.5, 1.0, 2.0] {
                for l2 in [0.5, 1.0, 2.0] {
                    for g in [0.01, 1.0, 9.81, 20.0] {
                        let sys = System { m1, m2, l1, l2, g, damping: 0.0 };
                        let [(w0, r0), (w1, r1)] = sys.normal_modes();
                        let ok = [w0, w1].iter().all(|w| w.is_finite() && *w > 0.0)
                            && r0.is_finite()
                            && r1.is_finite()
                            && w0 <= w1;
                        assert!(ok, "{sys:?}: modes ({w0}, {r0}), ({w1}, {r1})");
                    }
                }
            }
        }
    }
}
