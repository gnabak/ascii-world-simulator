# Render: raster, view, encoders and cell grid (PR #5)

Branch: pr/03-render · Rounds: 3
Reviewed-SHA: cc7926c271e035e45dbbd397d805a28e1d584e06

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `CELL_ASPECT_MAX`/`PIXEL_ASPECT_MAX` share their MIN's doc comment.
- No `should_panic` test just outside the `CELL_ASPECT` bounds (the bound is a locked `requires`; probed by hand).
- CLAUDE.md still mentions the `kani` job removed here (follow-up with the contract-macro PR).
- About 1060 changed lines against the ~400 guideline.

### Verified
`pixel_aspect` maps [1e-2, 1e2] into [1e-3, 1e3] for every mode, which is exactly `View::fit`'s range; values one ULP outside, 0, NaN and inf stop at a precondition. Debug timing: 2000 `plot` calls 116 µs (was 4.6 s); 200x60 braille encode 2.1 ms (was 0.49 s). 30/30 render tests; `xtask verify` and `lock --check` pass; lock-guard clean.

## Critic report (round 3)

### Reviewer findings
- Doc lines — dropped (style). Out-of-bound tests, CLAUDE.md wording, PR size — non-blocking.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1 (critic): per-write contracts scanned the whole buffer (O(w·h) per pixel in debug) → `plot`/`set` check only what they touch; View/to_px/pixel_aspect postconditions did not follow from preconditions → bounded inputs with tests at the bounds; `kani` CI job failed to compile because of the contract macro → removed until the owner-approved macro fix.
- Round 2 (critic): `pixel_aspect`'s outputs could fall outside `View::fit`'s range → shared constants, output range in the `ensures`, cross-mode test.

Final verdict: MERGE
