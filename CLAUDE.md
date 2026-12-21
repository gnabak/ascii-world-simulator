# CLAUDE.md

Read `AGENTS.md` first: it has the repo map, commands, the contract rules and the definition of done. This file adds the Claude-specific pull-request loop.

## Pull-request loop

The implementer (the main Claude session) ships work as small, focused PRs. Every PR goes through this loop before it may merge:

1. **Implement** on branch `pr/NN-short-slug`: tests or acceptance checks first, then the code. Run `cargo xtask verify`.
2. **Open the PR** with `gh pr create`. The body says what changed and why, and how it was verified.
3. **Reviewer.** Spawn the `reviewer` agent (`.claude/agents/reviewer.md`) with the PR number. It writes a report of findings.
4. **Critic.** Spawn the `critic` agent (`.claude/agents/critic.md`) with the PR number and the reviewer's report. It checks the review itself: findings that are wrong or unimportant are dropped, and anything the reviewer missed is added. Its output is the final report.
5. **Back to the implementer.**
   - If the final report lists required changes: fix them on the same branch, then go back to step 3. Stop after 3 rounds and ask the owner.
   - If the final report lists nothing: write it to `docs/reviews/pr-NN-short-slug.md` with a `Reviewed-SHA:` line naming the commit that was reviewed, ending with the line `Final verdict: MERGE`. Commit only that file, and push.
6. **Auto-verify and merge.** The push re-runs `ci` (jobs `verify`, `lock-guard`, `tla`, `review-gate`). When `ci` succeeds on a PR into `main`, the `automerge` workflow merges it, deletes the branch and starts the Pages deploy. If a check fails, fix it and return to step 3. A PR that touches `.github/`, `.cargo/`, `xtask/`, the root `Cargo.toml`, `.mcp.json`, any `.claude/` folder or `AGENTS.md`/`CLAUDE.md`/`CLAUDE.local.md` at any depth, or the site's build and smoke scripts, or whose file list may be incomplete (3000 or more changed files, or a count that does not match), is not auto-merged: after `ci` passes, automerge comments and the owner merges it by hand (`.github/scripts/needs-owner-merge.sh`). Tell the owner when a PR is waiting.

Open each PR against `main` only after the previous one has merged, so every PR's diff is its own work.

The report file format is in `docs/reviews/README.md`.

## Rules for Claude in this repo

- Implementer (main session) only: work in ponytail mode (`.claude/skills/ponytail/`, level full), meaning the smallest complete change, with each reply ending on what was skipped and any risk. AGENTS.md and the rules below take precedence (tests first, contracts and doc comments kept), and the reviewer and critic agents keep their exact output formats.
- Never edit `contracts.lock` by hand, never add `spec-change-approved` yourself, and never weaken a contract or protected test to get green. If one seems wrong, say so in the PR and stop.
- Keep PRs small: one concern, ideally under ~400 changed lines excluding generated files.
- Use `ascii-cli` output (plain text) to check visual changes; include before/after frames in the PR body when a frame changes.
- The spec lives in the Claude Doc "ASCII lab — base spec". When code and spec disagree, raise it rather than silently picking one.
