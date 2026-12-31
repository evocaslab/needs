//! The `check` report: one [`Row`] per need, as text lines or as `json.dumps(..., indent=2)` would write them.

use crate::py;

/// One need checked on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// ok, MISS, unknown, opt, virt, soft, n.a., skip.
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

fn json_string_array(items: &[String], indent: &str) -> String {
    if items.is_empty() {
        return "[]".to_owned();
    }
    let lines: Vec<String> = items
        .iter()
        .map(|item| format!("{indent}  {}", py::json_string(item)))
        .collect();
    format!("[\n{}\n{indent}]", lines.join(",\n"))
}

/// The `lint` result as JSON: `{"ok": bool, "problems": [...]}`.
#[must_use]
pub fn lint_json(problems: &[String]) -> String {
    let ok = problems.is_empty();
    let list = json_string_array(problems, "  ");
    format!("{{\n  \"ok\": {ok},\n  \"problems\": {list}\n}}")
}

/// The `ci` result as JSON: `{"state": "ok" | "n.a." | "diff", "problems": [...]}`.
#[must_use]
pub fn ci_json(state: &str, problems: &[String]) -> String {
    let state = py::json_string(state);
    let list = json_string_array(problems, "  ");
    format!("{{\n  \"state\": {state},\n  \"problems\": {list}\n}}")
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
        let unknown = rows.iter().filter(|row| row.state == "unknown").count();
        let unknown = if unknown == 0 {
            String::new()
        } else {
            format!(", {unknown} unknown")
        };
        format!("{} needs, {misses} missing{unknown}", rows.len())
    });
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lint_json_shapes() {
        let ok = lint_json(&[]);
        assert_eq!(ok, "{\n  \"ok\": true,\n  \"problems\": []\n}");
        let parsed: serde_json::Value = serde_json::from_str(&ok).unwrap();
        assert_eq!(parsed["ok"], serde_json::json!(true));
        assert_eq!(parsed["problems"], serde_json::json!([]));

        let bad = lint_json(&["first \"quote\"".to_owned(), "second".to_owned()]);
        let parsed: serde_json::Value = serde_json::from_str(&bad).unwrap();
        assert_eq!(parsed["ok"], serde_json::json!(false));
        assert_eq!(
            parsed["problems"],
            serde_json::json!(["first \"quote\"", "second"])
        );
    }

    #[test]
    fn ci_json_shapes() {
        let ok = ci_json("ok", &[]);
        let parsed: serde_json::Value = serde_json::from_str(&ok).unwrap();
        assert_eq!(parsed["state"], serde_json::json!("ok"));
        assert_eq!(parsed["problems"], serde_json::json!([]));

        let na = ci_json("n.a.", &[]);
        let parsed: serde_json::Value = serde_json::from_str(&na).unwrap();
        assert_eq!(parsed["state"], serde_json::json!("n.a."));

        let diff = ci_json("diff", &["missing apt".to_owned()]);
        let parsed: serde_json::Value = serde_json::from_str(&diff).unwrap();
        assert_eq!(parsed["state"], serde_json::json!("diff"));
        assert_eq!(parsed["problems"], serde_json::json!(["missing apt"]));
    }
}
