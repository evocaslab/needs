//! Byte parity with HQ's `scripts/repos/needs.py` 1.1.0.
//!
//! - `fixtures`: every synthetic case `tests/golden/sample-<what>/` gives the same exit code, stdout and stderr as
//!   the `<command>.out` files needs.py wrote for lint, ci and `render --check`.
//! - `provenance`: this repo is public, so a case is written for it and never copied from a real repository. The
//!   folders are exactly `CASES`, and every input file says "Synthetic fixture" in its first lines.
//! - `live`: with `NEEDS_GOLDEN_HQ=<HQ checkout>` (`just q-golden-live`), runs needs.py and this binary on HQ and on
//!   every clone under its `repos/*/*` that has a needs.yaml, for lint, ci, `render --check`, `check` in each context
//!   and `check --json`, and requires byte-equal results. The clones are read here only, never copied.
//!   Without the variable it has nothing to compare and passes; CI runs the fixtures.
//!
//! What each case covers:
//!
//! - `sample-rust-cli`: block style YAML; the native `rust-toolchain.toml` pin; package, network and env needs;
//!   `apt-get install` over continued lines ending at `&&`; a folded `run: >`; two workflow files; a `uses` step.
//! - `sample-python-lib`: flow style with comments; the `.python-version` and `pyproject.toml#...` pins; `min`;
//!   optional needs with a fallback; no workflow (`n.a.`).
//! - `sample-web-app`: `package.json` pins (root and nested, `engines.node`, `packageManager`); `part`, `version`;
//!   data with `fetched_by`, `path` and `url`; every service provider; `playwright install`; a job without steps.
//! - `sample-gui-app`: display and gpu hardware with `xvfb-run`; apt, brew and dnf; `os` filters; `toolset` and
//!   `override`; anchors and merge keys; an escaped pipe in the README; the `scripts/setup/` block and its quoting.
//! - `sample-minimal`: an empty `needs` list; a workflow without jobs; the `scripts/setup-check.sh` location.
//! - `sample-ci-undeclared`: workflows use apt, `xvfb-run` and playwright that the needs do not declare; `apt install`
//!   stops at `|` and a comment; a README without a needs block.
//! - `sample-ci-unused`: the needs declare apt, a virtual display and playwright that no workflow uses; a stale
//!   README block and setup-check block.
//! - `sample-lint-errors`: one entry per lint message of an entry.
//! - `sample-bad-header`: the `version`, `toolset` and `needs` messages; exit 2 of ci and render.
//! - `sample-bad-entries`: entries that are not mappings.
//! - `sample-empty-file`: a needs.yaml with no document.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use needs_core::model::CONTEXTS;

/// One command's result in the format `scripts/golden/fixtures.py` writes.
fn record(output: &Output) -> String {
    format!(
        "exit {}\n--- stdout\n{}--- stderr\n{}",
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
    .replace("\r\n", "\n")
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a binary that does not start fails the test"
)]
fn rust(args: &[&str], root: &Path) -> String {
    record(
        &Command::new(env!("CARGO_BIN_EXE_needs"))
            .args(args)
            .arg("--root")
            .arg(root)
            .output()
            .unwrap(),
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: uv that does not start fails the test"
)]
fn python(hq: &Path, args: &[&str], root: &Path) -> String {
    let script = hq.join("scripts").join("repos").join("needs.py");
    let output = Command::new("uv")
        .args(["run", "--script"])
        .arg(script)
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    record(&output)
}

/// What needs.py wrote, with the one known message difference applied: it names itself in the "run ..." hint.
fn as_needs(expected: &str) -> String {
    expected.replace("(run scripts/needs.py render)", "(run needs render)")
}

/// The first line where two results differ, for the failure message.
fn first_difference(expected: &str, actual: &str) -> String {
    let pair = expected
        .lines()
        .zip(actual.lines())
        .enumerate()
        .find(|(_, (e, a))| e != a);
    match pair {
        Some((index, (e, a))) => format!("line {}: expected {e:?}, got {a:?}", index + 1),
        None => format!(
            "lengths differ: {} vs {} lines",
            expected.lines().count(),
            actual.lines().count()
        ),
    }
}

/// The synthetic cases, sorted. A new case is added here by hand (see the module docs and `fixtures.py`).
const CASES: [&str; 11] = [
    "sample-bad-entries",
    "sample-bad-header",
    "sample-ci-undeclared",
    "sample-ci-unused",
    "sample-empty-file",
    "sample-gui-app",
    "sample-lint-errors",
    "sample-minimal",
    "sample-python-lib",
    "sample-rust-cli",
    "sample-web-app",
];

/// What every input file of a case says in its first three lines.
const MARKER: &str = "Synthetic fixture";

