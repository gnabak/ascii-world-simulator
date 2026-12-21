//! Acceptance checks for the Lorenz attractor (spec: "First experiments /
//! Lorenz attractor / Acceptance"), run through the experiment itself.
//! Protected by `contracts.lock`.

use super::{GHOSTS, Lorenz, META, PARAMS};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::math::log10;
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check {
        name: "at the default σ, ρ, β the trajectory stays inside |x| < 25, |y| < 30, 0 < z < 55 for 10,000 time units",
        run: bounded,
    },
    Check { name: "with ρ = 0.5 the trajectory decays to the origin", run: decays },
    Check { name: "at ρ = 50 the view zooms out so the whole attractor stays on screen", run: fits_at_high_rho },
    Check { name: "the trail keeps the last `trail` time units", run: trail_length },
    Check { name: "ghost dots are drawn once the ghosts separate", run: ghosts_drawn },
    Check {
        name: "separation from the nearest ghost grows roughly exponentially from 1e-8, then levels off at the attractor's size",
        run: separation,
    },
    Check { name: "both lobes are recognisable in all three render modes at 80x24", run: lobes },
    Check {
        name: "ghost k starts k·offset from the main run along x; the HUD shows x, y, z, t and sep",
        run: start_and_hud,
    },
    Check {
        name: "display settings do not change the simulation; σ, ρ and β change live from the current point",
        run: display_is_display,
    },
    Check { name: "time scale sets simulated time per tick", run: time_scale },
    Check {
        name: "rotation turns the view at the set rate, perspective enlarges nearer points, colour-by changes the trail",
        run: display_does_its_job,
    },
];

fn lorenz(params: &[(&str, ParamValue)]) -> Lorenz {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    let mut e = Lorenz::empty();
    e.reset(&p, 0);
    e
}

fn f(v: f64) -> ParamValue {
    ParamValue::Float(v)
}

fn bounded() -> CheckResult {
    // At time scale 2 (1/120 per tick) for speed. A different step gives a
    // different chaotic trajectory, but on the same attractor and inside the
    // same box; at time scale 1 the run stays within |x| ≤ 19.3, |y| ≤ 26.6,
    // 2.0 ≤ z ≤ 47.2 (measured in review).
    let mut e = lorenz(&[("timescale", f(2.0)), ("ghosts", ParamValue::Int(0))]);
    let mut t = 0usize;
    while e.time() < 10_000.0 {
        e.step(META.dt);
        t += 1;
        let [x, y, z] = e.main();
        ensure(x.abs() < 25.0 && y.abs() < 30.0 && z > 0.0 && z < 55.0, || {
            format!("left the box at time {:.3}: ({x:.3}, {y:.3}, {z:.3}), tick {t}", e.time())
        })?;
    }
    Ok(())
}

fn decays() -> CheckResult {
    let mut e = lorenz(&[("rho", f(0.5)), ("timescale", f(2.0))]);
    while e.time() < 50.0 {
        e.step(META.dt);
    }
    let [x, y, z] = e.main();
    let r = (x * x + y * y + z * z).sqrt();
    ensure(r < 1e-6, || format!("still {r:.3e} from the origin after 50 time units"))
}

fn separation() -> CheckResult {
    let mut e = lorenz(&[]);
    // 1 + 1e-8 is not exact in binary, so allow rounding in the start gap.
    ensure((e.separation_log10() + 8.0).abs() < 1e-6, || format!("starts at 10^{}", e.separation_log10()))?;
    let (mut t6, mut t1) = (None, None);
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    while e.time() < 60.0 {
        e.step(META.dt);
        let (t, s) = (e.time(), e.separation_log10());
        if t6.is_none() && s > -6.0 {
            t6 = Some(t);
        }
        if t1.is_none() && s > -1.0 {
            t1 = Some(t);
        }
        if t >= 30.0 {
            lo = lo.min(s);
            hi = hi.max(s);
        }
    }
    let (Some(t6), Some(t1)) = (t6, t1) else {
        return Err(format!("separation never reached 0.1 in 60 time units (now 10^{:.2})", e.separation_log10()));
    };
    // Lorenz's largest Lyapunov exponent is about 0.906 per time unit, i.e.
    // 0.39 decades per unit.
    let rate = 5.0 / (t1 - t6);
    ensure((0.2..0.8).contains(&rate), || format!("grew {rate:.3} decades per time unit between 10^-6 and 10^-1"))?;
    ensure(lo > -1.5 && hi < 2.0, || {
        format!("after t = 30 separation ranged 10^{lo:.2}..10^{hi:.2}, not the attractor's size")
    })
}

