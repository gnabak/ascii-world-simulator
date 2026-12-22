# Render: draw three corner cases that vanished

Branch: pr/26-drawing-corners · Rounds: 1
Reviewed-SHA: e9acbb12b532f1b6faf4630a64445bbe43d28abf

## Reviewer report (on 29cd232)

### Blocking
None

### Non-blocking
- `render_corners.rs:28-29`: the doc says "the only pixel centre it covers", but the test's ellipse covers two, both on the rim. Same wording in the PR body.
- `raster.rs:200`: `lit |= w > 0.0` rescues only a weight of exactly 0. With `edge = 0` and the only covered centre just inside the rim the shape stays almost black. Pre-existing; no experiment reaches it.

### Verified
- `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass; the lock gains one line. No golden, existing test or contract changed.
- CI on 29cd232: verify, lock-guard and tla succeed; review-gate fails until this report is committed.
- Old `round()` against `(x + 0.5).floor()` on about 44 million values: of the differences, only a line end at 0 changes a visible column.
- All three new tests fail with main's `src`; mutations of the line end and the half-block arm are caught.

## Critic report (on e9acbb1)

### Reviewer findings
- "The only pixel centre" — dropped: valid, fixed in e9acbb1 and in the PR body. That commit changes only the comment and its hash.
- Almost-black shape just inside a dark rim — kept as non-blocking; listed under Limits in the PR body.
- Verification claims hold, with one correction: `round()` and `(x + 0.5).floor()` also differ at 0.49999999999999994, which no coordinate gives after `line` subtracts 0.5.
- "No frame changes" confirmed: 72 `ascii-cli` runs identical between main and this PR. CI on e9acbb1: verify, lock-guard and tla succeed.

### Missed by the reviewer
- `render_corners.rs:35-38`: the disc is drawn at value 1.0, so its centre is saturated and an unwanted fallback plot would not show (`lit = w > 0.0` survives). Drawing it at 0.5 would close the gap; it can go in a new test file — non-blocking.

### Required changes for the implementer
None

## Implementer response
- The comment and PR body were corrected in e9acbb1. The half-bright disc check goes in the next PR, with the other test gaps.

Final verdict: MERGE
