//! `ascii-cli`: the headless runner agents and CI use.
//!
//! ```text
//! ascii-cli list
//! ascii-cli snapshot <exp> [--tick N] [--seed S] [--param k=v]... [--size 80x24] [--mode ramp|braille|half]
//! ascii-cli run <exp> --ticks N [--every K] [--format text|jsonl] [same options as snapshot]
//! ascii-cli check [<exp>]
//! ```
//!
//! Output is stable: no colour codes, no timestamps. Exit code 0 on success,
//! 1 on a failed check, 2 on bad usage.

use ascii_core::{ParamValues, Registration};
use ascii_experiments::{Check, REGISTRY, checks_for, find, runner};
use ascii_render::Mode;
use std::fmt::Write as _;

/// Most ticks `--tick` / `--ticks` accept (about 11.5 h of simulated time at 240 Hz).
pub const MAX_TICKS: u64 = 10_000_000;
/// Most samples one `run` may print.
pub const MAX_SAMPLES: u64 = 10_000;

/// What a command produced: the text to print and the process exit code
/// (0 ok, 1 a check failed, 2 bad usage; with 2 the text goes to stderr).
pub struct Outcome {
    pub stdout: String,
    pub code: i32,
}

const SNAPSHOT_OPTS: &[&str] = &["--tick", "--seed", "--param", "--size", "--mode"];
const RUN_OPTS: &[&str] = &["--ticks", "--every", "--format", "--seed", "--param", "--size", "--mode"];

fn usage(msg: &str) -> Outcome {
    Outcome {
        stdout: format!(
            "error: {msg}\n\nusage:\n  ascii-cli list\n  ascii-cli snapshot <exp> [--tick N] [--seed S] [--param k=v]... [--size COLSxROWS] [--mode ramp|braille|half]\n  ascii-cli run <exp> --ticks N [--every K] [--format text|jsonl] [options]\n  ascii-cli check [<exp>]\n"
        ),
        code: 2,
    }
}

struct Opts {
    tick: u64,
    ticks: u64,
    every: u64,
    seed: u64,
    params: Vec<(String, String)>,
    cols: usize,
    rows: usize,
    mode: Mode,
    jsonl: bool,
}

