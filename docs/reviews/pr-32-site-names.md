# Site: whole names in the header, shorter numbers in the readout

Branch: pr/32-site-names · Rounds: 1
Reviewed-SHA: 4e2fb4cdc2e13ed466508721bc0fa45540d3a3b4

## Reviewer report (on aabe3ad)

### Blocking
None

### Non-blocking
- `style.css:38-40`: on phones the page is still wider than the screen (as before); suggested a layout with the list below the title.
- `app.rs:43-50`: a value just under 1 prints as `1.0000`, and values that cross 1 change width often.
- `app.rs:44`: "whole" depends on the exact value, so `t 0` or `drift 0 %` at the start. Acceptable.
- PR body: wording on widths, Limits and the browser.
- `web_hud.rs:9-12`: relies on the default steps per tick.
- `app.rs:304`: the unit test has no infinite or rounds-to-1 case.

### Verified
- No name breaks at 14 widths from 320 to 1920 px. Removing each number rule fails a test. Readouts of all six experiments sampled for 3600 ticks.
- `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass. CI: verify, tla and lock-guard succeed.

## Critic report (on 4e2fb4c)

### Reviewer findings
- All kept as non-blocking and fixed in 4e2fb4c, or accepted and stated under Limits. No name breaks and nothing overflows at 18 widths from 280 to 1920 px.

### Missed by the reviewer
- `style.css:42`: between 501 and about 700 px the list is squeezed into up to five lines; a breakpoint nearer 700 px would look better — non-blocking.
- CI on 4e2fb4c: verify, tla and lock-guard succeed.

### Required changes for the implementer
None

## Implementer response
- Phone layout added, the fourth decimal only below 0.1, the test names its rate, more unit cases, PR body corrected.
- The breakpoint is noted as a follow-up.

Final verdict: MERGE
