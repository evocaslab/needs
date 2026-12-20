//! The `needs.yaml` schema: vocabularies, the [`Need`] record, and lint (`needs.py`'s `load_raw` and `lint_need`).

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::py;
use crate::yaml::{self, Mapping, Value};

/// The file name.
pub const NEEDS_FILE: &str = "needs.yaml";
/// The contexts a need applies to.
pub const CONTEXTS: [&str; 5] = ["run", "develop", "test", "ci", "release"];
/// The kinds of need.
pub const KINDS: [&str; 7] = [
    "tool", "package", "hardware", "service", "network", "env", "data",
];
/// The levels.
pub const LEVELS: [&str; 2] = ["required", "optional"];
/// The operating systems.
pub const OSES: [&str; 3] = ["linux", "macos", "windows"];
/// The longest `why`.
pub const WHY_MAX: usize = 110;
const COMMON_KEYS: [&str; 10] = [
    "kind", "name", "contexts", "part", "level", "why", "fallback", "check", "fix", "os",
];
const NAMED_KINDS: [&str; 4] = ["tool", "hardware", "service", "data"];
const HARDWARE_NAMES: [&str; 4] = ["display", "gpu", "memory", "disk"];

/// The keys a kind adds to the common ones.
#[must_use]
pub const fn kind_keys(kind: &str) -> &'static [&'static str] {
    match kind.as_bytes() {
        b"tool" => &["pinned_by", "min", "version", "override"],
        b"package" => &["apt", "brew", "dnf"],
        b"hardware" => &["protocols", "virtual_ok", "api", "software_ok"],
        b"service" => &["provided_by", "version"],
        b"network" => &["hosts", "login"],
        b"env" => &["names", "secret", "example"],
        b"data" => &["path", "url", "fetched_by"],
        _ => &[],
    }
}

/// The checks a kind allows.
#[must_use]
pub const fn kind_checks(kind: &str) -> &'static [&'static str] {
    match kind.as_bytes() {
        b"tool" => &["command", "none"],
        b"package" => &["package", "none"],
        b"hardware" => &["display", "gpu", "none"],
        b"service" => &["docker", "service", "none"],
        b"network" => &["url", "none"],
        b"env" => &["env", "none"],
        b"data" => &["file", "none"],
        _ => &[],
    }
}

fn anchored(pattern: &str) -> Regex {
    Regex::new(&format!(r"\A(?:{pattern})\z")).unwrap_or_else(|_| never())
}

#[expect(
    clippy::panic,
    reason = "the patterns are constants; a failure is a bug caught by the unit tests"
)]
fn never() -> Regex {
    panic!("a constant regex failed to compile")
}

static ENV_NAME: LazyLock<Regex> = LazyLock::new(|| anchored("[A-Z][A-Z0-9_]*"));
static TOOLSET_VERSION: LazyLock<Regex> = LazyLock::new(|| anchored(r"\d{4}\.\d{1,2}\.\d+"));
static VERSION_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+)*").unwrap_or_else(|_| never()));

/// The first dotted version in `content` (parts past `u128` saturate).
#[must_use]
pub fn version_tuple(content: &str) -> Option<Vec<u128>> {
    let found = VERSION_NUMBER.find(content)?;
    Some(
        found
            .as_str()
            .split('.')
            .map(|part| part.parse().unwrap_or(u128::MAX))
            .collect(),
    )
}

/// Python's `str(value)` for a scalar key; `""` when absent, null, a list or a mapping.
#[must_use]
pub fn text_of(raw: &Mapping, key: &str) -> String {
    match raw.get(key) {
        None | Some(Value::Null | Value::Seq(_) | Value::Map(_)) => String::new(),
        Some(value) => value.py_str(),
    }
}

/// Every item of a list key as text (empty when the key is not a list).
#[must_use]
pub fn strings_of(raw: &Mapping, key: &str) -> Vec<String> {
    raw.get(key)
        .and_then(Value::as_seq)
        .map_or_else(Vec::new, |items| items.iter().map(Value::py_str).collect())
}

/// Whether the value is a non-empty list of strings.
#[must_use]
pub fn is_strings(value: Option<&Value>) -> bool {
    value.and_then(Value::as_seq).is_some_and(|items| {
        !items.is_empty() && items.iter().all(|item| matches!(item, Value::Str(_)))
    })
}