fn parse_opts(args: &[String], allowed: &[&str]) -> Result<Opts, String> {
    let mut o = Opts {
        tick: 0,
        ticks: 0,
        every: 0,
        seed: 42,
        params: vec![],
        cols: 80,
        rows: 24,
        mode: Mode::Braille,
        jsonl: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a.starts_with("--") && !allowed.contains(&a.as_str()) {
            return Err(format!("{a} does not apply here (allowed: {})", allowed.join(" ")));
        }
        let mut val = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--tick" => o.tick = val()?.parse().map_err(|_| "--tick must be a whole number")?,
            "--ticks" => o.ticks = val()?.parse().map_err(|_| "--ticks must be a whole number")?,
            "--every" => o.every = val()?.parse().map_err(|_| "--every must be a whole number")?,
            "--seed" => o.seed = val()?.parse().map_err(|_| "--seed must be a whole number")?,
            "--param" => {
                let v = val()?;
                let (k, x) = v.split_once('=').ok_or("--param takes key=value")?;
                if v.contains('&') {
                    return Err("--param takes one key=value; repeat --param for more".into());
                }
                o.params.push((k.to_string(), x.to_string()));
            }
            "--size" => {
                let v = val()?;
                let (c, r) = v.split_once('x').ok_or("--size takes COLSxROWS")?;
                o.cols = c.parse().map_err(|_| "bad --size")?;
                o.rows = r.parse().map_err(|_| "bad --size")?;
                if !(1..=1024).contains(&o.cols) || !(1..=1024).contains(&o.rows) {
                    return Err("--size must be between 1x1 and 1024x1024".into());
                }
            }
            "--mode" => o.mode = Mode::from_name(&val()?).ok_or("--mode must be ramp, braille or half")?,
            "--format" => {
                o.jsonl = match val()?.as_str() {
                    "jsonl" => true,
                    "text" => false,
                    _ => return Err("--format must be text or jsonl".into()),
                }
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    if o.tick > MAX_TICKS || o.ticks > MAX_TICKS {
        return Err(format!("--tick and --ticks must be at most {MAX_TICKS}"));
    }
    Ok(o)
}

fn build(reg: &'static Registration, o: &Opts) -> Result<ascii_core::Runner, String> {
    let query: Vec<String> = o.params.iter().map(|(k, v)| format!("{k}={v}")).collect();
    for (k, _) in &o.params {
        if !reg.meta.params.iter().any(|s| s.key == k) {
            return Err(format!("{} has no parameter `{k}`", reg.meta.id));
        }
    }
    let params = ParamValues::from_query(reg.meta.params, &query.join("&")).map_err(|e| e.to_string())?;
    Ok(runner(reg, params, o.seed))
}

/// `s` as a JSON string literal: quotes, backslashes and control characters
/// escaped, everything else (including non-ASCII) kept as is.
pub fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `v` as a JSON number; `null` for NaN and infinities, which JSON cannot
/// write.
pub fn json_num(v: f64) -> String {
    if v.is_finite() { format!("{v}") } else { "null".into() }
}

/// `list`: every registered experiment as one JSON array.
pub fn list() -> Outcome {
    let mut s = String::from("[");
    for (i, r) in REGISTRY.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let keys: Vec<String> = r.meta.params.iter().map(|p| json_str(p.key)).collect();
        let _ = write!(
            s,
            "{{\"id\":{},\"title\":{},\"blurb\":{},\"params\":[{}]}}",
            json_str(r.meta.id),
            json_str(r.meta.title),
            json_str(r.meta.blurb),
            keys.join(",")
        );
    }
    s.push_str("]\n");
    Outcome { stdout: s, code: 0 }
}

/// `snapshot`: one plain-text frame after `--tick` fixed steps.
pub fn snapshot(id: &str, args: &[String]) -> Outcome {
    let Some(reg) = find(id) else { return usage(&format!("unknown experiment `{id}`")) };
    let o = match parse_opts(args, SNAPSHOT_OPTS) {
        Ok(o) => o,
        Err(e) => return usage(&e),
    };
    let mut r = match build(reg, &o) {
        Ok(r) => r,
        Err(e) => return usage(&e),
    };
    for _ in 0..o.tick {
        r.step_once();
    }
    Outcome { stdout: r.render(o.cols, o.rows, o.mode, 0.5).to_plain() + "\n", code: 0 }
}

/// `run`: metrics and frames every `--every` ticks and at the last tick, collected and printed at the end.
pub fn run(id: &str, args: &[String]) -> Outcome {
    let Some(reg) = find(id) else { return usage(&format!("unknown experiment `{id}`")) };
    let o = match parse_opts(args, RUN_OPTS) {
        Ok(o) => o,
        Err(e) => return usage(&e),
    };
    if o.ticks == 0 {
        return usage("run needs --ticks N with N > 0");
    }
    let mut r = match build(reg, &o) {
        Ok(r) => r,
        Err(e) => return usage(&e),
    };
    let every = if o.every == 0 { o.ticks } else { o.every };
    if o.ticks.div_ceil(every) > MAX_SAMPLES {
        return usage(&format!("run would print more than {MAX_SAMPLES} samples; raise --every"));
    }
    let mut out = String::new();
    for t in 1..=o.ticks {
        r.step_once();
        if t % every == 0 || t == o.ticks {
            let metrics = r.metrics();
            let frame = r.render(o.cols, o.rows, o.mode, 0.5).to_plain();
            if o.jsonl {
                let m: Vec<String> =
                    metrics.iter().map(|m| format!("{}:{}", json_str(m.name), json_num(m.value))).collect();
                let _ =
                    writeln!(out, "{{\"tick\":{t},\"metrics\":{{{}}},\"frame\":{}}}", m.join(","), json_str(&frame));
            } else {
                let m: Vec<String> = metrics
                    .iter()
                    .map(|m| format!("{} {:.4} {}", m.name, m.value, m.unit).trim_end().to_string())
                    .collect();
                let _ = writeln!(out, "== tick {t} | {}\n{frame}", m.join(" | "));
            }
        }
    }
    Outcome { stdout: out, code: 0 }
}

/// `check`: the acceptance checks of one experiment, or of all of them.
pub fn check(id: Option<&str>) -> Outcome {
    let regs: Vec<&Registration> = match id {
        Some(id) => match find(id) {
            Some(r) => vec![r],
            None => return usage(&format!("unknown experiment `{id}`")),
        },
        None => REGISTRY.iter().collect(),
    };
    let groups: Vec<(&str, &[Check])> = regs.iter().map(|r| (r.meta.id, checks_for(r.meta.id))).collect();
    run_checks(&groups)
}

/// Runs every check of every `(experiment id, checks)` group; exit code 1 if any failed.
pub fn run_checks(groups: &[(&str, &[Check])]) -> Outcome {
    let mut out = String::new();
    let mut failed = 0;
    for (id, checks) in groups {
        for c in *checks {
            match (c.run)() {
                Ok(()) => {
                    let _ = writeln!(out, "ok   {id}: {}", c.name);
                }
                Err(e) => {
                    failed += 1;
                    let _ = writeln!(out, "FAIL {id}: {} — {e}", c.name);
                }
            }
        }
    }
    let _ = writeln!(
        out,
        "{}",
        if failed == 0 { "all checks passed".to_string() } else { format!("{failed} check(s) failed") }
    );
    Outcome { stdout: out, code: if failed == 0 { 0 } else { 1 } }
}

/// Entry point used by `main` and by tests.
pub fn dispatch(args: &[String]) -> Outcome {
    match args.first().map(String::as_str) {
        Some("list") if args.len() == 1 => list(),
        Some("snapshot") if args.len() >= 2 => snapshot(&args[1], &args[2..]),
        Some("run") if args.len() >= 2 => run(&args[1], &args[2..]),
        Some("check") if args.len() <= 2 => check(args.get(1).map(String::as_str)),
        Some(cmd) => usage(&format!("bad arguments for `{cmd}`")),
        None => usage("no command given"),
    }
}
