# ascii-world-simulator

Physics and maths experiments rendered as text. Written in Rust, compiled to WebAssembly, and drawn on a canvas in braille or, by choice, solid dots. The page is Rust too: [Dioxus](https://dioxuslabs.com) with components from [Rust/UI](https://rust-ui.com).

**Live:** https://gnabak.github.io/ascii-world-simulator/

The frame below is real output of `ascii-cli snapshot ball --tick 600 --size 48x10`:

```text
    ⡏⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⡇   
    ⡇                                       ⡇   
    ⡇                                       ⡇   
    ⡇                          ⣤⡄     ⣠⡄    ⡇   
    ⡇                          ⠙⠁  ⠠⣶⡆⠙⠃    ⡇   
    ⡇                                       ⡇   
    ⡇                                       ⡇   
    ⡇                                       ⡇   
    ⡇                    ⢠⣄   ⢀⣤⡀           ⡇   
    ⣇⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣘⣛⣀⣀⣀⣈⣛⣁⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⡇   
```

## Experiments

| Id | Category | What it shows |
| --- | --- | --- |
| `ball` | Physics | Bouncing balls under gravity, losing speed at every bounce |
| `pendulum` | Physics | Double pendulum: chaos, and how well each integrator keeps the energy |
| `lorenz` | Maths | Lorenz attractor: tiny differences grow until the runs part |
| `waves` | Physics | Wave tank: slits, interference, reflections and rain |
| `orbits` | Physics | Planets under gravity: calm, colliding, in a figure eight or around two suns |
| `reaction` | Maths | Reaction-diffusion: coral, dividing dots, mazes, holes and waves |
| `swarm` | AI | Flocking birds: separation, alignment and cohesion, two flocks, and a hawk |
| `a-star` | Algorithms | A* finds the shortest way round rocks, a trap or through a maze; a slider turns it into Dijkstra or a greedy rush |
| `sorting` | Algorithms | Bubble, insertion, merge, quick and heap sort on the same bars, one step at a time |

## Try it locally

```sh
cargo run -p ascii-cli -- list
cargo run -p ascii-cli -- snapshot ball --tick 600 --mode braille
cargo run -p ascii-cli -- check
```

The website (needs Node, `rustup target add wasm32-unknown-unknown` and `cargo install wasm-bindgen-cli --version 0.2.100`):

```sh
crates/ascii-web/build-site.sh dist
node crates/ascii-web/smoke.mjs dist  # browser test, uses the installed Chrome
python3 -m http.server -d dist 8000   # then open http://localhost:8000
```

## How correctness is kept

- **Contracts.** Functions declare `#[requires]` and `#[ensures]`, checked in every test run and recorded in `contracts.lock`.
- **Tests first.** Behaviour is specified in `crates/*/tests/` and per-experiment acceptance checks before it is implemented.
- **Model checking.** The fixed-timestep loop is modelled in TLA+ (`spec/tla/Runner.tla`) and checked with TLC; a property test replays the same actions on the real code.
- **Proofs.** Kani harnesses are written for some render functions; running them in CI waits on a fix to the contract macros.
- **Browser test.** The built site is opened in Chrome and used with mouse, keyboard and touch.
- **Golden frames.** Every experiment and render mode has a plain-text reference frame.

See [AGENTS.md](AGENTS.md) for how to work in the repo and [CLAUDE.md](CLAUDE.md) for the review loop every PR goes through.

## Licence

MIT. The website uses components copied from Rust/UI (MIT), icons from Lucide (ISC) and the Inter font (SIL Open Font License 1.1); their licences are in `crates/ascii-web/www/`.
