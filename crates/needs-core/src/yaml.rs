//! YAML loading with the values PyYAML's `yaml.safe_load` gives.
//!
//! `saphyr-parser` reads the events (YAML 1.2 syntax); this module builds the tree and resolves plain scalars by
//! PyYAML's YAML 1.1 resolver: `yes`/`no`/`on`/`off` are booleans, `0755` is octal, `1_000` is an int, `1e3` is a
//! string (a float needs a dot), `2026-11-01` is a date. Merge keys (`<<`) follow `SafeConstructor.flatten_mapping`;
//! a repeated key keeps its first position and takes the last value, as a Python dict does.
//!
//! Not supported (PyYAML loads them, `needs.yaml` never uses them): `!!binary`, `!!set`, `!!omap`, `!!pairs` and an
//! anchor that refers to the node it is defined on. They are load errors here.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use saphyr_parser::{Event, Parser, ScalarStyle};

use crate::py;

/// A YAML loading failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct YamlError(String);

/// A loaded value, typed as PyYAML would type it.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// `~`, `null`, empty.
    Null,
    /// `true`, `yes`, `on`, ...
    Bool(bool),
    /// An integer (one that does not fit an `i128` loads as text).
    Int(i128),
    /// A float.
    Float(f64),
    /// Text.
    Str(String),
    /// A date or date-time: its Python `str` and `repr`.
    Timestamp {
        /// `str(value)`.
        text: String,
        /// `repr(value)`.
        repr: String,
    },
    /// A list.
    Seq(Vec<Self>),
    /// A mapping.
    Map(Mapping),
}

/// A mapping that keeps the insertion order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mapping {
    entries: Vec<(Value, Value)>,
}

impl Mapping {
    /// The value of a text key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries
            .iter()
            .find(|(k, _)| matches!(k, Value::Str(text) if text == key))
            .map(|(_, v)| v)
    }

    /// Whether the text key is present.
    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// The keys in order.
    pub fn keys(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(k, _)| k)
    }

    /// The values in order.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(_, v)| v)
    }

    /// The number of keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there is no key.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn insert(&mut self, key: Value, value: Value) {
        if let Some(slot) = self.entries.iter_mut().find(|(k, _)| key_eq(k, &key)) {
            slot.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }
}

/// Python's `==` between two hashable keys (`1 == 1.0 == True`).
fn key_eq(a: &Value, b: &Value) -> bool {
    match (number(a), number(b)) {
        // exact, as Python: `1e-16` is not `0`, `inf` is `inf` and `nan` is nothing
        (Some(x), Some(y)) => return x.partial_cmp(&y) == Some(Ordering::Equal),
        (Some(_), None) | (None, Some(_)) => return false,
        (None, None) => {}
    }
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Str(x), Value::Str(y))
        | (Value::Timestamp { text: x, .. }, Value::Timestamp { text: y, .. }) => x == y,
        _ => false,
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "key equality across int and float, as Python compares them"
)]
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::Int(i) => Some(*i as f64),
        Value::Float(f) => Some(*f),
        _ => None,
    }
}

impl Value {
    /// Python's `str(value)`.
    #[must_use]
    pub fn py_str(&self) -> String {
        match self {
            Self::Str(text) | Self::Timestamp { text, .. } => text.clone(),
            other => other.py_repr(),
        }
    }

    /// Python's `repr(value)`.
    #[must_use]
    pub fn py_repr(&self) -> String {
        match self {
            Self::Null => "None".to_owned(),
            Self::Bool(true) => "True".to_owned(),
            Self::Bool(false) => "False".to_owned(),
            Self::Int(i) => i.to_string(),
            Self::Float(f) => py::float_repr(*f),
            Self::Str(text) => py::str_repr(text),
            Self::Timestamp { repr, .. } => repr.clone(),
            Self::Seq(items) => {
                let parts: Vec<String> = items.iter().map(Self::py_repr).collect();
                format!("[{}]", parts.join(", "))
            }
            Self::Map(map) => {
                let parts: Vec<String> = map
                    .entries
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k.py_repr(), v.py_repr()))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
        }
    }

    /// Python's truthiness (`bool(value)`).
    #[must_use]
    pub fn truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(b) => *b,
            Self::Int(i) => *i != 0,
            Self::Float(f) => *f != 0.0,
            Self::Str(text) => !text.is_empty(),
            Self::Timestamp { .. } => true,
            Self::Seq(items) => !items.is_empty(),
            Self::Map(map) => !map.is_empty(),
        }
    }

    /// The mapping, if this is one.
    #[must_use]
    pub const fn as_map(&self) -> Option<&Mapping> {
        if let Self::Map(map) = self {
            Some(map)
        } else {
            None
        }
    }

    /// The list, if this is one.
    #[must_use]
    pub fn as_seq(&self) -> Option<&[Self]> {
        if let Self::Seq(items) = self {
            Some(items)
        } else {
            None
        }
    }

    /// Python's `value == 1` (an int, a float or `True`).
    #[must_use]
    pub fn equals_one(&self) -> bool {
        number(self) == Some(1.0)
    }
}

