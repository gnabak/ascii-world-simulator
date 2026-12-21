# Lorenz attractor experiment: ghosts, rotation, projection, fading trail (PR #14)

Branch: pr/14-lorenz · Rounds: 3
Reviewed-SHA: d4e5110683569e3b70aa48c91982a5213d3c1c0b

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- Perspective strength (camera distance), the trail fade and speed colouring are not checked; they change appearance only.
- A missing head dot is caught by the golden frames, not by an acceptance check.
- A lower freeze limit (90) behaves identically, since no run reaches it within the ranges.

### Verified
The ρ = 50 fit check runs in both projections and both β values, fails on any frozen run, and requires the attractor to fill at least 30 units of height and ±15 of width; `sep` shows with one ghost. Since round 2 only `checks.rs` and the regenerated `contracts.lock` changed; nothing was weakened. All tests, `ascii-cli check` and `lock --check` pass on a fresh target. 40 planted bugs: 35 caught by the acceptance checks (among them the round-2 freeze, over-zoom and one-ghost bugs, and new zoom and integrator variants), 1 by the golden frames, 3 cosmetic survivors, 1 equivalent. CI at the head: `verify`, `lock-guard` and `tla` pass.

## Critic report (round 3)

### Reviewer findings
- Round-2 fixes confirmed by re-running the freeze-at-60 and tenfold-zoom bugs; cosmetic survivors and the golden-only head kept as non-blocking; the freeze-at-90 note dropped (untested safety net by design).

### Missed by the reviewer
- Nothing tests that changing ghosts or offset restarts the run; a later protected test file should.
- The ρ = 50 fit check runs at σ = 10 only; a σ = 20 corner can be added later.

### Required changes for the implementer
None

## Implementer response
- Round 1: the view zooms out with ρ above 28, so the attractor stays on screen to ρ = 50 (golden frames unchanged); dots at least 0.75 px each way; one copy of the equations; checks added for the fit at ρ = 50, trail length and ghost dots, and strengthened for the nearest-ghost `sep` on every tick, time scale changed mid-run, rotation in real time, and a blank hole at each lobe's fixed point.
- Round 2: the ρ = 50 fit check fails on frozen runs and on a too-small attractor, in both projections; `sep` checked with one ghost.

Final verdict: MERGE
