//! Behavioural spec for ascii-cli. Protected by `contracts.lock`.

use ascii_cli::{dispatch, run_checks};
use ascii_core::ParamValues;
use ascii_experiments::{Check, CheckResult, checks_for, find, runner};

fn run(args: &[&str]) -> (String, i32) {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let o = dispatch(&a);
    (o.stdout, o.code)
}

#[test]
fn list_is_json_with_every_experiment() {
    let (out, code) = run(&["list"]);
    assert_eq!(code, 0);
    assert!(out.starts_with('[') && out.trim_end().ends_with(']'));
    assert!(out.contains("\"id\":\"ball\""));
    assert!(out.contains("\"params\":[\"g\",\"e\",\"n\",\"r\"]"), "{out}");
}

#[test]
fn snapshot_matches_the_golden_frames() {
    // Same seed, tick, size and cell aspect as ascii-experiments/tests/golden.rs.
    for mode in ["ramp", "braille", "half"] {
        let (out, code) = run(&["snapshot", "ball", "--tick", "600", "--mode", mode]);
        assert_eq!(code, 0);
        let path = format!("{}/../ascii-experiments/tests/golden/ball-{mode}.txt", env!("CARGO_MANIFEST_DIR"));
        let golden = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        assert_eq!(out, golden, "{mode}");
    }
}

#[test]
fn a_param_value_changes_the_frame() {
    let base = run(&["snapshot", "ball", "--tick", "300"]).0;
    let (no_gravity, code) = run(&["snapshot", "ball", "--tick", "300", "--param", "g=0"]);
    assert_eq!(code, 0);
    assert_ne!(base, no_gravity);
}