/// A node before construction (the composer's tree).
#[derive(Debug, Clone)]
enum Node {
    Scalar {
        value: String,
        plain: bool,
        tag: Option<String>,
    },
    Seq {
        items: Vec<Self>,
        tag: Option<String>,
    },
    Map {
        pairs: Vec<(Self, Self)>,
        tag: Option<String>,
    },
}

enum Frame {
    Seq {
        items: Vec<Node>,
        tag: Option<String>,
        anchor: usize,
    },
    Map {
        pairs: Vec<(Node, Node)>,
        key: Option<Node>,
        tag: Option<String>,
        anchor: usize,
    },
}

const CORE: &str = "tag:yaml.org,2002:";

/// Load one YAML document as PyYAML's `yaml.safe_load` would; an empty stream is [`Value::Null`].
///
/// # Errors
///
/// A syntax error, more than one document, an unknown tag, an unhashable key or a bad tagged value.
pub fn load(text: &str) -> Result<Value, YamlError> {
    compose(text)?.map_or(Ok(Value::Null), |node| construct(&node))
}

fn compose(text: &str) -> Result<Option<Node>, YamlError> {
    let mut anchors: HashMap<usize, Node> = HashMap::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut root = None;
    let mut documents = 0_usize;
    for event in Parser::new_from_str(text) {
        let (event, _) = event.map_err(|error| YamlError(error.to_string()))?;
        let finished = match event {
            Event::DocumentStart(_) => {
                documents += 1;
                if documents > 1 {
                    return Err(YamlError(
                        "expected a single document in the stream".to_owned(),
                    ));
                }
                None
            }
            Event::Scalar(value, style, anchor, tag) => {
                let node = Node::Scalar {
                    value: value.into_owned(),
                    plain: style == ScalarStyle::Plain,
                    tag: tag.map(|t| format!("{}{}", t.handle, t.suffix)),
                };
                Some((node, anchor))
            }
            Event::Alias(id) => {
                let node = anchors
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| YamlError("found undefined alias".to_owned()))?;
                Some((node, 0))
            }
            Event::SequenceStart(anchor, tag) => {
                stack.push(Frame::Seq {
                    items: Vec::new(),
                    tag: tag.map(|t| format!("{}{}", t.handle, t.suffix)),
                    anchor,
                });
                None
            }
            Event::MappingStart(anchor, tag) => {
                let tag = tag.map(|t| format!("{}{}", t.handle, t.suffix));
                stack.push(Frame::Map {
                    pairs: Vec::new(),
                    key: None,
                    tag,
                    anchor,
                });
                None
            }
            Event::SequenceEnd | Event::MappingEnd => match stack.pop() {
                Some(Frame::Seq { items, tag, anchor }) => Some((Node::Seq { items, tag }, anchor)),
                Some(Frame::Map {
                    pairs, tag, anchor, ..
                }) => Some((Node::Map { pairs, tag }, anchor)),
                None => return Err(YamlError("unbalanced collection end".to_owned())),
            },
            _ => None,
        };
        let Some((node, anchor)) = finished else {
            continue;
        };
        if anchor > 0 {
            drop(anchors.insert(anchor, node.clone()));
        }
        match stack.last_mut() {
            None => root = Some(node),
            Some(Frame::Seq { items, .. }) => items.push(node),
            Some(Frame::Map { pairs, key, .. }) => match key.take() {
                Some(k) => pairs.push((k, node)),
                None => *key = Some(node),
            },
        }
    }
    Ok(root)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Str,
    Null,
    Bool,
    Int,
    Float,
    Timestamp,
    Merge,
    Value,
    Unknown,
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|_| Regex::new("$^").unwrap_or_else(|_| unreachable_regex()))
}

