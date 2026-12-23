//! Acceptance checks for sorting, run through the experiment itself where
//! they can be. Protected by `contracts.lock`.

use super::draw::{COMPARED, MOVED, RESTING, SORTED};
use super::params::{BUBBLE, HEAP, INSERTION, MERGE, META, NEARLY, PARAMS, QUICK, REVERSED, SHUFFLED};
use super::sorts::Step::{self, Compare, Swap, Write};
use super::sorts::{apply, steps};
use super::{REST, Sorting, start_bars};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, Rgb, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check { name: "on three bars each algorithm takes the steps you can work out by hand", run: by_hand },
    Check { name: "every algorithm sorts every list of up to six bars, also with equal ones", run: small_lists },
    Check { name: "every algorithm sorts every number of bars from every start order", run: every_setting },
    Check { name: "bubble and insertion sort only swap neighbours, and never more than needed", run: neighbours },
    Check { name: "on reversed bars bubble, insertion and quick sort compare every pair", run: every_pair },
    Check { name: "merge and heap sort stay within n log n comparisons from every start order", run: within_n_log_n },
    Check { name: "nearly sorted bars make bubble and insertion sort fast and quick sort slow", run: nearly_sorted },
    Check { name: "the start orders are what they say, and the seed changes them", run: start_orders },
    Check { name: "it plays one step a tick, rests on the sorted bars, and plays again", run: over_time },
    Check { name: "another algorithm gets the same bars; every change starts over", run: live_changes },
    Check { name: "the HUD counts the comparisons and the writes so far", run: hud },
    Check {
        name: "every bar shows, in its height and colour, in all three render modes, also on a phone",
        run: renders,
    },
];

const ALL: [usize; 5] = [BUBBLE, INSERTION, MERGE, QUICK, HEAP];
const ORDERS: [usize; 3] = [SHUFFLED, NEARLY, REVERSED];

fn world(sort: usize, order: usize, bars: usize, seed: u64) -> Sorting {
    let mut p = ParamValues::defaults(PARAMS);
    p.set(PARAMS, "sort", ParamValue::Choice(sort)).expect("sort");
    p.set(PARAMS, "start", ParamValue::Choice(order)).expect("start");
    p.set(PARAMS, "bars", ParamValue::Int(bars as i64)).expect("bars");
    Sorting::new(&p, seed)
}

/// Pairs of bars that are the wrong way round.
fn wrong_pairs(bars: &[usize]) -> usize {
    (0..bars.len()).map(|b| bars[..b].iter().filter(|&&a| a > bars[b]).count()).sum()
}

fn comparisons(steps: &[Step]) -> usize {
    steps.iter().filter(|s| matches!(s, Compare(..))).count()
}

/// The bars after all the steps are the same bars, in order.
fn sorts(sort: usize, bars: &[usize]) -> CheckResult {
    let mut after = bars.to_vec();
    for step in steps(sort, bars) {
        apply(&mut after, step);
    }
    let mut want = bars.to_vec();
    want.sort_unstable();
    ensure(after == want, || format!("algorithm {sort} turned {bars:?} into {after:?}"))
}

fn by_hand() -> CheckResult {
    let want: [(usize, &[Step]); 5] = [
        // The last round finds nothing to swap.
        (BUBBLE, &[Compare(1, 0), Swap(1, 0), Compare(2, 1), Swap(2, 1), Compare(1, 0)]),
        (INSERTION, &[Compare(1, 0), Swap(1, 0), Compare(2, 1), Swap(2, 1), Compare(1, 0)]),
        // First the right half, 1 and 2, then 3 with both of them.
        (
            MERGE,
            &[
                Compare(2, 1),
                Write(1, 1),
                Write(2, 2),
                Compare(1, 0),
                Compare(2, 0),
                Write(0, 1),
                Write(1, 2),
                Write(2, 3),
            ],
        ),
        // The pivot is the 2 at the end: only the 1 goes before it.
        (QUICK, &[Compare(0, 2), Compare(1, 2), Swap(1, 0), Swap(2, 1)]),
        // 3 is on top already; it goes to the end, then 2 does.
        (HEAP, &[Compare(1, 2), Compare(0, 2), Swap(0, 2), Compare(0, 1), Swap(0, 1)]),
    ];
    for (sort, want) in want {
        let got = steps(sort, &[3, 1, 2]);
        ensure(got == want, || format!("algorithm {sort}: {got:?}, not {want:?}"))?;
    }
    // On bars in order every swap would be of a bar with itself, which is no step.
    let got = steps(QUICK, &[1, 2, 3]);
    ensure(got == [Compare(0, 2), Compare(1, 2), Compare(0, 1)], || format!("quick sort in order: {got:?}"))
}

