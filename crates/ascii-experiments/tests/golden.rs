//! Golden frames: each experiment x render mode at a fixed seed and tick,
//! compared as plain text with `tests/golden/<id>-<mode>.txt`.
//!
//! To accept intended changes run `cargo xtask bless`, which sets
//! `BLESS=1` for this test, then explain the change in the commit message
//! (CI rejects frame changes without a `Golden:` line).

use ascii_core::ParamValues;
use ascii_experiments::{REGISTRY, runner};
use ascii_render::Mode;
use std::path::PathBuf;

const SEED: u64 = 42;
const TICKS: usize = 600; // 2.5 s at 240 Hz
const COLS: usize = 80;
const ROWS: usize = 24;

#[test]
fn golden_frames_match() {
    let bless = std::env::var("BLESS").is_ok_and(|v| v == "1");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut failures = Vec::new();
    for reg in REGISTRY {
        let mut r = runner(reg, ParamValues::defaults(reg.meta.params), SEED);
        for _ in 0..TICKS {
            r.step_once();
        }
        for mode in Mode::ALL {
            let frame = r.render(COLS, ROWS, mode, 0.5).to_plain() + "\n";
            let path = dir.join(format!("{}-{}.txt", reg.meta.id, mode.name()));
            if bless {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&path, &frame).unwrap();
                continue;
            }
            match std::fs::read_to_string(&path) {
                Ok(expected) if expected == frame => {}
                Ok(expected) => {
                    failures.push(format!("{} differs.\n--- expected\n{expected}--- actual\n{frame}", path.display()))
                }
                Err(_) => failures.push(format!("{} is missing; run `cargo xtask bless`", path.display())),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
