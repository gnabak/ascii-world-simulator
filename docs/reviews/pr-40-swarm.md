# Swarm experiment: the first in the AI category

Branch: pr/40-swarm · Rounds: 3
Reviewed-SHA: e20450c2207d91072d3d8317ceb734edcf4a798d

Rounds 1 and 2 ran on the branch before its PR was opened, while it waited for PRs 38 and 39. Round 3 covers the version rebased onto them.

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `crates/ascii-web/tests/web_paint.rs:7`: the `EXPERIMENTS` list is hard-coded without `swarm`, so two pixel tests skip it. With it added in a copy, all 4 tests pass. The file is protected: change it in a separate owner-approved PR, ideally by looping over `REGISTRY`.
- PR body: "About 750 lines" is about 800.

### Verified
- The swarm files are unchanged since round 2. `REGISTRY`, `checks_for`, the README row and `MENU` in `smoke.mjs` are right and in order.
- `contracts.lock` gains 8 lines and changes none; `lock --check` is up to date. No protected file is touched.
- `cargo test -p ascii-experiments` and all acceptance checks pass; the frame in the PR body is reproduced exactly; 3 planted bugs are caught. Deterministic by reading.
- Round 2 points that stand: the hawk's dash length, the hawk deciding before the birds move, and flee growing with nearness are not pinned by checks.

## Critic report (round 3)

### Reviewer findings
- `web_paint.rs:7` — kept as non-blocking: no bug is hidden, and changing the protected file here would be out of scope.
- Line count in the PR body — dropped: fixed.
- Round 2 points — kept as non-blocking: gaps in test precision; the code does what its comments say.

### Missed by the reviewer
- `swarm/rules.rs:32`: the `ensures` on `separation`, `alignment`, `cohesion`, `pace` and `turn_back` only say the push is finite; the acceptance checks cover what these rules do — non-blocking

### Required changes for the implementer
None

## Implementer response
- Round 1 (blocking): the hawk check could not tell the nearest bird from the first; fixed. Also pinned the hawk's gap and speed, the shortest dash, that all birds decide before any moves, and the margin at the edges; the hawk's steering was simplified.
- Round 2: added a check that the head is brighter than the tail, and reworded a comment.
- Round 3: the line count in the PR body.

Final verdict: MERGE
