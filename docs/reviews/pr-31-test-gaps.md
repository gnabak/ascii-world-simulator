# Tests: close gaps in pendulum, planets and reaction-diffusion

Branch: pr/31-test-gaps · Rounds: 2
Reviewed-SHA: 99bda024901aba66e0dc391a0ee53dda65a45d4e

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
None

### Verified
- All round 1 findings are resolved, and the comments' numbers are true: collisions at 6.42, 8.94 and 9.47 years, the last trail sample at 96% of the path with the planet's disc from 97.9%.
- Correct changes (finer steps, reordered arithmetic, other trail lengths, a larger disc) still pass; about 20 planted bugs fail.
- `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass. CI: verify, tla and lock-guard succeed.

## Critic report (round 2)

### Reviewer findings
- Round 1 (semi-major axis called width, merge test too coarse, trail brightness and newest part unchecked, samples beside the line) — blocking, all fixed; 18 planted bugs each fail the intended test.
- Round 1 non-blocking findings — all fixed.

### Missed by the reviewer
- `orbits_details.rs:82`: trail fading is checked for the outer planet only; all bodies share the drawing code — non-blocking.
- `orbits_details.rs:18`: `scene()` assumes the scene is the first parameter; another order fails loudly — non-blocking.
- CI: verify, tla and lock-guard succeed.

### Required changes for the implementer
None

## Implementer response
- Round 1: wording corrected, merge test with ticks 10 times shorter, trails checked in colour and brightness up to the planet, ghost guards count only ghosts.

Final verdict: MERGE
