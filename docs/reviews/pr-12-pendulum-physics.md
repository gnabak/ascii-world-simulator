# Double pendulum physics: canonical equations and four integrators (PR #12)

Branch: pr/12-pendulum-physics · Rounds: 2
Reviewed-SHA: bc89e973fe1a67ef0724ca4d5297828d0a142e9b

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- The normal-mode test checks ω but not the mode shapes; a shape ×1.2 mutant passes (larger shape errors fail).
- Two rustdoc private-link warnings (`implicit_split`, `solve`).
- The module doc credits halving with the energy bound; `implicit_split`'s doc says the opposite.
- No doc comments on `State::is_finite`, `Integrator::ALL`, `System::is_valid`.

### Verified
No std trig left: all `sin`/`cos` go through `ascii_core::math` (only IEEE `sqrt` remains). Tests pass in debug and release (lib 1, conformance 6, golden 1, pendulum_physics 10); `xtask verify`, `lock --check`, lock-guard and `ascii-cli check` pass. Mutants killed by the protected tests include rod-length and gravity swaps, explicit Verlet θ and symplectic-Euler p updates, `k2 = m2·g·l1` (by the new unequal system), the missing near-predictor check and a wrong mass-matrix term; RK4-instead-of-splitting is killed by the unit test. CI at the head: `verify`, `lock-guard` and `tla` pass.

## Critic report (round 2)

### Reviewer findings
- Mode shapes, rustdoc warnings, module wording and missing docs kept as non-blocking (the shape check can go in a new protected test file later).
- The PR-body wording point dropped: the body already says the halving test is a unit test.

### Missed by the reviewer
- Symplectic Euler's `try_step` and the RK4 fallback can return a non-finite state; the experiment PR must check finiteness before each step.
- A failed step can cost up to about 2¹¹ `try_step` calls plus 1024 RK4 steps; the experiment PR should cap physics work per frame, ghosts included.

### Required changes for the implementer
None

## Implementer response
- Round 1: every `sin`/`cos` goes through `ascii_core::math` (AGENTS.md determinism rules); the normal-mode test adds m1 = 3, m2 = 0.5, l1 = 0.4, l2 = 1.7; the split-in-half test moves to a unit test so the protected file does not require the solver to fail; doc comments fixed for damping (a drag on each angle's rate) and for splitting (weakens the long-time guarantee on split steps).

Final verdict: MERGE
