# Params and CLI follow-ups: distinct choices, canonical parsing, -0 round trip, set_param contract, JSON helper tests (PR #19)

Branch: pr/19-params-cli · Rounds: 2
Reviewed-SHA: 06c828fd96e488798fc645f827c27fd917298bc0

## Reviewer report (round 2)

### Blocking
None

### Non-blocking
- `tests/cli_details.rs:113`: the round trip compares with `==`, so the `-0.0` case does not check the sign; a `json_num` writing `0` for `-0.0` survives. Compare `to_bits()`.
- `tests/cli_details.rs:103`: no bad case in the grammar self-test is a valid prefix followed by junk, so removing the end check (`i == b.len()`) survives the self-test; the `json_num` test still catches junk through Rust's parser. Add `1x`, `1.5.5` or `0x10`.

### Verified
- The grammar checker matches `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?` exactly; the decoder's `\u` needs exactly four hex digits.
- The new params test catches parameters committed before the experiment rejects, in debug and release. The `parse` doc matches the PR body.
- `cargo test --workspace` (params_details 6/6, cli_details 3/3), `ascii-cli check`, `lock --check` and `lock-guard origin/main` pass. Lock diff against main: one added `Runner::set_param` ensures line and two added hashes.
- Mutants: checker 9/10 killed (end check survives the self-test); `json_num` 3/5 (`{v:?}` is harmless; the `-0` sign drop survives); runner 3/3.
- CI on 06c828f: verify, lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 2)

### Reviewer findings
- `-0.0` sign not checked: kept as non-blocking. Current code writes `-0`; nothing reads JSONL and cares about the sign of zero; the case still checks that `-0` fits the grammar. The body's "parse back exactly" overclaims for the sign of zero.
- No prefix-plus-junk self-test case: kept as non-blocking. With the end check removed, a `json_num` writing `{v}x` still fails the number test; no real `json_num` bug gets past the two checks together.

### Missed by the reviewer
- `crates/ascii-web/src/app.rs:40` has its own private `json_str` for the experiment and parameter metadata, which these tests do not cover. Pre-existing and out of scope. Non-blocking.

### Required changes for the implementer
None

## Implementer response
- Round 1: the test decoder now needs exactly four hex digits after `\u`; each `json_num` output is checked against JSON's number grammar as well as the round trip, and both checks have negative cases. Added a test for the parameter half of the new `Runner::set_param` postcondition, and reworded the `parse` doc.
- Round 2: no changes requested. The PR body now says numbers parse back to the same value (equal, not bitwise for the sign of zero). The `-0` sign check, a prefix-plus-junk self-test case, and testing `ascii-web`'s copy of `json_str` are recorded as follow-ups.

Final verdict: MERGE