/// Seen straight on (no rotation, orthographic), each lobe's fixed point
/// (±√(β(ρ−1)), ±√(β(ρ−1)), ρ−1) sits inside a ring of trajectory: from its
/// cell, something is drawn within a few cells in all four directions.
fn lobes() -> CheckResult {
    let mut e = lorenz(&[("rot", f(0.0)), ("timescale", f(2.0)), ("ghosts", ParamValue::Int(0))]);
    while e.time() < 30.0 {
        e.step(META.dt);
    }
    let c = (e.beta() * (e.rho() - 1.0)).sqrt();
    let w = META.world;
    for mode in Mode::ALL {
        let (pw, ph) = pixels_per_cell(mode);
        let mut raster = Raster::new(80 * pw, 24 * ph);
        let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 80 * pw, 24 * ph, pixel_aspect(mode, 0.5));
        e.draw(&mut raster, &view);
        let mut grid = CellGrid::new(80, 24);
        encode(&raster, mode, 0.5, &mut grid);
        for (side, x) in [("left", -c), ("right", c)] {
            let (u, v) = e.project([x, x, e.rho() - 1.0]);
            let (px, py) = view.to_px(u, v);
            let (col, row) = ((px / pw as f64) as i64, (py / ph as f64) as i64);
            ensure((0..80).contains(&col) && (0..24).contains(&row), || {
                format!("{}: {side} lobe centre off screen", mode.name())
            })?;
            ensure(grid.get(col as usize, row as usize).ch == ' ', || {
                format!("{}: the {side} lobe's fixed point at ({col}, {row}) is filled, not a hole", mode.name())
            })?;
            for (dc, dr, reach, dir) in [(-1, 0, 12, "left"), (1, 0, 12, "right"), (0, -1, 6, "up"), (0, 1, 6, "down")]
            {
                let hit = (1..=reach).any(|k| {
                    let (cc, rr) = (col + dc * k, row + dr * k);
                    (0..80).contains(&cc) && (0..24).contains(&rr) && grid.get(cc as usize, rr as usize).ch != ' '
                });
                ensure(hit, || {
                    format!("{}: {side} lobe at cell ({col}, {row}) has nothing {dir} within {reach}", mode.name())
                })?;
            }
        }
    }
    Ok(())
}

fn start_and_hud() -> CheckResult {
    for (i, offset) in [1e-12, 1e-10, 1e-8, 1e-6, 1e-4].into_iter().enumerate() {
        let e = lorenz(&[("nudge", ParamValue::Choice(i)), ("ghosts", ParamValue::Int(3))]);
        let m = e.main();
        for (k, g) in e.runs().enumerate() {
            let want = [m[0] + k as f64 * offset, m[1], m[2]];
            ensure(g == want, || format!("offset {offset:e}: ghost {k} starts at {g:?}, not {want:?}"))?;
        }
    }
    // `sep` is the nearest ghost, which after the ghosts separate is often
    // not ghost 1.
    let mut e = lorenz(&[("nudge", ParamValue::Choice(4)), ("ghosts", ParamValue::Int(3))]);
    while e.time() < 30.0 {
        e.step(META.dt);
        let m = e.main();
        let nearest = e
            .runs()
            .skip(1)
            .map(|g| {
                ((g[0] - m[0]) * (g[0] - m[0]) + (g[1] - m[1]) * (g[1] - m[1]) + (g[2] - m[2]) * (g[2] - m[2])).sqrt()
            })
            .fold(f64::INFINITY, f64::min);
        let sep = e.metrics().iter().find(|q| q.name == "sep").map(|q| q.value);
        ensure(sep.is_some_and(|s| (s - log10(nearest)).abs() < 1e-9), || {
            format!("t {:.3}: HUD sep {sep:?}, nearest ghost 10^{:.6}", e.time(), log10(nearest))
        })?;
    }
    let mut e = lorenz(&[]);
    for _ in 0..100 {
        e.step(META.dt);
    }
    let [x, y, z] = e.main();
    let m = e.metrics();
    let get = |name: &str| m.iter().find(|q| q.name == name).map(|q| q.value);
    ensure(get("x") == Some(x) && get("y") == Some(y) && get("z") == Some(z), || format!("HUD position {m:?}"))?;
    ensure(get("t") == Some(e.time()), || format!("HUD time {:?} vs {}", get("t"), e.time()))?;
    ensure(get("sep") == Some(e.separation_log10()), || format!("HUD sep {:?}", get("sep")))?;
    let one = lorenz(&[("ghosts", ParamValue::Int(1))]);
    ensure(one.metrics().iter().any(|q| q.name == "sep"), || "sep hidden with one ghost".into())?;
    let none = lorenz(&[("ghosts", ParamValue::Int(0))]);
    ensure(none.metrics().iter().all(|q| q.name != "sep"), || "sep shown without ghosts".into())
}

