//! Acceptance checks: the spec's acceptance criteria as code. `ascii-cli check`
//! runs them; CI fails if any fails. Check files are protected by
//! `contracts.lock`.

pub type CheckResult = Result<(), String>;

pub struct Check {
    pub name: &'static str,
    pub run: fn() -> CheckResult,
}

/// `Err` with a message when `cond` is false.
pub fn ensure(cond: bool, msg: impl FnOnce() -> String) -> CheckResult {
    if cond { Ok(()) } else { Err(msg()) }
}
