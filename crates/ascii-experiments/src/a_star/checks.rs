//! Acceptance checks for the A* search, run through the experiment itself
//! where they can be. Protected by `contracts.lock`.

use super::draw::{GOAL, SEARCHED, START, WAITING, WALL, WAY};
use super::map::{Map, NX, NY, Square, at};
use super::params::{META, PARAMS};
use super::search::{Search, solve};
use super::{AStar, REST};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check { name: "on a small map it finds the way you can count by hand", run: by_hand },
    Check { name: "up to pull 1 the way is always a shortest one", run: shortest },
    Check { name: "above pull 1 the way is at most pull times as long, and sometimes longer", run: rushing },
    Check { name: "only above pull 1 is a square searched again, when a shorter way to it turns up", run: again },
    Check { name: "pull 0 searches evenly: every nearer square before any further one", run: evenly },
    Check { name: "on an open field A* searches only the straight way", run: open_field },
    Check { name: "in every scene A* searches less than pull 0", run: less_work },
    Check { name: "a goal behind walls ends the search with no way", run: no_way },
    Check { name: "every map has a way, and the seed changes it", run: maps },
    Check { name: "it searches one square a tick, traces the way back, rests, and plays again", run: over_time },
    Check { name: "another pull searches the same map; another scene is another map", run: live_changes },
    Check { name: "the HUD shows the squares searched and both lengths", run: hud },
    Check { name: "every part shows in all three render modes, also on a phone", run: renders },
];

const SCENES: [&str; 3] = ["rocks", "trap", "maze"];

fn scene(name: &str) -> ParamValue {
    PARAMS[0].parse(name).expect("scene name")
}

fn world(name: &str, pull: f64, seed: u64) -> AStar {
    let mut p = ParamValues::defaults(PARAMS);
    p.set(PARAMS, "scene", scene(name)).expect("scene");
    p.set(PARAMS, "pull", ParamValue::Float(pull)).expect("pull");
    AStar::new(&p, seed)
}

/// Step until the goal is found.
fn find(w: &mut AStar) {
    for _ in 0..10 * NX * NY {
        if w.search.found() {
            return;
        }
        w.step(META.dt);
    }
}

/// A map from text in the top left corner, with walls all round: `#` is a
/// wall, `S` the start and `G` the goal.
fn drawn(rows: &[&str]) -> Map {
    let mut map = Map { walls: vec![true; NX * NY], start: (0, 0), goal: (0, 0) };
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            map.walls[at((x, y))] = c == '#';
            match c {
                'S' => map.start = (x, y),
                'G' => map.goal = (x, y),
                _ => {}
            }
        }
    }
    map
}

/// Steps from the start to every square, by a method that shares nothing with
/// the search: each round, a square is one step further than its nearest
/// neighbour, until nothing changes.
fn distances(map: &Map) -> Vec<usize> {
    const FAR: usize = usize::MAX - 1;
    let mut steps = vec![FAR; NX * NY];
    steps[at(map.start)] = 0;
    loop {
        let mut changed = false;
        for y in 0..NY {
            for x in 0..NX {
                if map.walls[at((x, y))] {
                    continue;
                }
                let mut best = steps[at((x, y))];
                for (nx, ny) in [(x + 1, y), (x, y + 1), (x.max(1) - 1, y), (x, y.max(1) - 1)] {
                    if nx < NX && ny < NY && !map.walls[at((nx, ny))] {
                        best = best.min(steps[at((nx, ny))] + 1);
                    }
                }
                changed |= best < steps[at((x, y))];
                steps[at((x, y))] = best.min(FAR);
            }
        }
        if !changed {
            return steps;
        }
    }
}

/// The way from goal to start is unbroken and avoids walls. Returns its steps.
fn valid(map: &Map, way: &[Square]) -> Result<usize, String> {
    ensure(way.first() == Some(&map.goal) && way.last() == Some(&map.start), || format!("wrong ends: {way:?}"))?;
    for (i, &a) in way.iter().enumerate() {
        ensure(!map.walls[at(a)], || format!("the way goes through the wall at {a:?}"))?;
        ensure(!way[..i].contains(&a), || format!("the way crosses itself at {a:?}"))?;
        let next = way.get(i + 1).copied().unwrap_or((a.0 + 1, a.1));
        ensure(a.0.abs_diff(next.0) + a.1.abs_diff(next.1) == 1, || format!("a jump from {a:?} to {next:?}"))?;
    }
    Ok(way.len() - 1)
}

