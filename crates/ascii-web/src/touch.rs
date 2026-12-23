//! Tells a drag or tap on a slider from a page scroll that starts on one.
//! Setting a parameter can restart the simulation, so a touch counts only once
//! it has moved mostly sideways, or ends as a tap.

/// How far, in CSS pixels, a finger moves before the direction counts.
const SLACK: f64 = 8.0;

/// What to do with the slider's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Not decided, or not this touch: change nothing.
    Wait,
    /// Use the value the slider now shows.
    Apply,
    /// Put the slider back to this value.
    Undo(f64),
}

/// A touch on a slider that is not decided yet.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Touch {
    id: i32,
    x: f64,
    y: f64,
    value: f64,
}

/// The undecided touch on one slider, if any. A second finger is ignored.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gesture(Option<Touch>);

impl Gesture {
    pub fn undecided(&self) -> bool {
        self.0.is_some()
    }

    /// A finger lands at (x, y) while the slider shows `value`.
    pub fn down(&mut self, id: i32, x: f64, y: f64, value: f64) {
        self.0.get_or_insert(Touch { id, x, y, value });
    }

    pub fn moved(&mut self, id: i32, x: f64, y: f64) -> Verdict {
        match self.0 {
            Some(t) if t.id == id && (x - t.x).abs() > SLACK && (x - t.x).abs() > (y - t.y).abs() => {
                self.0 = None;
                Verdict::Apply
            }
            _ => Verdict::Wait,
        }
    }

    /// The finger lifts: a tap, unless it had moved up or down.
    pub fn up(&mut self, id: i32, y: f64) -> Verdict {
        self.end(id, |t| if (y - t.y).abs() > SLACK { Verdict::Undo(t.value) } else { Verdict::Apply })
    }

    /// The browser takes the touch over to scroll the page.
    pub fn cancel(&mut self, id: i32) -> Verdict {
        self.end(id, |t| Verdict::Undo(t.value))
    }

    fn end(&mut self, id: i32, verdict: impl Fn(Touch) -> Verdict) -> Verdict {
        match self.0 {
            Some(t) if t.id == id => {
                self.0 = None;
                verdict(t)
            }
            _ => Verdict::Wait,
        }
    }
}