/// One entry of `needs.yaml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Need {
    /// tool, package, hardware, ...
    pub kind: String,
    /// The name (a command, `display`, ...).
    pub name: String,
    /// The contexts.
    pub contexts: Vec<String>,
    /// required or optional.
    pub level: String,
    /// One line on why.
    pub why: String,
    /// How to check it.
    pub check: String,
    /// The part of the repo.
    pub part: String,
    /// What happens without an optional need.
    pub fallback: String,
    /// How to install it.
    pub fix: String,
    /// The operating systems it applies to (all when empty).
    pub oses: Vec<String>,
    /// `file#key` that holds the version.
    pub pinned_by: String,
    /// The lowest version (`min`).
    pub minimum: String,
    /// apt packages.
    pub apt: Vec<String>,
    /// brew packages.
    pub brew: Vec<String>,
    /// dnf packages.
    pub dnf: Vec<String>,
    /// A virtual display will do.
    pub virtual_ok: bool,
    /// The GPU API.
    pub api: String,
    /// Software rendering will do.
    pub software_ok: bool,
    /// Where a service comes from.
    pub provided_by: String,
    /// Network hosts.
    pub hosts: Vec<String>,
    /// Environment variable names.
    pub names: Vec<String>,
    /// A data path.
    pub path: String,
    /// What fetches the data.
    pub fetched_by: String,
}

impl Need {
    /// Build a need from a mapping.
    #[must_use]
    pub fn from_raw(raw: &Mapping) -> Self {
        Self {
            kind: text_of(raw, "kind"),
            name: text_of(raw, "name"),
            contexts: strings_of(raw, "contexts"),
            level: text_of(raw, "level"),
            why: text_of(raw, "why"),
            check: text_of(raw, "check"),
            part: text_of(raw, "part"),
            fallback: text_of(raw, "fallback"),
            fix: text_of(raw, "fix"),
            oses: strings_of(raw, "os"),
            pinned_by: text_of(raw, "pinned_by"),
            minimum: text_of(raw, "min"),
            apt: strings_of(raw, "apt"),
            brew: strings_of(raw, "brew"),
            dnf: strings_of(raw, "dnf"),
            virtual_ok: raw.get("virtual_ok") == Some(&Value::Bool(true)),
            api: text_of(raw, "api"),
            software_ok: raw.get("software_ok") == Some(&Value::Bool(true)),
            provided_by: text_of(raw, "provided_by"),
            hosts: strings_of(raw, "hosts"),
            names: strings_of(raw, "names"),
            path: text_of(raw, "path"),
            fetched_by: text_of(raw, "fetched_by"),
        }
    }

    /// A short name: the name, else the packages, hosts or variables, else the kind.
    #[must_use]
    pub fn label(&self) -> String {
        let packages = [&self.apt, &self.brew, &self.dnf]
            .into_iter()
            .find(|list| !list.is_empty());
        let candidates = [
            self.name.clone(),
            packages.map_or_else(String::new, |list| list.join(",")),
            self.hosts.join(","),
            self.names.join(","),
        ];
        candidates
            .into_iter()
            .find(|value| !value.is_empty())
            .unwrap_or_else(|| self.kind.clone())
    }
}

/// Read the top of `needs.yaml`: the raw needs and the problems that stop the file from being read at all.
#[must_use]
pub fn parse_raw(content: &str) -> (Vec<Mapping>, Vec<String>) {
    let data = match yaml::load(content) {
        Ok(data) => data,
        Err(error) => {
            return (
                Vec::new(),
                vec![format!("{NEEDS_FILE}: invalid YAML: {error}")],
            );
        }
    };
    let top = match data {
        Value::Map(top) if !top.is_empty() => top,
        _ => {
            return (
                Vec::new(),
                vec![format!(
                    "{NEEDS_FILE}: must be a mapping with `version` and `needs`"
                )],
            );
        }
    };
    let mut problems = Vec::new();
    if !top.get("version").is_some_and(Value::equals_one) {
        problems.push(format!("{NEEDS_FILE}: `version` must be 1"));
    }
    if let Some(toolset) = top.get("toolset")
        && !TOOLSET_VERSION.is_match(&toolset.py_str())
    {
        problems.push(format!(
            "{NEEDS_FILE}: `toolset` must be a calendar version YYYY.M.N (for example 2026.11.1)"
        ));
    }
    let Some(items) = top.get("needs").and_then(Value::as_seq) else {
        problems.push(format!("{NEEDS_FILE}: `needs` must be a list"));
        return (Vec::new(), problems);
    };
    let maps: Option<Vec<Mapping>> = items.iter().map(|item| item.as_map().cloned()).collect();
    let Some(maps) = maps else {
        problems.push(format!(
            "{NEEDS_FILE}: every entry of `needs` must be a mapping"
        ));
        return (Vec::new(), problems);
    };
    (maps, problems)
}

