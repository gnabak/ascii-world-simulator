//! Acceptance checks for the wave tank, run through the experiment itself.
//! Protected by `contracts.lock`.

use super::{BARRIER, H, HEIGHT, META, PARAMS, SOURCE, SOURCE_X, WALL, WIDTH, Waves};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::math::exp;
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check { name: "waves have the set wavelength and frequency to 2%", run: wavelength_and_frequency },
    Check {
        name: "the plane wave is about 1 high and a point source about 0.7 one wavelength away, at wavelengths of 3 and 5 cm",
        run: strength,
    },
    Check { name: "in a closed tank without damping a splash keeps its energy and its water", run: energy_kept },
    Check { name: "a driven closed tank keeps its mean level, also when the wave speed changes", run: level_kept },
    Check { name: "with absorbing edges water that stands too high runs off within 20 s", run: level_returns },
    Check { name: "the slits and sources make a pattern symmetric about the middle", run: symmetric },
    Check { name: "damping γ makes the energy fall as exp(−2γt)", run: damping },
    Check { name: "absorbing edges let a splash out: under 0.001% of its energy stays", run: edges_absorb },
    Check { name: "two slits: dark stripes where the paths differ by half a wavelength", run: fringes },
    Check { name: "one narrow slit spreads the wave; a wide one keeps it a beam", run: diffraction },
    Check { name: "walls stay dry and block the wave", run: walls },
    Check { name: "rain depends on the seed, and only rain does", run: rain },
    Check { name: "wave settings change live; tank settings start the water again", run: live_changes },
    Check { name: "crests, walls and sources show in all three render modes at 80x24", run: renders },
    Check {
        name: "at the extreme settings a closed tank stays finite and under 100 high for its first 1.5 s",
        run: extremes,
    },
];

fn f(v: f64) -> ParamValue {
    ParamValue::Float(v)
}

fn scene(name: &str) -> (&'static str, ParamValue) {
    ("scene", PARAMS[0].parse(name).expect("scene name"))
}

const REFLECT: (&str, ParamValue) = ("edges", ParamValue::Choice(1));

fn tank(params: &[(&str, ParamValue)]) -> Waves {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    Waves::new(&p, 0)
}

fn run(e: &mut Waves, seconds: f64) {
    for _ in 0..(seconds / META.dt).round() as usize {
        e.step(META.dt);
    }
}

/// Still water with one splash in it.
fn splashed(params: &[(&str, ParamValue)]) -> Waves {
    let mut e = tank(&[&[scene("rain"), ("rain", f(0.0))], params].concat());
    e.splash(20.0, 12.0);
    e
}

/// Root mean square height at each point over `periods` periods.
fn rms(e: &mut Waves, points: &[(f64, f64)], periods: f64) -> Vec<f64> {
    let ticks = (periods / e.frequency() / META.dt).round() as usize;
    let mut sum = vec![0.0; points.len()];
    for _ in 0..ticks {
        e.step(META.dt);
        for (s, p) in sum.iter_mut().zip(points) {
            *s += e.height(p.0, p.1).powi(2);
        }
    }
    sum.iter().map(|s| (s / ticks as f64).sqrt()).collect()
}

/// Upward zero crossings of evenly spaced samples, in sample steps.
fn crossings(v: &[f64]) -> Vec<f64> {
    (1..v.len()).filter(|&i| v[i - 1] < 0.0 && v[i] >= 0.0).map(|i| i as f64 - v[i] / (v[i] - v[i - 1])).collect()
}

/// NaN, which fails every comparison, if nothing crosses twice.
fn mean_spacing(c: &[f64]) -> f64 {
    c.last().map_or(f64::NAN, |last| (last - c[0]) / (c.len() - 1) as f64)
}