fn small_lists() -> CheckResult {
    for sort in ALL {
        for len in 0..=6_u32 {
            // Every list of that length with heights from 1 to its length.
            let highest = len.max(1) as usize;
            for number in 0..highest.pow(len) {
                let bars: Vec<usize> = (0..len).map(|place| number / highest.pow(place) % highest + 1).collect();
                sorts(sort, &bars)?;
            }
        }
    }
    Ok(())
}

fn every_setting() -> CheckResult {
    for sort in ALL {
        for order in ORDERS {
            for bars in 8..=40 {
                for seed in 0..5 {
                    sorts(sort, &start_bars(order, bars, seed))?;
                }
            }
        }
    }
    Ok(())
}

fn neighbours() -> CheckResult {
    for sort in [BUBBLE, INSERTION] {
        for order in ORDERS {
            let bars = start_bars(order, 40, 3);
            let steps = steps(sort, &bars);
            let apart = steps.iter().find(|s| matches!(**s, Swap(a, b) | Compare(a, b) if a.abs_diff(b) != 1));
            ensure(apart.is_none(), || format!("algorithm {sort}: {apart:?} are no neighbours"))?;
            // A swap of neighbours puts right one pair at most.
            let (swaps, wrong) = (steps.len() - comparisons(&steps), wrong_pairs(&bars));
            ensure(swaps == wrong, || format!("algorithm {sort}: {swaps} swaps for {wrong} wrong pairs"))?;
        }
    }
    Ok(())
}

fn every_pair() -> CheckResult {
    for bars in 8..=40 {
        for sort in [BUBBLE, INSERTION, QUICK] {
            let got = comparisons(&steps(sort, &start_bars(REVERSED, bars, 0)));
            let pairs = bars * (bars - 1) / 2;
            ensure(got == pairs, || format!("algorithm {sort}, {bars} bars: {got} comparisons, not {pairs}"))?;
        }
    }
    Ok(())
}

fn within_n_log_n() -> CheckResult {
    for bars in 8..=40_usize {
        // How often the bars can be halved, rounded up.
        let halvings = bars.next_power_of_two().ilog2() as usize;
        for order in ORDERS {
            for seed in 0..10 {
                let start = start_bars(order, bars, seed);
                // Heap sort compares twice for each level that a bar sinks.
                for (sort, limit) in [(MERGE, bars * halvings), (HEAP, 2 * bars * halvings)] {
                    let got = comparisons(&steps(sort, &start));
                    ensure(got <= limit, || format!("algorithm {sort}, {bars} bars: {got} comparisons, over {limit}"))?;
                }
            }
        }
    }
    Ok(())
}

fn nearly_sorted() -> CheckResult {
    for seed in 0..20 {
        let [bubble, insertion, quick] = [BUBBLE, INSERTION, QUICK]
            .map(|sort| [SHUFFLED, NEARLY].map(|order| comparisons(&steps(sort, &start_bars(order, 40, seed)))));
        ensure(bubble[1] * 2 < bubble[0], || format!("seed {seed}: bubble sort {bubble:?}"))?;
        ensure(insertion[1] * 4 < insertion[0], || format!("seed {seed}: insertion sort {insertion:?}"))?;
        ensure(quick[1] > quick[0] * 3 / 2, || format!("seed {seed}: quick sort {quick:?}"))?;
    }
    Ok(())
}

