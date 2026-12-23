//! The five algorithms, each written the way a textbook would.
//!
//! They sort at once, and note every step on the way. The experiment then
//! plays those steps back, one per tick.

use super::params::{BUBBLE, HEAP, INSERTION, MERGE};
use ascii_contracts::ensures;

/// One thing an algorithm does. Places count from 0 on the left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Look which of the bars in two places is lower.
    Compare(usize, usize),
    /// Let the bars in two places change places.
    Swap(usize, usize),
    /// Put a bar of this height in a place, over the one that was there. Only
    /// merge sort does this; the others just swap.
    Write(usize, usize),
}

/// Do one step to the bars.
pub fn apply(bars: &mut [usize], step: Step) {
    match step {
        Step::Compare(..) => {}
        Step::Swap(a, b) => bars.swap(a, b),
        Step::Write(place, height) => bars[place] = height,
    }
}

/// Every step that `algorithm`, a value of the `sort` parameter, takes to
/// sort the bars.
#[ensures(|steps: &Vec<Step>| {
    let (mut after, mut sorted) = (bars.to_vec(), bars.to_vec());
    steps.iter().for_each(|&step| apply(&mut after, step));
    sorted.sort_unstable();
    after == sorted
})]
pub fn steps(algorithm: usize, bars: &[usize]) -> Vec<Step> {
    let mut list = List { bars: bars.to_vec(), steps: Vec::new() };
    let all = bars.len();
    match algorithm {
        BUBBLE => bubble(&mut list),
        INSERTION => insertion(&mut list),
        MERGE => merge(&mut list, 0, all),
        HEAP => heap(&mut list),
        _ => quick(&mut list, 0, all),
    }
    list.steps
}

/// The bars, and what was done to them.
struct List {
    bars: Vec<usize>,
    steps: Vec<Step>,
}

impl List {
    fn note(&mut self, step: Step) {
        apply(&mut self.bars, step);
        self.steps.push(step);
    }

    /// Is the bar in place `a` lower than the one in place `b`?
    fn is_lower(&mut self, a: usize, b: usize) -> bool {
        self.note(Step::Compare(a, b));
        self.bars[a] < self.bars[b]
    }

    /// Swapping a bar with itself is no step.
    fn swap(&mut self, a: usize, b: usize) {
        if a != b {
            self.note(Step::Swap(a, b));
        }
    }
}

/// Bubble sort: go along the bars and swap every two neighbours that are the
/// wrong way round. That carries the highest bar to the end, so the next round
/// can stop one place sooner. A round without a swap means all is in order.
fn bubble(list: &mut List) {
    for end in (1..list.bars.len()).rev() {
        let mut swapped = false;
        for place in 0..end {
            if list.is_lower(place + 1, place) {
                list.swap(place + 1, place);
                swapped = true;
            }
        }
        if !swapped {
            return;
        }
    }
}

/// Insertion sort: take the bars one by one, as you would pick up cards, and
/// move each to the left until the bar before it is not higher.
fn insertion(list: &mut List) {
    for next in 1..list.bars.len() {
        let mut place = next;
        while place > 0 && list.is_lower(place, place - 1) {
            list.swap(place, place - 1);
            place -= 1;
        }
    }
}

/// Merge sort, for the places from `from` up to but not including `to`: sort
/// each half in the same way, then merge the two. The lowest bar left is
/// always at the front of one of the halves, so one comparison finds it.
/// The merged bars need a list of their own before they are written back.
fn merge(list: &mut List, from: usize, to: usize) {
    if to - from < 2 {
        return;
    }
    let middle = (from + to) / 2;
    merge(list, from, middle);
    merge(list, middle, to);

    let (mut left, mut right) = (from, middle);
    let mut merged = Vec::new();
    while left < middle && right < to {
        if list.is_lower(right, left) {
            merged.push(list.bars[right]);
            right += 1;
        } else {
            merged.push(list.bars[left]);
            left += 1;
        }
    }
    // One half is used up, and the rest of the other is in order already.
    merged.extend(&list.bars[left..middle]);
    merged.extend(&list.bars[right..to]);
    for (place, height) in (from..).zip(merged) {
        list.note(Step::Write(place, height));
    }
}

/// Quick sort, for the places from `from` up to but not including `to`: take
/// the last bar as the pivot, bring all lower bars to the front, and put the
/// pivot right after them. There it stays; sort both sides in the same way.
/// It is quick when the pivot lands near the middle. When the bars are
/// already in order it lands at an end every time, and that is slow.
fn quick(list: &mut List, from: usize, to: usize) {
    if to - from < 2 {
        return;
    }
    let pivot = to - 1;
    // Where the next lower bar goes.
    let mut border = from;
    for place in from..pivot {
        if list.is_lower(place, pivot) {
            list.swap(place, border);
            border += 1;
        }
    }
    list.swap(pivot, border);
    quick(list, from, border);
    quick(list, border + 1, to);
}

/// Heap sort: see the bars as a tree, in which the bar in place `p` stands
/// above those in places `2p + 1` and `2p + 2`. In a heap no bar is higher
/// than the one above it, so the highest is at the top, in place 0. Swap it
/// to the end, mend the heap that is left, and repeat.
fn heap(list: &mut List) {
    let all = list.bars.len();
    // From the bottom up; the second half has nothing below it.
    for top in (0..all / 2).rev() {
        sink(list, top, all);
    }
    for end in (1..all).rev() {
        list.swap(0, end);
        sink(list, 0, end);
    }
}

/// Move the bar at `top` down the heap, each time swapping it with the higher
/// of the two below, until neither is higher. The heap ends before `end`.
fn sink(list: &mut List, mut top: usize, end: usize) {
    while 2 * top + 1 < end {
        let mut below = 2 * top + 1;
        if below + 1 < end && list.is_lower(below, below + 1) {
            below += 1;
        }
        if !list.is_lower(top, below) {
            return;
        }
        list.swap(top, below);
        top = below;
    }
}