fn display_is_display() -> CheckResult {
    // Changed mid-run, so a restart would show.
    let (mut a, mut b) = (lorenz(&[]), lorenz(&[]));
    for _ in 0..500 {
        a.step(META.dt);
        b.step(META.dt);
    }
    for (key, v) in
        [("proj", ParamValue::Choice(1)), ("color", ParamValue::Choice(1)), ("rot", f(0.7)), ("trail", f(3.0))]
    {
        b.set_param(key, v).map_err(|err| format!("{key}: {err}"))?;
    }
    for t in 0..2000 {
        a.step(META.dt);
        b.step(META.dt);
        ensure(a.runs().eq(b.runs()) && a.time() == b.time(), || {
            format!("display settings changed the run at tick {t}")
        })?;
    }
    let before: Vec<[f64; 3]> = a.runs().collect();
    a.set_param("sigma", f(14.0)).map_err(|err| format!("sigma: {err}"))?;
    a.set_param("rho", f(35.0)).map_err(|err| format!("rho: {err}"))?;
    a.set_param("beta", f(2.0)).map_err(|err| format!("beta: {err}"))?;
    ensure(a.runs().eq(before.iter().copied()), || "changing σ, ρ or β moved the runs".into())?;
    ensure((a.sigma(), a.rho(), a.beta()) == (14.0, 35.0, 2.0), || "σ, ρ, β not applied".into())?;
    a.step(META.dt);
    b.step(META.dt);
    ensure(a.main() != b.main(), || "new σ, ρ, β did not change the next step".into())
}

fn time_scale() -> CheckResult {
    for scale in [0.5, 1.0, 2.0] {
        let mut e = lorenz(&[("timescale", f(scale))]);
        for _ in 0..240 {
            e.step(META.dt);
        }
        ensure((e.time() - scale).abs() < 1e-9, || {
            format!("time scale {scale}: {} time units after 240 ticks", e.time())
        })?;
    }
    // Changed mid-run: time keeps adding up and the runs carry on.
    let mut e = lorenz(&[]);
    for _ in 0..240 {
        e.step(META.dt);
    }
    let before: Vec<[f64; 3]> = e.runs().collect();
    e.set_param("timescale", f(2.0)).map_err(|err| format!("timescale: {err}"))?;
    ensure(e.runs().eq(before.iter().copied()) && (e.time() - 1.0).abs() < 1e-9, || {
        "changing the time scale restarted the run".into()
    })?;
    for _ in 0..240 {
        e.step(META.dt);
    }
    ensure((e.time() - 3.0).abs() < 1e-9, || format!("1 s at scale 1 then 1 s at scale 2 gave {} time units", e.time()))
}

fn display_does_its_job() -> CheckResult {
    // Rotation: after 1 s at 0.5 rad/s a point on the x axis has turned 0.5
    // rad, whatever the time scale (rotation runs in real time).
    let mut e = lorenz(&[("rot", f(0.5)), ("timescale", f(2.0))]);
    for _ in 0..240 {
        e.step(META.dt);
    }
    let (u, v) = e.project([10.0, 0.0, 25.0]);
    ensure((u - 10.0 * 0.5f64.cos()).abs() < 1e-9 && v.abs() < 1e-12, || {
        format!("after 1 s at 0.5 rad/s, (10, 0, 25) projects to ({u}, {v})")
    })?;
    // Perspective: a point nearer the camera is drawn larger than in the
    // orthographic view, a farther one smaller.
    let ortho = lorenz(&[("rot", f(0.0))]);
    let persp = lorenz(&[("rot", f(0.0)), ("proj", ParamValue::Choice(1))]);
    let (near, far) = ([10.0, 10.0, 40.0], [10.0, -10.0, 40.0]);
    let (on, pn, of, pf) = (ortho.project(near), persp.project(near), ortho.project(far), persp.project(far));
    ensure(pn.0.abs() > on.0.abs() && pn.1.abs() > on.1.abs(), || {
        format!("near point: ortho {on:?}, perspective {pn:?}")
    })?;
    ensure(pf.0.abs() < of.0.abs() && pf.1.abs() < of.1.abs(), || {
        format!("far point: ortho {of:?}, perspective {pf:?}")
    })?;
    // Colour-by: the same trail drawn by height and by speed differs.
    let colours = |choice: usize| -> Vec<Option<ascii_render::Rgb>> {
        let mut e = lorenz(&[("color", ParamValue::Choice(choice)), ("ghosts", ParamValue::Int(0))]);
        for _ in 0..2000 {
            e.step(META.dt);
        }
        let w = META.world;
        let mut raster = Raster::new(160, 96);
        e.draw(&mut raster, &View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 160, 96, 1.0));
        let mut grid = CellGrid::new(80, 24);
        encode(&raster, Mode::Braille, 0.5, &mut grid);
        grid.cells().iter().map(|c| c.fg).collect()
    };
    ensure(colours(0) != colours(1), || "colouring by z and by speed draw the same".into())
}

