# Foundation: workspace, contract attributes, CI and the review loop (PR #1)

Branch: pr/01-foundation · Rounds: 1

Merged by the owner before the loop finished. The required changes below are made in PR #2 (`pr/08-foundation-fixes`).

## Reviewer report

### Blocking
1. .github/workflows/automerge.yml:23 — merge condition does not check the run came from this repo (not a fork) or from .github/workflows/ci.yml; a fork PR or a PR that rewrites ci.yml / adds a workflow named "ci" could get merged. Fix: require workflow_run.head_repository == repository and workflow_run.path == .github/workflows/ci.yml; in the merge step refuse cross-repo PRs, authors not on an allow-list, and PRs touching .github/, .claude/, AGENTS.md, CLAUDE.md or protected paths unless owner-applied spec-change-approved (verify who applied it).
2. .github/workflows/ci.yml:52-54 — review-gate isn't bound to a commit; commits pushed after the report pass the gate unreviewed. Fix: report carries `Reviewed-SHA: <sha>`; gate fails if `git diff --name-only <sha>..HEAD` lists anything but the report; fetch-depth 0.
3. crates/ascii-contracts/src/lib.rs:48-59 — `#[requires]` nests the body as `{ ...; #body }`; for single-expression bodies rustc emits `unused_braces` (reproduced), which -D warnings would fail. Fix: splice body.stmts; add a requires-only test.
4. crates/ascii-contracts/tests/contracts_spec.rs:69-75 — `early_return_and_question_mark_still_check_postconditions` cannot fail (postcondition trivially true on those paths). Fix: should_panic tests where early return and `?` each violate the ensures.
5. Cargo.toml:12 — rust-version 1.85 but lib.rs:138-141 uses let-chains (stable in 1.88). Fix: 1.88 or rewrite.

### Non-blocking
- lib.rs:85-87 old() captured before precondition when requires is above ensures (index panic instead of precondition violation). Document order or re-emit.
- lib.rs:99 by-value `mut` params seen post-body in ensures; differs from Kani. Document/reject.
- lib.rs:49,106 cfg(debug_assertions) removes conditions in release: unused-variable warnings, contracts not type-checked. Use `if cfg!(debug_assertions) && !(cond)`.
- contracts_spec.rs:51-67 `cargo test --release` fails 3 tests. cfg_attr ignore or document.
- contracts_spec.rs:63-67 old test alone would also pass if old captured exit value; add explicit passing case.
- lib.rs:19-22,64,124 cfg(kani) output never built/tested; AGENTS.md overclaims.
- lib.rs:90-94 `impl` detection textual; `&mut T` return gives opaque error; emit compile_error!.
- ci.yml:1-3 stale header comment.
- automerge.yml:2-3, AGENTS.md:28,51,75,79, CLAUDE.md:15 refer to jobs/tools that arrive later; mark as later.
- docs/reviews/README.md:3 says "last line" but grep -qx matches any line; use tail -n1.
- automerge.yml:47 merges against current main, not tested base; consider mergeStateStatus/base SHA or "up to date" in ruleset.
- automerge.yml / ci.yml: workflow_run only from default branch (PR #1 merged by hand); GITHUB_TOKEN merges don't fire push so ci doesn't run on main after automerge.
- .claude/settings.json:20 deny pattern with `:*` mid-string likely doesn't match; gh api bypasses; label needs server-side applier check.
- CODEOWNERS only enforced if ruleset requires code-owner review; then automerge blocks on test-path PRs.

### Verified
fmt pass; clippy pass; cargo test 5/5 pass; release tests 3 fail (checks compiled out); scratch crate reproductions listed above; xtask/ascii-cli not in this PR.

## Critic report: required changes

- automerge.yml: merge only when the run is this repo's .github/workflows/ci.yml; refuse cross-repository PRs.
- ci.yml review-gate: tie the report to the reviewed commit (Reviewed-SHA) and require it to be written in the PR.
- contracts_spec.rs: should_panic tests where an early return and a ? path break an ensures.
- Cargo.toml: rust-version 1.88.

Downgraded by the critic: unused_braces (cargo fmt rules out one-line bodies). Dropped: the old() exit-value test finding (already covered by satisfied_contracts_are_silent).
