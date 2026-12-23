# Review: a solid style next to braille

Branch: pr/37-solid-style · Rounds: 2

Reviewed-SHA: d906008b9fe9091b9565884dec4c30a97ce0de01

## Reviewer findings
- Round 1, blocking, fixed: a `focusin` handler moved the menu under the finger, so taps on some menu links did nothing. It now acts only on keyboard focus.
- Round 1, non-blocking, fixed: no focus ring on the switch in forced colours; Space did nothing on the switch when reached by Tab; an outdated comment and README line.
- Round 2: nothing. All 100 menu links tried at four sizes opened; nine bugs planted in `app.rs` were caught.

## Confirmed by the critic
- 30 of 30 menu taps in solid opened the right link and kept the style; Tab brings every menu link into view.
- Solid lights whole squares only, exactly the dots of braille. Switch, address, menu links and Back agree; old and unknown modes open in braille.
- Five planted bugs in `app.rs` were caught.

## Added by the critic, not required
- No committed test covers the page's side of the style. `smoke.mjs` could try `mode=solid` in a later PR, which the owner merges by hand.
- Safari, Firefox and real phones are untested.

## Required changes
None

Final verdict: MERGE
