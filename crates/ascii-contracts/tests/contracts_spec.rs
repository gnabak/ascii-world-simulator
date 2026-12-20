//! Behavioural spec for the contract attributes. Protected by `contracts.lock`.

use ascii_contracts::{ensures, requires};

#[requires(x > 0)]
#[ensures(|r: &u32| *r > x)]
fn next(x: u32) -> u32 {
    x + 1
}

#[ensures(|r: &u32| *r == 0)]
fn broken() -> u32 {
    7
}

struct Counter {
    n: u64,
}

impl Counter {
    #[requires(by > 0)]
    #[ensures(|_: &()| self.n == old(self.n) + by)]
    fn add(&mut self, by: u64) {
        self.n += by;
    }

    #[ensures(|_: &()| self.n == old(self.n) + 1)]
    fn add_wrong(&mut self) {
        self.n += 2;
    }

    #[ensures(|r: &Result<u64, String>| r.is_err() || self.n > 0)]
    fn parse_into(&mut self, s: &str) -> Result<u64, String> {
        let v: u64 = s.parse().map_err(|_| format!("bad `{s}`"))?;
        if v == 0 {
            return Err("zero".into());
        }
        self.n = v;
        Ok(v)
    }
}

#[requires(x < 10)]
fn small(x: u32) -> u32 {
    x * 2
}

/// Violates its postcondition only on the early-`return` path.
#[ensures(|r: &u32| *r > 0)]
fn early_return_violates(x: u32) -> u32 {
    if x == 0 {
        return 0;
    }
    x
}

/// Violates its postcondition only on the `?` path.
#[ensures(|r: &Result<u32, String>| r.is_ok())]
fn question_mark_violates(s: &str) -> Result<u32, String> {
    let v: u32 = s.parse().map_err(|_| "bad".to_string())?;
    Ok(v)
}

#[test]
fn requires_alone_works() {
    assert_eq!(small(3), 6);
}

#[test]
#[should_panic(expected = "contract violation: postcondition")]
fn early_return_is_checked() {
    early_return_violates(0);
}

#[test]
#[should_panic(expected = "contract violation: postcondition")]
fn question_mark_is_checked() {
    let _ = question_mark_violates("x");
}

#[test]
fn satisfied_contracts_are_silent() {
    assert_eq!(next(1), 2);
    let mut c = Counter { n: 1 };
    c.add(3);
    assert_eq!(c.n, 4);
}

#[test]
#[should_panic(expected = "contract violation: precondition `x > 0` of `next` failed")]
fn precondition_violation_names_condition_and_function() {
    next(0);
}

#[test]
#[should_panic(expected = "contract violation: postcondition")]
fn postcondition_violation_panics() {
    broken();
}

#[test]
#[should_panic(expected = "contract violation: postcondition")]
fn old_captures_the_value_on_entry() {
    Counter { n: 5 }.add_wrong();
}

#[test]
fn early_return_and_question_mark_still_check_postconditions() {
    let mut c = Counter { n: 0 };
    assert!(c.parse_into("abc").is_err());
    assert!(c.parse_into("0").is_err());
    assert_eq!(c.parse_into("9"), Ok(9));
}
