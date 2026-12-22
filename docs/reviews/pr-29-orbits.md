# Planets experiment

Branch: pr/29-orbits · Rounds: 3
Reviewed-SHA: b1763b26978d50a3dd51898aa60e88d2e902f4ee

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
None

### Verified
- Since 63313ef only `orbits/mod.rs`, `orbits/checks.rs` and its hash changed; the round 2 finding (a false comment) is fixed.
- Massless mergers go on from between the two bodies; four planted bugs in that line each fail the merger check.
- At most 0.37 ms per 160x50 frame. `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass. CI: verify, tla and lock-guard succeed.
- Earlier rounds: every integer mass 0 to 100 for 7200 years in `planets` and `two-suns` without an empty frame; hundreds of fuzz runs with contracts on without a panic or NaN.

## Critic report (round 3)

### Reviewer findings
- Round 1 (view following thrown-out planets, belt checked for 5 of 50 years, mergers looking like the lighter body, surviving planted bugs) — blocking, all fixed.
- Round 2 (false comment; massless mergers, camera cost, check name) — fixed.

### Missed by the reviewer
The code is right in each case; only a check is missing. All non-blocking, and a new test file can close them.
- `orbits/mod.rs:135-136`: touch distances are not pinned.
- `orbits/mod.rs:230`: the two suns' starting speed is not checked.
- `orbits/mod.rs:247`: the asteroids' starting speed is not checked.
- `orbits/mod.rs:24`: a step 4 times longer passes.
- `orbits/mod.rs:438`: trails that fade the wrong way round pass.
- `cargo xtask verify` and lock-guard pass; the PR body's frame matches `ascii-cli`; no blank frame in 24 runs of 400 years. CI: verify, tla and lock-guard succeed.

### Required changes for the implementer
None

## Implementer response
- Round 1: the view follows the suns; mergers look like the heavier body; checks cover the HUD, every kind of merger, the giant's pull on asteroids and heavy runs.
- Round 2: comment corrected, massless mergers weighted by the masses they would have, camera computed once per frame.
- The critic's five test gaps go in the follow-up tests.

Final verdict: MERGE
