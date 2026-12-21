# automerge: leave PRs that change CI, agents or tooling for the owner (PR #11)

Branch: pr/11-manual-merge-guard · Rounds: 3
Reviewed-SHA: a6611591f1c1f8ef94dcf32e21db5845cafecfc2

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- A `changed_files` of 2^63 or more passes `^[0-9]+$`, the numeric tests then error and an ordinary PR merges. GitHub sets this value and cannot return it; `^[0-9]{1,9}$` would close it.
- The count and truncation logic is tested only in simulations, not in the CI path test.
- No `pipefail` on the comments check: an API failure can post a duplicate comment (nothing merges).
- Crate manifests are not gated (`autotests = false`); a follow-up.

### Verified
21 path cases pass, and gating `.claude/` only at the root fails them. The merge step, extracted from automerge.yml and run under `bash -e` with a fake `gh`: ordinary files, no files, a crate `Cargo.toml` and 2999 files merge; `ci.yml`, a rename out of `.github/`, the root `Cargo.toml`, nested `CLAUDE.md`/`.claude/`, `CLAUDE.local.md` + `.mcp.json`, 3000+ files and count mismatches get one comment and no merge; a non-integer `changed_files` (empty, null, 6.0, 6abc, -1, padded, true, missing) and API failures exit 1 without merging. CI at the head: `verify` (with the path test), `tla` and `lock-guard` pass.

## Critic report (round 3)

### Reviewer findings
- The 2^63 case is kept as non-blocking: the value comes from GitHub's API, not from PR content.
- The PR body's case count was already corrected to 21.
- Open follow-ups kept as non-blocking; the PR body names them.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1: gate the root `Cargo.toml` (profiles and lints can switch off contracts or clippy), `AGENTS.md`/`CLAUDE.md`/`CLAUDE.local.md` at any depth and `.mcp.json`; a PR with 3000+ changed files or a count mismatch is left for the owner, since the files API stops at 3000; the path cases became a test that `ci` runs.
- Round 2: `.claude/` at any depth; `changed_files` must be an integer or the step errors without merging; negative cases `Cargo.toml.bak` and `crates/x.claude/y`.

Final verdict: MERGE
