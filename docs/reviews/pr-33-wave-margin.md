# Wave tank: absorb long waves too, and push at mid-step

Branch: pr/33-wave-margin · Rounds: 1
Reviewed-SHA: 0158ce9a3f699fa1582c9096e8c4573c29bfd1a9

## Reviewer report (on f025047)

### Blocking
None

### Non-blocking
- Golden reason: the drive runs half a step ahead, not later, and the wider margin is the main cause of the change.
- `waves/mod.rs:289`: slit scenes at long wavelengths still differ from a 30 cm margin (3.6% at 3 cm, 15% at 8 cm; 4.1% and 40% with the old margin).
- `waves/mod.rs:289`: the level settles more slowly after the speed is lowered.
- `waves_margin.rs:9`: "at every wavelength" claims more than is tested.

### Verified
- The PR's table reproduced; ripple 0.39 to 1.22% at three speeds and six wavelengths. Stable at c = 40 for 180 s. Rain, level and closed tank as on main. Stability figure 3.58 correct.
- 1.87 ms per 160x50 braille frame against 1.55. `lock --check` and `lock-guard origin/main` pass. CI: verify, tla and lock-guard succeed.

## Critic report (on 0158ce9)

### Reviewer findings
- All kept as non-blocking and resolved. The wider margin changes the field by 11.1%, the half step by 1.8%.
- The shortened test fails for each of the five bad margins listed, and on main's code.

### Missed by the reviewer
- PR body: "within 0.03 after about 30 s" does not hold in the default scene, which takes about 40 s, much as on main — non-blocking.
- `waves_margin.rs`: only the one-source scene at the default speed is protected, as the PR states — non-blocking.
- CI on 0158ce9: verify, tla and lock-guard succeed.

### Required changes for the implementer
None

## Implementer response
- PR body and `Golden:` line corrected, test narrowed to the ends of the slider with an exact claim, limits added; the settling sentence now follows the critic's measurement.

Final verdict: MERGE
