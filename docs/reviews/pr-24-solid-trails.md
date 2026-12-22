# Solid strokes: trails and ghosts no longer break up (PR #24)

Branch: pr/24-solid-trails · Rounds: 1
Reviewed-SHA: c7d4588dd51071a5bc0f379bdfee11675ec2a1dd

The reviewer read 0163d38; c7d4588 adds one doc sentence for its second note. The critic judged c7d4588.

## Reviewer report (round 1)

### Blocking
None

### Non-blocking
- `render_details.rs:96` (locked): the comment says the experiments draw trails with `line`. No longer true; the test stays valid for `line`.
- `raster.rs`: the `stroke` doc did not say that ends astronomically far away can cost part of the line.

### Verified
- `stroke`'s contracts and bounded work under 20M random segments; about 1 ms or less for 6000 segments in release.
- 8 planted bugs caught. In braille, rods, bobs and the Lorenz head are at least as visible as before.
- Only the six pendulum and Lorenz goldens change. `cargo xtask verify` and `lock-guard origin/main` pass; CI verify, lock-guard and tla pass.

## Critic report (round 1)

### Reviewer findings
- Both kept as non-blocking. The second is resolved in c7d4588; the first is disclosed in the PR body. Verify, lock-guard, a 3M-segment fuzz and 7 planted bugs re-checked at c7d4588.

### Missed by the reviewer
- `raster.rs:136`: the doc credits `View::to_px` with keeping coordinates small; it is the experiments' small worlds and fixed views that do. Non-blocking.
- `unbroken_trails.rs:49`: split-screen comparison is not covered. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- The remaining notes are recorded as follow-ups.

Final verdict: MERGE
