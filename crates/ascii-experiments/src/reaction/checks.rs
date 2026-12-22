//! Acceptance checks for reaction-diffusion, run through the experiment
//! itself. Protected by `contracts.lock`.

use super::{COVERED, META, NX, NY, PARAMS, Reaction, at, color};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, Rgb, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check {
        name: "alone, v spreads at rate 1/2 and u at rate 1, by 0.2 to each side and 0.05 to each corner",
        run: spreading,
    },
    Check {
        name: "each named pattern has its rates, and each step gains what is fed less what is killed",
        run: balance,
    },
    Check { name: "the dish has no edges: a shifted start gives the same pattern, shifted", run: no_edges },
    Check {
        name: "after 6000 steps coral and maze are long shapes, dividing is separate dots, holes the reverse",
        run: shapes,
    },
    Check { name: "waves keep moving", run: moving },
    Check { name: "one dividing drop becomes many, from each of six seeds", run: divides },
    Check { name: "the starting drops are round, with radii from 3 to 4", run: round },
    Check {
        name: "at the ends of the feed and kill sliders u stays within 0 to 1, and v within 0 to 1.2",
        run: extremes,
    },
    Check { name: "killed fast, v dies out and the food comes back", run: dies },
    Check {
        name: "the seed places the drops; sliders act live and show in the HUD; another pattern or new drops start over",
        run: live_changes,
    },
    Check { name: "the pattern shows in all three render modes at 80x24", run: renders },
];

const NAMED: [&str; 5] = ["coral", "dividing", "maze", "holes", "waves"];

fn pattern(name: &str) -> (&'static str, ParamValue) {
    ("pattern", PARAMS[0].parse(name).expect("pattern name"))
}

fn dish(params: &[(&str, ParamValue)], seed: u64) -> Reaction {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    Reaction::new(&p, seed)
}

fn custom(feed: f64, kill: f64) -> Reaction {
    dish(&[pattern("custom"), ("feed", ParamValue::Float(feed)), ("kill", ParamValue::Float(kill))], 0)
}

fn run(e: &mut Reaction, steps: usize) {
    for _ in 0..steps {
        e.advance();
    }
}

fn sum(e: &Reaction, f: impl Fn(usize, usize, f64, f64) -> f64) -> f64 {
    let cells = (0..NY).flat_map(|y| (0..NX).map(move |x| (x, y)));
    cells.map(|(x, y)| f(x, y, e.cell(x, y).0, e.cell(x, y).1)).sum()
}

fn spreading() -> CheckResult {
    // One cell of one chemical with none of the other and no feed. The kill
    // rate (its lowest) thins v out evenly, which the shares below allow for.
    let kill = 0.03;
    let (cx, cy) = (NX / 2, NY / 2);
    for (what, rate) in [("u", 1.0), ("v", 0.5)] {
        let mut e = custom(0.0, kill);
        e.u.fill(0.0);
        e.v.fill(0.0);
        let c = if what == "u" { &mut e.u } else { &mut e.v };
        c[at(cx, cy)] = 1.0;
        let pick = |u: f64, v: f64| if what == "u" { u } else { v };
        run(&mut e, 1);
        for (dx, dy, share) in
            [(0, 1, 0.2), (1, 0, 0.2), (2, 1, 0.2), (1, 2, 0.2), (0, 0, 0.05), (2, 0, 0.05), (0, 2, 0.05), (2, 2, 0.05)]
        {
            let (u, v) = e.cell(cx + dx - 1, cy + dy - 1);
            ensure((pick(u, v) - rate * share).abs() < 1e-12, || {
                format!("{what}: {} went to ({}, {})", pick(u, v), dx as i32 - 1, dy as i32 - 1)
            })?;
        }
        run(&mut e, 199);
        let total = sum(&e, |_, _, u, v| pick(u, v));
        let left: f64 = if what == "u" { 1.0 } else { (0..200).map(|_| 1.0 - kill).product() };
        ensure((total / left - 1.0).abs() < 1e-9, || format!("{what}: 1 became {total}, not {left}"))?;
        // Over many steps that spreads by 0.6·rate per step along any line.
        let along = |ax: f64, ay: f64| {
            sum(&e, |x, y, u, v| {
                let d = ax * (x as f64 - cx as f64) + ay * (y as f64 - cy as f64);
                pick(u, v) * d * d / total
            })
        };
        let h = std::f64::consts::FRAC_1_SQRT_2;
        for (name, got) in [("x", along(1.0, 0.0)), ("y", along(0.0, 1.0)), ("the diagonal", along(h, h))] {
            let want = 0.6 * rate * 200.0 / if what == "u" { 1.0 } else { 1.0 - kill };
            ensure((got / want - 1.0).abs() < 1e-6, || format!("{what} spread {got:.4} along {name}, not {want}"))?;
        }
    }
    Ok(())
}

