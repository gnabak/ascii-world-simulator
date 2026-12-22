//! Trails and ghosts are drawn without gaps in the modes that show only
//! pixels at half brightness or more (braille and half-block). Protected by
//! `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::{find, runner};
use ascii_render::{Mode, Raster, View, pixel_aspect, pixels_per_cell};

/// Groups of touching pixels (corners count) at or above the 0.5 threshold.
fn pieces(r: &Raster) -> usize {
    let (w, h) = (r.width(), r.height());
    let mut left: Vec<bool> = (0..w * h).map(|i| r.get(i % w, i / w) >= 0.5).collect();
    let mut count = 0;
    for start in 0..w * h {
        if !left[start] {
            continue;
        }
        count += 1;
        let mut todo = vec![start];
        left[start] = false;
        while let Some(i) = todo.pop() {
            let (x, y) = (i % w, i / w);
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    if std::mem::take(&mut left[ny * w + nx]) {
                        todo.push(ny * w + nx);
                    }
                }
            }
        }
    }
    count
}

fn draw(e: &dyn Experiment, mode: Mode, cols: usize, rows: usize) -> Raster {
    let (pw, ph) = pixels_per_cell(mode);
    let w = e.meta().world;
    let mut r = Raster::new(cols * pw, rows * ph);
    let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, cols * pw, rows * ph, pixel_aspect(mode, 0.5));
    e.draw(&mut r, &view);
    r
}

/// The trail hangs on the run that draws it, and every ghost on the shared
/// pivot, so each picture is one connected piece. Sampled every two seconds
/// for 20 s. Strong gravity makes the pendulum fast, so its trail points lie
/// several pixels apart, and by the third sample its ghosts have parted.
#[test]
fn pendulum_and_lorenz_are_drawn_in_one_piece() {
    // Lorenz ghosts are loose dots, so it is drawn without them.
    let pendulum = [("g", ParamValue::Float(20.0)), ("nudge", ParamValue::Choice(3))];
    let lorenz = [("ghosts", ParamValue::Int(0))];
    let cases: [(_, &[_], _); 2] =
        [("pendulum", &pendulum, [(40, 16), (200, 60)]), ("lorenz", &lorenz, [(40, 16), (80, 24)])];
    for (id, params, sizes) in cases {
        let reg = find(id).unwrap();
        let mut p = ParamValues::defaults(reg.meta.params);
        for (k, v) in params {
            p.set(reg.meta.params, k, *v).unwrap();
        }
        let mut r = runner(reg, p, 1);
        for tick in 1..=4800 {
            r.step_once();
            if tick % 480 != 0 {
                continue;
            }
            for mode in [Mode::Braille, Mode::HalfBlock] {
                for (cols, rows) in sizes {
                    let n = pieces(&draw(r.experiment(), mode, cols, rows));
                    assert_eq!(n, 1, "{id} at tick {tick}, {} {cols}x{rows}: {n} pieces", mode.name());
                }
            }
        }
    }
}
