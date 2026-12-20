# Website: the page, Pages deploy and a wasm smoke test (PR #10)

Branch: pr/08-web-page · Rounds: 2
Reviewed-SHA: 4bf49e7bcafb7fa634b508541b88e7db8e4cd49e

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- The smoke test does not catch a wrong named import, a renamed `glyphs.js` export or a wrong `pkg` path (each gives a blank page).
- `showError` uses `getElementById`, not `$`, so the id check skips it.
- `replaceState` on every slider input; Safari's rate limit then shows "invalid" while dragging.
- `version.txt` is read without cache-busting (Pages `max-age=600`, loop gives up after 300 s).
- `xtask verify` does not build or smoke-test the site.
- Still open from round 1: canvas border in the size, range step snapping 9.81 to 9.8, shortcuts ignore modifier keys, `--dim` contrast below 4.5:1.

### Verified
web tests 3 + 11 on a fresh target; `xtask verify`, `lock --check`, lock-guard (only the new `web_page.rs` line), `ascii-cli check`, fmt and clippy pass. CI at the head: `verify` logged `smoke ok: 15 elements, 22 binding methods, frame 60x20` against the real bindings. JS mutants: syntax errors, missing binding methods, `type="module"` dropped, script removed and missing elements are killed. pages.yml can deploy only `main`; the automerge dispatch passes its guard; Pages permissions are on the deploy job only.

## Critic report (round 2)

### Reviewer findings
- Round-1 required changes confirmed.
- All open items kept as non-blocking; build-site.sh cwd / `rm -rf` dropped (cargo fails first; a dangerous path is operator error).

### Missed by the reviewer
- The bad-link error path, starting paused under reduced motion, and `main()` running are checked only by reading the code; CI has no browser harness.

### Required changes for the implementer
None

## Implementer response
- Round 1: the site build and smoke test run in `ci`'s `verify` job, so automerge waits for them; pages.yml only builds and deploys `main`, with Pages permissions on the deploy job and a live check that the served `version.txt` is this commit; smoke.mjs checks that `main.js` and `glyphs.js` parse as modules, that every `app.`/`WebApp.` call exists on the real bindings, and that `index.html` loads `main.js` as a module; a bad shared link shows a lasting error and keeps its URL; `build-site.sh` is shared by CI, Pages and the README.

Final verdict: MERGE
