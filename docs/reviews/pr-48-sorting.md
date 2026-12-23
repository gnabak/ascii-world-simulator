# Sorting: five algorithms put the same bars in order, step by step

Branch: pr/48-sorting · Rounds: 2
Reviewed-SHA: 09669544c30369944308d3fda31f1287b50b7771

Round 1 ran on the branch before its PR was opened, while it waited for PR 47. In round 2 the reviewer read 5beecd0; the critic judged 0966954, which only rewords the comment that the reviewer flagged.

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- `sorting/draw.rs:2`: "all turn green once they are in order" is not quite true. They turn green when the algorithm is done, which can be well after the bars are in order.
- `sorting/checks.rs:200`: the shuffle check does not catch the classic biased shuffle, `below(count)` instead of `below(place + 1)`. The code itself is a correct Fisher-Yates.

### Verified
- All 12 sorting checks, `lock --check`, and the golden, conformance and categories tests pass. The full suites and the smoke test were not re-run.
- Round 1 fixes, each by planting the bug again: bubble sort without its early stop, swaps of a bar with itself, no gap between bars, an uneven shuffle (two of three variants), a swap counted as one write. All caught, and so is a rest that is one tick short.
- The blurb is true at 30 bars. Average comparisons over 200 seeds, shuffled to nearly sorted: bubble 418 to 57, insertion 241 to 31, quick 127 to 401. The effect is weak at 8 bars (quick 17 to 25).
- `contracts.lock` only gains two lines; no existing check, contract or golden frame changed.
- Deterministic: only seeded `Pcg32`; no clock, no `HashMap`.
- All five algorithms match their comments. Not compared with the spec document.

## Critic report (round 2)

### Reviewer findings
- `draw.rs:2` — dropped: right, but already fixed in 0966954.
- `checks.rs:200` — kept as non-blocking: planted again, and all 12 checks still pass. The shipped code is correct, and the check does catch `below(place)`.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1 (blocking): the blurb was false for reversed bars, and no check covered bubble sort's early stop; both fixed. Also: "bars moved" is now "writes", with a comment on merge sort; checks for self-swaps, the gap between bars and an even shuffle; a truer comment in `draw.rs`.
- Round 2: the comment on when the bars turn green. The gap in the shuffle check is left as it is.

Final verdict: MERGE