fn wavelength_and_frequency() -> CheckResult {
    for (wavelength, c) in [(3.0, 15.0), (4.0, 30.0), (6.0, 20.0)] {
        let mut e = tank(&[scene("one-source"), ("wavelength", f(wavelength)), ("c", f(c))]);
        run(&mut e, 1.5 * WIDTH / c);
        let row: Vec<f64> = (0..((WIDTH - 1.0 - 20.0) / H) as usize)
            .map(|i| e.height(20.0 + (i as f64 + 0.5) * H, HEIGHT / 2.0))
            .collect();
        let got = mean_spacing(&crossings(&row)) * H;
        ensure((got / wavelength - 1.0).abs() < 0.02, || format!("wavelength {got:.3} cm, set {wavelength}"))?;
        let mut at = Vec::new();
        for _ in 0..(5.0 * wavelength / c / META.dt) as usize {
            e.step(META.dt);
            at.push(e.height(30.0, HEIGHT / 2.0));
        }
        let got = 1.0 / (mean_spacing(&crossings(&at)) * META.dt);
        ensure((got / (c / wavelength) - 1.0).abs() < 0.02, || format!("{got:.3} Hz, set {}", c / wavelength))?;
    }
    Ok(())
}

fn strength() -> CheckResult {
    for (wavelength, c) in [(3.0, 15.0), (3.0, 40.0), (5.0, 10.0)] {
        let period = wavelength / c;
        // Highest water at x over a period, `wait` seconds in.
        let top = |name: &str, x: f64, wait: f64| {
            let mut e = tank(&[scene(name), ("wavelength", f(wavelength)), ("c", f(c))]);
            run(&mut e, wait);
            (0..(period / META.dt).ceil() as usize).fold(0.0_f64, |m, _| {
                e.step(META.dt);
                m.max(e.height(x, HEIGHT / 2.0))
            })
        };
        // At x = 5, before the echo from the slit wall gets back.
        let plane = top("double-slit", 5.0, 12.0 / c);
        let point = top("one-source", SOURCE_X + wavelength, 4.0 * period);
        ensure((plane - 1.0).abs() < 0.1 && (point - 0.7).abs() < 0.1, || {
            format!("wavelength {wavelength}, c {c}: plane wave {plane:.3} high, point source {point:.3}")
        })?;
    }
    Ok(())
}

fn total(e: &Waves) -> f64 {
    let n = |len: f64| (len / H) as usize;
    let at = |i: usize| (i as f64 + 0.5) * H;
    (0..n(HEIGHT)).flat_map(|j| (0..n(WIDTH)).map(move |i| (at(i), at(j)))).map(|(x, y)| e.height(x, y)).sum()
}

fn energy_kept() -> CheckResult {
    let mut e = splashed(&[REFLECT, ("damping", f(0.0))]);
    let (e0, w0) = (e.energy(), total(&e));
    ensure(e0 > 1.0 && w0.abs() < 0.01, || format!("splash has energy {e0} and adds {w0} of water"))?;
    for _ in 0..10 {
        run(&mut e, 0.5);
        let (rel, water) = (e.energy() / e0 - 1.0, total(&e) - w0);
        ensure(rel.abs() < 1e-9, || format!("energy changed by {rel:e} by t = {}", e.time()))?;
        ensure(water.abs() < 1e-8, || format!("water changed by {water:e} by t = {}", e.time()))?;
    }
    Ok(())
}

fn level_kept() -> CheckResult {
    // Unbalanced pushes would move the level steadily, so 5 s is enough to
    // see them: before the drive was balanced it rose by 0.2 in that time.
    for (name, damping) in [("double-slit", 0.0), ("two-sources", 0.0), ("rain", 0.0), ("one-source", 2.0)] {
        let mut e = tank(&[scene(name), REFLECT, ("damping", f(damping)), ("rain", f(10.0))]);
        for (c, seconds) in [(15.0, 2.0), (40.0, 3.0)] {
            e.set_param("c", f(c)).map_err(|err| format!("{err:?}"))?;
            run(&mut e, seconds);
            let mean = total(&e) / ((WIDTH / H) * (HEIGHT / H));
            ensure(mean.abs() < 1e-9, || format!("{name}: mean level {mean:e} at t = {:.1}", e.time()))?;
        }
    }
    // A drop right at the edge adds no water either.
    let mut e = tank(&[scene("rain"), REFLECT]);
    e.splash(0.3, HEIGHT);
    ensure(e.energy() > 1.0 && total(&e).abs() < 1e-9, || format!("a drop at the edge adds {}", total(&e)))
}

