#!/usr/bin/env bash
# Reads changed file paths (one per line) on stdin. Prints the ones that
# change how the repo checks itself (CI, agent instructions and config, build
# and check tooling, the root Cargo manifest with its profiles and lints) and
# exits 0 if there are any: such PRs are merged by the owner, not by
# automerge. Exits 1 when none match. Cases: needs-owner-merge.test.sh.
set -euo pipefail
pattern='^(\.github/|\.cargo/|xtask/|Cargo\.toml$|\.mcp\.json$|crates/ascii-web/build-site\.sh$|crates/ascii-web/smoke\.mjs$|crates/ascii-web/package(-lock)?\.json$)|(^|/)(\.claude/|(AGENTS|CLAUDE)(\.local)?\.md$)'
grep -E "$pattern"
