//! `pinned_by`: the version a native pin file holds (`needs.py`'s `read_pin`, without the file read).
//!
//! `*.toml` and `*.json` files are walked by the dotted key after `#`; `rust-toolchain.toml` defaults to
//! `toolchain.channel`; any other file yields its first non-empty line that does not start with `#`.
//! Values print as Python's `str()` (`True`, `1.0`, `2026-11-01 10:00:00+00:00`).
//! toml 1.x: `toml_datetime::Time.second` is an `Option` (TOML 1.1 lets it be left out).

use crate::py;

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
        _ => py::splitlines(&content)
            .into_iter()
            .find(|line| !py::strip(line).is_empty() && !line.starts_with('#'))
            .map(|line| py::strip(line).to_owned())?,
    };
    (!value.is_empty()).then_some(value)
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
