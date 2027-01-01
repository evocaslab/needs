//! `pinned_by`: the version a native pin file holds (`needs.py`'s `read_pin`, without the file read).
//!
//! `*.toml` and `*.json` files are walked by the dotted key after `#`; `rust-toolchain.toml` defaults to
//! `toolchain.channel`; any other file yields the value of the `key=value` line, or without a key its first non-empty
//! line that does not start with `#`.
//! Values print as Python's `str()` (`True`, `1.0`, `2026-11-01 10:00:00+00:00`).
//! toml 1.x: `toml_datetime::Time.second` is an `Option` (TOML 1.1 lets it be left out).

use crate::py;

/// How an installed version stands against the value of a pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinMatch {
    /// The version is one the pin allows, or the pin names a channel.
    Met,
    /// The pin asks for another version.
    Other,
    /// The value holds no version to compare with.
    NoVersion,
}

/// Names a pin can give instead of a version; any installed version meets one.
const CHANNELS: [&str; 6] = ["stable", "beta", "nightly", "lts", "latest", "system"];
const OPERATORS: [&str; 10] = [">=", "<=", "==", "~=", "!=", ">", "<", "=", "^", "~"];

/// Compare an installed version with a pin: `1.2`, `==1.2.*`, `>=1.2,<2`, `^1 || ^3`, `name@1.2.3+hash` or a
/// channel. A plain version asks for the parts it names; with `major_only` (a package manager, which switches to the
/// pinned release itself) only for its first part.
#[must_use]
pub fn pin_match(pin: &str, found: &[u128], major_only: bool) -> PinMatch {
    let pin = pin.trim();
    // The name alone, `lts/*` or with a target (`stable-x86_64-…`); `lts/jod` and `beta-cli@3.0.0` are not channels.
    // A channel with a date (`nightly-2026-01-01`) is one build, which no version number tells.
    let channel = |name: &&str| {
        pin.strip_prefix(*name).is_some_and(|rest| {
            rest.is_empty()
                || rest == "/*"
                || rest.strip_prefix('-').is_some_and(|target| {
                    !target.starts_with(|c: char| c.is_ascii_digit()) && !target.contains('@')
                })
        })
    };
    if CHANNELS.iter().any(channel) {
        return PinMatch::Met;
    }
    let pin = bare(pin);
    let mut met = false;
    for alternative in pin.split("||") {
        let Some(clauses) = clauses(alternative) else {
            return PinMatch::NoVersion;
        };
        met |= clauses.iter().all(|(operator, wanted)| {
            if major_only {
                wanted.first() == found.first()
            } else {
                meets(operator, wanted, found)
            }
        });
    }
    if met { PinMatch::Met } else { PinMatch::Other }
}

/// The version of a pin without its package name and hash.
fn bare(pin: &str) -> &str {
    let pin = pin.trim();
    let pin = pin.rsplit_once('@').map_or(pin, |(_, version)| version);
    pin.split_once('+').map_or(pin, |(version, _)| version)
}

/// The version of a pin that names one pre-release or variant (`3.15.0rc1`, `3.14t`, `1.91.0-beta.2`). [`pin_match`]
/// compares only its numbers, so a caller asks the tool for the whole text too.
#[must_use]
pub fn pre_release(pin: &str) -> Option<&str> {
    let pin = bare(pin);
    let version = pin.trim_start_matches(['=', 'v', ' ']);
    let exact = !version.contains([',', ' ', '|']);
    let marked = version
        .split('.')
        .any(|part| split_part(part).is_some_and(|(_, mark)| !mark.is_empty()));
    (exact && version.starts_with(|c: char| c.is_ascii_digit()) && marked).then_some(version)
}

/// A dotted part as its number and its pre-release or variant mark; `None` when it is neither.
fn split_part(part: &str) -> Option<(u128, &str)> {
    let at = part
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(part.len());
    let (digits, mark) = part.split_at(at);
    let numbered = |prefix: &str| {
        mark.strip_prefix(prefix)
            .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit()))
    };
    let known = mark.is_empty()
        || mark == "t"
        || ["a", "b", "rc"].into_iter().any(numbered)
        || ["-alpha", "-beta", "-rc", "-pre", "-dev", "-nightly"]
            .into_iter()
            .any(|prefix| mark.starts_with(prefix));
    known
        .then(|| digits.parse().ok())
        .flatten()
        .map(|number| (number, mark))
}

