//! Acceptance checks for the bouncing-ball experiment. Protected by
//! `contracts.lock`.

use super::{Ball, HEIGHT, META, PARAMS, WIDTH};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check { name: "balls never leave the box", run: stays_inside },
    Check { name: "with restitution 0 every ball comes to rest on the floor", run: comes_to_rest },
    Check { name: "with no gravity and restitution 1 kinetic energy is conserved", run: elastic_conserves_energy },
    Check {
        name: "with no gravity and restitution 0 every ball stops at the first wall it hits",
        run: inelastic_walls_stop,
    },
    Check {
        name: "with restitution 0.85 energy falls by more than half in 60 s and never rises above 101%",
        run: damped_loses_energy,
    },
    Check { name: "same seed gives the same run; another seed gives another", run: deterministic },
    Check { name: "every render mode draws the balls at 80x24", run: renders },
];

fn ball(params: &[(&str, ParamValue)], seed: u64) -> Ball {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    let mut b = Ball::empty();
    b.reset(&p, seed);
    b
}

/// Steps `ticks` times, checking the box bounds here (not only through
/// `invariant()`, which lives in mod.rs and is not locked).
fn run(b: &mut Ball, ticks: usize) -> CheckResult {
    for t in 0..ticks {
        b.step(META.dt);
        ensure(b.invariant(), || format!("invariant broken at tick {}", t + 1))?;
        let r = b.r;
        for (i, p) in b.bodies().iter().enumerate() {
            ensure((r..=WIDTH - r).contains(&p.x) && (r..=HEIGHT - r).contains(&p.y), || {
                format!("ball {i} left the box at tick {}: ({}, {})", t + 1, p.x, p.y)
            })?;
        }
    }
    Ok(())
}

fn stays_inside() -> CheckResult {
    for seed in [1, 2, 3] {
        for (g, e, r) in [(30.0, 1.0, 2.0), (9.81, 0.85, 0.2), (0.0, 1.0, 0.6)] {
            let mut b = ball(
                &[
                    ("g", ParamValue::Float(g)),
                    ("e", ParamValue::Float(e)),
                    ("r", ParamValue::Float(r)),
                    ("n", ParamValue::Int(12)),
                ],
                seed,
            );
            run(&mut b, 20_000)?;
        }
    }
    Ok(())
}

fn comes_to_rest() -> CheckResult {
    let mut b = ball(&[("e", ParamValue::Float(0.0))], 7);
    run(&mut b, 2_400)?; // 10 s
    for (i, body) in b.bodies().iter().enumerate() {
        ensure(body.vy.abs() < 1e-9 && (body.y - b.r).abs() < 1e-9, || {
            format!("ball {i} still moving vertically: y={} vy={}", body.y, body.vy)
        })?;
    }
    Ok(())
}

fn inelastic_walls_stop() -> CheckResult {
    // With e = 0, every wall (low or high, x or y) absorbs the normal velocity
    // at once, so after 20 000 ticks at seed 11 every ball is still.
    let mut b = ball(&[("g", ParamValue::Float(0.0)), ("e", ParamValue::Float(0.0))], 11);
    for t in 0..20_000 {
        run(&mut b, 1)?;
        let r = b.r;
        for (i, p) in b.bodies().iter().enumerate() {
            // A ball touching any wall has no velocity into or away from it.
            let on_x_wall = p.x == r || p.x == WIDTH - r;
            let on_y_wall = p.y == r || p.y == HEIGHT - r;
            ensure((!on_x_wall || p.vx == 0.0) && (!on_y_wall || p.vy == 0.0), || {
                format!("ball {i} bounced off a wall at tick {}: vx={} vy={}", t + 1, p.vx, p.vy)
            })?;
        }
    }
    for (i, p) in b.bodies().iter().enumerate() {
        ensure(p.vx == 0.0 && p.vy == 0.0, || format!("ball {i} still moving: vx={} vy={}", p.vx, p.vy))?;
    }
    Ok(())
}

/// Energy computed here rather than through mod.rs, so the check stays
/// independent of the code under test.
fn total_energy(b: &Ball) -> f64 {
    b.bodies().iter().map(|p| 0.5 * (p.vx * p.vx + p.vy * p.vy) + b.g * (p.y - b.r)).sum()
}

fn kinetic(b: &Ball) -> f64 {
    b.bodies().iter().map(|p| 0.5 * (p.vx * p.vx + p.vy * p.vy)).sum()
}

fn elastic_conserves_energy() -> CheckResult {
    let mut b = ball(&[("g", ParamValue::Float(0.0)), ("e", ParamValue::Float(1.0))], 11);
    let k0 = kinetic(&b);
    run(&mut b, 10_000)?;
    let rel = (kinetic(&b) - k0).abs() / k0;
    ensure(rel < 1e-9, || format!("kinetic energy changed by {rel:e}"))
}

fn damped_loses_energy() -> CheckResult {
    let mut b = ball(&[], 5);
    let e0 = total_energy(&b);
    for t in 0..14_400 {
        b.step(META.dt);
        let e = total_energy(&b);
        ensure(e <= e0 * 1.01, || format!("energy rose to {:.3}% of start at tick {}", 100.0 * e / e0, t + 1))?;
    }
    let e1 = total_energy(&b);
    ensure(e1 < 0.5 * e0, || format!("energy only fell to {:.1}% of start", 100.0 * e1 / e0))
}

fn deterministic() -> CheckResult {
    let mut a = ball(&[], 42);
    let mut b = ball(&[], 42);
    let mut c = ball(&[], 43);
    run(&mut a, 3_000)?;
    run(&mut b, 3_000)?;
    run(&mut c, 3_000)?;
    let bits = |x: &Ball| x.state().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    ensure(bits(&a) == bits(&b), || "same seed diverged".into())?;
    ensure(bits(&a) != bits(&c), || "different seeds gave identical runs".into())
}

fn renders() -> CheckResult {
    let b = ball(&[], 42);
    let (cols, rows) = (80, 24);
    for m in Mode::ALL {
        let (pw, ph) = pixels_per_cell(m);
        let mut raster = Raster::new(cols * pw, rows * ph);
        let view = View::fit(0.0, WIDTH, 0.0, HEIGHT, cols * pw, rows * ph, pixel_aspect(m, 0.5));
        b.draw(&mut raster, &view);
        let mut grid = CellGrid::new(cols, rows);
        encode(&raster, m, 0.5, &mut grid);
        for (i, p) in b.bodies().iter().enumerate() {
            let (x, y) = view.to_px(p.x, p.y);
            let (c, r) = ((x / pw as f64) as usize, (y / ph as f64) as usize);
            ensure(grid.get(c.min(cols - 1), r.min(rows - 1)).ch != ' ', || {
                format!("{} mode: nothing drawn at ball {i}'s centre (cell {c},{r})", m.name())
            })?;
        }
    }
    Ok(())
}
