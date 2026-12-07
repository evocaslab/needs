//! The `check` report: one [`Row`] per need, as text lines or as `json.dumps(..., indent=2)` would write them.

use crate::py;

/// One need checked on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// ok, MISS, opt, virt, soft, n.a., skip.
    pub state: String,
    /// The need's label.
    pub name: String,
    /// Its kind.
    pub kind: String,
    /// Its level.
    pub level: String,
    /// Its part.
    pub part: String,
    /// What was found, and why it is needed.
    pub detail: String,
}

/// The rows as JSON, byte-equal to `needs.py check --json`.
#[must_use]
pub fn json(rows: &[Row]) -> String {
    if rows.is_empty() {
        return "[]".to_owned();
    }
    let objects: Vec<String> = rows
        .iter()
        .map(|row| {
            let fields = [
                ("state", &row.state),
                ("name", &row.name),
                ("kind", &row.kind),
                ("level", &row.level),
                ("part", &row.part),
                ("detail", &row.detail),
            ];
            let lines: Vec<String> = fields
                .iter()
                .map(|(key, value)| format!("    \"{key}\": {}", py::json_string(value)))
                .collect();
            format!("  {{\n{}\n  }}", lines.join(",\n"))
        })
        .collect();
    format!("[\n{}\n]", objects.join(",\n"))
}

/// The text report, one line per element (without line ends).
#[must_use]
pub fn text(rows: &[Row], context: &str, part: &str, root: &str) -> Vec<String> {
    let part_note = if part.is_empty() {
        String::new()
    } else {
        format!(" part {part}")
    };
    let mut lines = vec![format!("== needs: context {context}{part_note} ({root})")];
    for row in rows {
        let row_part = if row.part.is_empty() {
            String::new()
        } else {
            format!(" ({})", row.part)
        };
        lines.push(format!(
            "{} {}{row_part} - {}",
            py::pad(&row.state, 5),
            row.name,
            row.detail
        ));
    }
    let misses = rows.iter().filter(|row| row.state == "MISS").count();
    lines.push(if rows.is_empty() {
        format!("no needs declared for {context}")
    } else {
        format!("{} needs, {misses} missing", rows.len())
    });
    lines
}
