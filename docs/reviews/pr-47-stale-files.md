# Site: recover when old cached files meet a new version

Branch: pr/47-stale-files · Rounds: 2
Reviewed-SHA: e07548c9bdd5b96476c84f01b4b7bd4b14e75c2a

## Reviewer report: pr/47-stale-files

### Blocking
None

### Non-blocking
None

### Verified
- Reviewed the whole diff at e07548c: 2 files, +39/-3, one concern. No contracts, protected tests, `checks.rs` or `spec/` files are touched. The `smoke.mjs` changes only add checks.
- `smoke.mjs`: `smoke ok: 719 checks`, including the new old-`ascii_web.js` and old-`ascii_web_bg.wasm` cases.
- `cargo xtask lock --check`: up to date. `cargo run -p ascii-cli -- check`: all checks passed.
- Both round 1 findings are fixed. In Chromium: wasm always 404: the page loads twice, then shows the message, with no reload loop. Connection dropped: message at once. Refresh that never answers: message after 20 s. `sessionStorage` blocked: message at once.
- The files under `pkg/snippets/` are not in the refresh list. Their folder names carry a hash, so this is not a finding (by reading, not tested).
- Not run: `cargo xtask verify` (the implementer reports it passed on the previous commit) and `cargo test` (no Rust changed). Only Chromium was tested.

## Critic report: pr/47-stale-files

### Reviewer findings
- No findings reported: kept, the diff bears this out.
- "The new test was not re-run against the old `index.html`": gap closed. With `origin/main`'s `index.html` the test fails ("an old ascii_web.js stops the page"), and also if only `cache: "reload"` is removed.
- `pkg/snippets/` not in the refresh list: dropped, the folder names carry a hash.

### Missed by the reviewer
- `crates/ascii-web/smoke.mjs:197` No committed test covers "at most once a minute" or a file that is really missing. With the guard line deleted, smoke still passes, while a wasm that always returns 404 made the page load 200 times in 5 s. The shipped code is correct: the same probe gave 2 loads, then the message. A case with a wasm that always returns 404 would cover both. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- Round 1 (reviewer only; its two non-blocking findings were fixed before a critic ran): the refresh now gives up after 20 s, and the once-a-minute mark is set only after the files arrive, so a lost connection does not block a retry.
- Not done: the 404 test the critic suggests.

Final verdict: MERGE
