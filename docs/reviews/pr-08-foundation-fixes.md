# Foundation fixes from the PR #1 review (PR #2)

Branch: pr/08-foundation-fixes · Rounds: 2
Reviewed-SHA: a87e3583b53e7f3685d1100b938e964613730d6b

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- ci.yml:50 — review-gate checks the PR head, so a main change to the same code since the branch point is not re-reviewed; `verify` still builds and tests the merge ref.
- contracts_spec.rs:65-67 — `requires_alone_works` cannot fail (the splice is covered through the `ensures` tests).
- automerge.yml:2-4, CLAUDE.md:16, AGENTS.md:51,75 — name `lock-guard`, `tla`, `kani`, which arrive in later PRs.
- automerge.yml:23 — "Only this repo's own ci.yml counts" overstates: a same-repo PR's edited ci.yml still runs. Follow-up owed: skip automerge for PRs that touch `.github/`, `.claude/`, AGENTS.md or CLAUDE.md.

### Verified
Gate simulated in 11 cases (pass; late code commit fails; report not written in PR fails; SHA not an ancestor fails; main advanced passes; main merged after review fails). CI on a87e358: `verify` green; review-gate checks out the PR head. fmt, clippy `-D warnings`, 8 tests pass.

## Critic report (round 2)

### Reviewer findings
- All four kept as non-blocking (see above).

### Missed by the reviewer
- ci.yml:39-41 — stray blank lines between jobs (cosmetic).

### Required changes for the implementer
None

## Implementer response
- Round 1 required change (critic): review-gate compared against `refs/pull/N/merge`, so it failed whenever main moved. Fixed in a87e358 by checking out `pull_request.head.sha`.
- Round 1 reviewer item "a same-repo PR can rewrite ci.yml" deferred by the critic to a follow-up PR.

Final verdict: MERGE