fn level_returns() -> CheckResult {
    // Water 1 too high everywhere, as if a lot of rain had raised it. Damping
    // stops the tank from sloshing, but does not bring a level down by itself.
    let mut e = tank(&[scene("rain"), ("rain", f(0.0)), ("damping", f(0.5))]);
    for (u, open) in e.now.iter_mut().chain(&mut e.before).zip(e.open.iter().cycle()) {
        *u = *open;
    }
    run(&mut e, 20.0);
    let mean = total(&e) / ((WIDTH / H) * (HEIGHT / H));
    ensure(mean.abs() < 0.01, || format!("the level is still {mean:.4} after 20 s"))
}

fn symmetric() -> CheckResult {
    for name in ["double-slit", "single-slit", "two-sources", "one-source"] {
        let mut e = tank(&[scene(name)]);
        run(&mut e, 2.0);
        for (i, j) in (0..(WIDTH / H) as usize).flat_map(|i| (0..(HEIGHT / H) as usize / 2).map(move |j| (i, j))) {
            let (x, y) = ((i as f64 + 0.5) * H, (j as f64 + 0.5) * H);
            let (low, high) = (e.height(x, y), e.height(x, HEIGHT - y));
            ensure((low - high).abs() < 1e-9, || format!("{name}: {low} at ({x}, {y}) but {high} opposite"))?;
        }
    }
    Ok(())
}

fn damping() -> CheckResult {
    for gamma in [0.25, 1.0] {
        let mut e = splashed(&[REFLECT, ("damping", f(gamma))]);
        run(&mut e, 0.5);
        let e0 = e.energy();
        run(&mut e, 2.0);
        let (got, want) = (e.energy() / e0, exp(-4.0 * gamma));
        ensure((got / want - 1.0).abs() < 0.05, || format!("γ = {gamma}: {got:.4} left after 2 s, not {want:.4}"))?;
    }
    Ok(())
}

fn edges_absorb() -> CheckResult {
    let mut e = splashed(&[("damping", f(0.0))]);
    let e0 = e.energy();
    run(&mut e, 1.2 * (WIDTH + HEIGHT) / 15.0);
    let left = e.energy() / e0;
    ensure(left < 1e-5, || format!("{:.5}% of the energy is still there", 100.0 * left))
}

/// Points on a screen near the right edge, and how much longer the way to
/// each is from the lower slit than from the upper one.
fn screen(gap: f64) -> Vec<(f64, f64)> {
    let (x, n) = (WIDTH - 4.0, (HEIGHT / H) as usize);
    let d = |y: f64, slit: f64| ((x - BARRIER).powi(2) + (y - slit).powi(2)).sqrt();
    let mid = HEIGHT / 2.0;
    let y = |j: usize| (j as f64 + 0.5) * H;
    (0..n).map(|j| (y(j), d(y(j), mid - gap / 2.0) - d(y(j), mid + gap / 2.0))).collect()
}

fn fringes() -> CheckResult {
    let x = WIDTH - 4.0;
    for (gap, wavelength) in [(12.0, 3.0), (9.0, 2.5)] {
        let mut e = tank(&[("gap", f(gap)), ("wavelength", f(wavelength))]);
        run(&mut e, 5.0);
        let points = screen(gap);
        let at: Vec<_> = points.iter().map(|p| (x, p.0)).collect();
        let seen = rms(&mut e, &at, 4.0);
        // Mean brightness where the path difference is near `m` wavelengths.
        let near = |m: f64| {
            let hit: Vec<f64> = (0..seen.len())
                .filter(|&j| (points[j].1.abs() / wavelength - m).abs() < 0.08)
                .map(|j| seen[j])
                .collect();
            hit.iter().sum::<f64>() / hit.len() as f64
        };
        let [b0, d1, b1, d2] = [0.0, 0.5, 1.0, 1.5].map(near);
        ensure(d1 < 0.3 * b0 && d1 < 0.3 * b1 && d2 < 0.5 * b1, || {
            format!("gap {gap}, wavelength {wavelength}: bright {b0:.3} {b1:.3}, dark {d1:.3} {d2:.3}")
        })?;
    }
    Ok(())
}

