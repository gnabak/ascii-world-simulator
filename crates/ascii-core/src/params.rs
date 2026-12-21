//! Experiment parameters: declared once as specs, edited by frontends, and
//! carried in URLs.
//!
//! Contracts guard programmer errors. User input (a slider value, a query
//! string) is validated and returns `Result`, never a contract violation.

use ascii_contracts::{ensures, requires};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamKind {
    Float { min: f64, max: f64, step: f64, default: f64 },
    Int { min: i64, max: i64, default: i64 },
    Bool { default: bool },
    Choice { options: &'static [&'static str], default: usize },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamSpec {
    /// Short key used in URLs: lowercase letters, digits and `_`.
    pub key: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub kind: ParamKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamValue {
    Float(f64),
    Int(i64),
    Bool(bool),
    Choice(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParamError {
    UnknownKey(String),
    WrongType { key: String },
    OutOfRange { key: String },
    Unparsable { key: String, text: String },
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamError::UnknownKey(k) => write!(f, "unknown parameter `{k}`"),
            ParamError::WrongType { key } => write!(f, "wrong type for parameter `{key}`"),
            ParamError::OutOfRange { key } => write!(f, "value out of range for parameter `{key}`"),
            ParamError::Unparsable { key, text } => write!(f, "cannot parse `{text}` for parameter `{key}`"),
        }
    }
}

impl std::error::Error for ParamError {}

impl ParamSpec {
    /// A spec is well formed when its key is URL-safe, its range is
    /// non-empty and finite, and its default lies inside the range. Choice
    /// options must be URL-safe and distinct, since a URL names an option by
    /// its text.
    pub fn is_well_formed(&self) -> bool {
        let key_ok =
            !self.key.is_empty() && self.key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        let kind_ok = match self.kind {
            ParamKind::Float { min, max, step, default } => {
                [min, max, step, default].iter().all(|v| v.is_finite())
                    && min <= max
                    && step > 0.0
                    && (min..=max).contains(&default)
            }
            ParamKind::Int { min, max, default } => min <= max && (min..=max).contains(&default),
            ParamKind::Bool { .. } => true,
            ParamKind::Choice { options, default } => {
                !options.is_empty()
                    && default < options.len()
                    && options
                        .iter()
                        .all(|o| !o.is_empty() && o.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                    && options.iter().enumerate().all(|(i, o)| !options[..i].contains(o))
            }
        };
        key_ok && kind_ok
    }

    pub fn default_value(&self) -> ParamValue {
        match self.kind {
            ParamKind::Float { default, .. } => ParamValue::Float(default),
            ParamKind::Int { default, .. } => ParamValue::Int(default),
            ParamKind::Bool { default } => ParamValue::Bool(default),
            ParamKind::Choice { default, .. } => ParamValue::Choice(default),
        }
    }

    /// Ok if `value` has this spec's type and lies inside its range.
    pub fn validate(&self, value: ParamValue) -> Result<(), ParamError> {
        let key = self.key.to_string();
        let in_range = match (self.kind, value) {
            (ParamKind::Float { min, max, .. }, ParamValue::Float(v)) => v.is_finite() && (min..=max).contains(&v),
            (ParamKind::Int { min, max, .. }, ParamValue::Int(v)) => (min..=max).contains(&v),
            (ParamKind::Bool { .. }, ParamValue::Bool(_)) => true,
            (ParamKind::Choice { options, .. }, ParamValue::Choice(i)) => i < options.len(),
            _ => return Err(ParamError::WrongType { key }),
        };
        if in_range { Ok(()) } else { Err(ParamError::OutOfRange { key }) }
    }

    /// Text form used in query strings. Floats use Rust's shortest
    /// round-trip formatting, so `parse(format(v)) == v` exactly.
    pub fn format(&self, value: ParamValue) -> String {
        match (self.kind, value) {
            (_, ParamValue::Float(v)) => format!("{v}"),
            (_, ParamValue::Int(v)) => format!("{v}"),
            (_, ParamValue::Bool(v)) => (if v { "1" } else { "0" }).to_string(),
            (ParamKind::Choice { options, .. }, ParamValue::Choice(i)) => {
                options.get(i).map_or_else(|| i.to_string(), |s| s.to_string())
            }
            (_, ParamValue::Choice(i)) => i.to_string(),
        }
    }

    /// Value from its text form. Only the forms [`ParamSpec::format`] could
    /// write are accepted, plus `true`/`false` for booleans and any float or
    /// integer spelling Rust parses, except a leading `+` (in a query string
    /// `+` often means a space, so one value would have two spellings).
    pub fn parse(&self, text: &str) -> Result<ParamValue, ParamError> {
        let bad = || ParamError::Unparsable { key: self.key.to_string(), text: text.to_string() };
        if text.starts_with('+') {
            return Err(bad());
        }
        let value = match self.kind {
            ParamKind::Float { .. } => ParamValue::Float(text.parse::<f64>().map_err(|_| bad())?),
            ParamKind::Int { .. } => ParamValue::Int(text.parse::<i64>().map_err(|_| bad())?),
            ParamKind::Bool { .. } => match text {
                "1" | "true" => ParamValue::Bool(true),
                "0" | "false" => ParamValue::Bool(false),
                _ => return Err(bad()),
            },
            ParamKind::Choice { options, .. } => {
                ParamValue::Choice(options.iter().position(|o| *o == text).ok_or_else(bad)?)
            }
        };
        self.validate(value)?;
        Ok(value)
    }
}

/// Current values for a set of specs. Always holds exactly one valid value per
/// spec.
#[derive(Clone, Debug, PartialEq)]
pub struct ParamValues {
    values: BTreeMap<&'static str, ParamValue>,
}

impl ParamValues {
    #[requires(specs.iter().all(|s| s.is_well_formed()))]
    #[ensures(|v: &ParamValues| v.is_valid_for(specs))]
    pub fn defaults(specs: &'static [ParamSpec]) -> ParamValues {
        ParamValues { values: specs.iter().map(|s| (s.key, s.default_value())).collect() }
    }

    /// True when there is exactly one valid value per spec and nothing else.
    pub fn is_valid_for(&self, specs: &[ParamSpec]) -> bool {
        self.values.len() == specs.len()
            && specs.iter().all(|s| self.values.get(s.key).is_some_and(|v| s.validate(*v).is_ok()))
    }

    pub fn get(&self, key: &str) -> Option<ParamValue> {
        self.values.get(key).copied()
    }

    /// Float value of a parameter the experiment itself declared.
    #[requires(matches!(self.get(key), Some(ParamValue::Float(_))))]
    pub fn float(&self, key: &str) -> f64 {
        match self.get(key) {
            Some(ParamValue::Float(v)) => v,
            _ => unreachable!(),
        }
    }

    #[requires(matches!(self.get(key), Some(ParamValue::Int(_))))]
    pub fn int(&self, key: &str) -> i64 {
        match self.get(key) {
            Some(ParamValue::Int(v)) => v,
            _ => unreachable!(),
        }
    }

    #[requires(matches!(self.get(key), Some(ParamValue::Bool(_))))]
    pub fn bool(&self, key: &str) -> bool {
        match self.get(key) {
            Some(ParamValue::Bool(v)) => v,
            _ => unreachable!(),
        }
    }

    #[requires(matches!(self.get(key), Some(ParamValue::Choice(_))))]
    pub fn choice(&self, key: &str) -> usize {
        match self.get(key) {
            Some(ParamValue::Choice(v)) => v,
            _ => unreachable!(),
        }
    }

    /// Set one value. On error nothing changes.
    #[requires(self.is_valid_for(specs))]
    #[ensures(|_: &Result<(), ParamError>| self.is_valid_for(specs))]
    #[ensures(|r: &Result<(), ParamError>| r.is_err() || self.get(key) == Some(value))]
    #[ensures(|r: &Result<(), ParamError>| r.is_ok() || *self == old(self.clone()))]
    pub fn set(&mut self, specs: &[ParamSpec], key: &str, value: ParamValue) -> Result<(), ParamError> {
        let spec = specs.iter().find(|s| s.key == key).ok_or_else(|| ParamError::UnknownKey(key.to_string()))?;
        spec.validate(value)?;
        self.values.insert(spec.key, value);
        Ok(())
    }

    /// `k=v&k=v` in spec order, only for values that differ from the default.
    /// Floats are compared bit for bit, so `-0` survives a default of `0`.
    #[requires(self.is_valid_for(specs))]
    pub fn to_query(&self, specs: &[ParamSpec]) -> String {
        let same = |a: ParamValue, b: ParamValue| match (a, b) {
            (ParamValue::Float(x), ParamValue::Float(y)) => x.to_bits() == y.to_bits(),
            _ => a == b,
        };
        specs
            .iter()
            .filter_map(|s| {
                let v = self.values.get(s.key).copied()?;
                (!same(v, s.default_value())).then(|| format!("{}={}", s.key, s.format(v)))
            })
            .collect::<Vec<_>>()
            .join("&")
    }

    /// Defaults overridden by the `k=v` pairs in `query`. Keys that are not
    /// parameters (such as `exp` or `seed`) are ignored; a bad value for a
    /// known key is an error.
    #[requires(specs.iter().all(|s| s.is_well_formed()))]
    #[ensures(|r: &Result<ParamValues, ParamError>| r.as_ref().map_or(true, |v| v.is_valid_for(specs)))]
    pub fn from_query(specs: &'static [ParamSpec], query: &str) -> Result<ParamValues, ParamError> {
        let mut values = ParamValues::defaults(specs);
        for pair in query.trim_start_matches('?').split('&').filter(|p| !p.is_empty()) {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            if let Some(spec) = specs.iter().find(|s| s.key == k) {
                let value = spec.parse(v)?;
                values.values.insert(spec.key, value);
            }
        }
        Ok(values)
    }
}