fn start_orders() -> CheckResult {
    for bars in 8..=40 {
        for order in ORDERS {
            let mut others = 0;
            for seed in 0..50 {
                let start = start_bars(order, bars, seed);
                let mut sorted = start.clone();
                sorted.sort_unstable();
                ensure(sorted.iter().copied().eq(1..=bars), || format!("not the bars 1 to {bars}: {start:?}"))?;
                let wrong = wrong_pairs(&start);
                let pairs = bars * (bars - 1) / 2;
                let fits = match order {
                    NEARLY => wrong == bars / 8,
                    REVERSED => wrong == pairs,
                    // One in four pairs at the very least, for more than a few bars.
                    _ => wrong > 0 && (bars < 30 || (pairs / 4..=pairs * 3 / 4).contains(&wrong)),
                };
                ensure(fits, || format!("order {order}: {wrong} of {pairs} pairs are wrong in {start:?}"))?;
                others += usize::from(start != start_bars(order, bars, 0));
            }
            ensure(order == REVERSED || others > 30, || format!("order {order}: only {others} of 50 seeds differ"))?;
        }
    }
    // A fair shuffle leaves the last of 8 bars in its place one time in 8.
    let stays = (0..800).filter(|&seed| start_bars(SHUFFLED, 8, seed)[7] == 8).count();
    ensure((60..=140).contains(&stays), || format!("the last bar stays {stays} times in 800"))
}

fn over_time() -> CheckResult {
    for sort in ALL {
        let mut w = world(sort, SHUFFLED, 12, 7);
        let begin = w.state();
        let mut bars = start_bars(SHUFFLED, 12, 7);
        for step in steps(sort, &bars) {
            ensure(w.bars == bars && !w.is_done(), || format!("algorithm {sort}: {:?}, not {bars:?}", w.bars))?;
            w.step(META.dt);
            apply(&mut bars, step);
        }
        for _ in 0..=REST {
            ensure(w.is_done() && w.bars.is_sorted(), || format!("algorithm {sort}: no rest on the sorted bars"))?;
            w.step(META.dt);
        }
        ensure(w.state() == begin, || format!("algorithm {sort} did not start again on the same bars"))?;
    }
    Ok(())
}

fn live_changes() -> CheckResult {
    let mut w = world(QUICK, SHUFFLED, 40, 5);
    let begin = w.bars.clone();
    for (key, value, want) in [
        ("sort", ParamValue::Choice(HEAP), world(HEAP, SHUFFLED, 40, 5)),
        ("bars", ParamValue::Int(20), world(HEAP, SHUFFLED, 20, 5)),
        ("start", ParamValue::Choice(REVERSED), world(HEAP, REVERSED, 20, 5)),
    ] {
        for _ in 0..50 {
            w.step(META.dt);
        }
        w.set_param(key, value).map_err(|e| format!("{e:?}"))?;
        ensure(w.state() == want.state() && w.steps == want.steps, || format!("a new `{key}` did not start over"))?;
        ensure(key != "sort" || w.bars == begin, || "another algorithm got other bars".into())?;
    }
    let before = w.state();
    ensure(w.set_param("bars", ParamValue::Int(41)).is_err() && w.state() == before, || "41 bars were taken".into())
}

fn hud() -> CheckResult {
    // By hand, from the steps in `by_hand`: a swap is two writes.
    for (sort, want) in [(BUBBLE, [3.0, 4.0]), (MERGE, [3.0, 5.0]), (QUICK, [2.0, 4.0])] {
        let mut w = world(sort, SHUFFLED, 8, 0);
        w.bars = vec![3, 1, 2];
        w.steps = steps(sort, &w.bars);
        let shown = |w: &Sorting| w.metrics().iter().map(|m| (m.name, m.value)).collect::<Vec<_>>();
        ensure(shown(&w) == [("comparisons", 0.0), ("writes", 0.0)], || format!("at the start {:?}", shown(&w)))?;
        w.step(META.dt);
        ensure(shown(&w)[0].1 == 1.0, || format!("after a comparison {:?}", shown(&w)))?;
        // The rest adds nothing.
        for _ in 0..50 {
            w.step(META.dt);
        }
        ensure(shown(&w) == [("comparisons", want[0]), ("writes", want[1])], || {
            format!("algorithm {sort}, at the end: {:?}, not {want:?}", shown(&w))
        })?;
    }
    Ok(())
}

