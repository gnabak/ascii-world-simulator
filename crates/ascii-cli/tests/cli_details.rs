//! CLI JSON helpers (follow-ups from the PR #6 review): the strings and
//! numbers `list` and `run --format jsonl` write must be valid JSON whatever
//! an experiment's metadata or frames contain. Protected by `contracts.lock`.

use ascii_cli::{json_num, json_str};

/// Reads back one JSON string literal (the subset of JSON escapes a writer
/// may use), or None if it is not one.
fn decode(lit: &str) -> Option<String> {
    let body = lit.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return None,
            c if (c as u32) < 0x20 => return None,
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    Some(out)
}

#[test]
fn strings_with_quotes_backslashes_and_control_characters_round_trip() {
    for s in [
        "",
        "plain",
        "say \"hi\"",
        "back\\slash",
        "two\nlines",
        "tab\there",
        "bell\u{7}",
        "\u{1f}\u{0}",
        "ρ = 28, σ = 10 ⠿ █",
        "\"\\\"",
    ] {
        let lit = json_str(s);
        assert_eq!(decode(&lit).as_deref(), Some(s), "{s:?} wrote {lit}");
    }
}

#[test]
fn numbers_are_json_numbers_and_non_finite_values_are_null() {
    for v in [0.0, -2.5, 1e-300, 123456789.0, f64::MAX] {
        assert_eq!(json_num(v).parse::<f64>(), Ok(v), "{v}");
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(json_num(v), "null", "{v}");
    }
}
