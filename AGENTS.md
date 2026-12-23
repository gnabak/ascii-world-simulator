# AGENTS.md

How to work in this repository, for AI agents and humans. Read it all before changing anything.

## What this is

ascii-world-simulator: physics and maths simulations rendered as text, in Rust. The website (WebAssembly on GitHub Pages) comes first; a terminal app is planned for v2/v3.

```
crates/
  ascii-contracts/    #[requires]/#[ensures] attributes (proc macro)
  ascii-render/       Raster, View, encoders, CellGrid. No physics.
  ascii-core/         Experiment trait, Runner, params, integrators, RNG. No IO.
  ascii-experiments/  The experiments, their acceptance checks, golden frames.
  ascii-cli/          Headless runner: frames, metrics, checks as text.
  ascii-web/          The website: Dioxus page, Rust/UI components, canvas.
spec/tla/             TLA+ models, checked with TLC in CI.
xtask/                cargo xtask lock | lock-guard | bless | verify
docs/reviews/         Reviewer + critic report for every PR.
```

Dependencies point one way: `ascii-web`, `ascii-cli` → `ascii-experiments` → `ascii-core` → `ascii-render`. Nothing below the frontends does IO.

## Commands

| Task | Command |
| --- | --- |
| Everything CI's `verify` job runs | `cargo xtask verify` |
| Tests | `cargo test --workspace` |
| One frame as text | `cargo run -p ascii-cli -- snapshot ball --tick 600 --mode braille` |
| Frames + metrics over time | `cargo run -p ascii-cli -- run ball --ticks 2400 --every 240 --format jsonl` |
| Acceptance checks | `cargo run -p ascii-cli -- check` |
| Website, then its browser test | `crates/ascii-web/build-site.sh dist && node crates/ascii-web/smoke.mjs dist` |
| Regenerate golden frames | `cargo xtask bless`, then add a `Golden: <why>` line to the commit message |
| TLA+ model | `java -cp tla2tools.jar tlc2.TLC -config spec/tla/Runner.cfg spec/tla/Runner.tla` |
| Kani proofs | `cargo kani -p ascii-render -Z function-contracts` |

Use `ascii-cli` to see what you changed. Frames are plain text, so read them directly; no screenshots are needed.

## Contracts: the rule that matters most

Functions carry preconditions and postconditions:

```rust
#[requires(len >= 2)]
#[ensures(|i: &usize| *i < len)]
pub fn ramp_index(v: f32, len: usize) -> usize { ... }
```

- `requires` is the caller's obligation; `ensures` is the function's. Both are checked at runtime in every debug build and test, and proven by Kani where a proof exists.
- **Contracts, files under `crates/*/tests/`, `checks.rs` files and `spec/` define expected behaviour. Do not weaken, delete or rewrite them to make your change pass.** Change the implementation until it satisfies them.
- `contracts.lock` records every contract and a hash of every protected file. CI fails if it is stale (`lock --check`), and `lock-guard` fails a PR that changes or removes an existing line. Adding new contracts, tests and test files is fine; regenerate the lock with `cargo xtask lock` and commit it.
- If a contract or test is genuinely wrong, stop. Explain why in the PR and leave it for the owner, who approves with the `spec-change-approved` label.
- User input (URL queries, sliders, CLI flags) is validated and returns `Result`. Never let it reach a `requires`.

## Determinism rules (ascii-core and experiments)

- `f64` for state. Use `ascii_core::math` (backed by `libm`) for `sin`, `cos`, `exp`, `atan2`.
- All randomness comes from `Pcg32` seeded by the run's seed.
- No `HashMap`/`HashSet` iteration in simulation code. No clock, no threads.
- Same params + seed + tick count ⇒ bit-identical `state()`. Golden frames and `state_hash` rely on this.

## Adding an experiment

1. Copy `crates/ascii-experiments/src/ball/` to a new folder; rename.
2. Implement `Experiment`; keep `invariant()` honest and cheap.
3. Write acceptance checks in `checks.rs` first, from the spec's acceptance criteria. Run them and watch them fail.
4. Implement until `cargo run -p ascii-cli -- check <id>` passes.
5. Add it to `REGISTRY`, with its category, and `checks_for` in `src/lib.rs`. The conformance tests then cover it automatically.
6. `cargo xtask bless`, then `cargo xtask lock`, then `cargo xtask verify`.

## Pull requests

Small and focused: one crate or one concern per PR. Branch names follow `pr/NN-short-slug`.

Every PR goes through the review loop described in `CLAUDE.md` and leaves its report in `docs/reviews/pr-NN-short-slug.md`. The `ci` workflow (`verify`, `tla`, `lock-guard`, `review-gate`) must pass; the `automerge` workflow then merges the PR, except a PR that changes CI, agent instructions or configuration, build and check tooling or the root `Cargo.toml` (`.github/scripts/needs-owner-merge.sh`), which the owner merges by hand.

## Definition of done

- `cargo xtask verify` passes locally.
- New behaviour has a test or acceptance check written before the implementation.
- No contract or protected test was weakened.
- The review report ends with `Final verdict: MERGE`.
