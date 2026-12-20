#!/usr/bin/env bash
# Reads changed file paths (one per line) on stdin. Prints the ones that
# change how the repo checks itself (CI, agent instructions, build and check
# tooling) and exits 0 if there are any: such PRs are merged by the owner,
# not by automerge. Exits 1 when none match.
set -euo pipefail
pattern='^(\.github/|\.claude/|\.cargo/|xtask/|AGENTS\.md$|CLAUDE\.md$|crates/ascii-web/build-site\.sh$|crates/ascii-web/smoke\.mjs$)'
grep -E "$pattern"
