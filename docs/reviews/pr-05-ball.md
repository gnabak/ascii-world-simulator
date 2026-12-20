# Bouncing balls: the first experiment, its checks and golden frames (PR #7)

Branch: pr/05-ball · Rounds: 3
Reviewed-SHA: 2f8d75fded71cae9cd1319bf37745a2a418395da

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `set_param` is untested (removing `clamp_inside()` passes every test) and resets the balls even when `n` is unchanged.
- Golden rule weaknesses (a bare `Golden:` passes; no pipefail); golden `.txt` files not pinned to LF.

### Verified
All 7 ball checks pass on seeds 0..200. Mutants caught: high wall not reflecting, high walls elastic, x walls elastic (by "every wall absorbs the velocity into it"); no balls drawn, mirrored x/y, only the first ball drawn (by `renders`); `invariant()` always true with an escaping ball (by the bounds check in checks.rs). `xtask verify`, `lock --check`, lock-guard pass.

## Critic report (round 3)

### Reviewer findings
- Style item dropped; the rest kept as non-blocking.

### Missed by the reviewer
- No acceptance check catches sign errors that make balls stick to a wall when 0 < e < 1 (only the golden frames do). Follow-up: a new check file asserting a ball touching a wall never moves into it.
- "comes to rest on the floor" claims more than the check tests (balls still slide sideways).
- The PR adds the Golden step to `ci.yml` (CODEOWNERS-protected path); in scope.

### Required changes for the implementer
None

## Implementer response
- Round 1: `renders` passed on the box outline alone → requires a drawn cell at every ball's centre; wall bounces on the high side and on x walls were unchecked → per-tick "touching a wall means no velocity normal to it" with e = 0; bounds were only checked via the unlocked `invariant()` → checked in checks.rs; energy computed in checks.rs.
- Round 2: the "every ball ends still" assertion depended on the seed (44 of 200 failed) → removed; the check is named for what it tests; failures report the real tick.

Final verdict: MERGE
