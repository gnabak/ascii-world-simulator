# Dot-colour tests cover every experiment

Branch: pr/44-dot-colour-tests · Rounds: 1
Reviewed-SHA: 1eb336f1d5d3de7844ec15ac1a0415d9a55024e7

## Reviewer report (on dad2ee3)

### Blocking
None

### Non-blocking
- `crates/ascii-web/tests/web_paint.rs:8`: "covered by itself" can be read as "covered alone".

### Verified
- Only `web_paint.rs` and its hash line in `contracts.lock` change; every assertion, tick count and picture size is the same.
- Coverage is not weakened: `REGISTRY` holds all six formerly listed ids plus swarm. An experiment dropped from `REGISTRY` would no longer fail here, but `smoke.mjs:26` lists all seven by hand.
- The 4 tests pass. With the swarm's colours set to black the new test fails and the old one passes.
- `lock --check` is up to date and all acceptance checks pass.

## Critic report (on 1eb336f)

### Reviewer findings
- `web_paint.rs:8` — dropped: fixed in 1eb336f, which changes only that comment and its hash line

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Reworded the comment, in 1eb336f.

Final verdict: MERGE