fn balance() -> CheckResult {
    let rates = [(0.0545, 0.062), (0.0367, 0.0649), (0.029, 0.057), (0.039, 0.058), (0.018, 0.051)];
    for (name, (feed, kill)) in NAMED.into_iter().zip(rates) {
        let mut e = dish(&[pattern(name)], 0);
        ensure(e.rates() == (feed, kill), || format!("{name} has rates {:?}", e.rates()))?;
        run(&mut e, 500);
        for _ in 0..5 {
            let before = sum(&e, |_, _, u, v| u + v);
            let gain = sum(&e, |_, _, u, v| feed * (1.0 - u) - (feed + kill) * v);
            run(&mut e, 1);
            let got = sum(&e, |_, _, u, v| u + v) - before;
            ensure((got - gain).abs() < 1e-8, || format!("{name}: gained {got:.9}, should be {gain:.9}"))?;
        }
    }
    Ok(())
}

fn no_edges() -> CheckResult {
    let mut a = dish(&[], 3);
    let mut b = dish(&[], 3);
    let (dx, dy) = (NX / 2 + 7, NY / 2 + 5);
    for y in 0..NY {
        for x in 0..NX {
            let (i, j) = (at(x, y), at((x + dx) % NX, (y + dy) % NY));
            (b.u[j], b.v[j]) = (a.u[i], a.v[i]);
        }
    }
    run(&mut a, 1000);
    run(&mut b, 1000);
    let off = sum(&a, |x, y, u, v| {
        let (u2, v2) = b.cell(x + dx, y + dy);
        (u - u2).abs() + (v - v2).abs()
    });
    ensure(off == 0.0, || format!("the shifted dish differs by {off:e}"))
}

/// Sizes of the groups of touching cells (edges wrap) where `inside` holds.
fn groups(e: &Reaction, inside: impl Fn(f64) -> bool) -> Vec<usize> {
    let mut left: Vec<bool> = (0..NX * NY).map(|i| inside(e.cell(i % NX, i / NX).1)).collect();
    let mut sizes = Vec::new();
    for start in 0..NX * NY {
        let mut todo = vec![start];
        let mut n = 0;
        while let Some(i) = todo.pop() {
            if std::mem::take(&mut left[i]) {
                n += 1;
                let (x, y) = (i % NX, i / NX);
                let (l, r) = ((x + NX - 1) % NX, (x + 1) % NX);
                let (d, u) = ((y + NY - 1) % NY, (y + 1) % NY);
                todo.extend([y * NX + l, y * NX + r, d * NX + x, u * NX + x]);
            }
        }
        if n > 0 {
            sizes.push(n);
        }
    }
    sizes
}

fn shapes() -> CheckResult {
    let grown = |name: &str| {
        let mut e = dish(&[pattern(name)], 0);
        run(&mut e, 6000);
        e
    };
    let average = |g: &[usize]| g.iter().sum::<usize>() as f64 / g.len().max(1) as f64;
    for name in ["coral", "maze"] {
        let g = groups(&grown(name), |v| v > COVERED);
        ensure(average(&g) > 500.0, || format!("{name}: {} pieces of {:.0} cells", g.len(), average(&g)))?;
    }
    let g = groups(&grown("dividing"), |v| v > COVERED);
    ensure(g.len() > 60 && average(&g) < 100.0, || format!("dividing: {} dots of {:.0} cells", g.len(), average(&g)))?;
    let e = grown("holes");
    let g = groups(&e, |v| v <= COVERED);
    ensure(g.len() > 60 && average(&g) < 150.0 && e.cover() > 0.5, || {
        format!("holes: {} holes of {:.0} cells, {:.0}% covered", g.len(), average(&g), 100.0 * e.cover())
    })
}

