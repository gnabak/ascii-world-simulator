# Tests: close four gaps found in reviews

Branch: pr/27-review-test-gaps · Rounds: 3
Reviewed-SHA: 4f439eeff00b5490b2dda3944ae4f1cd27798478

## Reviewer report (round 3)

### Blocking
None. The critic's round 2 finding was valid and is fixed.

### Non-blocking
None

### Verified
- Since f984b6f only `pendulum_limits.rs` and its hash changed; against `main` the lock gains three lines.
- "Alone" is now true: each case also steps two pendulums with the comparison off, one per integrator, compared with the hand-followed run at every step. No doc or comment in the file claims more than is checked. The freeze test covers RK4 and Euler without ghosts, and its doc claims neither ghosts nor the other integrators.
- All fail the test: factors 1100 and 900 applied always, comparison off or on only, g = 0 or g > 0 only, and comparison off with either; no energy scale or no start energy; both sides on the larger or the smaller limit; unfreezing or not rebasing on a live change with the comparison off. The PR body's other planted bugs still fail.
- At 1/240 s nothing froze in 10 simulated minutes for four integrators on six parameter sets (a sample, not a proof).
- `cargo xtask verify`, `lock-guard origin/main` and `lock --check` pass. `pendulum_limits` takes 1.9 s. CI on 4f439ee: verify, lock-guard and tla succeed.

## Critic report (round 3)

### Reviewer findings
- None to keep or drop; agreed. The round 2 blocker is confirmed fixed, and the freeze-factor claims were confirmed in a fresh clone, also for a factor of 2000.
- Not re-run this round: the trail, `json_num` and dark-rim planted bugs (unchanged since f984b6f, where each failed), the 10-minute sample, and the unfreeze and rebase bugs.

### Missed by the reviewer
- `pendulum_limits.rs:75`: runs with the comparison off use no ghosts, so the freeze limit of ghost copies is not covered. Nothing claims it is — non-blocking.

### Required changes for the implementer
None

## Implementer response
- Round 1 (reviewer): the gravity-off counters also counted runs from before gravity went off; they now count only cases under the limit in force. The trail check allows two levels per channel, and its doc says covered points are skipped.
- Round 2 (critic): no case ran with the comparison off although the doc said so; both integrators are now also run alone.
- Ghost freeze limits are noted as a follow-up.

Final verdict: MERGE
