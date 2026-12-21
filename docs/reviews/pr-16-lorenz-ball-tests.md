# Lorenz and ball follow-ups: details tests, golden frames pinned to LF (PR #16)

Branch: pr/16-lorenz-ball-tests · Rounds: 2
Reviewed-SHA: 2df1c7815e7228ec6e9269253f527836d65a3f47

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- PR body: the known-issue note left out the β ≥ 8/3 bound (a re-run confirms none below 8/3). Otherwise the note matches the re-run exactly: 30 cases, perspective only, σ 14–20, ρ 28–44, worst |u| ≈ 36.49 at σ 17, ρ 32, β 5, ρ = 28 included.
- `tests/lorenz_details.rs:100`: the turned-view point gives ou ≈ −0.81, so the u half of the assertion catches little; the v half (ov = 15) catches a wrong depth easily.

### Verified
- Round-2 diff: the two test files and `contracts.lock`, no source changes.
- The σ 20 / ρ 50 doc no longer says "steepest" and states it is not the worst case. The ball test is `..._at_the_floor_and_side_walls`, with the ceiling explained in its doc.
- Turned-view case is sound: the angle after 240 steps is exactly the test's 0.5 rad, the residual against std sin/cos is 0, and it is deterministic. Mutants `depth = p[1]` and the wrong-sign depth both fail it.
- Lock diff against main is the two new hashes only; `lock-guard origin/main` and `lock --check` pass; checks, spec and golden files are untouched.
- `cargo xtask verify`, `lorenz_details` (4), `ball_details` (3) and `ascii-cli check` pass. CI on 2df1c78: verify, lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 2)

### Reviewer findings
- β bound missing from the body: dropped, already fixed. The body says "β from 8/3 to 5 (none below 8/3)".
- Turned-view point mostly exercises v: dropped. Any error in k fails u by about 0.2 against a 1e-9 tolerance; a u-only scaling bug is caught by the angle-0 cases (ou = 10); a depth mutant invisible at angle 0 fails the turned case.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1: the σ = 20, ρ = 50 test doc no longer calls it the steepest corner, since perspective at lower ρ goes slightly further off screen. The PR body records the measured region (perspective, σ 14–20, ρ 28–44, β 8/3–5, |u| up to about 36.5 against 34, ρ = 28 included) as a known issue for a separate follow-up PR. Also added a turned-view perspective case, renamed the ball test to "floor and side walls", and noted that existing Windows checkouts keep CRLF golden files until re-checkout.
- Round 2: no changes requested. The body's β bound was added after the reviewer's note.

Final verdict: MERGE
