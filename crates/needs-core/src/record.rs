//! `check-result/1` records (evocaslab/ommascore `docs/spec.md`): what `check`, `lint` and `ci` print with
//! `--format check-result`, one JSON object per line.

use serde_json::{Map, Value};

use crate::report::Row;

/// A check this tool runs, with its `weight` (how much a failure matters) and `confidence`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// The check id.
    pub id: &'static str,
    /// 0 to 100.
    pub weight: u8,
    /// 0 to 100.
    pub confidence: u8,
}

/// One need on this machine: the answer of a probe is an observed fact.
pub const CHECK: Check = Check {
    id: "needs-check",
    weight: 70,
    confidence: 90,
};

/// `needs.yaml` is valid.
pub const LINT: Check = Check {
    id: "needs-lint",
    weight: 70,
    confidence: 90,
};

/// The workflows match the `ci` needs: the `run:` scripts are read by pattern, so this one can be wrong.
pub const CI: Check = Check {
    id: "needs-ci",
    weight: 50,
    confidence: 70,
};

/// The weight of an optional need: nothing fails without it.
const OPTIONAL_WEIGHT: u8 = 20;

/// One record without the fields every record of a run shares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    check: Check,
    outcome: &'static str,
    evidence: String,
    part: Option<String>,
}

impl Record {
    /// The record of a whole check; `outcome` is one of the outcomes of the spec.
    #[must_use]
    pub fn new(check: Check, outcome: &'static str, evidence: impl Into<String>) -> Self {
        Self {
            check,
            outcome,
            evidence: evidence.into(),
            part: None,
        }
    }

    /// The record of one row of `check`: its part is the need, so each need keeps its own identity.
    #[must_use]
    pub fn of_row(row: &Row) -> Self {
        let outcome = match row.state.as_str() {
            "ok" => "pass",
            "MISS" => "fail",
            // met in a weaker way, or an optional need that is not met
            "virt" | "soft" | "opt" => "warn",
            "n.a." => "n-a",
            // `unknown`, and `skip`: nothing was checked, so it must count against coverage
            _ => "unknown",
        };
        let mut check = CHECK;
        if row.level == "optional" {
            check.weight = OPTIONAL_WEIGHT;
        }
        let part = if row.part.is_empty() {
            format!("{}:{}", row.kind, row.name)
        } else {
            format!("{}/{}:{}", row.part, row.kind, row.name)
        };
        Self {
            part: Some(part),
            ..Self::new(check, outcome, row.detail.clone())
        }
    }

    /// The record as one JSON line.
    #[must_use]
    pub fn line(&self, subject: &str, checker: &str) -> String {
        let words: Vec<&str> = self.evidence.split_whitespace().collect();
        let mut fields = Map::new();
        fields.insert("subject".to_owned(), subject.into());
        fields.insert("check".to_owned(), self.check.id.into());
        fields.insert("outcome".to_owned(), self.outcome.into());
        fields.insert("weight".to_owned(), self.check.weight.into());
        fields.insert("confidence".to_owned(), self.check.confidence.into());
        fields.insert("checker".to_owned(), checker.into());
        fields.insert("evidence".to_owned(), words.join(" ").into());
        if let Some(id) = &self.part {
            let mut part = Map::new();
            part.insert("kind".to_owned(), "dependency".into());
            part.insert("id".to_owned(), id.as_str().into());
            fields.insert("part".to_owned(), part.into());
        }
        Value::Object(fields).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_state_maps_to_an_outcome() {
        for (state, outcome) in [
            ("ok", "pass"),
            ("MISS", "fail"),
            ("unknown", "unknown"),
            ("skip", "unknown"),
            ("opt", "warn"),
            ("virt", "warn"),
            ("soft", "warn"),
            ("n.a.", "n-a"),
        ] {
            let row = Row {
                state: state.to_owned(),
                name: "git".to_owned(),
                kind: "tool".to_owned(),
                level: "required".to_owned(),
                part: "web".to_owned(),
                detail: "two\nlines".to_owned(),
            };
            let record = Record::of_row(&row);
            assert_eq!(record.outcome, outcome, "{state}");
            let line = record.line("demo", "needs 0");
            assert!(line.contains("\"id\":\"web/tool:git\""), "{line}");
            assert!(line.contains("\"evidence\":\"two lines\""), "{line}");
        }
    }
}
