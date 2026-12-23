# Menu grouped by category: Physics, Maths, AI, Algorithms

Branch: pr/39-categories · Rounds: 1

Reviewed-SHA: 264ec260cc0dee7f56805177aaed68da1245061c

## Reviewer report: pr/39-categories

### Blocking
None

### Non-blocking
- crates/ascii-web/style/page.css:268 In forced colours, keyboard focus on the current experiment's link cannot be seen: this rule overrides `a:focus-visible`. Unchanged from main. Fix: `nav a[aria-current]:not(:focus-visible)`.
- crates/ascii-web/src/page.rs:224-231 The global shortcuts still act while the menu is open: `s` on a menu link replaced the seed, and Space after opening the menu by mouse pauses instead of closing it.
- crates/ascii-web/src/page.rs:324 On a phone, the tap that closes the menu also activates whatever is under it.
- crates/ascii-web/src/page.rs:324 Tabbing past the last link leaves the menu open.
- crates/ascii-web/smoke.mjs:278 The layout check does not compare the menu with its button.
- crates/ascii-core/src/experiment.rs:111 `Category::title` has no doc comment.

### Verified
- Tests of `ascii-core`, `ascii-experiments` and `ascii-web`, `ascii-cli check`, `lock --check`, `lock-guard origin/main`, clippy and fmt pass. `xtask verify` was not run as a whole.
- `build-site.sh` and `smoke.mjs`: ok, 615 checks. The removed smoke checks covered only the old scrolling row.
- Own browser script: the menu under its button on a phone, also when the page scrolls; short windows; keyboard; accessibility tree; forced colours; the position used without CSS anchors.
- Not verified: Safari, Firefox, a real phone, the back-forward cache.

## Critic report: pr/39-categories

### Reviewer findings
- Focus on the current link in forced colours — kept as non-blocking: reproduced; the PR does not touch this rule.
- Shortcuts while the menu is open — kept as non-blocking: reproduced; the handler is unchanged and its Space rule is deliberate.
- The closing tap also activates what is under it — dropped: the browser's standard behaviour for `popover="auto"`, and nothing is lost.
- Tabbing past the last link leaves the menu open — dropped: standard popover behaviour, and Escape closes it.
- Layout check against the button — kept as non-blocking: the build is correct at the six sizes tried.
- `Category::title` without a doc comment — dropped: style preference.

### Missed by the reviewer
- crates/ascii-web/smoke.mjs:257-265 Closing by a press outside is not tested; it works in Chrome, checked by hand — non-blocking

### Required changes for the implementer
None

## Implementer response
- No changes requested. The kept suggestions are left for a later PR.

Final verdict: MERGE
