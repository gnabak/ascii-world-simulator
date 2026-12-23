# Bouncing balls and Lorenz: controls and drawing in their own files

Branch: pr/41-split-ball-lorenz · Rounds: 2

Reviewed-SHA: 70c742c883e459b52aa722831f5b6943b7083e4d

## Reviewer report: pr/41-split-ball-lorenz

### Blocking
None

### Non-blocking
None

### Verified
- The `draw` bodies match the old trait `draw` line for line, compared by script, apart from indentation and `self` renamed to `ball`/`lorenz`.
- Nothing lost: comparing the old `mod.rs` with the new `mod.rs`, `params.rs` and `draw.rs`, only the old `use ascii_core::{...}` lines disappear. The additions are module declarations, imports, re-exports, wrappers and comments.
- The round 1 suggestions are done.
- `cargo test -p ascii-experiments` (55 passed), `ascii-cli check`, `lock --check`, `lock-guard origin/main`, clippy and fmt pass.
- Not run: the full `cargo xtask verify` and the website build.

## Critic report: pr/41-split-ball-lorenz

### Reviewer findings
- None reported. The "move only" claim was checked independently and holds. The full `cargo xtask verify` passes at 70c742c. The website build was not run locally.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1 had no blocking findings. Its three suggestions were done, since they serve the PR's purpose: `draw` is a free function like the swarm's, `lorenz/params.rs` says which order the ghost offsets follow, and the reading guide in `lorenz/mod.rs` mentions the projection.

Final verdict: MERGE
