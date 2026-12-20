# Core: Runner, params, integrators, PCG32 and the TLA+ model (PR #6)

Branch: pr/04-core · Rounds: 3
Reviewed-SHA: 067c2b4714b08e1c5263aee34ba529e68be0900a

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- Two cap variants still pass the model (keep the remainder at the cap; `owed > MaxTicks`). Neither invents time; they are boundary design choices.
- `>=` vs `>` at exactly 8.0 owed ticks, and the floor tolerance (1e-3 caught most runs, 1e-6 never), lack deterministic tests. Follow-up as a new test file (core_spec.rs is locked whole once merged).
- CI fetches TLC from `releases/latest` without a checksum. Follow-up: pin a version and its sha256.

### Verified
21 core tests (20 extra clean runs, no flakes). `xtask verify`, `lock --check` pass; the lock diff only adds lines. TLC: 3608 distinct states, no error. 14 planted model bugs violate `Conservation` (dropped remainder, ceil, extra tick, cap one tick early, capped extra tick, paused frame/TogglePause/SetSpeed ticking or clearing the remainder, StepOnce clearing it, Reset keeping it). The matching Rust mutants fail `runner_conforms_to_the_tla_model`.

## Critic report (round 3)

### Reviewer findings
- Cap variants, tolerance tests, TLC pinning — non-blocking. Doc line length — dropped.

### Missed by the reviewer
- `advance_caps_ticks_and_drops_backlog` catches keep-remainder-at-cap only because 10.0 is not a whole number of ticks in floating point; use 10.001 in the follow-up.
- PR body's "Verified" was stale (updated).

### Required changes for the implementer
None

## Implementer response
- Round 1: neither the model nor the test checked that simulated time is conserved; four model bugs and a 1e-3 tolerance passed → `Conservation` action property and per-frame conservation in the property test; vacuous `semi_implicit_euler` ensures removed.
- Round 2: a frame owing 7.x ticks could run 8 → "no invented ticks" for every running frame in both; paused frames, TogglePause and SetSpeed pinned as not touching tick or remainder.

Final verdict: MERGE