fn renders() -> CheckResult {
    // The last is what a phone shows: 120 x 80 dots.
    for (cols, rows, modes) in [(80, 24, &Mode::ALL[..]), (60, 20, &[Mode::Braille])] {
        for &m in modes {
            for bars in [8, 23, 40] {
                for sort in ALL {
                    let mut w = world(sort, SHUFFLED, bars, 1);
                    // Before the first step, after each kind of step, and at the end.
                    shows(&w, cols, rows, m)?;
                    for kind in [|s| matches!(s, Compare(..)), |s| !matches!(s, Compare(..))] {
                        while !w.steps[..w.ticks].last().copied().is_some_and(kind) {
                            w.step(META.dt);
                        }
                        shows(&w, cols, rows, m)?;
                    }
                    while !w.is_done() {
                        w.step(META.dt);
                    }
                    shows(&w, cols, rows, m)?;
                }
            }
        }
    }
    Ok(())
}

/// Each bar is as high as it should be, to a pixel, in the right colour and,
/// without colours, the right character.
fn shows(w: &Sorting, cols: usize, rows: usize, m: Mode) -> CheckResult {
    let (pw, ph) = pixels_per_cell(m);
    let (width, height) = (cols * pw, rows * ph);
    let r = META.world;
    let view = View::fit(r.x_min, r.x_max, r.y_min, r.y_max, width, height, pixel_aspect(m, 0.5));
    let mut raster = Raster::new(width, height);
    w.draw(&mut raster, &view);
    let mut grid = CellGrid::new(cols, rows);
    encode(&raster, m, 0.5, &mut grid);
    let count = w.bars.len() as f64;
    for (place, &bar) in w.bars.iter().enumerate() {
        let (colour, letter): (Rgb, char) = match w.played().last() {
            _ if w.is_done() => (SORTED, '@'),
            Some(&Compare(a, b)) if place == a || place == b => (COMPARED, '%'),
            Some(&Swap(a, b)) if place == a || place == b => (MOVED, '@'),
            Some(&Write(a, _)) if place == a => (MOVED, '@'),
            _ => (RESTING, '*'),
        };
        let what = || format!("{}, {cols}x{rows}, {count} bars, place {place}", m.name());
        let x = view.to_px((place as f64 + 0.5) / count * r.x_max, 0.0).0 as usize;
        let lit: Vec<usize> = (0..height).filter(|&y| raster.get(x, y) >= 0.5).collect();
        let want = bar as f64 / count * r.y_max * view.scale_y();
        ensure(!lit.is_empty() && (lit.len() as f64 - want).abs() <= 1.0, || {
            format!("{}: {} pixels high, not {want}", what(), lit.len())
        })?;
        // With three pixels or more to a bar, a dark column parts it from the next.
        let last = view.to_px((place + 1) as f64 / count * r.x_max, 0.0).0.round() as usize - 1;
        let parted = (0..height).all(|y| raster.get(last, y) == 0.0);
        ensure(parted || r.x_max * view.scale_x() / count < 3.0, || format!("{}: no gap after it", what()))?;
        for &y in &lit {
            let shown = raster.color_at(x, y);
            ensure(shown == Some(colour), || format!("{}: {shown:?}, not {colour:?}", what()))?;
            let ch = grid.get(x / pw, y / ph).ch;
            ensure(m != Mode::Ramp || ch == letter, || format!("{}: `{ch}`, not `{letter}`", what()))?;
        }
    }
    Ok(())
}
