//! The page's JSON (the experiment menu and the controls) parsed as JSON and
//! checked against the registry, for every experiment (a follow-up from the
//! PR #10 review). Protected by `contracts.lock`.

use ascii_core::{ParamKind, ParamValue};
use ascii_experiments::REGISTRY;
use ascii_web::app::App;

/// Just enough of JSON to read the page's data back.
#[derive(Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> &Json {
        match self {
            Json::Obj(fields) => &fields.iter().find(|(k, _)| k == key).unwrap_or_else(|| panic!("no `{key}`")).1,
            _ => panic!("not an object: {self:?}"),
        }
    }
    fn str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => panic!("not a string: {self:?}"),
        }
    }
    fn arr(&self) -> &[Json] {
        match self {
            Json::Arr(a) => a,
            _ => panic!("not an array: {self:?}"),
        }
    }
}

/// Strict parse of a whole document; None if it is not valid JSON.
fn parse(text: &str) -> Option<Json> {
    let b = text.as_bytes();
    let mut i = 0;
    let v = value(b, &mut i)?;
    skip_ws(b, &mut i);
    (i == b.len()).then_some(v)
}

fn skip_ws(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b'\t' | b'\n' | b'\r') {
        *i += 1;
    }
}

fn value(b: &[u8], i: &mut usize) -> Option<Json> {
    skip_ws(b, i);
    let lit = |i: &mut usize, word: &str, v: Json| {
        b[*i..].starts_with(word.as_bytes()).then(|| {
            *i += word.len();
            v
        })
    };
    match *b.get(*i)? {
        b'n' => lit(i, "null", Json::Null),
        b't' => lit(i, "true", Json::Bool(true)),
        b'f' => lit(i, "false", Json::Bool(false)),
        b'"' => string(b, i).map(Json::Str),
        b'[' => {
            *i += 1;
            let mut items = Vec::new();
            skip_ws(b, i);
            if b.get(*i) == Some(&b']') {
                *i += 1;
                return Some(Json::Arr(items));
            }
            loop {
                items.push(value(b, i)?);
                skip_ws(b, i);
                match *b.get(*i)? {
                    b',' => *i += 1,
                    b']' => {
                        *i += 1;
                        return Some(Json::Arr(items));
                    }
                    _ => return None,
                }
            }
        }
        b'{' => {
            *i += 1;
            let mut fields = Vec::new();
            skip_ws(b, i);
            if b.get(*i) == Some(&b'}') {
                *i += 1;
                return Some(Json::Obj(fields));
            }
            loop {
                skip_ws(b, i);
                let k = string(b, i)?;
                skip_ws(b, i);
                if b.get(*i) != Some(&b':') {
                    return None;
                }
                *i += 1;
                fields.push((k, value(b, i)?));
                skip_ws(b, i);
                match *b.get(*i)? {
                    b',' => *i += 1,
                    b'}' => {
                        *i += 1;
                        return Some(Json::Obj(fields));
                    }
                    _ => return None,
                }
            }
        }
        _ => number(b, i).map(Json::Num),
    }
}

