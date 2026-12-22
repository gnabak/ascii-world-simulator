//! When a pendulum run freezes, and what its trail looks like when drawn
//! (gaps left by the PR #22 and #23 reviews). Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::pendulum::physics::{Integrator, State, System};
use ascii_experiments::pendulum::{BOB1, BOB2, META, PARAMS, Pendulum, ROD, trail_color};
use ascii_render::{Raster, Rgb, View};

fn pendulum(params: &[(&str, ParamValue)]) -> Pendulum {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).unwrap();
    }
    Pendulum::new(&p)
}

fn bits(s: State) -> [u64; 4] {
    [s.theta1, s.theta2, s.p1, s.p2].map(f64::to_bits)
}

/// One run followed by hand, with the freeze rule written out: a run stops
/// for good before a state that is not finite or whose energy is over 1000
/// times the larger of its start energy and the energy of both rods pointing
/// straight up.
struct ByHand {
    how: Integrator,
    s: State,
    limit: f64,
    /// The highest energy it kept under this limit, as a part of it.
    kept: f64,
    /// The energy it froze at, and the limit then.
    froze_at: Option<(f64, f64)>,
}

impl ByHand {
    fn new(sys: &System, how: Integrator, s: State) -> ByHand {
        let scale = 2.0 * sys.g * ((sys.m1 + sys.m2) * sys.l1 + sys.m2 * sys.l2);
        ByHand { how, s, limit: 1000.0 * scale.max(sys.energy(&s).abs()), kept: 0.0, froze_at: None }
    }

    fn step(&mut self, sys: &System, dt: f64, substeps: usize) {
        for _ in 0..substeps {
            if self.froze_at.is_some() {
                return;
            }
            let next = self.how.step(sys, &self.s, dt / substeps as f64);
            let energy = sys.energy(&next).abs();
            if next.is_finite() && energy <= self.limit {
                self.s = next;
                self.kept = self.kept.max(energy / self.limit);
            } else {
                self.froze_at = Some((energy, self.limit));
            }
        }
    }
}

/// Freezing follows that rule step for step, alone and on either side of the
/// comparison, before and after a live change. The cases include runs that
/// freeze on energy while still finite, close to the limit, and with gravity
/// off, where the limit rests on the energy each side has left.
#[test]
fn a_run_freezes_at_1000_times_its_energy() {
    let (f, choice) = (ParamValue::Float, ParamValue::Choice);
    let (rk4, euler) = (Integrator::Rk4, Integrator::Euler);
    let sides = [(0, 4, [rk4, euler]), (3, 1, [euler, rk4])];
    let (mut just_kept, mut just_froze, mut between) = ([0; 2], [0; 2], 0);
    for (method, versus, hows) in sides {
        for start in (20..=170).step_by(2) {
            for g_off_after in [usize::MAX, 5, 7, 8, 10, 17, 30, 50] {
                let angles = [("a1", f(start as f64)), ("a2", f(start as f64))];
                let mut e = pendulum(&[angles[0], angles[1], ("method", choice(method)), ("versus", choice(versus))]);
                // Each side's integrator on its own, with the comparison off.
                let mut alone = [method, versus - 1]
                    .map(|m| pendulum(&[angles[0], angles[1], ("method", choice(m)), ("ghosts", ParamValue::Int(0))]));
                let first = e.main();
                let mut by_hand = hows.map(|how| ByHand::new(&e.system(), how, first));
                for step in 0..400 {
                    if step == g_off_after {
                        for e in alone.iter_mut().chain([&mut e]) {
                            e.set_param("g", f(0.0)).unwrap();
                        }
                        let now: Vec<_> = e.runs().collect();
                        for (h, s) in by_hand.iter_mut().zip(now) {
                            // A frozen run stays frozen, with a new limit.
                            *h = ByHand { froze_at: h.froze_at, ..ByHand::new(&e.system(), h.how, s) };
                        }
                    }
                    e.step(0.3);
                    let (sys, n) = (e.system(), e.substeps());
                    by_hand.iter_mut().for_each(|h| h.step(&sys, 0.3, n));
                    let got: Vec<_> = e.runs().map(bits).collect();
                    let what = format!("{hows:?} from {start}°, g off after {g_off_after}, step {step}");
                    assert_eq!(got, by_hand.each_ref().map(|h| bits(h.s)), "{what}");
                    assert_eq!(e.diverged(), by_hand.iter().filter(|h| h.froze_at.is_some()).count(), "{what}");
                    for (a, h) in alone.iter_mut().zip(&by_hand) {
                        a.step(0.3);
                        let got = (bits(a.main()), a.diverged());
                        assert_eq!(got, (bits(h.s), usize::from(h.froze_at.is_some())), "alone, {what}");
                    }
                }
                let off = usize::from(g_off_after != usize::MAX);
                for (h, other) in [(0, 1), (1, 0)].map(|(a, b)| (&by_hand[a], &by_hand[b])) {
                    just_kept[off] += usize::from(h.kept > 0.9);
                    // Only runs that froze under the limits still in force.
                    if let Some((energy, limit)) = h.froze_at.filter(|(_, limit)| *limit == h.limit) {
                        just_froze[off] += usize::from(energy < 1.1 * limit);
                        between += usize::from(energy > limit && energy <= other.limit);
                    }
                }
            }
        }
    }
    // The cases pin the limit to within a tenth from below and above, with
    // gravity on and after it goes off, and some runs freeze at an energy the
    // other side's limit would have allowed.
    assert!(just_kept.iter().chain(&just_froze).all(|n| *n > 0), "kept {just_kept:?}, froze {just_froze:?}");
    assert!(between > 0, "no case tells the two sides' limits apart");
}

/// The drawn trail takes its colour from `trail_color` by age, oldest to
/// newest: the pixel at each trail point not covered by a rod or bob has,
/// within two levels per channel, the colour of a point that lies within 1.5
/// pixels of it.
#[test]
fn the_drawn_trail_fades_with_age() {
    let mut e = pendulum(&[]);
    let mut points = Vec::new();
    for _ in 0..240 {
        e.step(META.dt);
        points.push(e.system().positions(&e.main()).1);
    }
    let (w, k) = (META.world, 1.0 / (e.system().l1 + e.system().l2));
    let mut r = Raster::new(400, 400);
    let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 400, 400, 1.0);
    e.draw(&mut r, &view);
    let n = points.len();
    let px: Vec<_> = points.iter().map(|p| view.to_px(p.0 * k, p.1 * k)).collect();
    let color = |i: usize| trail_color((i + 1) as f32 / n as f32);
    let close = |a: Rgb, b: Rgb| [(a.r, b.r), (a.g, b.g), (a.b, b.b)].iter().all(|(x, y)| x.abs_diff(*y) <= 2);
    let mut seen = Vec::new();
    for (i, &(x, y)) in px.iter().enumerate() {
        let c = r.color_at(x as usize, y as usize).unwrap_or_else(|| panic!("nothing drawn at point {i}"));
        // Rods and bobs cover part of the trail.
        if [ROD, BOB1, BOB2].contains(&c) {
            continue;
        }
        let here = |j: &usize| (px[*j].0 - x).hypot(px[*j].1 - y) <= 1.5;
        assert!(
            (0..n).filter(here).any(|j| close(color(j), c)),
            "point {i} of {n} has {c:?}, its age's is {:?}",
            color(i)
        );
        seen.push(i);
    }
    assert!(seen.len() > 200 && seen[0] < 10, "only {} trail points seen, from {}", seen.len(), seen[0]);
}
