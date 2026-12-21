# Pendulum follow-ups: details test file, physics guard and docs (PR #15)

Branch: pr/15-pendulum-followups · Rounds: 3
Reviewed-SHA: f478d05631cf685cb8522843ac5f03aa09207ecd

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `tests/pendulum_details.rs:128`: the live-change test's "every run" relies on the `ghosts` default being 2 (`pendulum/mod.rs:111`, not locked). Passing `("ghosts", ParamValue::Int(2))` explicitly would pin it.

### Verified
- Toggling stays sound: every `set_param` in the 300-tick loop is a real change (g 9.81↔3.0, d 0↔0.2, method rk4↔symplectic-euler), and before/after are read around a single call.
- Not platform or libm dependent: on the g, d and method path `set_param` does no arithmetic on angles or momenta, and both sides are read in the same process.
- "Recompute the main run only" mutants mismatch at 192 (g), 177 (d) and 159 (method) of 300 ticks, each from tick 0. Trail-clear mutants on g, m1, m2, d and method are all caught.
- Lock diff against main is one added line, the `pendulum_details.rs` hash. `lock --check` is current; `lock-guard origin/main` reports no existing contract or protected file changed.
- `cargo xtask verify`, `pendulum_details` (7/7), `ascii-cli check` and `cargo fmt --check` pass. CI run 50826100296: verify, lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 3)

### Reviewer findings
- `tests:128` "every run" depends on the ghosts default: kept as non-blocking. The risk is smaller than stated: the locked `pendulum/checks.rs:201` already fails if ghosts are off by default, and the golden frames would change too.

### Missed by the reviewer
- The PR body said "ghost bobs are drawn", but the test only checks that each ghost colour appears, and the ghost rods use it too. The test's name and doc are accurate, so only the body was too strong. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- Round 1: dropped the new `normal_modes` postcondition, which tiny-but-valid masses or gravity and overflow or underflow scales break; the stable root formula fixes tiny masses but breaks tiny g. A test over the slider ranges pins the property instead. Extended the bit-exact live-change test to damping and the integrator, added m1 to the trail test, `boxed()` reuses `new()`, and the body notes the symplectic Euler guard is untested.
- Round 2: the live-change test now checks after each of 300 ticks while toggling the value, since at one state a recomputation round-trips to the same bits; the trail-kept loop covers damping and the integrator; the normal-modes test doc says g from 0.01.
- Round 3: no changes requested. The body now says "ghosts are drawn" rather than "ghost bobs".

Final verdict: MERGE
