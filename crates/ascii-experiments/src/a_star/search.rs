//! The A* algorithm (Hart, Nilsson and Raphael, 1968).
//!
//! The search keeps a list of squares that wait to be searched, at first only
//! the start. Again and again it takes the most promising one and notes, for
//! each neighbour, how many steps lead there and from which square. Once it
//! takes the goal, those notes lead back to the start: that is the way.
//!
//! What "most promising" means is the whole trick; see [`Search::promise`].

use super::map::{Map, NX, NY, Square, at};
use ascii_contracts::ensures;

/// What is known about a square that the search has reached.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Note {
    /// Steps from the start, by the best way so far.
    steps: usize,
    /// The square before it on that way. For the start, itself.
    from: Square,
}

pub struct Search {
    goal: Square,
    /// How strongly the goal pulls.
    pull: f64,
    /// One per square; `None` where the search has not been.
    notes: Vec<Option<Note>>,
    /// Reached, and still to be searched, or searched again.
    waiting: Vec<Square>,
    /// One per square.
    searched: Vec<bool>,
    /// Squares searched so far. One that was searched twice counts twice.
    turns: usize,
}

/// The guess at how far it is: the steps there would be if there were no
/// walls. It is never too high, which is why A* finds the shortest way.
pub fn guess(from: Square, to: Square) -> usize {
    from.0.abs_diff(to.0) + from.1.abs_diff(to.1)
}

impl Search {
    pub fn new(map: &Map, pull: f64) -> Search {
        let mut notes = vec![None; NX * NY];
        notes[at(map.start)] = Some(Note { steps: 0, from: map.start });
        Search { goal: map.goal, pull, notes, waiting: vec![map.start], searched: vec![false; NX * NY], turns: 0 }
    }

    /// The lower, the sooner a square is searched: the steps taken to it, plus
    /// the guess at the steps still to go, times the pull.
    /// * Pull 0 ignores the goal and searches evenly all round. That is
    ///   Dijkstra's algorithm.
    /// * Pull 1 is A*: the length of the whole way through this square, if no
    ///   wall is in the way.
    /// * A bigger pull rushes at the goal. It often searches less, but the way
    ///   can be up to `pull` times as long as the shortest.
    fn promise(&self, square: Square) -> f64 {
        self.steps(square).unwrap_or(0) as f64 + self.pull * guess(square, self.goal) as f64
    }

    /// The waiting square to search next. Of equally promising ones it is the
    /// one nearest to the goal.
    pub fn most_promising(&self) -> Option<Square> {
        let nearness = |s: Square| guess(s, self.goal);
        let order = |a: &Square, b: &Square| {
            self.promise(*a).total_cmp(&self.promise(*b)).then(nearness(*a).cmp(&nearness(*b)))
        };
        // This looks through the whole list, which is short here. For big maps
        // use a heap, which keeps the best one on top.
        self.waiting.iter().copied().min_by(order)
    }

    /// One turn of the algorithm: search the most promising square.
    pub fn look_at_next(&mut self, map: &Map) {
        let Some(here) = self.most_promising() else { return };
        self.waiting.retain(|&s| s != here);
        self.searched[at(here)] = true;
        self.turns += 1;
        if here == self.goal {
            return;
        }
        let steps = self.steps(here).unwrap_or(0) + 1;
        for next in map.neighbours(here) {
            // Reached before, and no shorter from here: nothing to learn.
            if self.steps(next).is_some_and(|known| known <= steps) {
                continue;
            }
            self.notes[at(next)] = Some(Note { steps, from: here });
            // A square may wait again after it was searched, if a shorter way
            // to it turns up. That happens only when the pull is above 1.
            if !self.waiting.contains(&next) {
                self.waiting.push(next);
            }
        }
    }

    /// The way from the goal back to the start, or nothing before it is found.
    #[ensures(|way: &Vec<Square>| way.is_empty() != self.found())]
    #[ensures(|way: &Vec<Square>| way.is_empty() || (way[0] == map.goal && way[way.len() - 1] == map.start))]
    #[ensures(|way: &Vec<Square>| way.windows(2).all(|w| guess(w[0], w[1]) == 1 && !map.is_wall(w[1])))]
    pub fn way_back(&self, map: &Map) -> Vec<Square> {
        let mut way = Vec::new();
        if self.found() {
            let mut here = map.goal;
            way.push(here);
            while let Some(note) = self.notes[at(here)].filter(|_| here != map.start) {
                here = note.from;
                way.push(here);
            }
        }
        way
    }

    pub fn found(&self) -> bool {
        self.is_searched(self.goal)
    }

    pub fn waiting(&self) -> &[Square] {
        &self.waiting
    }

    pub fn is_searched(&self, square: Square) -> bool {
        self.searched[at(square)]
    }

    /// How much work the search was: see the field.
    pub fn turns(&self) -> usize {
        self.turns
    }

    /// Steps from the start to a square, by the best way so far.
    pub fn steps(&self, square: Square) -> Option<usize> {
        self.notes[at(square)].map(|note| note.steps)
    }

    /// Everything the search knows, as numbers; -1 where it has not been.
    pub fn state(&self) -> Vec<f64> {
        let note = |n: &Option<Note>| n.map_or([-1.0; 2], |n| [n.steps as f64, at(n.from) as f64]);
        let mut state: Vec<f64> = self.notes.iter().flat_map(note).collect();
        state.extend(self.searched.iter().map(|&s| f64::from(u8::from(s))));
        state.push(self.turns as f64);
        state.extend(self.waiting.iter().map(|&s| at(s) as f64));
        state
    }
}

/// Search to the end: the way from the goal back to the start, if there is one.
pub fn solve(map: &Map, pull: f64) -> Option<Vec<Square>> {
    let mut search = Search::new(map, pull);
    while !search.found() && !search.waiting.is_empty() {
        search.look_at_next(map);
    }
    search.found().then(|| search.way_back(map))
}
