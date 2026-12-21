//! Lorenz details not pinned by the acceptance checks (follow-ups from the
//! PR #14 review). Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::lorenz::{HEAD, Lorenz, META, PARAMS, START};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

fn lorenz(params: &[(&str, ParamValue)]) -> Lorenz {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).unwrap();
    }
    Lorenz::new(&p)
}

fn run(e: &mut Lorenz, ticks: usize) {
    for _ in 0..ticks {
        e.step(META.dt);
    }
}

/// A new ghost count or offset is a new start: time and trail reset, and
/// ghost k starts k·offset from the main run along x. σ, by contrast,
/// changes live.
#[test]
fn changing_ghosts_or_offset_mid_run_restarts_and_sigma_does_not() {
    let mut e = lorenz(&[]);
    run(&mut e, 500);
    let starts = |e: &Lorenz, ghosts: usize, nudge: f64| {
        assert_eq!((e.time(), e.trail_len()), (0.0, 0), "not restarted");
        let runs: Vec<_> = e.runs().collect();
        assert_eq!(runs.len(), ghosts + 1, "run count");
        for (k, p) in runs.iter().enumerate() {
            assert_eq!(*p, [START[0] + k as f64 * nudge, START[1], START[2]], "run {k}");
        }
    };
    e.set_param("ghosts", ParamValue::Int(5)).unwrap();
    starts(&e, 5, 1e-8);
    run(&mut e, 500);
    e.set_param("nudge", ParamValue::Choice(4)).unwrap();
    starts(&e, 5, 1e-4);
    run(&mut e, 500);
    let (t, main) = (e.time(), e.main());
    e.set_param("sigma", ParamValue::Float(14.0)).unwrap();
    assert_eq!((e.time(), e.main(), e.runs().count()), (t, main, 6), "σ restarted the run");
}

/// At σ = 20, ρ = 50 (the top of both ranges, where the zoom-out is largest)
/// every run stays on screen in both projections and none freezes. This is
/// not the worst case: some lower ρ with perspective goes slightly further out.
#[test]
fn at_sigma_20_and_rho_50_every_run_stays_on_screen() {
    let w = META.world;
    for proj in [0, 1] {
        for beta in [0.5, 8.0 / 3.0, 5.0] {
            let f = ParamValue::Float;
            let mut e = lorenz(&[
                ("sigma", f(20.0)),
                ("rho", f(50.0)),
                ("beta", f(beta)),
                ("rot", f(1.0)),
                ("timescale", f(2.0)),
                ("proj", ParamValue::Choice(proj)),
            ]);
            while e.time() < 120.0 {
                e.step(META.dt);
                assert!(e.metrics().iter().all(|m| m.name != "diverged"), "proj {proj}, β {beta}: a run froze");
                for p in e.runs() {
                    let (u, v) = e.project(p);
                    let on = (w.x_min..=w.x_max).contains(&u) && (w.y_min..=w.y_max).contains(&v);
                    assert!(on, "proj {proj}, β {beta}, t {:.2}: {p:?} projects to ({u:.2}, {v:.2})", e.time());
                }
            }
        }
    }
}

/// Perspective scales a point by camera distance over its distance from the
/// camera (100 units away), never by more than 10. Depth is measured along
/// the rotated view, so a turned view changes it.
#[test]
fn perspective_scales_by_camera_distance() {
    let ortho = lorenz(&[("rot", ParamValue::Float(0.0))]);
    let persp = lorenz(&[("rot", ParamValue::Float(0.0)), ("proj", ParamValue::Choice(1))]);
    // At angle 0 the depth of (x, y, z) is y.
    for (y, k) in [(20.0, 100.0 / 80.0), (-25.0, 100.0 / 125.0), (95.0, 10.0)] {
        let p = [10.0, y, 40.0];
        let ((ou, ov), (pu, pv)) = (ortho.project(p), persp.project(p));
        assert!(
            (pu - ou * k).abs() < 1e-12 && (pv - ov * k).abs() < 1e-12,
            "depth {y}: ({pu}, {pv}) vs {k}×({ou}, {ov})"
        );
    }
    // After 1 s at 0.5 rad/s the depth of (x, y, z) is x·sin 0.5 + y·cos 0.5.
    let turned = |proj| {
        let mut e = lorenz(&[("rot", ParamValue::Float(0.5)), ("proj", ParamValue::Choice(proj))]);
        run(&mut e, 240);
        e
    };
    let (ortho, persp) = (turned(0), turned(1));
    let p = [10.0, 20.0, 40.0];
    let k = 100.0 / (100.0 - (10.0 * 0.5f64.sin() + 20.0 * 0.5f64.cos()));
    let ((ou, ov), (pu, pv)) = (ortho.project(p), persp.project(p));
    assert!((pu - ou * k).abs() < 1e-9 && (pv - ov * k).abs() < 1e-9, "turned: ({pu}, {pv}) vs {k}×({ou}, {ov})");
}

/// The main run's dot is drawn on top: in ramp mode (one pixel per cell, last
/// colour drawn wins) its cell shows the head colour.
#[test]
fn the_head_is_drawn_on_top_of_the_trail_and_ghosts() {
    let mut e = lorenz(&[("ghosts", ParamValue::Int(2))]);
    let (pw, ph) = pixels_per_cell(Mode::Ramp);
    let w = META.world;
    let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 80 * pw, 24 * ph, pixel_aspect(Mode::Ramp, 0.5));
    for ticks in [1, 240, 2400] {
        run(&mut e, ticks);
        let mut raster = Raster::new(80 * pw, 24 * ph);
        e.draw(&mut raster, &view);
        let mut grid = CellGrid::new(80, 24);
        encode(&raster, Mode::Ramp, 0.5, &mut grid);
        let (u, v) = e.project(e.main());
        let (x, y) = view.to_px(u, v);
        let cell = &grid.cells()[(y.floor() as usize / ph) * 80 + x.floor() as usize / pw];
        assert_eq!(cell.fg, Some(HEAD), "after {ticks} more ticks the head's cell is {cell:?}");
    }
}