#[expect(
    clippy::panic,
    reason = "only reached if the regex engine cannot compile `$^`, a constant"
)]
fn unreachable_regex() -> Regex {
    panic!("the regex engine rejected a constant pattern")
}

// PyYAML 6 resolver.py, in its registration order (the first match wins).
static BOOL: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:yes|Yes|YES|no|No|NO|true|True|TRUE|false|False|FALSE|on|On|ON|off|Off|OFF)$")
});
static FLOAT: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"^(?:[-+]?(?:[0-9][0-9_]*)\.[0-9_]*(?:[eE][-+][0-9]+)?",
        r"|\.[0-9][0-9_]*(?:[eE][-+][0-9]+)?",
        r"|[-+]?[0-9][0-9_]*(?::[0-5]?[0-9])+\.[0-9_]*",
        r"|[-+]?\.(?:inf|Inf|INF)",
        r"|\.(?:nan|NaN|NAN))$",
    ))
});
static INT: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"^(?:[-+]?0b[0-1_]+",
        r"|[-+]?0[0-7_]+",
        r"|[-+]?(?:0|[1-9][0-9_]*)",
        r"|[-+]?0x[0-9a-fA-F_]+",
        r"|[-+]?[1-9][0-9_]*(?::[0-5]?[0-9])+)$",
    ))
});
static NULL: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:~|null|Null|NULL|)$"));
static TIMESTAMP: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"^(?:[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]",
        r"|[0-9][0-9][0-9][0-9]-[0-9][0-9]?-[0-9][0-9]?",
        r"(?:[Tt]|[ \t]+)[0-9][0-9]?",
        r":[0-9][0-9]:[0-9][0-9](?:\.[0-9]*)?",
        r"(?:[ \t]*(?:Z|[-+][0-9][0-9]?(?::[0-9][0-9])?))?)$",
    ))
});
static TIMESTAMP_PARTS: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"^(?P<year>[0-9][0-9][0-9][0-9])-(?P<month>[0-9][0-9]?)-(?P<day>[0-9][0-9]?)",
        r"(?:(?:[Tt]|[ \t]+)(?P<hour>[0-9][0-9]?):(?P<minute>[0-9][0-9]):(?P<second>[0-9][0-9])",
        r"(?:\.(?P<fraction>[0-9]*))?",
        r"(?:[ \t]*(?P<tz>Z|(?P<tz_sign>[-+])(?P<tz_hour>[0-9][0-9]?)(?::(?P<tz_minute>[0-9][0-9]))?))?)?$",
    ))
});

/// The tag PyYAML's resolver gives a plain scalar.
fn resolve_plain(value: &str) -> Kind {
    let first = value.chars().next();
    let starts = |set: &str| first.is_some_and(|c| set.contains(c));
    if starts("yYnNtTfFoO") && BOOL.is_match(value) {
        return Kind::Bool;
    }
    if starts("-+0123456789.") && FLOAT.is_match(value) {
        return Kind::Float;
    }
    if starts("-+0123456789") && INT.is_match(value) {
        return Kind::Int;
    }
    if value == "<<" {
        return Kind::Merge;
    }
    if (first.is_none() || starts("~nN")) && NULL.is_match(value) {
        return Kind::Null;
    }
    if starts("0123456789") && TIMESTAMP.is_match(value) {
        return Kind::Timestamp;
    }
    if value == "=" {
        return Kind::Value;
    }
    if matches!(value, "!" | "&" | "*") {
        return Kind::Unknown;
    }
    Kind::Str
}

fn scalar_kind(value: &str, plain: bool, tag: Option<&str>) -> Kind {
    match tag {
        Some("!") => Kind::Str,
        Some(full) => match full.strip_prefix(CORE) {
            Some("str") => Kind::Str,
            Some("null") => Kind::Null,
            Some("bool") => Kind::Bool,
            Some("int") => Kind::Int,
            Some("float") => Kind::Float,
            Some("timestamp") => Kind::Timestamp,
            Some("merge") => Kind::Merge,
            Some("value") => Kind::Value,
            _ => Kind::Unknown,
        },
        None if plain => resolve_plain(value),
        None => Kind::Str,
    }
}