/// The problems of one need; `pin` reads a `pinned_by` spec (`None` when it yields no version).
pub fn lint_need(
    index: usize,
    raw: &Mapping,
    pin: &mut dyn FnMut(&str) -> Option<String>,
) -> Vec<String> {
    let need = Need::from_raw(raw);
    let name = format!("needs[{index}] ({})", need.label());
    let kind = need.kind.as_str();
    if !KINDS.contains(&kind) {
        return vec![format!(
            "{name}: `kind` must be one of {}",
            KINDS.join(", ")
        )];
    }
    let mut problems = unknown_keys(raw, kind)
        .into_iter()
        .map(|key| format!("{name}: unknown key `{key}` for kind {kind}"))
        .collect::<Vec<_>>();
    if need.contexts.is_empty()
        || need
            .contexts
            .iter()
            .any(|c| !CONTEXTS.contains(&c.as_str()))
        || !is_strings(raw.get("contexts"))
    {
        problems.push(format!(
            "{name}: `contexts` must be a non-empty list from {}",
            CONTEXTS.join(", ")
        ));
    }
    if !LEVELS.contains(&need.level.as_str()) {
        problems.push(format!("{name}: `level` must be required or optional"));
    } else if need.level == "optional" && need.fallback.is_empty() {
        problems.push(format!(
            "{name}: an optional need needs a `fallback` (what happens without it)"
        ));
    }
    let why = py::strip(&need.why);
    if why.is_empty() {
        problems.push(format!("{name}: `why` is required (one line)"));
    } else if need.why.chars().count() > WHY_MAX || why.contains('\n') {
        problems.push(format!(
            "{name}: `why` must be one line of at most {WHY_MAX} characters"
        ));
    }
    if raw.contains("os")
        && (!is_strings(raw.get("os")) || need.oses.iter().any(|o| !OSES.contains(&o.as_str())))
    {
        problems.push(format!(
            "{name}: `os` must be a list from {}",
            OSES.join(", ")
        ));
    }
    let checks = kind_checks(kind);
    if !checks.contains(&need.check.as_str()) {
        problems.push(format!(
            "{name}: `check` for kind {kind} must be one of {}",
            checks.join(", ")
        ));
    }
    if NAMED_KINDS.contains(&kind) && need.name.is_empty() {
        problems.push(format!("{name}: `name` is required for kind {kind}"));
    }
    problems.extend(lint_kind(&name, raw, &need, pin));
    problems
}

/// The keys outside the schema, sorted as Python sorts them (text keys only; other keys are shown as text).
fn unknown_keys(raw: &Mapping, kind: &str) -> BTreeSet<String> {
    let allowed = kind_keys(kind);
    raw.keys()
        .filter(|key| !matches!(key, Value::Str(text) if COMMON_KEYS.contains(&text.as_str()) || allowed.contains(&text.as_str())))
        .map(Value::py_str)
        .collect()
}

