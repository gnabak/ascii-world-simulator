# Reaction-diffusion experiment

Branch: pr/30-reaction · Rounds: 2
Reviewed-SHA: 3eb162385a7c5d401c9f6eef194bda361122e3fd

## Reviewer report (round 2, on 617d832)

### Blocking
None

### Non-blocking
- `reaction/mod.rs:273`: the comment on v rising above 1 is out of date; the highest found is 0.991.
- `reaction/checks.rs:25`: "the starting drops are round" also pins their radii.
- `reaction/checks.rs:85`: the failure message prints offsets as 0 to 2.

### Verified
- Round 1 findings fixed: a pattern change starts over; 3000 drops match an independent disc test; 700 fresh single-drop dividing seeds all divide.
- No `invariant()` failure in 450 custom runs or 2500 live slider moves. All five patterns alive after 64,000 steps.
- 1.3-2.1 ms per 160x50 frame at 3 steps per tick, 3.3-4.1 ms at 8. `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass. CI: verify, tla and lock-guard succeed.

## Critic report (on 3eb1623)

### Reviewer findings
- Round 1 (emptied dish on a pattern change, drops cut off on two sides) — blocking, fixed. Round 1 non-blocking findings — fixed.
- Round 2 wording findings — fixed; 3eb1623 changes nothing else.

### Missed by the reviewer
- `reaction/checks.rs:333`: brightness is only checked as above or below 0.5; the golden frames catch a loss of shading — non-blocking.
- `reaction/mod.rs:212`: the food level inside a starting drop is not pinned; the golden frames catch a change — non-blocking.
- 240 new runs to 8000 steps without a death, 150 custom runs with live jumps without an invariant failure. CI: verify, tla and lock-guard succeed.

### Required changes for the implementer
None

## Implementer response
- Round 1: a pattern change starts over, drops are round and slightly uneven, and the checks pin the neighbour weights, all five rate pairs, the HUD by name and a mid-range colour.
- Round 2: the three wording points, in 3eb1623.

Final verdict: MERGE