fn moving() -> CheckResult {
    let mut e = dish(&[pattern("waves")], 0);
    run(&mut e, 4000);
    for _ in 0..4 {
        let before: Vec<bool> = e.v.iter().map(|v| *v > COVERED).collect();
        run(&mut e, 500);
        let changed = e.v.iter().zip(before).filter(|(v, b)| (**v > COVERED) != *b).count();
        ensure(changed > NX * NY / 20, || format!("only {changed} cells changed in 500 steps"))?;
    }
    ensure(e.invariant(), || "a value out of range".into())
}

fn divides() -> CheckResult {
    for seed in 0..6 {
        let mut e = dish(&[pattern("dividing"), ("blobs", ParamValue::Int(1))], seed);
        let count = |e: &Reaction| groups(e, |v| v > COVERED).len();
        ensure(count(&e) == 1, || format!("seed {seed}: {} dots at the start", count(&e)))?;
        run(&mut e, 5000);
        ensure(count(&e) >= 4, || format!("seed {seed}: {} dots after 5000 steps", count(&e)))?;
    }
    Ok(())
}

/// From a starting drop's middle, its furthest cell is at most 0.25 cells
/// further out than the nearest cell outside it. One drop is too coarse to
/// show more, so taken together 200 drops are also as wide as they are high
/// and as large as discs with radii from 3 to 4.
fn round() -> CheckResult {
    let (mut whole, mut area, mut wide, mut high) = (0.0, 0.0, 0.0, 0.0);
    for seed in 0..200 {
        let e = dish(&[("blobs", ParamValue::Int(1))], seed);
        let cells = |wet: bool| {
            let all = (0..NY).flat_map(|y| (0..NX).map(move |x| (x, y)));
            all.filter(|(x, y)| (e.cell(*x, *y).1 > 0.0) == wet).map(|(x, y)| (x as f64, y as f64)).collect::<Vec<_>>()
        };
        let (wet, dry) = (cells(true), cells(false));
        let n = wet.len() as f64;
        let mid = wet.iter().fold((0.0, 0.0), |m, c| (m.0 + c.0 / n, m.1 + c.1 / n));
        let away = |c: &(f64, f64)| ((c.0 - mid.0).powi(2) + (c.1 - mid.1).powi(2)).sqrt();
        let furthest = wet.iter().map(away).fold(0.0, f64::max);
        // Leave out the few drops that wrap round an edge.
        if furthest > 20.0 {
            continue;
        }
        whole += 1.0;
        area += n;
        wide += wet.iter().map(|c| (c.0 - mid.0).powi(2)).sum::<f64>();
        high += wet.iter().map(|c| (c.1 - mid.1).powi(2)).sum::<f64>();
        let nearest = dry.iter().map(away).fold(f64::MAX, f64::min);
        ensure(furthest - nearest < 0.25, || {
            format!("seed {seed}: {n} cells, the furthest at {furthest:.2}, the nearest outside at {nearest:.2}")
        })?;
    }
    // The mean of πr² for r spread evenly from 3 to 4 is 37π/3 = 38.7.
    let (ratio, mean) = (wide / high, area / whole);
    ensure(whole > 100.0 && (ratio - 1.0).abs() < 0.03 && (mean - 38.7).abs() < 2.0, || {
        format!("{whole} drops: width against height {ratio:.3}, {mean:.1} cells on average")
    })
}

fn extremes() -> CheckResult {
    for feed in [0.0, 0.05, 0.1] {
        for kill in [0.03, 0.05, 0.08] {
            for blobs in [1, 40] {
                let mut e = custom(feed, kill);
                e.set_param("blobs", ParamValue::Int(blobs)).map_err(|err| format!("{err:?}"))?;
                for _ in 0..500 {
                    run(&mut e, 1);
                    ensure(e.invariant(), || {
                        format!("feed {feed}, kill {kill}, {blobs} drops: out of range at step {}", e.steps())
                    })?;
                }
            }
        }
    }
    Ok(())
}

fn dies() -> CheckResult {
    let mut e = custom(0.03, 0.08);
    run(&mut e, 2000);
    let (u, v) = (sum(&e, |_, _, u, _| u) / (NX * NY) as f64, sum(&e, |_, _, _, v| v));
    ensure(v < 1e-6 && (u - 1.0).abs() < 1e-6, || format!("{v:e} of v is left, food at {u}"))
}