#[test]
fn snapshot_has_exact_size_and_no_escape_codes() {
    let (out, code) = run(&["snapshot", "ball", "--tick", "100", "--size", "40x12", "--mode", "ramp"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 12);
    assert!(lines.iter().all(|l| l.chars().count() == 40));
    assert!(!out.contains('\u{1b}'));
}

#[test]
fn snapshot_is_deterministic_and_seed_sensitive() {
    let a = run(&["snapshot", "ball", "--tick", "300", "--seed", "1"]).0;
    let b = run(&["snapshot", "ball", "--tick", "300", "--seed", "1"]).0;
    let c = run(&["snapshot", "ball", "--tick", "300", "--seed", "2"]).0;
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn run_jsonl_emits_one_object_per_sample() {
    let (out, code) = run(&["run", "ball", "--ticks", "240", "--every", "60", "--format", "jsonl", "--size", "20x6"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines.iter().all(|l| l.starts_with("{\"tick\":") && l.contains("\"energy\":") && l.ends_with('}')));
}

#[test]
fn run_samples_every_k_ticks_and_the_last_tick() {
    let (out, code) = run(&["run", "ball", "--ticks", "250", "--every", "60", "--format", "jsonl", "--size", "20x6"]);
    assert_eq!(code, 0);
    let ticks: Vec<u64> = out
        .lines()
        .map(|l| l.strip_prefix("{\"tick\":").unwrap().split(',').next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(ticks, [60, 120, 180, 240, 250]);

    let (text, code) = run(&["run", "ball", "--ticks", "250", "--every", "60", "--size", "20x6"]);
    assert_eq!(code, 0);
    let headers: Vec<&str> = text.lines().filter(|l| l.starts_with("== tick ")).collect();
    assert_eq!(headers.len(), 5);
    assert!(text.starts_with("== tick 60 | ") && headers[4].starts_with("== tick 250 | "), "{text}");
    assert_eq!(text.lines().count(), 5 * (1 + 6));
}

/// The ball's metrics after `ticks` steps at the defaults and seed 42, computed without the CLI.
fn ball_metrics(ticks: u64) -> Vec<(&'static str, f64, &'static str)> {
    let reg = find("ball").unwrap();
    let mut r = runner(reg, ParamValues::defaults(reg.meta.params), 42);
    for _ in 0..ticks {
        r.step_once();
    }
    r.metrics().iter().map(|m| (m.name, m.value, m.unit)).collect()
}

#[test]
fn run_prints_the_real_metric_values() {
    let (out, code) = run(&["run", "ball", "--ticks", "240", "--every", "120", "--format", "jsonl", "--size", "8x4"]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2);
    for (line, tick) in lines.iter().zip([120, 240]) {
        for (name, value, _) in ball_metrics(tick) {
            let field = format!("\"{name}\":");
            let rest = &line[line.find(&field).unwrap_or_else(|| panic!("{name} missing: {line}")) + field.len()..];
            let printed: f64 = rest.split([',', '}']).next().unwrap().parse().unwrap();
            assert_eq!(printed, value, "{name} at tick {tick}");
        }
    }
    let energies: Vec<f64> = [120, 240].iter().map(|&t| ball_metrics(t)[0].1).collect();
    assert!(energies[0] > 0.0 && energies[0] != energies[1]);

    let (text, code) = run(&["run", "ball", "--ticks", "240", "--size", "8x4"]);
    assert_eq!(code, 0);
    let header = text.lines().next().unwrap();
    for (name, value, unit) in ball_metrics(240) {
        let want = format!("{name} {value:.4} {unit}");
        assert!(header.contains(want.trim_end()), "{want:?} not in {header:?}");
    }
}

#[test]
fn run_without_every_samples_only_the_last_tick() {
    let (out, code) = run(&["run", "ball", "--ticks", "100", "--format", "jsonl", "--size", "8x4"]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with("{\"tick\":100,"), "{out}");
}

#[test]
fn run_mode_changes_the_frames() {
    let ramp = run(&["run", "ball", "--ticks", "120", "--mode", "ramp"]).0;
    let braille = run(&["run", "ball", "--ticks", "120", "--mode", "braille"]).0;
    assert_ne!(ramp, braille);
}

#[test]
fn check_passes_for_ball() {
    let (out, code) = run(&["check", "ball"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.ends_with("all checks passed\n"));
    let n = checks_for("ball").len();
    assert!(n > 0);
    assert_eq!(out.lines().filter(|l| l.starts_with("ok   ball: ")).count(), n, "{out}");
}

fn passes() -> CheckResult {
    Ok(())
}

fn fails() -> CheckResult {
    Err("boom".into())
}

#[test]
fn a_failing_check_exits_1_and_says_which() {
    let checks = [Check { name: "good", run: passes }, Check { name: "bad", run: fails }];
    let o = run_checks(&[("fake", &checks)]);
    assert_eq!(o.code, 1);
    assert!(o.stdout.contains("ok   fake: good\n"), "{}", o.stdout);
    assert!(o.stdout.contains("FAIL fake: bad — boom\n"), "{}", o.stdout);
    assert!(o.stdout.ends_with("1 check(s) failed\n"), "{}", o.stdout);
    assert_eq!(run_checks(&[("fake", &checks[..1])]).code, 0);
}

#[test]
fn bad_input_is_a_usage_error_not_a_panic() {
    for args in [
        vec![],
        vec!["snapshot", "nope"],
        vec!["snapshot", "ball", "--mode", "fancy"],
        vec!["snapshot", "ball", "--size", "0x10"],
        vec!["snapshot", "ball", "--size", "1025x10"],
        vec!["snapshot", "ball", "--param", "g=999"],
        vec!["snapshot", "ball", "--param", "zz=1"],
        vec!["snapshot", "ball", "--param", "g=0&zz=1"],
        vec!["snapshot", "ball", "--ticks", "300"],
        vec!["snapshot", "ball", "--tick", "10000001"],
        vec!["run", "ball"],
        vec!["run", "ball", "--ticks", "100", "--tick", "50"],
        vec!["run", "ball", "--ticks", "10000001", "--every", "10000"],
        vec!["run", "ball", "--ticks", "10001", "--every", "1"],
        vec!["check", "nope"],
        vec!["check", "ball", "extra"],
        vec!["list", "extra"],
        vec!["frobnicate"],
    ] {
        let (_, code) = run(&args);
        assert_eq!(code, 2, "{args:?}");
    }
}
