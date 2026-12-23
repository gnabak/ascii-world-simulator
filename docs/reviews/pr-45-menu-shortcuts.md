# Rest keyboard shortcuts while the simulation menu is open

Branch: pr/45-menu-shortcuts · Rounds: 2

Reviewed-SHA: e1a6e356f1382b17f136c31e895d1fe363feea5b

## Reviewer report: pr/45-menu-shortcuts

### Blocking
None

### Non-blocking
None

### Verified
- `git diff 9c806e3 HEAD`: the new commit only drops `-` from the key list at `crates/ascii-web/smoke.mjs:270`. This resolves the round 1 finding: none of the remaining keys undoes another. `page.rs` is unchanged since round 1.
- `git diff origin/main...HEAD`: 2 files, +21/-2, one concern. No contract, protected test, `checks.rs` or `spec/` file is touched, and no existing smoke check is removed or weakened.
- `smoke.mjs` on this head: ok, 682 checks. On `main`: fails at "shortcuts with the menu open" (seed changed, tick 43 to 1, speed 1.0× to 1.2×).
- `cargo test -p ascii-web` (last 15 lines viewed), `ascii-cli check`, `cargo xtask lock --check` and `cargo fmt --all --check`: ok.
- Not run: `cargo xtask verify` as a whole, a fresh site build, Safari or Firefox.

## Critic report: pr/45-menu-shortcuts

### Reviewer findings
- Round 1: `+` and `-` pressed as a pair in `smoke.mjs` cancelled out, hiding a leak: kept as non-blocking; resolved in e1a6e35.
- Round 2: no findings: confirmed against the diff; smoke rerun passes on this head and fails on `main`.

### Missed by the reviewer
None

### Required changes for the implementer
None

Final verdict: MERGE
