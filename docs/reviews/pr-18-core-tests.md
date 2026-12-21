# Core follow-ups: deterministic runner cases, TLA cap property (PR #18)

Branch: pr/18-core-tests · Rounds: 2
Reviewed-SHA: 186171c7ec8a63b7d105611369f46ceff6580bfa

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- `tests/core_details.rs:69`: the floor tolerance is bounded only from above (1e-8 and 2e-8 fail); 1e-12 and 1e-15 pass, since 49 parts fall short by only about 4.4e-16. A case of about 1e6 parts (short by about 9.6e-12) would add a lower bound. Optional.

### Verified
- Round-2 diff: `RunnerCap.tla` pins `tick'` in both branches (`tick + MaxTicks` at the cap, `tick + owed` below it); `core_details.rs` reads `DT` from `META.dt`, adds a frame short by 1e-8, and uses parts [3, 11, 49] with an accurate doc (3 sums exactly; 11 and 49 fall short by 2.2e-16 and 4.4e-16).
- Lock diff against main: three added hashes (`core_details.rs`, `RunnerCap.cfg`, `RunnerCap.tla`), no existing line changed; `lock --check` and `lock-guard origin/main` pass; `runner.rs` changes in its module doc only.
- `core_details` 4/4, `cargo xtask verify` (137 tests) and `ascii-cli check` pass. Rust mutants killed: tolerance 1e-8, 2e-8 and none; cap with `>`; cap keeping the remainder; ceil.
- TLC: `Runner.tla` and `RunnerCap.tla` each explore 3608 distinct states with no error. Every planted model bug violates `CapDropsBacklog`: capped `tick` short by one, one over or unchanged; below-cap `tick` unchanged or one over; cap only above `MaxTicks`; capped frame keeping `a % D`; capped `lastRun` of `MaxTicks − 1`. Replacing either branch with FALSE gives a counterexample.
- CI run 50848049570: verify, lock-guard and tla (both modules) pass; review-gate waits for this report.

## Critic report (round 2)

### Reviewer findings
- No lower bound on the tolerance: dropped. A smaller tolerance is not a bug; the code and test only promise it "absorbs rounding", and realistic frame cadences (30–360 Hz at 0.1× for 100 s) run the same ticks with tolerance 1e-9, 1e-12, 1e-15 or 0. Locking a 1e6-part case would make an arbitrary constant a protected contract.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1: `CapDropsBacklog` checked `lastRun` and `acc` but not `tick`, so a model reporting `MaxTicks` while running fewer passed; both branches now pin `tick'`. Optional items taken: a frame short by 1e-8 of a tick, parts that really fall short (11, 49) next to an exact one (3), and `DT` read from `META.dt`.
- Round 2: no changes requested.

Final verdict: MERGE