/// At ρ = 50 the attractor (|y| up to ~50, z up to ~86) is far bigger than
/// the default view. Zoomed out, every run must stay inside the view in both
/// projections, nothing may freeze (a frozen point would trivially fit), and
/// the attractor must still fill a good part of the view (so a zoom that
/// shrinks it to a dot fails). Measured: v spans 39–43, |u| reaches 24–30.
fn fits_at_high_rho() -> CheckResult {
    let w = META.world;
    for proj in [0, 1] {
        for beta in [8.0 / 3.0, 5.0] {
            let mut e = lorenz(&[
                ("rho", f(50.0)),
                ("beta", f(beta)),
                ("rot", f(1.0)),
                ("timescale", f(2.0)),
                ("proj", ParamValue::Choice(proj)),
                ("ghosts", ParamValue::Int(0)),
            ]);
            let (mut v_lo, mut v_hi, mut u_max) = (f64::MAX, f64::MIN, 0.0f64);
            while e.time() < 120.0 {
                e.step(META.dt);
                if e.time() < 20.0 {
                    continue;
                }
                ensure(e.metrics().iter().all(|m| m.name != "diverged"), || {
                    format!("proj {proj}, β {beta:.3}: a run froze at t {:.2}", e.time())
                })?;
                let (u, v) = e.project(e.main());
                ensure((w.x_min..=w.x_max).contains(&u) && (w.y_min..=w.y_max).contains(&v), || {
                    format!("proj {proj}, β {beta:.3}: {:?} projects to ({u:.2}, {v:.2}), off screen", e.main())
                })?;
                v_lo = v_lo.min(v);
                v_hi = v_hi.max(v);
                u_max = u_max.max(u.abs());
            }
            ensure(v_hi - v_lo >= 30.0 && u_max >= 15.0, || {
                format!("proj {proj}, β {beta:.3}: drawn only {:.1} tall and ±{u_max:.1} wide", v_hi - v_lo)
            })?;
        }
    }
    Ok(())
}

fn trail_length() -> CheckResult {
    let mut lens = Vec::new();
    for trail in [1.0, 8.0] {
        let mut e = lorenz(&[("trail", f(trail))]);
        for _ in 0..3000 {
            e.step(META.dt);
        }
        // One point per tick, 240 ticks per time unit at time scale 1.
        let want = trail * 240.0;
        ensure((e.trail_len() as f64 - want).abs() <= 2.0, || {
            format!("trail {trail}: {} points, want about {want}", e.trail_len())
        })?;
        lens.push(e.trail_len());
    }
    ensure(lens[0] < lens[1], || format!("trail 1 keeps {} points, trail 8 keeps {}", lens[0], lens[1]))
}

fn ghosts_drawn() -> CheckResult {
    let mut e = lorenz(&[("nudge", ParamValue::Choice(4)), ("ghosts", ParamValue::Int(3)), ("timescale", f(2.0))]);
    while e.time() < 30.0 {
        e.step(META.dt);
    }
    // Ramp mode: one pixel per cell, so a cell keeps the last colour drawn
    // (ghost dots go after the trail); a braille cell takes its first
    // brightest pixel's colour, which may be the trail's.
    let w = META.world;
    let (pw, ph) = pixels_per_cell(Mode::Ramp);
    let mut raster = Raster::new(80 * pw, 24 * ph);
    e.draw(
        &mut raster,
        &View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 80 * pw, 24 * ph, pixel_aspect(Mode::Ramp, 0.5)),
    );
    let mut grid = CellGrid::new(80, 24);
    encode(&raster, Mode::Ramp, 0.5, &mut grid);
    for (i, c) in GHOSTS.iter().take(3).enumerate() {
        ensure(grid.cells().iter().any(|cell| cell.fg == Some(*c)), || format!("ghost {} ({c:?}) not drawn", i + 1))?;
    }
    Ok(())
}
