# Review: build tests lightly optimized

Branch: pr/35-faster-tests · Rounds: 1

Reviewed-SHA: 825bd8d1fb5023fd3ba5276824fbaa43b0cac270

## Reviewer findings
None blocking, none non-blocking.

## Verified
- `cargo xtask verify` from nothing: 7 min 12 s on main, about 2 min on this branch (1 min 56 s for the reviewer, 2 min 11 s for the critic). In CI, `verify` took 2 min 19 s against 9 min 48 s on main; cache state may differ.
- Contracts stay on: `debug-assertions=on` for the workspace crates, and the tests that expect a broken contract to panic pass. Overflow checks stay on, shown with a separate small program.
- No difference in the output of 157 CLI commands over all six experiments, or in the state hashes at opt-level 0, 1 and release, on one x86-64 machine. The critic repeated a smaller sample.
- The website is built with `--release` and is not affected.

## Dropped by the critic
- `CLAUDE.md` mentions a Kani job: wrong, only an outdated copy outside the repository does.
- No slowdown seen when building after an edit: one trial does not disprove the limit stated in the PR.

## Required changes
None

Final verdict: MERGE