fn string(b: &[u8], i: &mut usize) -> Option<String> {
    if b.get(*i) != Some(&b'"') {
        return None;
    }
    *i += 1;
    let mut out = String::new();
    let rest = std::str::from_utf8(&b[*i..]).ok()?;
    let mut chars = rest.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => {
                *i += at + 1;
                return Some(out);
            }
            c if (c as u32) < 0x20 => return None,
            '\\' => match chars.next()?.1 {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                'u' => {
                    let hex: String = (0..4).filter_map(|_| chars.next().map(|(_, c)| c)).collect();
                    if hex.len() != 4 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                        return None;
                    }
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

/// `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`
fn number(b: &[u8], i: &mut usize) -> Option<f64> {
    let start = *i;
    let digits = |i: &mut usize| {
        let s = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - s
    };
    if b.get(*i) == Some(&b'-') {
        *i += 1;
    }
    let int_start = *i;
    let n = digits(i);
    if n == 0 || (n > 1 && b[int_start] == b'0') {
        return None;
    }
    if b.get(*i) == Some(&b'.') {
        *i += 1;
        if digits(i) == 0 {
            return None;
        }
    }
    if matches!(b.get(*i), Some(b'e' | b'E')) {
        *i += 1;
        if matches!(b.get(*i), Some(b'+' | b'-')) {
            *i += 1;
        }
        if digits(i) == 0 {
            return None;
        }
    }
    std::str::from_utf8(&b[start..*i]).ok()?.parse().ok()
}

#[test]
fn the_parser_rejects_what_json_rejects() {
    assert_eq!(parse("{\"a\":[1,-2.5e3,true,null,\"x\\u0041\"]}").map(|j| j.get("a").arr().len()), Some(5));
    for bad in
        ["", "{", "[1,]", "{\"a\":1,}", "{a:1}", "+1", "01", "1.", ".5", "\"\\u7\"", "\"a\"x", "NaN", "[1 2]", "\"\t\""]
    {
        assert_eq!(parse(bad), None, "{bad} parsed");
    }
}

/// The menu lists every registered experiment, in order, with its title.
#[test]
fn the_menu_json_lists_every_experiment() {
    let menu = parse(&App::experiments_json()).expect("experiments_json is not JSON");
    let items = menu.arr();
    assert_eq!(items.len(), REGISTRY.len());
    for (item, reg) in items.iter().zip(REGISTRY) {
        assert_eq!((item.get("id").str(), item.get("title").str()), (reg.meta.id, reg.meta.title));
        assert_eq!(item.get("blurb").str(), reg.meta.blurb);
    }
}

/// Each experiment's controls JSON is valid, names its experiment, and
/// carries every parameter with its kind, range and current value.
#[test]
fn the_controls_json_carries_every_parameter_of_every_experiment() {
    for reg in REGISTRY {
        let id = reg.meta.id;
        let app = App::from_query(&format!("?exp={id}")).unwrap();
        let info = parse(&app.params_json()).unwrap_or_else(|| panic!("{id}: params_json is not JSON"));
        assert_eq!((info.get("id").str(), info.get("title").str()), (id, reg.meta.title));
        assert_eq!(info.get("blurb").str(), reg.meta.blurb, "{id}");
        let params = info.get("params").arr();
        assert_eq!(params.len(), reg.meta.params.len(), "{id}");
        for (p, spec) in params.iter().zip(reg.meta.params) {
            assert_eq!(
                (p.get("key").str(), p.get("label").str(), p.get("unit").str()),
                (spec.key, spec.label, spec.unit)
            );
            let want = match (spec.kind, spec.default_value()) {
                (ParamKind::Float { min, max, step, .. }, ParamValue::Float(v)) => {
                    vec![("float", min), ("min", min), ("max", max), ("step", step), ("value", v)]
                }
                (ParamKind::Int { min, max, .. }, ParamValue::Int(v)) => {
                    vec![("int", 0.0), ("min", min as f64), ("max", max as f64), ("step", 1.0), ("value", v as f64)]
                }
                (ParamKind::Choice { options, .. }, ParamValue::Choice(i)) => {
                    let o: Vec<&str> = p.get("options").arr().iter().map(Json::str).collect();
                    assert_eq!(o, options, "{id}.{}", spec.key);
                    vec![("choice", 0.0), ("value", i as f64)]
                }
                // No registered experiment has a bool parameter yet, so this
                // branch is checked only once one does.
                (ParamKind::Bool { .. }, ParamValue::Bool(v)) => {
                    assert_eq!(p.get("value"), &Json::Bool(v), "{id}.{}", spec.key);
                    vec![("bool", 0.0)]
                }
                _ => unreachable!(),
            };
            assert_eq!(p.get("kind").str(), want[0].0, "{id}.{}", spec.key);
            for (field, v) in &want[1..] {
                assert_eq!(p.get(field), &Json::Num(*v), "{id}.{}: {field}", spec.key);
            }
        }
    }
}

/// A live float value (not the default) written to the controls JSON reads
/// back exactly: 12.34 stays 12.34.
#[test]
fn a_live_float_value_reads_back_exactly() {
    let mut app = App::from_query("?exp=ball").unwrap();
    app.set_param("g", "12.34").unwrap();
    let info = parse(&app.params_json()).unwrap();
    let g = info.get("params").arr().iter().find(|p| p.get("key").str() == "g").unwrap();
    assert_eq!(g.get("value"), &Json::Num(12.34));
}