/// The `(operator, version)` pairs of one alternative; `None` when a part of it is not one.
fn clauses(text: &str) -> Option<Vec<(&'static str, Vec<u128>)>> {
    let mut out = Vec::new();
    let mut pending = "";
    for word in text.split([',', ' ']).filter(|word| !word.is_empty()) {
        let written = OPERATORS
            .into_iter()
            .find(|operator| word.starts_with(operator));
        let rest = written
            .and_then(|operator| word.strip_prefix(operator))
            .unwrap_or(word);
        // what is left of an operator this does not know (`<>2`, `!1.0`)
        if rest.starts_with(['>', '<', '=', '~', '!', '^']) {
            return None;
        }
        let operator = written.unwrap_or(pending);
        if rest.is_empty() {
            pending = operator;
            continue;
        }
        pending = "";
        let mut version = Vec::new();
        for part in rest.strip_prefix('v').unwrap_or(rest).split('.') {
            if matches!(part, "*" | "x" | "X") {
                break;
            }
            let (number, mark) = split_part(part)?;
            version.push(number);
            // what follows a mark (`-beta.2`) belongs to it
            if !mark.is_empty() {
                break;
            }
        }
        if version.is_empty() {
            return None;
        }
        out.push((operator, version));
    }
    (!out.is_empty() && pending.is_empty()).then_some(out)
}

fn meets(operator: &str, wanted: &[u128], found: &[u128]) -> bool {
    let len = wanted.len().max(found.len());
    let padded = |version: &[u128]| {
        let mut out = version.to_vec();
        out.resize(len, 0);
        out
    };
    let (have, want) = (padded(found), padded(wanted));
    let same = |parts: usize| have.iter().take(parts).eq(wanted.iter().take(parts));
    match operator {
        ">=" => have >= want,
        "<=" => have <= want,
        ">" => have > want,
        "<" => have < want,
        "!=" => !same(wanted.len()),
        "^" => {
            let first = wanted.iter().position(|part| *part > 0);
            have >= want && same(first.map_or(wanted.len(), |at| at + 1))
        }
        "~" => have >= want && same(wanted.len().min(2)),
        "~=" => have >= want && same(wanted.len().saturating_sub(1).max(1)),
        _ => same(wanted.len()),
    }
}

/// Split `file#key.path` into the file and the key path.
#[must_use]
pub fn split_pin(spec: &str) -> (&str, &str) {
    spec.split_once('#').unwrap_or((spec, ""))
}

/// The version that `content` (the text of the pin file named `file_name`) holds under `key`.
#[must_use]
pub fn pin_value(file_name: &str, key: &str, content: &str) -> Option<String> {
    let key = if file_name == "rust-toolchain.toml" && key.is_empty() {
        "toolchain.channel"
    } else {
        key
    };
    let content = py::universal_newlines(content);
    let path = key.split('.').filter(|part| !part.is_empty());
    let value = match extension(file_name) {
        Some("toml") => {
            let mut value = toml::Value::Table(toml::from_str::<toml::Table>(&content).ok()?);
            for part in path {
                value = match value {
                    toml::Value::Table(mut table) => table.remove(part)?,
                    _ => return None,
                };
            }
            toml_text(&value)?
        }
        Some("json") => {
            let mut value: serde_json::Value = serde_json::from_str(&content).ok()?;
            for part in path {
                value = match value {
                    serde_json::Value::Object(mut map) => map.remove(part)?,
                    _ => return None,
                };
            }
            json_text(&value)?
        }
        _ if key.is_empty() => py::splitlines(&content)
            .into_iter()
            .find(|line| !py::strip(line).is_empty() && !line.starts_with('#'))
            .map(|line| py::strip(line).to_owned())?,
        _ => assigned(&content, key)?,
    };
    (!value.is_empty()).then_some(value)
}

/// The value of the shell-style assignment `key=value` (also after `export` or `readonly`), without its quotes.
fn assigned(content: &str, key: &str) -> Option<String> {
    py::splitlines(content).into_iter().find_map(|line| {
        let line = py::strip(line);
        let line = ["export ", "readonly "]
            .into_iter()
            .find_map(|word| line.strip_prefix(word))
            .unwrap_or(line);
        let value = line.strip_prefix(key)?.strip_prefix('=')?;
        let value = match value.chars().next()? {
            quote @ ('"' | '\'') => value.get(1..)?.split(quote).next()?,
            _ => value.split_whitespace().next()?,
        };
        Some(value.to_owned())
    })
}

/// The commit a pin names, when its value is one and not a version: seven or more hex digits, a letter among them.
#[must_use]
pub fn commit_of(pin: &str) -> Option<&str> {
    let hex = pin.len() >= 7
        && pin.bytes().all(|byte| byte.is_ascii_hexdigit())
        && pin.bytes().any(|byte| byte.is_ascii_alphabetic());
    hex.then(|| pin.get(..7)).flatten()
}