fn override_ok(raw: &Mapping) -> bool {
    let Some(Value::Map(map)) = raw.get("override") else {
        return false;
    };
    let keys: BTreeSet<&str> = map
        .keys()
        .filter_map(|k| {
            if let Value::Str(text) = k {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect();
    let filled = map.values().all(|v| match v {
        Value::Str(text) => !text.is_empty(),
        Value::Bool(_) | Value::Int(_) | Value::Float(_) => true,
        _ => false,
    });
    map.len() == 2 && keys == BTreeSet::from(["above_set", "reason"]) && filled
}

fn lint_kind(
    name: &str,
    raw: &Mapping,
    need: &Need,
    pin: &mut dyn FnMut(&str) -> Option<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let kind = need.kind.as_str();
    if kind == "tool" && raw.contains("override") {
        if !override_ok(raw) {
            problems.push(format!(
                "{name}: `override` must be a mapping with `above_set` and `reason`"
            ));
        }
        if text_of(raw, "version").is_empty() {
            problems.push(format!(
                "{name}: `override` needs the tool's `version` (the pin above the set)"
            ));
        }
    }
    if kind == "tool" && !need.pinned_by.is_empty() {
        if !need.minimum.is_empty() {
            problems.push(format!(
                "{name}: `min` is forbidden when `pinned_by` names the version"
            ));
        }
        if pin(&need.pinned_by).is_none() {
            problems.push(format!(
                "{name}: `pinned_by` {} is missing or yields no version",
                py::str_repr(&need.pinned_by)
            ));
        }
        return problems;
    }
    match kind {
        "package" => {
            let listed: Vec<&str> = ["apt", "brew", "dnf"]
                .into_iter()
                .filter(|key| raw.get(key).is_some_and(Value::truthy))
                .collect();
            if listed.is_empty() {
                problems.push(format!(
                    "{name}: a package need lists packages under `apt`, `brew` or `dnf`"
                ));
            }
            for key in listed {
                if !is_strings(raw.get(key)) {
                    problems.push(format!("{name}: `{key}` must be a list of strings"));
                }
            }
        }
        "hardware" => {
            if !HARDWARE_NAMES.contains(&need.name.as_str()) {
                problems.push(format!(
                    "{name}: hardware `name` must be one of {}",
                    HARDWARE_NAMES.join(", ")
                ));
            } else if matches!(need.check.as_str(), "display" | "gpu") && need.check != need.name {
                problems.push(format!(
                    "{name}: `check: {0}` needs `name: {0}`",
                    need.check
                ));
            }
        }
        "service" if need.check == "service" && need.provided_by.is_empty() => {
            problems.push(format!("{name}: `check: service` needs `provided_by`"));
        }
        "network" if !is_strings(raw.get("hosts")) => {
            problems.push(format!("{name}: `hosts` must be a list of host names"));
        }
        "env"
            if !is_strings(raw.get("names"))
                || need.names.iter().any(|n| !ENV_NAME.is_match(n)) =>
        {
            problems.push(format!(
                "{name}: `names` must be a list of UPPER_CASE variable names (never a value)"
            ));
        }
        "data" if need.check == "file" && need.path.is_empty() => {
            problems.push(format!("{name}: `check: file` needs `path`"));
        }
        _ => {}
    }
    problems
}

/// Lint a whole file: the top-level problems plus each need's; the needs only when there is no problem.
pub fn lint_all(
    content: &str,
    pin: &mut dyn FnMut(&str) -> Option<String>,
) -> (Vec<Need>, Vec<String>) {
    let (raws, mut problems) = parse_raw(content);
    for (index, raw) in raws.iter().enumerate() {
        problems.extend(lint_need(index, raw, pin));
    }
    let needs = if problems.is_empty() {
        raws.iter().map(Need::from_raw).collect()
    } else {
        Vec::new()
    };
    (needs, problems)
}

/// Compare two version tuples, treating missing trailing components as zero (`0.2` == `0.2.0`).
#[must_use]
pub fn compare_versions(a: &[u128], b: &[u128]) -> std::cmp::Ordering {
    let len = a.len().max(b.len());
    for i in 0..len {
        let lhs = a.get(i).copied().unwrap_or(0);
        let rhs = b.get(i).copied().unwrap_or(0);
        match lhs.cmp(&rhs) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
    }
    std::cmp::Ordering::Equal
}

/// The highest `min` version requested for `needs` itself across `kind: tool, name: needs` entries, if any.
#[must_use]
pub fn required_self_version(needs: &[Need]) -> Option<&str> {
    needs
        .iter()
        .filter(|n| n.kind == "tool" && n.name == "needs" && !n.minimum.is_empty())
        .filter_map(|n| version_tuple(&n.minimum).map(|v| (v, n.minimum.as_str())))
        .max_by(|(a, _), (b, _)| compare_versions(a, b))
        .map(|(_, raw)| raw)
}

/// Outcome of checking the installed `needs` version against `needs.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelfVersionStatus {
    /// No minimum version for `needs` is declared in `needs.yaml`.
    Unconstrained,
    /// Installed version meets or exceeds the declared minimum.
    Ok {
        /// The minimum version declared in `needs.yaml`.
        required: String,
    },
    /// Installed version is older than the declared minimum.
    TooOld {
        /// The minimum version declared in `needs.yaml`.
        required: String,
    },
}

/// Compare `installed` against the highest `min` declared for `kind: tool, name: needs`.
#[must_use]
pub fn check_self_version(installed: &str, needs: &[Need]) -> SelfVersionStatus {
    let Some(required) = required_self_version(needs) else {
        return SelfVersionStatus::Unconstrained;
    };
    match (version_tuple(installed), version_tuple(required)) {
        (Some(have), Some(want)) if compare_versions(&have, &want).is_lt() => {
            SelfVersionStatus::TooOld {
                required: required.to_owned(),
            }
        }
        _ => SelfVersionStatus::Ok {
            required: required.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_version_comparison() {
        let mut need = Need {
            kind: "tool".to_owned(),
            name: "needs".to_owned(),
            ..Need::default()
        };
        assert_eq!(
            check_self_version("0.2.0", std::slice::from_ref(&need)),
            SelfVersionStatus::Unconstrained
        );
        need.minimum = "0.2".to_owned();
        assert_eq!(
            check_self_version("0.2.0", std::slice::from_ref(&need)),
            SelfVersionStatus::Ok {
                required: "0.2".to_owned()
            }
        );
        need.minimum = "0.10.0".to_owned();
        assert_eq!(
            check_self_version("0.2.0", &[need]),
            SelfVersionStatus::TooOld {
                required: "0.10.0".to_owned()
            }
        );
    }
}
