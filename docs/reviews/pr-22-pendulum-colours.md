# Pendulum: muted trail and a distinct lower bob (PR #22)

Branch: pr/22-pendulum-colours · Rounds: 1
Reviewed-SHA: 8ba4b2b65a04a631b7fa3cf899e1b8fcfec19518

## Reviewer report (round 1)

### Blocking
None

### Non-blocking
- The test locks colour separation, not the muted palette: restoring only the old bob or only the old trail passes; restoring both fails.
- Contrast on #0d0f12: newest trail 3.96:1 (was 9.33), half age 2.35:1 (was 3.90), oldest 1.44:1 (was 1.38). As the owner asked.

### Verified
- Only colours changed: text snapshots are byte-identical to main at ticks 0, 600, 2243 and 6200 in all three modes; no golden file is in the diff.
- `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass; the lock adds one line. CI on 8ba4b2b: verify, tla and lock-guard pass; review-gate waits for this report.

## Critic report (round 1)

### Reviewer findings
- Both kept as non-blocking and confirmed by mutation and recomputation.

### Missed by the reviewer
- `tests/pendulum_colours.rs` compares the constants and `trail_color`, and never draws a frame, so an inline trail colour in `draw` would go unnoticed. Today's `draw` uses them all. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- The body discloses the single-colour cases and the contrast figures. The palette stays unlocked so the owner can retune it.
- A drawn-frame colour check is recorded as a follow-up.

Final verdict: MERGE