/// Python's `Path.suffix` without the dot (none for a dot file such as `.toml`).
fn extension(file_name: &str) -> Option<&str> {
    let (stem, ext) = file_name.rsplit_once('.')?;
    (!stem.is_empty() && !stem.chars().all(|c| c == '.')).then_some(ext)
}

fn toml_text(value: &toml::Value) -> Option<String> {
    match value {
        toml::Value::String(text) => Some(text.clone()),
        toml::Value::Integer(n) => Some(n.to_string()),
        toml::Value::Float(f) => Some(py::float_repr(*f)),
        toml::Value::Boolean(b) => Some(if *b { "True" } else { "False" }.to_owned()),
        toml::Value::Datetime(dt) => Some(datetime_text(dt)),
        toml::Value::Array(_) | toml::Value::Table(_) => None,
    }
}

/// Python's `str()` of the date, time or datetime `tomllib` returns.
fn datetime_text(dt: &toml::value::Datetime) -> String {
    let mut parts = Vec::new();
    if let Some(date) = dt.date {
        parts.push(format!(
            "{:04}-{:02}-{:02}",
            date.year, date.month, date.day
        ));
    }
    if let Some(time) = dt.time {
        let micro = time.nanosecond.unwrap_or(0) / 1000;
        let fraction = if micro > 0 {
            format!(".{micro:06}")
        } else {
            String::new()
        };
        parts.push(format!(
            "{:02}:{:02}:{:02}{fraction}",
            time.hour,
            time.minute,
            time.second.unwrap_or(0)
        ));
    }
    let zone = match dt.offset {
        Some(toml::value::Offset::Z) => "+00:00".to_owned(),
        Some(toml::value::Offset::Custom { minutes }) => {
            let sign = if minutes < 0 { '-' } else { '+' };
            let total = minutes.unsigned_abs();
            format!("{sign}{:02}:{:02}", total / 60, total % 60)
        }
        None => String::new(),
    };
    format!("{}{zone}", parts.join(" "))
}

fn json_text(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Bool(b) => Some(if *b { "True" } else { "False" }.to_owned()),
        serde_json::Value::Number(n) if n.is_f64() => n.as_f64().map(py::float_repr),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Null | serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_that_starts_like_a_channel_is_not_one() {
        let found = [16, 0, 0];
        for pin in ["stable", "lts/*", "stable-x86_64-unknown-linux-gnu"] {
            assert_eq!(pin_match(pin, &found, false), PinMatch::Met, "{pin}");
        }
        assert_eq!(pin_match("lts/jod", &found, false), PinMatch::NoVersion);
        assert_eq!(pin_match("beta-cli@3.0.0", &found, false), PinMatch::Other);
    }

    #[test]
    fn an_unknown_operator_is_no_version() {
        for pin in ["!1.0.0", "<>2", "! 1.0.0"] {
            assert_eq!(
                pin_match(pin, &[1, 0, 0], false),
                PinMatch::NoVersion,
                "{pin}"
            );
        }
        assert_eq!(
            pin_match(">= 1.0, != 2.0", &[1, 0, 0], false),
            PinMatch::Met
        );
    }

    #[test]
    fn reads_toml_json_and_plain_pins() {
        assert_eq!(
            pin_value(
                "rust-toolchain.toml",
                "",
                "[toolchain]\nchannel = \"1.90.0\"\n"
            )
            .as_deref(),
            Some("1.90.0")
        );
        assert_eq!(
            pin_value(
                "package.json",
                "engines.node",
                r#"{"engines": {"node": ">=22"}}"#
            )
            .as_deref(),
            Some(">=22")
        );
        assert_eq!(
            pin_value("package.json", "engines.nope", r#"{"engines": {}}"#),
            None
        );
        assert_eq!(
            pin_value(".python-version", "", "# c\n\n 3.12 \n").as_deref(),
            Some("3.12")
        );
        assert_eq!(
            pin_value(".python-version", "", "  # c\n3.12\n").as_deref(),
            Some("3.12")
        );
        assert_eq!(
            pin_value("a.toml", "v", "v = 1.0\n").as_deref(),
            Some("1.0")
        );
        assert_eq!(
            pin_value("a.toml", "d", "d = 2026-11-01T10:00:00Z\n").as_deref(),
            Some("2026-11-01 10:00:00+00:00")
        );
        assert_eq!(pin_value("a.json", "", "1.5").as_deref(), Some("1.5"));
        assert_eq!(
            pin_value(".pre-commit-config.yaml", "", "repos: []\n").as_deref(),
            Some("repos: []")
        );
    }
}
