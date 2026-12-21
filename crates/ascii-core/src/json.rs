//! The two JSON writers the frontends share: the CLI's `list` and
//! `run --format jsonl`, and the web page's controls and menu.

use std::fmt::Write as _;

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
