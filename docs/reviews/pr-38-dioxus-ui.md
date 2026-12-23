# Website in Dioxus with Rust/UI components; every dot in its own colour

Branch: pr/38-dioxus-ui · Rounds: 2

Reviewed-SHA: c1228ca6b01d8c1cc052c6121256b0f1adea01f7

## Reviewer report: pr/38-dioxus-ui

### Blocking
None

### Non-blocking
- crates/ascii-web/smoke.mjs:73-89 The check of the canvas label that ran for every experiment is gone; the new exact check covers only `ball`. All seven views have a correct label today.
- crates/ascii-web/src/page.rs:466 `aria-keyshortcuts` is `"- +"`, but `+` also joins key combinations in that attribute. ARIA may want `Plus`; not checked against the spec.

### Verified
- A clean rebuild is byte-identical; `cargo test -p ascii-web`, `lock-guard`, `verify` and `tla` pass; `contracts.lock` only gains lines.
- The canvas label follows pause and restart in all experiments, and a paused, idle page makes no DOM changes.
- A script or wasm file that is missing or broken shows "The page failed to start".
- The new browser checks fail on the round 1 build, for the shortcuts, the label and the message.
- 250 random actions per experiment without a panic; swipes, taps and drags agree with the address on a slowed CPU; nine window sizes and pixel densities redraw correctly.
- Not tested: Safari, Firefox, a real phone, a screen reader. `pages.yml` was read, not run.

## Critic report: pr/38-dioxus-ui

### Reviewer findings
- Label check only for `ball` — kept as non-blocking: every experiment shares the same label code, and the label was right in all seven views after pause, step, setting, restart and reseed.
- `aria-keyshortcuts` `"- +"` — kept as non-blocking: the shortcuts and their visible hints work.

### Missed by the reviewer
- PR description: the wasm is about 323 KB with gzip, not 328 KB — non-blocking

### Required changes for the implementer
None

## Implementer response
- Round 1, blocking, fixed: the canvas's `aria-label` went stale while the simulation was paused or slow. It now follows the clock, with a browser check that fails on the old code.
- Round 1, non-blocking, fixed: no message when `ascii_web.js` does not arrive; the speed slider's `aria-keyshortcuts`; no edge on Pause in forced colours; no browser check of the side-by-side pendulum, `-`, `r` or failed loading; outdated comments in `app.rs`.
- Round 2: the size in the PR description is corrected. The two other suggestions are left for a later PR.

Final verdict: MERGE
