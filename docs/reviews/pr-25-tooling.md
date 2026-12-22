# Tooling: check the right checkout, pin TLC, smoke-test every experiment (PR #25)

Branch: pr/25-tooling · Rounds: 3
Reviewed-SHA: 75b9c6e073a35232946abf2f7269b60b2e92855c

## Reviewer report (round 3)

### Blocking
- PR body only: the first limits bullet warned about a shared target directory and called the default unaffected, which is false when `CARGO_BUILD_BUILD_DIR` is shared with an older checkout. Corrected in the body after this report, in the reviewer's wording; no code change.

### Non-blocking
- `xtask/src/main.rs:41`: a dangling `target` link is treated as missing. Harmless.
- `xtask/src/main.rs:420`: the new test does not use the `scratch()` helper.

### Verified
- `cargo xtask verify`, `lock --check` and `lock-guard` pass; unit tests pass 15 of 15 runs and clean up.
- Normal use works from a subdirectory, through a symlink, with `--manifest-path` and with a custom target directory; `bless` leaves a clean tree. Copied, moved and linked checkouts are refused, and behave once `target` is deleted.
- The `bless` limit is as the PR body describes.
- CI on 75b9c6e: verify (with the site smoke test), lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 3)

### Reviewer findings
- Blocking item: valid when reported, now fixed in the PR body. Dropped.
- Both non-blocking items kept.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1: `verify` could still run another checkout's tests from a shared directory. `xtask` now refuses to run outside the checkout it was built in, and `verify` and `bless` always build in `<checkout>/target`. `Golden:` also rejects tabs.
- Round 2: the recovery advice could bring the false pass back; corrected, and a `target` linked to outside is refused.
- Round 3: the PR body names both kinds of shared directory.

Final verdict: MERGE
