# Review: website redesign

Branch: pr/36-site-redesign · Rounds: 3

Reviewed-SHA: 6302627a53b0fee2f60a8ec7af9ff5bea29138e4

## Reviewer findings
- Round 1, blocking, fixed: a vertical swipe that began on a slider changed the setting and could restart the run.
- Round 1, blocking, fixed: Space after clicking a button pressed it again instead of pausing.
- Round 1, non-blocking, fixed: README font lines, the minimum of `lift()`, canvas sizing, 44 px checkbox.
- Round 2, blocking, fixed: slanted swipes counted as drags.
- Round 2, non-blocking, fixed: a second finger on a slider.
- Non-blocking, under Limits in the PR: no committed browser test, `smoke.mjs` does not check the new font, the wave tank's energy overflows its cell at 360 px.
- Round 3: nothing.

## Confirmed by the critic
- Swipes every 5° from 0° to 90° never changed a value while the page scrolled; drags and taps apply on every slider.
- Text contrast 10.4:1 or better; no simulation dot under 3:1 in one frame of each experiment. Old mode links, bad links, copy link and reduced motion work.

## Added by the critic, none required
- `style.css:61`: tabbing to a menu link that is partly in view does not bring it fully in on narrow screens.
- `style.css:187`: slider tracks disappear in forced-colours mode; thumbs, labels and values stay.
- Safari, Firefox and a real phone are untested; try a slider on an iPhone after the deploy.

## Required changes
None

Final verdict: MERGE