fn by_hand() -> CheckResult {
    // Down the left, along the bottom and up: 3 + 4 + 3. Over the top is 12.
    let map = drawn(&["......", ".####.", ".####.", "S#.#G.", ".#.#.#", ".#.#.#", "....."]);
    let way = solve(&map, 1.0).ok_or("no way found")?;
    let steps = valid(&map, &way)?;
    ensure(steps == 10, || format!("{steps} steps"))
}

fn shortest() -> CheckResult {
    for name in SCENES {
        for seed in 0..20 {
            for pull in [0.0, 0.5, 1.0] {
                let mut w = world(name, pull, seed);
                find(&mut w);
                let steps = valid(&w.map, &w.search.way_back(&w.map))?;
                let want = distances(&w.map)[at(w.map.goal)];
                ensure(steps == want, || format!("{name}, seed {seed}, pull {pull}: {steps} steps, not {want}"))?;
            }
        }
    }
    Ok(())
}

fn rushing() -> CheckResult {
    for name in SCENES {
        let mut longer = 0;
        for seed in 0..20 {
            for pull in [1.5, 5.0] {
                let mut w = world(name, pull, seed);
                find(&mut w);
                let steps = valid(&w.map, &w.search.way_back(&w.map))?;
                let best = distances(&w.map)[at(w.map.goal)];
                ensure(steps as f64 <= pull * best as f64, || {
                    format!("{name}, seed {seed}, pull {pull}: {steps} steps, the shortest is {best}")
                })?;
                longer += usize::from(steps > best);
            }
        }
        // Round the trap even a rush takes the shortest way.
        ensure(longer > 0 || name == "trap", || format!("{name}: rushing never cost a step"))?;
    }
    Ok(())
}

fn again() -> CheckResult {
    for name in ["rocks", "maze"] {
        let mut repeats = 0;
        for seed in 0..20 {
            for pull in [0.0, 0.5, 1.0, 3.0] {
                let mut w = world(name, pull, seed);
                let mut ticks = 0;
                while !w.search.found() && ticks < 10 * NX * NY {
                    w.step(META.dt);
                    ticks += 1;
                }
                let squares = (0..NX * NY).filter(|i| w.search.is_searched((i % NX, i / NX))).count();
                let what = format!("{name}, seed {seed}, pull {pull}: {ticks} ticks, {squares} squares");
                ensure(pull > 1.0 || ticks == squares, || format!("{what}: one was searched again"))?;
                // The HUD counts the work, so a repeat counts too.
                ensure(w.metrics()[0].value == ticks as f64, || format!("{what}: the HUD differs"))?;
                repeats += ticks - squares;
            }
        }
        ensure(repeats > 0, || format!("{name}: nothing was ever searched again"))?;
    }
    Ok(())
}

fn evenly() -> CheckResult {
    for name in SCENES {
        let mut w = world(name, 0.0, 3);
        let steps = distances(&w.map);
        let mut last = 0;
        while let Some(next) = w.search.most_promising().filter(|_| !w.search.found()) {
            w.step(META.dt);
            let now = steps[at(next)];
            ensure(w.search.is_searched(next) && now >= last, || format!("{name}: {now} steps after {last}"))?;
            last = now;
        }
        for (i, &d) in steps.iter().enumerate() {
            let square = (i % NX, i / NX);
            ensure(d >= last || w.search.is_searched(square), || format!("{name}: {square:?} was left out"))?;
        }
    }
    Ok(())
}

fn open_field() -> CheckResult {
    let map = Map { walls: vec![false; NX * NY], start: (2, 3), goal: (NX - 3, NY - 5) };
    let mut search = Search::new(&map, 1.0);
    while !search.waiting().is_empty() && !search.found() {
        search.look_at_next(&map);
    }
    let (searched, squares) = (search.turns(), search.way_back(&map).len());
    ensure(searched == squares && squares == 42, || format!("searched {searched} squares for a way of {squares}"))
}

