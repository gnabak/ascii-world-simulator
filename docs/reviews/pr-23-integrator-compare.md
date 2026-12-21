# Pendulum: split-screen comparison of two integrators (PR #23)

Branch: pr/23-integrator-compare · Rounds: 3
Reviewed-SHA: 671495cd86d732d20b6017b99636bed7e2242519

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `tests/pendulum_compare.rs:115-117`: "neither side takes the other's" is slightly wide. Nothing freezes in that loop, so giving both sides the larger freeze limit passes.
- `physics.rs:96` (not changed here): verlet with `step(0.1)` at the defaults violates `try_step`'s precondition in debug instead of freezing. `Runner` steps by 1/240 s.

### Verified
- The round changes only the test file and its lock hash; the lock gains one line against main. All three round-2 requirements are done.
- 24 of 25 of the reviewer's own planted bugs are caught; the survivor is the case above.
- `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass. CI on 671495c: verify, lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 3)

### Reviewer findings
- Both notes confirmed and kept as non-blocking.

### Missed by the reviewer
- `pendulum/mod.rs:461`: no test in the crate pins the size of the energy freeze limit (the 1e3 factor predates this PR). A case that freezes on energy while still finite would cover this and the first note. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- Round 1: after a live change the right side's drift and freeze limit used the left side's start energy. Each side now has its own. Ghost settings no longer restart a comparison, and the HUD names both sides.
- Round 2: the freeze test never froze a run and ignored the left side; it now does both. Added the trail check on restart, all HUD labels, the saved start energy and both rods in `gap`.
- Round 3: no changes requested. The three notes are recorded as follow-ups.

Final verdict: MERGE
