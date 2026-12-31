//! `--format check-result`: the `check-result/1` records of `check`, `lint` and `ci` (evocaslab/ommascore).

use std::path::Path;
use std::time::Duration;

use needs::host::Host;

/// A Linux machine where the tools in the list answer `--version` and nothing else exists.
struct Machine(&'static [&'static str]);

impl Host for Machine {
    fn os(&self) -> &'static str {
        "linux"
    }
    fn which(&self, name: &str) -> bool {
        self.0.contains(&name)
    }
    fn env(&self, _name: &str) -> Option<String> {
        None
    }
    fn run(&self, argv: &[&str], _timeout: Duration) -> Option<String> {
        argv.first()
            .filter(|name| self.0.contains(*name))
            .map(|name| format!("{name} version 2.0"))
    }
    fn render_node(&self) -> Option<bool> {
        None
    }
    fn head(&self, _url: &str) -> bool {
        false
    }
}

/// Exit code, stdout lines and stderr of `needs <args> --root <root>`.
#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed run fails the test"
)]
fn needs(args: &[&str], root: &Path) -> (u8, Vec<String>, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let line = std::iter::once("needs")
        .chain(args.iter().copied())
        .chain(["--root"])
        .map(std::ffi::OsString::from)
        .chain([root.as_os_str().to_owned()]);
    let code = needs::cli::run(line, &Machine(&["git"]), &mut out, &mut err).unwrap();
    let out = String::from_utf8(out).unwrap();
    (
        code,
        out.lines().map(str::to_owned).collect(),
        String::from_utf8(err).unwrap(),
    )
}

/// A repo folder named `demo`, with `needs.yaml` when given.
#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed write fails the test"
)]
fn repo(yaml: Option<&str>) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("demo");
    std::fs::create_dir_all(&root).unwrap();
    if let Some(yaml) = yaml {
        std::fs::write(root.join("needs.yaml"), yaml).unwrap();
    }
    (dir, root)
}

fn record(check: &str, outcome: &str, weight: u8, confidence: u8, evidence: &str) -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!(
        "{{\"check\":\"{check}\",\"checker\":\"needs {version}\",\"confidence\":{confidence},\
         \"evidence\":\"{evidence}\",\"outcome\":\"{outcome}\",\"subject\":\"demo\",\"weight\":{weight}}}"
    )
}

fn need(name: &str, level: &str) -> String {
    let fallback = if level == "optional" {
        "    fallback: none\n"
    } else {
        ""
    };
    format!(
        "  - kind: tool\n    name: {name}\n    contexts: [develop]\n    level: {level}\n    \
         why: build\n    check: command\n{fallback}"
    )
}

#[test]
fn check_writes_one_record_per_need_with_the_text_exit_code() {
    let yaml = format!(
        "version: 1\nneeds:\n{}{}{}",
        need("git", "required"),
        need("absent", "required"),
        need("extra", "optional")
    );
    let (_dir, root) = repo(Some(&yaml));
    let (code, out, err) = needs(
        &["check", "--context", "develop", "--format", "check-result"],
        &root,
    );
    assert_eq!((code, err.as_str()), (1, ""));
    let part = |line: String, name: &str| {
        line.replace(
            "\"subject\"",
            &format!("\"part\":{{\"id\":\"tool:{name}\",\"kind\":\"dependency\"}},\"subject\""),
        )
    };
    let evidence = [
        "git version 2.0 [build]",
        "install absent [build]",
        "install extra; fallback: none [build]",
    ];
    assert_eq!(
        out,
        [
            part(record("needs-check", "pass", 70, 90, evidence[0]), "git"),
            part(record("needs-check", "fail", 70, 90, evidence[1]), "absent"),
            part(record("needs-check", "warn", 20, 90, evidence[2]), "extra"),
        ]
    );
}

#[test]
fn check_of_a_context_without_a_need_is_not_applicable() {
    let yaml = format!("version: 1\nneeds:\n{}", need("git", "required"));
    let (_dir, root) = repo(Some(&yaml));
    let (code, out, _) = needs(
        &["check", "--context", "release", "--format", "check-result"],
        &root,
    );
    assert_eq!(code, 0);
    assert_eq!(
        out,
        [record(
            "needs-check",
            "n-a",
            70,
            90,
            "no need in context `release`"
        )]
    );
}

