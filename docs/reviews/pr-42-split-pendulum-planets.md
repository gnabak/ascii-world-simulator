# Pendulum and planets: controls, drawing and scenes in their own files

Branch: pr/42-split-pendulum-planets · Rounds: 1

Reviewed-SHA: 2563b183bb0bd3fa994c298e33b08342c8bcbaca

## Reviewer report: pr/42-split-pendulum-planets

### Blocking
None

### Non-blocking
- crates/ascii-experiments/src/orbits/draw.rs:1 The header says this file covers "how much of space is in view", but the point the view follows, `camera()`, stays in `mod.rs` because it carries a contract, and nothing says so. Suggest adding "What the view follows is [`Orbits::camera`]."

### Verified
- The move-only claim holds, comparing the old and new files as sorted trimmed lines and in order. The differences are headers, reading guides, imports, `mod` and `use` lines, the new `draw` and `bodies` signatures and calls, `self` renamed in `draw`, one reflowed call and four comments.
- The new comments are accurate, and every public path still works.
- `contracts.lock`, the tests, the golden frames, `spec/` and every `checks.rs` are untouched.
- `cargo xtask verify`, `lock --check`, `lock-guard origin/main`, clippy, fmt and `cargo doc` with warnings denied pass.
- Not run: the website build and its browser test.

## Critic report: pr/42-split-pendulum-planets

### Reviewer findings
- The missing pointer to `Orbits::camera` — kept as non-blocking: real, and `lorenz/draw.rs` already has such a pointer.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- No changes requested. The pointer to `Orbits::camera` goes into the next pull request, the last of the three splits.

Final verdict: MERGE