fn construct(node: &Node) -> Result<Value, YamlError> {
    match node {
        Node::Scalar { value, plain, tag } => {
            match (scalar_kind(value, *plain, tag.as_deref()), tag) {
                (Kind::Unknown, Some(full)) => Err(YamlError(format!(
                    "could not determine a constructor for the tag {full:?}"
                ))),
                (kind, _) => construct_scalar(value, kind),
            }
        }
        Node::Seq { items, tag } => {
            check_collection_tag(tag.as_deref(), "seq")?;
            items
                .iter()
                .map(construct)
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Seq)
        }
        Node::Map { pairs, tag } => {
            check_collection_tag(tag.as_deref(), "map")?;
            let mut map = Mapping::default();
            for (key, value) in flatten(pairs)? {
                let key = construct(&key)?;
                if matches!(key, Value::Seq(_) | Value::Map(_)) {
                    return Err(YamlError("found unhashable key".to_owned()));
                }
                map.insert(key, construct(&value)?);
            }
            Ok(Value::Map(map))
        }
    }
}

fn check_collection_tag(tag: Option<&str>, kind: &str) -> Result<(), YamlError> {
    match tag {
        None | Some("!") => Ok(()),
        Some(full) if full.strip_prefix(CORE) == Some(kind) => Ok(()),
        Some(full) => Err(YamlError(format!(
            "could not determine a constructor for the tag {full:?}"
        ))),
    }
}

fn is_merge_key(node: &Node) -> bool {
    matches!(node, Node::Scalar { value, plain, tag } if scalar_kind(value, *plain, tag.as_deref()) == Kind::Merge)
}

fn is_value_key(node: &Node) -> bool {
    matches!(node, Node::Scalar { value, plain, tag } if scalar_kind(value, *plain, tag.as_deref()) == Kind::Value)
}

/// `SafeConstructor.flatten_mapping`: merged pairs first (later maps of a `<<` list first), then the own pairs.
fn flatten(pairs: &[(Node, Node)]) -> Result<Vec<(Node, Node)>, YamlError> {
    let mut merged = Vec::new();
    let mut own = Vec::new();
    for (key, value) in pairs {
        if is_merge_key(key) {
            match value {
                Node::Map { pairs: sub, .. } => merged.extend(flatten(sub)?),
                Node::Seq { items, .. } => {
                    let mut submerge = Vec::new();
                    for item in items {
                        let Node::Map { pairs: sub, .. } = item else {
                            return Err(YamlError("expected a mapping for merging".to_owned()));
                        };
                        submerge.push(flatten(sub)?);
                    }
                    for sub in submerge.into_iter().rev() {
                        merged.extend(sub);
                    }
                }
                Node::Scalar { .. } => {
                    return Err(YamlError(
                        "expected a mapping or list of mappings for merging".to_owned(),
                    ));
                }
            }
        } else if is_value_key(key) {
            let text = Node::Scalar {
                value: "=".to_owned(),
                plain: false,
                tag: None,
            };
            own.push((text, value.clone()));
        } else {
            own.push((key.clone(), value.clone()));
        }
    }
    merged.extend(own);
    Ok(merged)
}

fn construct_scalar(value: &str, kind: Kind) -> Result<Value, YamlError> {
    match kind {
        Kind::Str => Ok(Value::Str(value.to_owned())),
        Kind::Null => Ok(Value::Null),
        Kind::Bool => match value.to_lowercase().as_str() {
            "yes" | "true" | "on" => Ok(Value::Bool(true)),
            "no" | "false" | "off" => Ok(Value::Bool(false)),
            _ => Err(YamlError(format!("not a boolean: {value:?}"))),
        },
        Kind::Int => construct_int(value),
        Kind::Float => construct_float(value),
        Kind::Timestamp => construct_timestamp(value),
        Kind::Merge | Kind::Value | Kind::Unknown => Err(YamlError(format!(
            "could not determine a constructor for the scalar {value:?}"
        ))),
    }
}

fn bad_number(value: &str) -> YamlError {
    YamlError(format!("not a number: {value:?}"))
}

