//! Behavioural spec for ascii-cli. Protected by `contracts.lock`.

use ascii_cli::dispatch;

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
fn check_passes_for_ball() {
    let (out, code) = run(&["check", "ball"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.ends_with("all checks passed\n"));
}

#[test]
fn bad_input_is_a_usage_error_not_a_panic() {
    for args in [
        vec![],
        vec!["snapshot", "nope"],
        vec!["snapshot", "ball", "--mode", "fancy"],
        vec!["snapshot", "ball", "--size", "0x10"],
        vec!["snapshot", "ball", "--param", "g=999"],
        vec!["snapshot", "ball", "--param", "zz=1"],
        vec!["run", "ball"],
        vec!["frobnicate"],
    ] {
        let (_, code) = run(&args);
        assert_eq!(code, 2, "{args:?}");
    }
}
