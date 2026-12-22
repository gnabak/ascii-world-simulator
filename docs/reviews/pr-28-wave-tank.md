# Wave tank experiment

Branch: pr/28-wave-tank · Rounds: 3
Reviewed-SHA: 605a97f1368020fba427ce4cb05f8cce9371ef5e

## Reviewer report (round 3, on cdf88c6)

### Blocking
None

### Non-blocking
- `waves/checks.rs:21`: the absorption check allows 0.1% of the energy to stay, while the real figure is about 0.00007%; halving the margin's strength passes.
- `waves/mod.rs:304-307`: the stability comment leaves out the margin's pull: `8·(c·dt/H)² + soak² < 4`, at most about 3.64 at c = 40.
- `waves/mod.rs:281-282`: at 8 cm the waves are longer than the 6 cm margin, and reflections are visible. Worth a line under Limits.

### Verified
- Round 2 findings fixed: in rain the mean level stays within 0.001 of 0 at c = 5, 15 and 40, and removing the margin's pull fails the new check.
- All scenes stable for 120 simulated seconds at c = 40. `cargo xtask verify`, `lock --check` and `lock-guard origin/main` pass. CI: verify, tla and lock-guard succeed.
- The PR body's frame matches `ascii-cli`; all 15 check names match their code.

## Critic report (on 605a97f)

### Reviewer findings
- Rounds 1 and 2 (level rising from the drive or rain, drops by walls adding water, source offset, drive not scaled by damping, overclaiming check name) — blocking, all fixed at head.
- Absorption check too loose — fixed: the limit is 0.001%, and a half-strength margin fails at 0.00629%.
- Stability comment — fixed; 3.64 of 4 confirmed by hand.
- Long waves partly reflect — non-blocking, now under Limits.

### Missed by the reviewer
- `waves/mod.rs:288`: the margin's estimated reflection is about 1% at 3 cm, 11% at 5 cm, 19% at 6 cm, 36% at 7 cm and 57% at 8 cm. A wider margin could follow later — non-blocking.
- `waves/checks.rs:204`: no check covers how long driven waves are absorbed; the name claims only the splash — non-blocking.
- `waves/mod.rs:371`: slit width and spacing restart the water even in scenes that do not use them, as documented — non-blocking.
- 12 of 12 planted bugs made a check fail. CI on 605a97f: verify, tla and lock-guard succeed.

### Required changes for the implementer
None

## Implementer response
- Round 1: the drive no longer raises a closed tank's level, drops by walls add no water, point sources are centred, check names say what is tested.
- Round 2: the margin also pulls the height back to 0, with a check; driven tanks are also checked with damping.
- Round 3: absorption limit, stability comment and Limits line, in 605a97f.
- Follow-ups noted: a wider margin with a long-wave check; restarts from unused settings.

Final verdict: MERGE