fn construct_int(value: &str) -> Result<Value, YamlError> {
    let cleaned = value.replace('_', "");
    let (sign, digits) = match cleaned.strip_prefix('-') {
        Some(rest) => (-1_i128, rest.to_owned()),
        None => (1, cleaned.strip_prefix('+').unwrap_or(&cleaned).to_owned()),
    };
    let parsed = if digits == "0" {
        Some(0)
    } else if let Some(bin) = digits.strip_prefix("0b") {
        i128::from_str_radix(bin, 2).ok()
    } else if let Some(hex) = digits.strip_prefix("0x") {
        i128::from_str_radix(hex, 16).ok()
    } else if digits.starts_with('0') {
        i128::from_str_radix(&digits, 8).ok()
    } else if digits.contains(':') {
        sexagesimal(&digits)
    } else {
        digits.parse::<i128>().ok()
    };
    match parsed.and_then(|n| n.checked_mul(sign)) {
        Some(n) => Ok(Value::Int(n)),
        None if digits
            .chars()
            .all(|c| c.is_ascii_hexdigit() || "xob:".contains(c))
            && !digits.is_empty() =>
        {
            Ok(Value::Str(value.to_owned()))
        }
        None => Err(bad_number(value)),
    }
}

fn sexagesimal(digits: &str) -> Option<i128> {
    digits.split(':').try_fold(0_i128, |total, part| {
        total
            .checked_mul(60)?
            .checked_add(part.parse::<i128>().ok()?)
    })
}

fn construct_float(value: &str) -> Result<Value, YamlError> {
    let cleaned = value.replace('_', "").to_lowercase();
    let (sign, body) = match cleaned.strip_prefix('-') {
        Some(rest) => (-1.0, rest.to_owned()),
        None => (
            1.0,
            cleaned.strip_prefix('+').unwrap_or(&cleaned).to_owned(),
        ),
    };
    let magnitude = if body == ".inf" {
        f64::INFINITY
    } else if body == ".nan" {
        f64::NAN
    } else if body.contains(':') {
        sexagesimal_float(&body).ok_or_else(|| bad_number(value))?
    } else {
        parse_float(&body).ok_or_else(|| bad_number(value))?
    };
    Ok(Value::Float(sign * magnitude))
}

/// `1:30.5` as PyYAML sums it: from the last part, `value += digit * base`, so the result rounds the same.
#[expect(
    clippy::suboptimal_flops,
    reason = "a fused multiply-add rounds differently from Python"
)]
fn sexagesimal_float(body: &str) -> Option<f64> {
    let mut value = 0.0;
    let mut base = 1.0;
    for part in body.rsplit(':') {
        value += parse_float(part)? * base;
        base *= 60.0;
    }
    Some(value)
}

/// Python's `float()` on the shapes the resolver lets through (`1.`, `.5`, `1.e+5`).
fn parse_float(text: &str) -> Option<f64> {
    let (mantissa, exponent) = text
        .split_once('e')
        .map_or((text, None), |(m, e)| (m, Some(e)));
    let mut normal = String::new();
    if mantissa.starts_with('.') {
        normal.push('0');
    }
    normal.push_str(mantissa);
    if mantissa.ends_with('.') {
        normal.push('0');
    }
    if let Some(exponent) = exponent {
        normal.push('e');
        normal.push_str(exponent);
    }
    normal.parse::<f64>().ok()
}

