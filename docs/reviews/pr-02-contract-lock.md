# Contract lock: record every contract and protected file (PR #4)

Branch: pr/02-contract-lock · Rounds: 2
Reviewed-SHA: e70b61f8dbf03c62b93dcf4d0b7f0e03fdd2cb6c

## Reviewer report (round 2)

### Blocking
None. The five round-1 required changes are done and each has a test that fails when its fix is reverted.

### Non-blocking
- Contract lines carry no module path: a duplicate contract can be "moved" to a new same-named fn, and a `cfg(any())` dead copy keeps an old line alive. Deferred with the cfg_attr/macro follow-up.
- `states` is skipped anywhere under spec/; the walk uses the filesystem, not tracked files; non-UTF-8 spec files fail `lock`. Fix in the PR that adds spec/tla.
- `cat-file -e` failure read as "no lock" in partial clones (CI uses full clones).
- Test git commands inherit `GIT_DIR` and global commit signing.
- Deferred from round 1: label not tied to a commit; the guard runs xtask code the PR can edit (covered by the planned protected-path manual-merge rule); compile-time `root()`; `Experiment::invariant`.

### Verified
`cargo xtask verify` passes (5 xtask unit tests). `lock-guard`: origin/main 0, HEAD 0, unknown ref 1. Mutation matrix: weakening or deleting a duplicate, a trait default, an impl contract, a protected test, a nested spec file or the lock all fail; additions pass.

## Critic report (round 2)

### Reviewer findings
- All kept as non-blocking or dropped (duplicate-count diff output is cosmetic).

### Missed by the reviewer
- Test commit may fail with `commit.gpgsign=true` (follow-up); PR body "Verified" was out of date (updated).

### Required changes for the implementer
None

## Implementer response
- Round 1 required changes, fixed in e70b61f: duplicate lines counted; trait default methods recorded; all of spec/ hashed; unknown base fails closed; unit tests for visitor, guard and generate.

Final verdict: MERGE
