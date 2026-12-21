# Render follow-ups: details tests, overflow clip, tiny discs, half-block plain text (PR #17)

Branch: pr/17-render-fixes · Rounds: 3
Reviewed-SHA: 8950d7b64ebe9dca84e60c51331dbed69b334c93

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `tests/render_details.rs:84-90`: the start column is pinned only by the chained-trail test; every start in the end-column test has a fraction of .5, .0, .6 or .7 after the shift, so `xs = x0.ceil()` fails only the trail test. `lit(2.8, 7.2) == 2..=7` would make the named test cover it too.
- `tests/render_details.rs:75-77`: the test's doc could mention ends inside pixels.

### Verified
- Round diff: `contracts.lock` (one hash), `raster.rs` (doc comment only) and two asserts in `render_details.rs`. The `Raster::line` doc was checked by hand: a start on an edge lights the pixel containing it; the end with the larger coordinate overshoots; a steep line swaps so the larger y is last.
- All 8 non-identity xs/xe combinations of round, ceil and floor fail `render_details.rs` alone (ceil/round through the trail test only).
- Goldens are byte-identical to b32365c. Lock diff against main is one added line, the `render_details.rs` hash, matching the file's sha256. `lock --check` and `lock-guard origin/main` pass.
- `cargo xtask verify`, `render_details` (10/10) and `ascii-cli check` pass. CI run 50844678920: verify, lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 3)

### Reviewer findings
- Start column pinned only by the trail test: kept as non-blocking. Confirmed; the file still catches it.
- Doc line about ends inside pixels: kept as non-blocking (wording only).

### Missed by the reviewer
- `raster.rs:146-168`: `lit` is set even when the added weight is 0. With `edge = 0` and a pixel centre exactly on the rim, nothing is drawn (`ellipse(5.0, 5.5, 0.5, 0.3, 1.0, 0.0, None)` leaves total 0). Unreachable today (experiments use edge 0.35 to 1.0). Non-blocking; recorded as a follow-up.
- `raster.rs:85-90,112-113`: a far end at x = 0 (or y = 0 if steep) does not light one column past it, since `round(-0.5)` is −1. Same cause as the recorded zero-length-line follow-up, which is widened to any end at 0. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- Round 1: the new end-column rule (only columns whose centre lies on the segment) broke chained trails in braille, half-block and ramp, because rounded end columns light each joint twice and keep trails above the 0.5 threshold. Rounding was restored and documented as intended, with tests pinning the rounded ends and trail continuity. Also: the tiny-shape fallback leaves a normal disc's centre alone, `clip_halves` documents the far-midpoint case, and the aspect tests expect the contract panic. Commit b32365c's `Golden:` line supersedes 96f3e5e's (braille back to main; half-block `▀`→`█`; the pendulum pivot cell in ramp).
- Round 2 (optional items taken): ends inside pixels (2.2 to 7.8, both directions) pinned, so round/ceil and ceil/ceil end columns fail the render tests; the `Raster::line` doc names the end with the larger coordinate.
- Round 3: no changes requested. The remaining notes are recorded as follow-ups.

Final verdict: MERGE
