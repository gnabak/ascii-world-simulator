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
    /// non-empty and finite, and its default lies inside the range.
    pub fn is_well_formed(&self) -> bool {
        todo!()
    }

    pub fn default_value(&self) -> ParamValue {
        todo!()
    }

    /// Ok if `value` has this spec's type and lies inside its range.
    pub fn validate(&self, value: ParamValue) -> Result<(), ParamError> {
        todo!()
    }

    /// Text form used in query strings. Floats use Rust's shortest
    /// round-trip formatting, so `parse(format(v)) == v` exactly.
    pub fn format(&self, value: ParamValue) -> String {
        todo!()
    }

    pub fn parse(&self, text: &str) -> Result<ParamValue, ParamError> {
        todo!()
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
        todo!()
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
        todo!()
    }

    /// `k=v&k=v` in spec order, only for values that differ from the default.
    #[requires(self.is_valid_for(specs))]
    pub fn to_query(&self, specs: &[ParamSpec]) -> String {
        todo!()
    }

    /// Defaults overridden by the `k=v` pairs in `query`. Keys that are not
    /// parameters (such as `exp` or `seed`) are ignored; a bad value for a
    /// known key is an error.
    #[requires(specs.iter().all(|s| s.is_well_formed()))]
    #[ensures(|r: &Result<ParamValues, ParamError>| r.as_ref().map_or(true, |v| v.is_valid_for(specs)))]
    pub fn from_query(specs: &'static [ParamSpec], query: &str) -> Result<ParamValues, ParamError> {
        todo!()
    }
}
