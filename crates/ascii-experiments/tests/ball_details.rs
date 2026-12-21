//! Ball details not pinned by the acceptance checks (follow-ups from the
//! PR #5 review). Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::ball::{Ball, Body, HEIGHT, META, PARAMS, WIDTH};

fn ball(params: &[(&str, ParamValue)], seed: u64) -> Ball {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).unwrap();
    }
    Ball::new(&p, seed)
}

fn radius(b: &Ball) -> f64 {
    b.state()[2]
}

/// A ball touching a wall after a step never has velocity into it, at any
/// gravity, restitution, radius or seed (a reflection with the wrong sign
/// would leave it pressing into the wall).
#[test]
fn a_ball_touching_a_wall_never_moves_into_it() {
    for g in [0.0, 9.81, 30.0] {
        for e in [0.0, 0.5, 1.0] {
            for r in [0.2, 2.0] {
                for seed in 1..=3 {
                    let f = ParamValue::Float;
                    let mut b = ball(&[("g", f(g)), ("e", f(e)), ("r", f(r)), ("n", ParamValue::Int(12))], seed);
                    for tick in 1..=2400 {
                        b.step(META.dt);
                        for (i, p) in b.bodies().iter().enumerate() {
                            let into = (p.x == r && p.vx < 0.0)
                                || (p.x == WIDTH - r && p.vx > 0.0)
                                || (p.y == r && p.vy < 0.0)
                                || (p.y == HEIGHT - r && p.vy > 0.0);
                            assert!(!into, "g {g}, e {e}, r {r}, seed {seed}: ball {i} at tick {tick} {p:?}");
                        }
                    }
                }
            }
        }
    }
}

/// With restitution 0 a wall takes all the velocity into it: once a ball has
/// reached the floor it stays on it with no vertical speed, and once it has
/// reached a side wall it stays there with no horizontal speed. (A ball that
/// has not reached a side wall yet keeps sliding along the floor, and one
/// that touches the ceiling falls away from it.)
#[test]
fn with_restitution_0_a_ball_stops_for_good_at_the_floor_and_side_walls() {
    for seed in 1..=4 {
        let mut b = ball(&[("e", ParamValue::Float(0.0)), ("n", ParamValue::Int(12))], seed);
        let r = radius(&b);
        let n = b.bodies().len();
        let (mut floor, mut side) = (vec![false; n], vec![None; n]);
        for tick in 1..=24_000 {
            b.step(META.dt);
            for (i, p) in b.bodies().iter().enumerate() {
                if floor[i] {
                    assert!(p.y == r && p.vy == 0.0, "seed {seed}: ball {i} left the floor at tick {tick}: {p:?}");
                }
                if let Some(x) = side[i] {
                    assert!(p.x == x && p.vx == 0.0, "seed {seed}: ball {i} left its wall at tick {tick}: {p:?}");
                }
                floor[i] |= p.y == r;
                if p.x == r || p.x == WIDTH - r {
                    side[i] = Some(p.x);
                }
            }
        }
        assert!(floor.iter().all(|f| *f), "seed {seed}: a ball never reached the floor in 100 s");
        assert!(side.iter().any(Option::is_some), "seed {seed}: no ball reached a side wall in 100 s");
    }
}

/// A larger radius mid-run pushes every ball back inside and keeps its
/// velocity; gravity and restitution change without touching any ball.
#[test]
fn live_changes_keep_the_balls_inside_and_their_velocities() {
    let mut b = ball(&[("n", ParamValue::Int(12))], 5);
    for _ in 0..2400 {
        b.step(META.dt);
    }
    let before: Vec<Body> = b.bodies().to_vec();
    assert!(before.iter().any(|p| p.y < 2.0), "no ball near the floor to push back inside");
    b.set_param("r", ParamValue::Float(2.0)).unwrap();
    assert!(b.invariant(), "a ball is outside the box after the radius grew");
    for (p, q) in before.iter().zip(b.bodies()) {
        assert_eq!((p.vx, p.vy), (q.vx, q.vy), "velocity changed with the radius");
        assert!(q.x == p.x.clamp(2.0, WIDTH - 2.0) && q.y == p.y.clamp(2.0, HEIGHT - 2.0), "{p:?} moved to {q:?}");
    }
    let before: Vec<Body> = b.bodies().to_vec();
    b.set_param("g", ParamValue::Float(3.0)).unwrap();
    b.set_param("e", ParamValue::Float(0.4)).unwrap();
    assert_eq!(b.bodies(), &before[..], "changing g or e moved a ball");
    assert_eq!(&b.state()[..3], &[3.0, 0.4, 2.0], "g, e, r not applied");
}