fn diffraction() -> CheckResult {
    // 60° off the axis, and straight on, 14 cm behind the slit.
    let mid = HEIGHT / 2.0;
    let points = [(BARRIER + 14.0, mid), (BARRIER + 7.0, mid + 12.1)];
    let spread = |slit: f64| {
        let mut e = tank(&[scene("single-slit"), ("slit", f(slit)), ("wavelength", f(2.5))]);
        run(&mut e, 4.0);
        let r = rms(&mut e, &points, 4.0);
        r[1] / r[0]
    };
    let (narrow, wide) = (spread(1.0), spread(10.0));
    ensure(narrow > 0.5 && wide < 0.2, || format!("60° off the axis: {narrow:.2} of the middle, wide slit {wide:.2}"))
}

fn walls() -> CheckResult {
    let mut e = tank(&[]);
    let mid = HEIGHT / 2.0;
    run(&mut e, 2.0);
    let (mut wall, mut slits) = (0, 0);
    for j in 0..(HEIGHT / H) as usize {
        let y = (j as f64 + 0.5) * H;
        let open = ((y - mid).abs() - 4.5).abs() < 0.75;
        ensure(e.is_wall(BARRIER, y) != open, || format!("wall and slit are swapped at y = {y}"))?;
        ensure(open || e.height(BARRIER, y) == 0.0, || format!("wet wall at y = {y}"))?;
        if open { slits += 1 } else { wall += 1 }
    }
    ensure((slits, wall) == (12, 108), || format!("{slits} open and {wall} wall cells"))?;
    // In front of the wall the wave is strong; just behind it, between the
    // slits, there is little.
    let r = rms(&mut e, &[(8.0, mid), (BARRIER + 0.6, mid)], 4.0);
    ensure(r[0] > 0.5 && r[1] < 0.35 * r[0], || format!("{:.2} in front of the wall, {:.2} behind", r[0], r[1]))
}

fn bits(e: &Waves) -> Vec<u64> {
    e.state().iter().map(|v| v.to_bits()).collect()
}

fn rain() -> CheckResult {
    for name in ["rain", "double-slit", "single-slit", "two-sources", "one-source"] {
        let mut p = ParamValues::defaults(PARAMS);
        p.set(PARAMS, "scene", scene(name).1).expect("scene");
        let mut e = [1, 1, 2].map(|seed| Waves::new(&p, seed));
        e.iter_mut().for_each(|e| run(e, 0.3));
        ensure(bits(&e[0]) == bits(&e[1]), || format!("{name}: same seed, different water"))?;
        ensure((bits(&e[0]) == bits(&e[2])) == (name != "rain"), || format!("{name}: wrong use of the seed"))?;
    }
    // The rate is drops per second on average.
    let drops = |rate: f64| {
        let mut e = tank(&[scene("rain"), ("rain", f(rate))]);
        let mut n = 0;
        for _ in 0..(5.0 / META.dt) as usize {
            let before = e.next_drop;
            e.step(META.dt);
            n += usize::from(e.next_drop > before);
        }
        n
    };
    let n = [0.0, 2.0, 5.0].map(drops);
    ensure(n[0] == 0 && (8..=12).contains(&n[1]) && (22..=28).contains(&n[2]), || {
        format!("{n:?} drops in 5 s at 0, 2 and 5 per second")
    })
}

fn live_changes() -> CheckResult {
    let mut e = tank(&[]);
    run(&mut e, 1.0);
    let water = |e: &Waves| (e.now.clone(), e.before.clone());
    for (key, v) in [("wavelength", 5.0), ("c", 30.0), ("damping", 0.5), ("rain", 3.0)] {
        let before = water(&e);
        e.set_param(key, f(v)).map_err(|err| format!("{err:?}"))?;
        ensure(water(&e) == before, || format!("{key} disturbed the water"))?;
    }
    ensure((e.frequency() - 6.0).abs() < 1e-12, || format!("{} Hz after the change", e.frequency()))?;
    for (key, v) in [("gap", f(6.0)), ("slit", f(3.0)), ("edges", REFLECT.1), ("scene", scene("two-sources").1)] {
        run(&mut e, 0.2);
        ensure(e.energy() > 0.0, || format!("no water moving before {key}"))?;
        e.set_param(key, v).map_err(|err| format!("{err:?}"))?;
        let fresh = Waves::new(&e.params, 0);
        ensure(
            water(&e) == water(&fresh) && e.phase == 0.0 && e.open == fresh.open && e.driven == fresh.driven,
            || format!("{key} did not start a new tank"),
        )?;
    }
    Ok(())
}