fn live_changes() -> CheckResult {
    let set = |e: &mut Reaction, k: &str, v: ParamValue| e.set_param(k, v).map_err(|err| format!("{err:?}"));
    let same = |a: &Reaction, b: &Reaction| a.state() == b.state();
    let mut e = dish(&[], 1);
    ensure(same(&e, &dish(&[], 1)) && !same(&e, &dish(&[], 2)), || "the seed does not set the start".into())?;
    e.step(META.dt);
    ensure(e.steps() == 3, || format!("{} steps in a tick at rate 3", e.steps()))?;
    set(&mut e, "rate", ParamValue::Int(7))?;
    e.step(META.dt);
    ensure(e.steps() == 10, || format!("{} steps after a tick at rate 7", e.steps()))?;
    let shown = |e: &Reaction, name: &str| e.metrics().iter().find(|m| m.name == name).map(|m| m.value);
    let lit = sum(&e, |_, _, _, v| if v > COVERED { 1.0 } else { 0.0 });
    let covered = 100.0 * (lit / (NX * NY) as f64);
    for (name, value) in [("steps", 10.0), ("feed", 0.0545), ("kill", 0.062), ("covered", covered)] {
        ensure(lit > 0.0 && shown(&e, name) == Some(value), || format!("the HUD's {name} is {:?}", shown(&e, name)))?;
    }
    let before = e.state();
    for (key, v) in [("feed", 0.02), ("kill", 0.05)] {
        set(&mut e, key, ParamValue::Float(v))?;
    }
    ensure(e.rates() == (0.0545, 0.062), || format!("the sliders changed coral to {:?}", e.rates()))?;
    ensure(e.state() == before, || "a slider disturbed the dish".into())?;
    // Another pattern starts over with the same seed; the sliders do not.
    for name in ["custom", "maze", "coral", "custom"] {
        let (key, v) = pattern(name);
        set(&mut e, key, v)?;
        ensure(same(&e, &Reaction::new(&e.params, 1)) && e.steps() == 0, || format!("{name} did not start over"))?;
        run(&mut e, 5);
    }
    let before = e.state();
    set(&mut e, "feed", ParamValue::Float(0.04))?;
    ensure(e.rates() == (0.04, 0.05) && e.state() == before, || "a slider disturbed the custom dish".into())?;
    set(&mut e, "blobs", ParamValue::Int(3))?;
    ensure(e.steps() == 0 && same(&e, &Reaction::new(&e.params, 1)), || "new drops did not start over".into())
}

fn renders() -> CheckResult {
    let (cols, rows) = (80, 24);
    for name in NAMED {
        let mut e = dish(&[pattern(name)], 0);
        run(&mut e, 3000);
        for m in Mode::ALL {
            let (pw, ph) = pixels_per_cell(m);
            let mut raster = Raster::new(cols * pw, rows * ph);
            let w = META.world;
            let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, cols * pw, rows * ph, pixel_aspect(m, 0.5));
            e.draw(&mut raster, &view);
            let mut grid = CellGrid::new(cols, rows);
            encode(&raster, m, 0.5, &mut grid);
            let what = format!("{name}, {} mode", m.name());
            // Every pixel is lit exactly where its cell is covered, with row
            // 0 at the top, and coloured by how much v there is.
            for py in 0..raster.height() {
                for px in 0..raster.width() {
                    let x = (px as f64 + 0.5 - view.to_px(0.0, 0.0).0) / view.scale_x();
                    let y = (view.to_px(0.0, 0.0).1 - py as f64 - 0.5) / view.scale_y();
                    if !(0.0..NX as f64).contains(&x) || !(0.0..NY as f64).contains(&y) {
                        ensure(raster.get(px, py) == 0.0, || format!("{what}: drawn outside the dish"))?;
                        continue;
                    }
                    let v = e.cell(x as usize, y as usize).1;
                    let lit = raster.get(px, py) >= 0.5;
                    ensure(lit == (v > COVERED) || (v - COVERED).abs() < 1e-6, || {
                        format!("{what}: v {v:.3} lit {lit}")
                    })?;
                    ensure(raster.color_at(px, py) == Some(color(v / (2.0 * COVERED))), || format!("{what}: colour"))?;
                }
            }
            let shown = grid.cells().iter().filter(|c| c.ch != ' ').count();
            ensure(shown > 100, || format!("{what}: only {shown} cells drawn"))?;
        }
    }
    ensure(color(0.25) == Rgb::new(140, 100, 80), || format!("a quarter is {:?}", color(0.25)))?;
    let (none, lots) = (color(0.0), color(1.0));
    ensure(lots.r > none.r + 100 && lots.g > none.g + 100, || format!("colours {none:?} and {lots:?}"))
}
