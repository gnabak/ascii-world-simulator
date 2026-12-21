# Lorenz: widen the view so the attractor fits from every angle (PR #21)

Branch: pr/21-lorenz-view · Rounds: 2
Reviewed-SHA: 663c28c0cf20d2dd547ff08ec9086b48b96746c8

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
None

### Verified
- The round changes wording only, plus the regenerated `contracts.lock` hash. Assertions, grid and `META.world` are unchanged.
- The META doc gives the largest values found, says they are not bounds, and discloses the ~0.4 overflow at the top; the test header says it samples and proves no bound.
- `lorenz_view.rs`'s sha256 matches the lock, which adds one line against main. `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass.
- CI on 663c28c: verify, tla and lock-guard pass; review-gate waits for this report.

## Critic report (round 2)

### Reviewer findings
- No findings: confirmed. The three round-1 blockers are resolved, and the lock and checks hold.

### Missed by the reviewer
None. The body's stated top overflow reproduces on the real crate: v = 30.414 for one tick, with no sideways overflow in that run.

### Required changes for the implementer
None

## Implementer response
- Round 1: the sweep's extremes were stated as bounds. The review found a rare perspective peak 0.4 past the top (σ 18, ρ 34.1, β 2.59), which main also has. The docs, test header, test name and PR body now say what was sampled; the peak is a known limit.
- Commit b640f7d had a stale lock hash: `xtask` was run from a build folder shared with another checkout and checked that one. 663c28c regenerates it.

Final verdict: MERGE
