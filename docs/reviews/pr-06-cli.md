# ascii-cli: headless frames, metrics and acceptance checks (PR #8)

Branch: pr/06-cli · Rounds: 3
Reviewed-SHA: e131f8768d31f3b1ed4cc45ef3378d4e21a65163

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- `json_str`'s `"`, `\` and `\n` escapes and `json_num`'s NaN → `null` are untested (4 mutants survive; no current output reaches `"`, `\` or NaN).
- Integer metrics print as `balls 5.0000`.

### Verified
13 cli tests pass on a fresh target; `ascii-cli check` 7/7 ok; `check nope` exits 2; `xtask verify`, `lock --check` and lock-guard pass. 41 mutants: 37 killed, none hang (slowest 22 s); the 4 survivors are the JSON escape / NaN items.

## Critic report (round 3)

### Reviewer findings
- Required changes from round 2 confirmed; the lock change is only the new `cli_spec.rs` hash.
- JSON escapes kept as non-blocking; the `\n` mutant is equivalent (falls through to `\u000a`, still valid JSON).
- Outcome field docs dropped (struct doc covers them).

### Missed by the reviewer
- No test parses `list` or jsonl output as JSON. Follow-up: a unit test of `json_str` in lib.rs before an experiment adds quotes to its metadata.

### Required changes for the implementer
None

## Implementer response
- Round 1: `run_checks` makes the failure path testable (exit 1, `FAIL` line, count); `check` must run every ball check; snapshots equal the golden frames for every mode; a param value changes the frame; `run` sampling and text format pinned. Options that do not apply, `&` in `--param`, and `--tick`/`--ticks` above 10 000 000 are usage errors; the dead xtask verify shortcut is removed; PR body wording fixed.
- Round 2: metric values equal a directly built Runner's in both formats; the `--ticks` cap and the sample cap are tested on their own and fail fast; `check <unknown>`, extra args, `--size` above 1024, default `--every` and `run --mode` covered.

Final verdict: MERGE
