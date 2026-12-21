# Double pendulum experiment: ghosts, trail, metrics, acceptance checks (PR #13)

Branch: pr/13-pendulum-experiment · Rounds: 3
Reviewed-SHA: eb59e7736e9acec2fc90838a1680f17444b8c973

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- The HUD check covers 1 and 8 substeps only; hiding `substeps` at 2 is not caught, though the PR body says g 9.86 shows it.
- Drawing mutants still survive (for example, the trail not cleared when only l2 changes); listed as follow-ups.

### Verified
All five round-2 changes present: the corner sweep covers 16 mass/length corners × g 9.81 and 20 × three near-upright starts × 60 s; the HUD hides `substeps` at the defaults and shows the right count at the stiffest corner; m1, m2, l1, l2 and g each change live keeping θ bit-equal and ω within 1e-9; a live change does not thaw frozen runs; `PROXY_REF` is documented. `contracts.lock` only adds lines; determinism unchanged. All tests and `ascii-cli check` pass on a fresh target. 32 mutants: 24 killed (all eight named in round 2 among them); 6 survivors change the substep rule but still keep RK4 under 0.1% at every corner, 1 is equivalent, 2 are the gaps above. CI at the head: `verify`, `lock-guard` and `tla` pass.

## Critic report (round 3)

### Reviewer findings
- The HUD threshold gap and drawing mutants kept as non-blocking; PR-body wording already fixed.

### Missed by the reviewer
- The `corners` check name says the HUD shows substeps "only when above 1", but only 1 and 8 are tested; cover 2 in a later test file.
- `substeps`' postcondition is always true after the clamp (documentation only).
- A live change of g keeps the momenta exactly in code, but the check only pins ω within 1e-9.

### Required changes for the implementer
None

## Implementer response
- Round 1: parameter-dependent substeps (1 at the defaults, up to 8 at stiff corners) instead of narrower sliders; the HUD shows `substeps` above 1; g, damping and integrator changes keep momenta bit-exact; new corner-sweep check; checks for live integrator and damping changes, reset clearing a blow-up on the same pendulum, the drift formula, no false freezes, exact ghost starts and the gap over both angles every tick.
- Round 2: the corner sweep widened to g 9.81 and 20, three starts and 60 s; HUD `substeps` absent at the defaults and correct at the stiffest corner; each mass and length changed live on its own; frozen runs stay frozen through live changes; `PROXY_REF` named and documented.

Final verdict: MERGE