fn less_work() -> CheckResult {
    for name in SCENES {
        for seed in 0..20 {
            let [even, a_star] = [0.0, 1.0].map(|pull| {
                let mut w = world(name, pull, seed);
                find(&mut w);
                w.search.turns()
            });
            ensure(a_star < even, || format!("{name}, seed {seed}: A* searched {a_star}, pull 0 {even}"))?;
        }
    }
    Ok(())
}

fn no_way() -> CheckResult {
    let map = drawn(&["S..#G", "...#.", "...#."]);
    for pull in [0.0, 1.0, 5.0] {
        ensure(solve(&map, pull).is_none(), || format!("pull {pull} found a way through a wall"))?;
    }
    // It gives up only after trying every square it can reach; further turns
    // change nothing.
    let mut search = Search::new(&map, 1.0);
    for _ in 0..20 {
        search.look_at_next(&map);
    }
    ensure(search.turns() == 9 && search.waiting().is_empty(), || format!("searched {} of 9 squares", search.turns()))
}

fn maps() -> CheckResult {
    for name in SCENES {
        let mut others = 0;
        let first = Map::new(world(name, 1.0, 0).params.choice("scene"), 0);
        for seed in 0..200 {
            let map = world(name, 1.0, seed).map;
            ensure(!map.walls[at(map.start)] && !map.walls[at(map.goal)], || format!("{name}: a wall on an end"))?;
            ensure(solve(&map, 1.0).is_some(), || format!("{name}, seed {seed}: no way"))?;
            others += usize::from(map != first);
        }
        ensure(others > 190, || format!("{name}: only {others} of 200 seeds differ from the first"))?;
    }
    // In a maze every room can be reached.
    let map = world("maze", 1.0, 1).map;
    let steps = distances(&map);
    for y in (1..NY).step_by(2) {
        for x in (1..NX).step_by(2) {
            ensure(steps[at((x, y))] < NX * NY, || format!("room {x}, {y} is closed"))?;
        }
    }
    Ok(())
}

fn over_time() -> CheckResult {
    let mut w = world("rocks", 1.0, 7);
    let begin = w.state();
    let mut searched = 0;
    while !w.search.found() {
        ensure(w.search.turns() == searched, || format!("tick {searched}: not one square a tick"))?;
        ensure(w.traced().is_empty(), || "a way is drawn before the goal is found".into())?;
        w.step(META.dt);
        searched += 1;
        ensure(searched <= NX * NY, || "the goal is never found".into())?;
    }
    let way = w.search.way_back(&w.map);
    for drawn in 0..=way.len() {
        ensure(w.traced() == way[..drawn], || format!("{drawn} ticks on: {:?}", w.traced()))?;
        w.step(META.dt);
    }
    // One of those steps already rested.
    for _ in 1..REST {
        ensure(w.traced() == way, || "the way went away too soon".into())?;
        w.step(META.dt);
    }
    ensure(w.traced() == way && w.state() != begin, || "it did not rest for long enough".into())?;
    w.step(META.dt);
    ensure(w.state() == begin, || "it did not start again on the same map".into())
}

fn live_changes() -> CheckResult {
    let mut w = world("rocks", 1.0, 5);
    let map = w.map.clone();
    find(&mut w);
    w.set_param("pull", ParamValue::Float(0.0)).map_err(|e| format!("{e:?}"))?;
    ensure(w.map == map && w.state() == world("rocks", 0.0, 5).state(), || "a new pull did not start over".into())?;
    find(&mut w);
    ensure(w.search.turns() > 100, || "the new pull is not used".into())?;
    w.set_param("scene", scene("maze")).map_err(|e| format!("{e:?}"))?;
    ensure(w.map != map && w.state() == world("maze", 0.0, 5).state(), || "a new scene did not start over".into())
}

fn hud() -> CheckResult {
    let mut w = world("trap", 5.0, 0);
    let shown = |w: &AStar| w.metrics().iter().map(|m| (m.name, m.value, m.unit)).collect::<Vec<_>>();
    let best = distances(&w.map)[at(w.map.goal)] as f64;
    let want = [("searched", 0.0, "squares"), ("way found", 0.0, "steps"), ("shortest", best, "steps")];
    ensure(shown(&w) == want, || format!("at the start {:?}", shown(&w)))?;
    find(&mut w);
    let steps = (w.search.way_back(&w.map).len() - 1) as f64;
    let searched = (0..NX * NY).filter(|i| w.search.is_searched((i % NX, i / NX))).count() as f64;
    let want = [("searched", searched, "squares"), ("way found", steps, "steps"), ("shortest", best, "steps")];
    ensure(shown(&w) == want && searched >= steps, || format!("at the end {:?}, not {want:?}", shown(&w)))
}

