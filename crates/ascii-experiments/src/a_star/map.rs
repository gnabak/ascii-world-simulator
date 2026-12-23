//! The maps: which squares are walls, and where the way starts and ends.

use super::params::{MAZE, TRAP};
use super::search::solve;
use ascii_core::Pcg32;

/// Squares across and down. Both are odd, so that a maze has a wall on every
/// side, and few enough that a square is 3 dots or more on a phone.
pub const NX: usize = 33;
pub const NY: usize = 21;

/// Column and row; (0, 0) is the top left.
pub type Square = (usize, usize);

/// Chance that a square is a rock in the `rocks` scene.
const ROCK: f64 = 0.3;
/// Walls knocked out of the maze, so that more than one way leads to the goal.
const SHORTCUTS: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    /// One per square, row by row: see [`at`].
    pub walls: Vec<bool>,
    pub start: Square,
    pub goal: Square,
}

/// Where a square is kept in a list of all squares.
pub fn at((x, y): Square) -> usize {
    y * NX + x
}

impl Map {
    /// The map of a scene. The seed alone decides its details.
    pub fn new(scene: usize, seed: u64) -> Map {
        let mut rng = Pcg32::new(seed);
        match scene {
            TRAP => trap(&mut rng),
            MAZE => maze(&mut rng),
            _ => rocks(&mut rng),
        }
    }

    pub fn is_wall(&self, square: Square) -> bool {
        self.walls[at(square)]
    }

    /// The squares one step away (up, down, left or right) that are not walls.
    pub fn neighbours(&self, (x, y): Square) -> impl Iterator<Item = Square> {
        // Left of column 0 wraps round to a huge number, which is not on the map.
        [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]
            .into_iter()
            .filter(|&(x, y)| x < NX && y < NY && !self.is_wall((x, y)))
    }
}

/// A whole number from `low` up to and including `high`.
fn between(rng: &mut Pcg32, low: usize, high: usize) -> usize {
    low + (rng.next_f64() * (high - low + 1) as f64) as usize
}

/// Rocks lie anywhere. Now and then they close every way to the goal; then
/// they are thrown again.
fn rocks(rng: &mut Pcg32) -> Map {
    let (start, goal) = ((1, NY / 2), (NX - 2, NY / 2));
    loop {
        let mut walls: Vec<bool> = (0..NX * NY).map(|_| rng.next_f64() < ROCK).collect();
        walls[at(start)] = false;
        walls[at(goal)] = false;
        let map = Map { walls, start, goal };
        if solve(&map, 1.0).is_some() {
            return map;
        }
    }
}

/// A cup between start and goal, open towards the start: the straight way
/// leads into a dead end.
fn trap(rng: &mut Pcg32) -> Map {
    let (mouth, back) = (between(rng, 8, 14), between(rng, 20, 26));
    let (top, bottom) = (between(rng, 2, 6), between(rng, 14, 18));
    let mut walls = vec![false; NX * NY];
    for x in mouth..=back {
        walls[at((x, top))] = true;
        walls[at((x, bottom))] = true;
    }
    for y in top..=bottom {
        walls[at((back, y))] = true;
    }
    Map { walls, start: (1, NY / 2), goal: (NX - 2, NY / 2) }
}

/// Rooms are the squares with odd numbers. From the newest room that still has
/// a closed neighbour, dig through to one of those, until every room is open.
fn maze(rng: &mut Pcg32) -> Map {
    let (start, goal) = ((1, 1), (NX - 2, NY - 2));
    let mut walls = vec![true; NX * NY];
    walls[at(start)] = false;
    let mut trail = vec![start];
    while let Some(&(x, y)) = trail.last() {
        // Each closed room two squares away, and the wall in between.
        let mut closed = Vec::new();
        if x + 2 < NX {
            closed.push(((x + 2, y), (x + 1, y)));
        }
        if y + 2 < NY {
            closed.push(((x, y + 2), (x, y + 1)));
        }
        if x > 2 {
            closed.push(((x - 2, y), (x - 1, y)));
        }
        if y > 2 {
            closed.push(((x, y - 2), (x, y - 1)));
        }
        closed.retain(|&(room, _)| walls[at(room)]);
        if closed.is_empty() {
            trail.pop();
            continue;
        }
        let (room, between_them) = closed[between(rng, 0, closed.len() - 1)];
        walls[at(room)] = false;
        walls[at(between_them)] = false;
        trail.push(room);
    }
    for _ in 0..SHORTCUTS {
        // A wall between two rooms side by side; it may be open already.
        let (x, y) = (between(rng, 1, NX / 2 - 1) * 2, between(rng, 0, NY / 2 - 1) * 2 + 1);
        walls[at((x, y))] = false;
    }
    Map { walls, start, goal }
}
