# A* pathfinding, the first simulation under Algorithms

Branch: pr/46-a-star · Rounds: 2
Reviewed-SHA: 646dadad2d65ec09ff17d66d5bb50b4b26de1986

Round 1 ran on the branch before its PR was opened, while it waited for PR 45. In round 2 the reviewer read 91d368a; the critic judged 646dada, which only rewords the comment that the reviewer flagged.

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- `a_star/search.rs:28`: "Reached but not searched yet." is not true above pull 1, where a searched square can wait again.

### Verified
- `lock --check` is up to date; no `contracts.lock` line is removed and no existing test, `checks.rs` or `spec/` file is changed.
- All 13 a-star checks and `cargo test -p ascii-experiments` pass. Two planted bugs (not counting repeats, never searching a square again) are caught.
- 300 seeds per scene at 11 pulls: no repeats and no longer ways up to pull 1; less searching in total above it, though single maps can need more; the trap never gives a longer way.
- The round 1 fixes read as true. The PR body's frame and size are right.
- Deterministic by reading. Not re-run: the full `cargo xtask verify` and `smoke.mjs`. The CSS was reviewed by reading only in this round; in round 1 the menu was measured in Chromium at 10 sizes. Not tested: phones with a notch.

## Critic report (round 2)

### Reviewer findings
- `search.rs:28` — dropped: right, but already fixed in 646dada.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1 (blocking): two false comments, on which end of the way comes first and on the size of a square in ramp mode; fixed. Also: the HUD counts repeat searches, with a check for them; the blurb and the menu's 112px are clearer; the HUD check expects turns.
- Round 2: the comment on the waiting list.

Final verdict: MERGE