fn renders() -> CheckResult {
    // The last is what a phone shows: 120 x 80 dots.
    for (cols, rows, modes) in [(80, 24, &Mode::ALL[..]), (60, 20, &[Mode::Braille])] {
        for &m in modes {
            for name in SCENES {
                let (pw, ph) = pixels_per_cell(m);
                let (width, height) = (cols * pw, rows * ph);
                let w = META.world;
                let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, width, height, pixel_aspect(m, 0.5));
                let mut a = world(name, 1.0, 1);
                let shot = |a: &AStar| {
                    let mut raster = Raster::new(width, height);
                    a.draw(&mut raster, &view);
                    raster
                };
                // The pixel in the middle of a square: lit, and its colour.
                let middle = |r: &Raster, (x, y): Square| {
                    let (px, py) = view.to_px(x as f64 + 0.5, (NY - 1 - y) as f64 + 0.5);
                    let (px, py) = (px as usize, py as usize);
                    (r.get(px, py) >= 0.5).then(|| r.color_at(px, py)).flatten()
                };
                for _ in 0..40 {
                    a.step(META.dt);
                }
                // The ends are bigger than a square and may cover those next to them.
                let ends = [(a.map.start, START), (a.map.goal, GOAL)];
                let clear = |s: Square| ends.iter().all(|(e, _)| s.0.abs_diff(e.0) > 1 || s.1.abs_diff(e.1) > 1);
                let r = shot(&a);
                for i in 0..NX * NY {
                    let square = (i % NX, i / NX);
                    let want = if a.map.walls[i] {
                        Some(WALL)
                    } else if a.search.waiting().contains(&square) {
                        Some(WAITING)
                    } else {
                        a.search.is_searched(square).then_some(SEARCHED)
                    };
                    ensure(!clear(square) || middle(&r, square) == want, || {
                        format!(
                            "{name}, {}, {cols}x{rows}: {square:?} is {:?}, not {want:?}",
                            m.name(),
                            middle(&r, square)
                        )
                    })?;
                }
                find(&mut a);
                for _ in 0..REST {
                    a.step(META.dt);
                }
                let r = shot(&a);
                ensure(ends.iter().all(|&(s, c)| middle(&r, s) == Some(c)), || format!("{name}: an end is hidden"))?;
                if m == Mode::Ramp {
                    ramp_letters(&a, &r, &view)?;
                }
                for square in a.traced() {
                    ensure(!clear(square) || middle(&r, square) == Some(WAY), || {
                        format!("{name}, {}, {cols}x{rows}: no way at {square:?}", m.name())
                    })?;
                }
            }
        }
    }
    Ok(())
}

/// Without colours or dots, each kind of square still has its own character.
fn ramp_letters(a: &AStar, r: &Raster, view: &View) -> CheckResult {
    let mut grid = CellGrid::new(r.width(), r.height());
    encode(r, Mode::Ramp, 0.5, &mut grid);
    let way = a.traced();
    for i in 0..NX * NY {
        let square = (i % NX, i / NX);
        if [a.map.start, a.map.goal].iter().any(|e| square.0.abs_diff(e.0) < 2 && square.1.abs_diff(e.1) < 2) {
            continue;
        }
        let want = match () {
            _ if a.map.walls[i] => '#',
            _ if way.contains(&square) => '@',
            _ if a.search.waiting().contains(&square) => '*',
            _ if a.search.is_searched(square) => '+',
            _ => ' ',
        };
        let (x, y) = view.to_px(square.0 as f64 + 0.5, (NY - 1 - square.1) as f64 + 0.5);
        let shown = grid.get(x as usize, y as usize).ch;
        ensure(shown == want, || format!("{square:?} is `{shown}`, not `{want}`"))?;
    }
    Ok(())
}