const OUTPUTS: [&str; 3] = ["ci.out", "lint.out", "render-check.out"];

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden")
}

/// The entries of a folder, sorted.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: an unreadable folder fails the test"
)]
fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    paths
}

/// Why a golden folder is not made of synthetic cases only: an unlisted entry, or a file without the marker.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: an unreadable file fails the test"
)]
fn provenance_problems(golden: &Path, cases: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut pending = Vec::new();
    for path in entries(golden) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() && cases.contains(&name.as_str()) {
            pending.extend(entries(&path));
        } else {
            problems.push(format!("{name}: not a listed synthetic case"));
        }
    }
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(entries(&path));
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if OUTPUTS.contains(&name.as_str()) {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let marked = String::from_utf8_lossy(&bytes)
            .lines()
            .take(3)
            .any(|line| line.contains(MARKER));
        if !marked {
            // `/` on every OS: Windows would join the parts with `\`.
            let relative = path
                .strip_prefix(golden)
                .unwrap()
                .iter()
                .map(|part| part.to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            problems.push(format!("{relative}: no \"{MARKER}\" line at the top"));
        }
    }
    problems.sort();
    problems
}

#[test]
fn provenance() {
    let golden = golden_dir();
    let missing: Vec<&str> = CASES
        .into_iter()
        .filter(|case| !golden.join(case).is_dir())
        .collect();
    assert!(missing.is_empty(), "missing cases: {missing:?}");
    assert!(CASES.iter().all(|case| case.starts_with("sample-")));
    let problems = provenance_problems(&golden, &CASES);
    assert!(
        problems.is_empty(),
        "golden cases are synthetic, never copies of real repos:\n{}",
        problems.join("\n")
    );
}

/// The check must fail on what it exists to stop.
#[test]
fn provenance_rejects_copied_files() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("sample-ok/needs.yaml", "# Synthetic fixture\nversion: 1\n");
    write("sample-ok/lint.out", "exit 0\n");
    assert_eq!(
        provenance_problems(dir.path(), &["sample-ok"]),
        Vec::<String>::new()
    );

    write("owner-project/needs.yaml", "version: 1\nneeds: []\n");
    write("sample-ok/.github/workflows/ci.yml", "name: ci\non: push\n");
    assert_eq!(
        provenance_problems(dir.path(), &["sample-ok"]),
        [
            "owner-project: not a listed synthetic case",
            "sample-ok/.github/workflows/ci.yml: no \"Synthetic fixture\" line at the top",
        ]
    );
}

#[test]
fn fixtures() {
    let dirs: Vec<PathBuf> = CASES.iter().map(|case| golden_dir().join(case)).collect();
    let commands: [(&str, &[&str]); 3] = [
        ("lint", &["lint"]),
        ("ci", &["ci"]),
        ("render-check", &["render", "--check"]),
    ];
    let mut failures = Vec::new();
    let mut total = 0;
    for dir in &dirs {
        for (name, args) in commands {
            total += 1;
            let written = std::fs::read_to_string(dir.join(format!("{name}.out")))
                .unwrap()
                .replace("\r\n", "\n");
            let expected = as_needs(&written);
            let actual = rust(args, dir);
            if actual != expected {
                failures.push(format!(
                    "{} {name}: {}",
                    dir.display(),
                    first_difference(&expected, &actual)
                ));
            }
        }
    }
    println!("fixtures: {}/{total} byte-equal", total - failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn live() {
    let Some(hq) = std::env::var_os("NEEDS_GOLDEN_HQ").map(PathBuf::from) else {
        println!("live: NEEDS_GOLDEN_HQ not set, nothing to compare");
        return;
    };
    let mut roots = vec![hq.clone()];
    for owner in std::fs::read_dir(hq.join("repos")).unwrap().flatten() {
        for repo in std::fs::read_dir(owner.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            if repo.path().join("needs.yaml").is_file() {
                roots.push(repo.path());
            }
        }
    }
    roots[1..].sort();
    let mut commands: Vec<Vec<&str>> = vec![vec!["lint"], vec!["ci"], vec!["render", "--check"]];
    commands.extend(
        CONTEXTS
            .iter()
            .map(|context| vec!["check", "--context", context]),
    );
    commands.push(vec!["check", "--context", "develop", "--json"]);
    let mut failures = Vec::new();
    let mut total = 0;
    for root in &roots {
        for args in &commands {
            total += 1;
            let expected = as_needs(&python(&hq, args, root));
            let actual = rust(args, root);
            if actual != expected {
                failures.push(format!(
                    "{} {}: {}",
                    root.display(),
                    args.join(" "),
                    first_difference(&expected, &actual)
                ));
            }
        }
    }
    println!(
        "live: {}/{total} byte-equal over {} roots",
        total - failures.len(),
        roots.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
