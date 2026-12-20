# ascii-web: browser app state and WASM bindings (PR #9)

Branch: pr/07-web-crate · Rounds: 2
Reviewed-SHA: 715e01cbec5eb67343ff6d3dc0be33f68e930e29

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- Nothing tests that `resize` stores `cell_aspect`, or that `step_once`/`reset`/`reseed`/`set_param` redraw (each `frame` redraws anyway).
- `MAX_GRID_SIDE` repeats the 1024 in `Runner::render`'s `requires`.
- Doc comments missing on several public methods.
- HUD metrics, `json_str` escaping, `params_json` values and duplicate-key handling are untested.

### Verified
11/11 web tests on a fresh target; `xtask verify`, `lock --check`, lock-guard, `ascii-cli check`, fmt and clippy pass. CI at the head: `verify` (with the WebAssembly build), `lock-guard` and `tla` pass. Round-1 blockers all killed by tests (weak aspect guard, swapped cols/rows, BGR, zeroed fg/bg, transposed chars, `advance` returning 0).

## Critic report (round 2)

### Reviewer findings
- Round-1 changes confirmed on a clean copy; the survivor tally is 10 of 32 (one equivalent: `.min(1.0)`), not 9; no verdict changes.
- All surviving mutants kept as non-blocking: the code is correct today; tests go in a new file in the page PR.

### Missed by the reviewer
- The JSON test checks prefixes only; add a parse-based test in the page PR.
- HUD prints integer metrics with 3 decimals.
- `query_get` does not percent-decode; the page must pass `location.search` through unchanged.
- Protected-file changes are only the expected ones (3 contract lines and the `web_spec.rs` hash).

### Required changes for the implementer
None

## Implementer response
- Round 1: `resize` requires `App::valid_size` (sides 1..=`MAX_GRID_SIDE`, aspect in `CELL_ASPECT_MIN..=CELL_ASPECT_MAX`); `lib.rs` calls `try_resize` so page input never reaches a `requires`; `frame` ensures the drawn size and the tick cap; tests pin row-major `chars` and `0xRRGGBB`/`NO_COLOR` colours cell by cell at 37x11, refused sizes and aspects, frames advancing, and the controls' effects; draw at start and after resize; unused `insta` removed.

Final verdict: MERGE