#[test]
fn a_run_that_cannot_check_is_one_error_record_and_exit_2() {
    let (_dir, root) = repo(None);
    for (args, check, weight, confidence) in [
        (&["check", "--context", "run"][..], "needs-check", 70, 90),
        (&["lint"][..], "needs-lint", 70, 90),
        (&["ci"][..], "needs-ci", 50, 70),
    ] {
        let args: Vec<&str> = args
            .iter()
            .copied()
            .chain(["--format", "check-result"])
            .collect();
        let (code, out, err) = needs(&args, &root);
        assert_eq!(code, 2, "{args:?}");
        assert_eq!(out.len(), 1, "{args:?}: {out:?}");
        let start = format!(
            "{{\"check\":\"{check}\",\"checker\":\"needs {}\",\"confidence\":{confidence},\"evidence\":\"needs.yaml: not found",
            env!("CARGO_PKG_VERSION")
        );
        let end = format!("\"outcome\":\"error\",\"subject\":\"demo\",\"weight\":{weight}}}");
        assert!(
            out.iter()
                .all(|l| l.starts_with(&start) && l.ends_with(&end)),
            "{out:?}"
        );
        assert!(err.contains("needs.yaml: not found"), "{err}");
    }
}

#[test]
fn a_part_that_cannot_be_checked_is_an_error() {
    let yaml = format!(
        "version: 1\nneeds:\n{}    part: web\n",
        need("git", "required")
    );
    let (_dir, root) = repo(Some(&yaml));
    for (context, part) in [("develop", "nope"), ("release", "web")] {
        let (code, out, _) = needs(
            &[
                "check",
                "--context",
                context,
                "--part",
                part,
                "--format",
                "check-result",
            ],
            &root,
        );
        assert_eq!(code, 2, "{context} {part}");
        assert!(
            matches!(out.as_slice(), [line] if line.contains("\"outcome\":\"error\"")),
            "{out:?}"
        );
    }
}

#[test]
fn lint_and_ci_write_their_result() {
    let yaml = format!("version: 1\nneeds:\n{}", need("git", "required"));
    let (_dir, root) = repo(Some(&yaml));
    let (code, out, _) = needs(&["lint", "--format", "check-result"], &root);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        [record("needs-lint", "pass", 70, 90, "needs.yaml lints")]
    );
    let (code, out, _) = needs(&["ci", "--format", "check-result"], &root);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        [record(
            "needs-ci",
            "n-a",
            50,
            70,
            "no active workflow in .github/workflows"
        )]
    );

    let (_dir, root) = repo(Some("version: 1\nneeds: 3\n"));
    let (code, out, _) = needs(&["lint", "--format", "check-result"], &root);
    assert_eq!(code, 1);
    assert!(
        matches!(out.as_slice(), [line] if line.contains("\"outcome\":\"fail\"")),
        "{out:?}"
    );
}

#[test]
fn format_and_json_do_not_mix() {
    let (_dir, root) = repo(None);
    let (code, out, err) = needs(&["lint", "--json", "--format", "check-result"], &root);
    assert_eq!((code, out.len()), (2, 0));
    assert!(err.contains("cannot be used with"), "{err}");
}

#[test]
fn empty_part_exits_1_in_text_and_2_in_check_result_as_agent_help_says() {
    let yaml = format!(
        "version: 1\nneeds:\n{}    part: web\n",
        need("git", "required")
    );
    let (_dir, root) = repo(Some(&yaml));
    let text_args = ["check", "--context", "release", "--part", "web"];
    let (code, _, err) = needs(&text_args, &root);
    assert_eq!(code, 1);
    assert!(err.contains("nothing was checked"), "{err}");

    let (code, out, _) = needs(
        &[
            "check",
            "--context",
            "release",
            "--part",
            "web",
            "--format",
            "check-result",
        ],
        &root,
    );
    assert_eq!(code, 2);
    assert_eq!(out.len(), 1, "{out:?}");
    let is_error = out.iter().all(|l| l.contains("\"outcome\":\"error\""));
    assert!(is_error, "{out:?}");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let args = ["needs", "agent-help"];
    let code = needs::cli::run(args, &Machine(&[]), &mut out, &mut err).unwrap();
    assert_eq!(code, 0);
    let help = String::from_utf8(out).unwrap();
    let has_text_note = help.contains("--part has nothing to check in the context");
    assert!(has_text_note, "{help}");
    let (_, records) = help.split_once("\n--format check-result (").unwrap();
    let flat = records.split_whitespace().collect::<Vec<_>>().join(" ");
    let has_record_note = flat.contains("nothing to check in the context");
    assert!(has_record_note, "{flat}");
}