fn renders() -> CheckResult {
    let (cols, rows) = (80, 24);
    for name in ["double-slit", "single-slit", "two-sources", "one-source", "rain"] {
        let mut e = tank(&[scene(name)]);
        run(&mut e, 2.0);
        for m in Mode::ALL {
            let (pw, ph) = pixels_per_cell(m);
            let mut raster = Raster::new(cols * pw, rows * ph);
            let view = View::fit(0.0, WIDTH, 0.0, HEIGHT, cols * pw, rows * ph, pixel_aspect(m, 0.5));
            e.draw(&mut raster, &view);
            let mut grid = CellGrid::new(cols, rows);
            encode(&raster, m, 0.5, &mut grid);
            let what = format!("{name}, {} mode", m.name());
            let colour = |x: f64, y: f64| {
                let (px, py) = view.to_px(x, y);
                let cell = grid.get(px as usize / pw, py as usize / ph);
                (cell.ch != ' ').then_some(cell.fg).flatten()
            };
            if name.ends_with("slit") {
                ensure(colour(BARRIER, 1.0) == Some(WALL), || format!("{what}: no wall"))?;
            }
            for (x, y) in e.sources() {
                ensure(colour(x, y) == Some(SOURCE), || format!("{what}: no source at ({x}, {y})"))?;
            }
            // Crests light part of the water, not all of it.
            let bright = (0..raster.width() * raster.height())
                .filter(|i| raster.get(i % raster.width(), i / raster.width()) >= 0.5)
                .count();
            let part = bright as f64 / (raster.width() * raster.height()) as f64;
            ensure((0.02..0.6).contains(&part), || format!("{what}: {:.0}% is lit", 100.0 * part))?;
        }
    }
    // Still water is dim, crests are lighter in colour than troughs.
    let mut e = tank(&[scene("one-source")]);
    let draw = |e: &Waves| {
        let mut raster = Raster::new(192, 120);
        e.draw(&mut raster, &View::fit(0.0, WIDTH, 0.0, HEIGHT, 192, 120, 1.0));
        raster
    };
    let v = draw(&e).get(150, 60);
    ensure((v - 0.2).abs() < 1e-6, || format!("still water has brightness {v}"))?;
    run(&mut e, 2.5);
    let raster = draw(&e);
    for i in 60..120 {
        // One pixel per cell; row 0 is at the top.
        let u = e.height((i as f64 + 0.5) * 0.25, HEIGHT - 0.125);
        let c = raster.color_at(i, 0).ok_or("water without colour")?;
        let still = super::water_color(0.0);
        let v = raster.get(i, 0);
        ensure(u.abs() > 0.02 || v < 0.3, || format!("nearly still water, height {u:.3}, has brightness {v}"))?;
        ensure((c.g > still.g) == (u > 0.01) || u.abs() < 0.01, || format!("height {u:.3} has colour {c:?}"))?;
    }
    ensure(tank(&[scene("two-sources")]).sources() == [(SOURCE_X, 10.5), (SOURCE_X, 19.5)], || "sources".into())
}

fn extremes() -> CheckResult {
    for name in ["double-slit", "rain"] {
        for (wavelength, c) in [(2.0, 40.0), (2.0, 5.0), (8.0, 40.0), (8.0, 5.0)] {
            for damping in [0.0, 2.0] {
                let mut e = tank(&[
                    scene(name),
                    REFLECT,
                    ("wavelength", f(wavelength)),
                    ("c", f(c)),
                    ("damping", f(damping)),
                    ("rain", f(10.0)),
                ]);
                run(&mut e, 1.5);
                let top = e.now.iter().fold(0.0_f64, |m, u| m.max(u.abs()));
                ensure(e.invariant() && top < 100.0, || {
                    format!("{name}, wavelength {wavelength}, c {c}, damping {damping}: height {top:e}")
                })?;
            }
        }
    }
    Ok(())
}
