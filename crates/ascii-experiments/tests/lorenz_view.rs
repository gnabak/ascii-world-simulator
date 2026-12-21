//! The whole Lorenz attractor fits the view (a follow-up from the PR #16
//! review: perspective used to run past the sides for σ 14–20, ρ 28–44).
//! Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::lorenz::{Lorenz, META, PARAMS};

/// Over the region where the attractor is widest on screen, every run
/// projects inside the view from every side. The view angle is covered by
/// turning each point about the vertical axis in 15° steps, so the result
/// does not depend on where the rotation happens to be when a run is at its
/// widest.
#[test]
fn every_run_stays_in_view_from_every_angle() {
    let f = ParamValue::Float;
    let w = META.world;
    let turns: Vec<(f64, f64)> = (0..24).map(|i| (i as f64 * 15.0).to_radians().sin_cos()).collect();
    for sigma in [14.0, 15.5, 17.0, 18.5, 20.0] {
        for rho in [28.0, 30.0, 34.0, 40.0, 44.0, 50.0] {
            for beta in [8.0 / 3.0, 4.0, 4.75, 5.0] {
                for proj in [0, 1] {
                    let mut p = ParamValues::defaults(PARAMS);
                    for (k, v) in [("sigma", f(sigma)), ("rho", f(rho)), ("beta", f(beta)), ("timescale", f(2.0))] {
                        p.set(PARAMS, k, v).unwrap();
                    }
                    p.set(PARAMS, "rot", f(0.0)).unwrap();
                    p.set(PARAMS, "proj", ParamValue::Choice(proj)).unwrap();
                    let mut e = Lorenz::new(&p);
                    for tick in 0..12_000 {
                        e.step(META.dt);
                        if tick % 10 != 0 {
                            continue;
                        }
                        for [x, y, z] in e.runs() {
                            for (s, c) in &turns {
                                let (u, v) = e.project([x * c - y * s, x * s + y * c, z]);
                                assert!(
                                    (w.x_min..=w.x_max).contains(&u) && (w.y_min..=w.y_max).contains(&v),
                                    "σ {sigma}, ρ {rho}, β {beta}, proj {proj}, t {:.2}: ({u:.2}, {v:.2}) is off screen",
                                    e.time()
                                );
                            }
                        }
                    }
                    assert!(e.metrics().iter().all(|m| m.name != "diverged"), "a run froze");
                }
            }
        }
    }
}
