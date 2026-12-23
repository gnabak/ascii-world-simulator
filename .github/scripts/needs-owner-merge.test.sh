#!/usr/bin/env bash
# Cases for needs-owner-merge.sh; run in CI (ci.yml, verify).
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
fails=0
case_() {
  local want=$1; shift
  local got=auto
  printf '%s\n' "$@" | "$here/needs-owner-merge.sh" >/dev/null && got=owner
  if [ "$got" != "$want" ]; then echo "FAIL want $want, got $got: $*"; fails=$((fails + 1)); fi
}
case_ owner .github/workflows/ci.yml
case_ owner crates/ascii-core/src/lib.rs .claude/agents/reviewer.md
case_ owner .cargo/config.toml
case_ owner xtask/src/main.rs
case_ owner Cargo.toml
case_ owner .mcp.json
case_ owner AGENTS.md
case_ owner CLAUDE.md
case_ owner CLAUDE.local.md
case_ owner crates/ascii-core/CLAUDE.md
case_ owner crates/x/AGENTS.md
case_ owner crates/x/.claude/skills/a/SKILL.md
case_ owner crates/ascii-web/build-site.sh
case_ owner crates/ascii-web/smoke.mjs
case_ auto crates/ascii-core/src/lib.rs docs/reviews/pr-11-x.md
case_ auto README.md contracts.lock Cargo.lock
case_ auto crates/ascii-core/Cargo.toml
case_ owner crates/ascii-web/package.json
case_ owner crates/ascii-web/package-lock.json
case_ auto crates/ascii-web/src/page.rs crates/ascii-web/style/page.css
case_ auto docs/AGENTS.md.bak my.github/x xCLAUDE.md notCargo.toml
case_ auto Cargo.toml.bak crates/x.claude/y
case_ auto ""
[ "$fails" -eq 0 ] && echo "needs-owner-merge: all cases pass" || exit 1