fn construct_timestamp(value: &str) -> Result<Value, YamlError> {
    let bad = || YamlError(format!("not a timestamp: {value:?}"));
    let parts = TIMESTAMP_PARTS.captures(value).ok_or_else(bad)?;
    let int = |name: &str| {
        parts
            .name(name)
            .and_then(|m| m.as_str().parse::<u32>().ok())
    };
    let (year, month, day) = (
        int("year").ok_or_else(bad)?,
        int("month").ok_or_else(bad)?,
        int("day").ok_or_else(bad)?,
    );
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) || year == 0 {
        return Err(bad());
    }
    let date = format!("{year:04}-{month:02}-{day:02}");
    let Some(hour) = int("hour") else {
        return Ok(Value::Timestamp {
            text: date,
            repr: format!("datetime.date({year}, {month}, {day})"),
        });
    };
    let (minute, second) = (
        int("minute").ok_or_else(bad)?,
        int("second").ok_or_else(bad)?,
    );
    if hour > 23 || minute > 59 || second > 59 {
        return Err(bad());
    }
    let mut fraction: String = parts
        .name("fraction")
        .map_or("", |m| m.as_str())
        .chars()
        .take(6)
        .collect();
    while fraction.len() < 6 {
        fraction.push('0');
    }
    let micro: u32 = fraction.parse().unwrap_or(0);
    let fraction = if micro > 0 {
        format!(".{micro:06}")
    } else {
        String::new()
    };
    let zone = if parts.name("tz_sign").is_some() {
        let total = int("tz_hour").unwrap_or(0) * 60 + int("tz_minute").unwrap_or(0);
        let negative = parts.name("tz_sign").is_some_and(|m| m.as_str() == "-") && total > 0;
        format!(
            "{}{:02}:{:02}",
            if negative { '-' } else { '+' },
            total / 60 % 24,
            total % 60
        )
    } else if parts.name("tz").is_some() {
        "+00:00".to_owned()
    } else {
        String::new()
    };
    let text = format!("{date} {hour:02}:{minute:02}:{second:02}{fraction}{zone}");
    let repr = format!("datetime.datetime({year}, {month}, {day}, {hour}, {minute}, {second})");
    Ok(Value::Timestamp { text, repr })
}

const fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(text: &str) -> Mapping {
        load(text).unwrap().as_map().cloned().unwrap()
    }

    #[test]
    fn a_merge_of_something_else_than_mappings_is_an_error() {
        let listed = load("base: &b {x: 1}\nm: {<<: [*b, bad]}\n").unwrap_err();
        assert!(
            listed.0.contains("expected a mapping for merging"),
            "{listed:?}"
        );
        let scalar = load("m: {<<: bad}\n").unwrap_err();
        assert!(
            scalar.0.contains("mapping or list of mappings"),
            "{scalar:?}"
        );
    }

    #[test]
    fn plain_scalars_resolve_like_pyyaml() {
        let map = top(concat!(
            "a: yes\nb: 'yes'\nc: 0755\nd: 1_000\ne: 1e3\nf: 1.10\ng: 2026-11-01\nh: ~\ni:\nj: 089\n",
            "k: 1:30\nl: .5\nm: on\nn: 0x1F\no: 2026-1-5 7:08:09.5Z\n"
        ));
        let shown: Vec<String> = map.values().map(Value::py_str).collect();
        assert_eq!(
            shown,
            [
                "True",
                "yes",
                "493",
                "1000",
                "1e3",
                "1.1",
                "2026-11-01",
                "None",
                "None",
                "089",
                "90",
                "0.5",
                "True",
                "31",
                "2026-01-05 07:08:09.500000+00:00"
            ]
        );
    }

    #[test]
    fn merge_keys_and_duplicates_follow_pyyaml() {
        let map = top("base: &b {x: 1, y: 2}\nm:\n  <<: *b\n  y: 3\n  x: 4\n  x: 5\n");
        let merged = map.get("m").and_then(Value::as_map).unwrap();
        assert_eq!(merged.py_repr_for_test(), "{'x': 5, 'y': 3}");
    }

    #[test]
    fn number_keys_are_equal_only_when_exactly_equal() {
        let map = top("0: a\n1.0e-17: b\n.inf: c\n.inf: d\n");
        assert_eq!(map.py_repr_for_test(), "{0: 'a', 1e-17: 'b', inf: 'd'}");
        assert!(!Value::Float(0.999_999_999_999_999_9).equals_one());
        assert!(Value::Int(1).equals_one());
    }

    #[test]
    fn errors_on_two_documents_and_unknown_tags() {
        assert_eq!(
            load("a: 1\n---\nb: 2\n").unwrap_err().to_string(),
            "expected a single document in the stream"
        );
        assert!(
            load("a: !Ref x\n")
                .unwrap_err()
                .to_string()
                .contains("!Ref")
        );
        assert_eq!(load("").unwrap(), Value::Null);
        assert_ne!(load("a: [").unwrap_err().to_string(), "");
    }

    impl Mapping {
        fn py_repr_for_test(&self) -> String {
            Value::Map(self.clone()).py_repr()
        }
    }
}
