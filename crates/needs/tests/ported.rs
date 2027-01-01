//! Every case of HQ's `scripts/repos/test_needs.py` (needs.py 1.1.0), on small temp repos and a fake host.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use needs::check::{check_display, check_needs};
use needs::host::Host;
use needs::repo::{ci_problems, generated_problems, lint, load_needs, read_pin, render};
use needs_core::ci::apt_packages;
use needs_core::render::{README_BEGIN, README_END, SETUP_BEGIN, SETUP_END};
use needs_core::report::Row;

const GOOD: &str = "\
version: 1
needs:
  - kind: tool
    name: git
    contexts: [develop, ci]
    level: required
    why: version control
    check: command
    fix: sudo apt install git
  - kind: tool
    name: no-such-tool-xyz
    contexts: [develop]
    level: optional
    why: only for a demo
    fallback: skip the demo
    check: command
    fix: install it
  - kind: package
    contexts: [ci]
    level: required
    why: window libraries
    check: none
    apt: [libfoo-dev, libbar-dev]
  - kind: hardware
    name: display
    contexts: [test, ci]
    level: required
    why: the GUI needs a display
    check: display
    virtual_ok: true
";

const WORKFLOW: &str = "\
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: sudo apt-get install -y libfoo-dev libbar-dev
      - run: xvfb-run cargo test
";

const POOL: &str = "\
version: 1
toolset: 2026.11.1
needs:
  - kind: tool
    name: sample-linter
    version: 1.4.2
    pinned_by: .pre-commit-config.yaml
    contexts: [develop, ci]
    why: checks the sample files
    check: command
    override: {above_set: 1.4.3, reason: \"security fix\"}
";

/// A machine with a fixed OS, a fixed set of commands on PATH and no display (stands in for the monkeypatching).
struct FakeHost {
    os: &'static str,
    commands: BTreeSet<&'static str>,
    env: BTreeMap<&'static str, &'static str>,
}

impl FakeHost {
    fn linux(commands: &[&'static str]) -> Self {
        Self {
            os: "linux",
            commands: commands.iter().copied().collect(),
            env: BTreeMap::new(),
        }
    }
}

impl Host for FakeHost {
    fn os(&self) -> &str {
        self.os
    }
    fn which(&self, name: &str) -> bool {
        self.commands.contains(name) || self.commands.contains("*")
    }
    fn env(&self, name: &str) -> Option<String> {
        self.env.get(name).map(|value| (*value).to_owned())
    }
    fn run(&self, argv: &[&str], _timeout: Duration) -> Option<String> {
        (argv.last() == Some(&"--version")).then(|| format!("{} 2.0.0\n", argv.join(" ")))
    }
    fn render_node(&self) -> Option<bool> {
        None
    }
    fn head(&self, _url: &str) -> bool {
        false
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed write fails the test"
)]
fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn repo(dir: &Path, text: &str) -> std::path::PathBuf {
    write(&dir.join("needs.yaml"), text);
    dir.to_path_buf()
}

fn has(problems: &[String], part: &str) -> bool {
    problems.iter().any(|p| p.contains(part))
}

fn by_name(rows: Vec<Row>) -> BTreeMap<String, Row> {
    rows.into_iter()
        .map(|row| (row.name.clone(), row))
        .collect()
}

/// A host with uv and no `python` on PATH; uv finds the pinned one.
struct UvOnly;

impl Host for UvOnly {
    fn os(&self) -> &'static str {
        "linux"
    }
    fn which(&self, name: &str) -> bool {
        name == "uv"
    }
    fn env(&self, _name: &str) -> Option<String> {
        None
    }
    fn run(&self, argv: &[&str], _timeout: Duration) -> Option<String> {
        argv.starts_with(&["uv", "python", "find"])
            .then(|| "/python\n".to_owned())
    }
    fn render_node(&self) -> Option<bool> {
        None
    }
    fn head(&self, _url: &str) -> bool {
        false
    }
}

#[test]
fn a_python_only_uv_has_counts() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join(".python-version"), "3.14\n");
    let text = "version: 1\nneeds:\n  - {kind: tool, name: python, pinned_by: .python-version, \
                contexts: [develop], level: required, why: x, check: command, fix: x}\n";
    let (needs, problems) = load_needs(&repo(dir.path(), text));
    assert_eq!(problems, Vec::<String>::new());
    let rows = by_name(check_needs(
        &UvOnly,
        &needs,
        dir.path(),
        "develop",
        "",
        false,
    ));
    assert_eq!(rows["python"].state, "ok");
}

#[test]
fn good_file_lints_clean() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(lint(&repo(dir.path(), GOOD)), Vec::<String>::new());
}

#[test]
fn missing_file_is_a_problem() {
    let dir = tempfile::tempdir().unwrap();
    assert!(has(&lint(dir.path()), "not found"));
}

#[test]
fn invalid_yaml_and_wrong_shape() {
    let dir = tempfile::tempdir().unwrap();
    assert!(has(&lint(&repo(dir.path(), "a: [")), "invalid YAML"));
    assert!(has(
        &lint(&repo(dir.path(), "version: 1\nneeds: x\n")),
        "`needs` must be a list"
    ));
    assert!(has(
        &lint(&repo(dir.path(), "version: 2\nneeds: []\n")),
        "`version` must be 1"
    ));
}

#[test]
fn optional_needs_a_fallback_and_why_is_one_short_line() {
    let dir = tempfile::tempdir().unwrap();
    let bad = GOOD
        .replace("    fallback: skip the demo\n", "")
        .replace("version control", &"x".repeat(111));
    let problems = lint(&repo(dir.path(), &bad));
    assert!(has(&problems, "needs a `fallback`"));
    assert!(has(&problems, "`why` must be one line"));
}

#[test]
fn unknown_key_kind_context_and_check() {
    let dir = tempfile::tempdir().unwrap();
    let bad = GOOD
        .replace("contexts: [develop, ci]", "contexts: [develop, deploy]")
        .replace(
            "check: command\n    fix: sudo",
            "check: gpu\n    colour: red\n    fix: sudo",
        );
    let problems = lint(&repo(dir.path(), &bad));
    assert!(has(&problems, "`contexts` must be"));
    assert!(has(&problems, "unknown key `colour`"));
    assert!(has(&problems, "`check` for kind tool"));
    assert!(has(
        &lint(&repo(dir.path(), "version: 1\nneeds:\n  - kind: x\n")),
        "`kind` must be one of"
    ));
}

#[test]
fn env_names_only_and_secret_values_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let entry = "version: 1\nneeds:\n  - kind: env\n    contexts: [run]\n    level: required\n    why: a key\n    \
                 check: env\n    names: [{v}]\n";
    assert_eq!(
        lint(&repo(dir.path(), &entry.replace("{v}", "API_KEY"))),
        Vec::<String>::new()
    );
    assert!(has(
        &lint(&repo(dir.path(), &entry.replace("{v}", "sk-123abc"))),
        "UPPER_CASE"
    ));
}

#[test]
fn pinned_by_reads_native_files_and_forbids_min() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(
        &root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.90.0\"\n",
    );
    write(
        &root.join("package.json"),
        "{\"engines\": {\"node\": \">=22\"}}",
    );
    assert_eq!(
        read_pin(root, "rust-toolchain.toml").as_deref(),
        Some("1.90.0")
    );
    assert_eq!(
        read_pin(root, "package.json#engines.node").as_deref(),
        Some(">=22")
    );
    assert_eq!(read_pin(root, "package.json#engines.nope"), None);
    assert_eq!(read_pin(root, "missing.toml#a"), None);
    let tool = "version: 1\nneeds:\n  - kind: tool\n    name: cargo\n    contexts: [develop]\n    level: required\n    \
                why: build\n    check: command\n    pinned_by: {p}\n";
    assert_eq!(
        lint(&repo(root, &tool.replace("{p}", "rust-toolchain.toml"))),
        Vec::<String>::new()
    );
    assert!(has(
        &lint(&repo(root, &tool.replace("{p}", "gone.toml#x"))),
        "missing or yields"
    ));
    let both = format!(
        "{}    min: '1.0'\n",
        tool.replace("{p}", "rust-toolchain.toml")
    );
    assert!(has(&lint(&repo(root, &both)), "`min` is forbidden"));
}

#[test]
fn check_finds_present_and_missing_tools() {
    let dir = tempfile::tempdir().unwrap();
    let (needs, problems) = load_needs(&repo(dir.path(), GOOD));
    assert_eq!(problems, Vec::<String>::new());
    let rows = by_name(check_needs(
        &FakeHost::linux(&["git"]),
        &needs,
        dir.path(),
        "develop",
        "",
        false,
    ));
    assert_eq!(rows["git"].state, "ok");
    assert_eq!(rows["no-such-tool-xyz"].state, "opt");
    assert!(
        rows["no-such-tool-xyz"]
            .detail
            .contains("fallback: skip the demo")
    );
    assert!(!rows.contains_key("libfoo-dev,libbar-dev"));
    let rows = by_name(check_needs(
        &FakeHost::linux(&[]),
        &needs,
        dir.path(),
        "develop",
        "",
        false,
    ));
    assert_eq!(rows["git"].state, "MISS");
}

#[test]
fn check_filters_by_context_and_part() {
    let dir = tempfile::tempdir().unwrap();
    let with_parts = GOOD
        .replace("    apt:", "    part: api\n    apt:")
        .replace("    virtual_ok:", "    part: web\n    virtual_ok:");
    let (needs, problems) = load_needs(&repo(dir.path(), &with_parts));
    assert_eq!(problems, Vec::<String>::new());
    let names = |part: &str| -> Vec<String> {
        check_needs(
            &FakeHost::linux(&["git"]),
            &needs,
            dir.path(),
            "ci",
            part,
            false,
        )
        .into_iter()
        .map(|row| row.name)
        .collect()
    };
    assert_eq!(names(""), ["git", "libfoo-dev,libbar-dev", "display"]);
    // A need with no part is shared: every part has it.
    assert_eq!(names("api"), ["git", "libfoo-dev,libbar-dev"]);
    assert_eq!(names("web"), ["git", "display"]);
}

#[test]
fn display_is_virtual_when_allowed() {
    let dir = tempfile::tempdir().unwrap();
    let (needs, _) = load_needs(&repo(dir.path(), GOOD));
    let display = needs.iter().find(|need| need.name == "display").unwrap();
    assert_eq!(check_display(&FakeHost::linux(&["*"]), display).0, "virt");
    assert_eq!(check_display(&FakeHost::linux(&[]), display).0, "MISS");
    let mut shown = FakeHost::linux(&[]);
    shown.env.insert("WAYLAND_DISPLAY", "wayland-0");
    assert_eq!(check_display(&shown, display).0, "ok");
}

#[test]
fn os_restricted_need_is_not_applicable() {
    let dir = tempfile::tempdir().unwrap();
    let text = GOOD.replace(
        "    fix: sudo apt install git\n",
        "    fix: x\n    os: [macos]\n",
    );
    let (needs, _) = load_needs(&repo(dir.path(), &text));
    let rows = by_name(check_needs(
        &FakeHost::linux(&["git"]),
        &needs,
        dir.path(),
        "develop",
        "",
        false,
    ));
    assert_eq!(rows["git"].state, "n.a.");
}

#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed render fails the test"
)]
fn states(root: &Path, write: bool) -> BTreeMap<String, String> {
    let (needs, _) = load_needs(root);
    render(root, &needs, "", write)
        .unwrap()
        .into_iter()
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed read fails the test"
)]
fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn render_writes_a_linked_needs_page() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    write(&root.join("README.md"), "# Repo\n");
    assert_eq!(states(&root, false)["README.md"], "no-block");
    let written = states(&root, true);
    assert_eq!(written["README.md"], "updated");
    assert_eq!(written["docs/needs.md"], "updated");
    let page = read(&root.join("docs").join("needs.md"));
    assert!(page.starts_with("# Needs\n"));
    assert!(page.contains(
        "| `git` | \u{1f527} tool | \u{2757} required | develop, ci | version control |"
    ));
    assert!(page.contains("\u{2795} optional"));
    let readme = read(&root.join("README.md"));
    assert!(readme.contains("](docs/needs.md)"));
    assert!(!readme.contains(README_BEGIN));
    assert_eq!(generated_problems(&root).unwrap(), Vec::<String>::new());
    let again = states(&root, true);
    assert_eq!(again["README.md"], "current");
    assert_eq!(again["docs/needs.md"], "current");

    write(
        &root.join("needs.yaml"),
        &GOOD.replace("version control", "vcs"),
    );
    assert!(has(
        &generated_problems(&root).unwrap(),
        "docs/needs.md: stale"
    ));
    states(&root, true);
    write(&root.join("README.md"), "# Repo\n");
    assert!(has(
        &generated_problems(&root).unwrap(),
        "README.md: no-link"
    ));
}

#[test]
fn render_keeps_the_text_of_a_hand_written_needs_page() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    write(&root.join("README.md"), "[needs](docs/needs.md)\n");
    write(
        &root.join("docs").join("needs.md"),
        "# Mine\n\nHand text.\n",
    );
    assert_eq!(states(&root, false)["README.md"], "no-block");
    assert_eq!(states(&root, true)["docs/needs.md"], "updated");
    let page = read(&root.join("docs").join("needs.md"));
    assert!(page.starts_with("# Mine\n\nHand text.\n\n"));
    assert!(page.contains(README_BEGIN));
    assert_eq!(read(&root.join("README.md")), "[needs](docs/needs.md)\n");
}

#[test]
fn render_refuses_a_non_utf8_readme() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let bytes = b"# Repo \xff\n";
    std::fs::write(root.join("README.md"), bytes).unwrap();
    let (needs, _) = load_needs(&root);
    let error = render(&root, &needs, "", true).unwrap_err();
    assert_eq!(error.to_string(), "README.md: not UTF-8 text");
    assert_eq!(std::fs::read(root.join("README.md")).unwrap(), bytes);
}

#[test]
fn render_writes_blocks_and_check_detects_staleness() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    // Before any generated block or table exists, the check reports problems.
    write(&root.join("README.md"), "# Repo\n");
    assert_ne!(generated_problems(&root).unwrap(), Vec::<String>::new());
    // A README that holds the block itself keeps its table there.
    write(
        &root.join("README.md"),
        &format!("# Repo\n\n{README_BEGIN}\n{README_END}\n"),
    );
    let script_path = root.join("scripts").join("setup").join("setup-check.sh");
    write(
        &script_path,
        &format!("before\n{SETUP_BEGIN}\nold\n{SETUP_END}\nafter\n"),
    );
    let (needs, _) = load_needs(&root);
    let states: BTreeMap<String, String> = render(&root, &needs, "", false)
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(states["README.md"], "stale");
    assert_ne!(generated_problems(&root).unwrap(), Vec::<String>::new());
    let states: BTreeMap<String, String> = render(&root, &needs, "", true)
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(states["README.md"], "updated");
    let readme = std::fs::read_to_string(root.join("README.md"))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(readme.contains(README_BEGIN));
    assert!(readme.contains("| `git` (tool) | develop, ci | required | version control |"));
    let script = std::fs::read_to_string(&script_path)
        .unwrap()
        .replace("\r\n", "\n");
    assert!(script.contains("tool need git \"sudo apt install git\""));
    assert!(script.contains("tool want no-such-tool-xyz \"install it\""));
    assert!(script.starts_with("before\n"));
    assert!(script.ends_with("after\n"));
    assert_eq!(generated_problems(&root).unwrap(), Vec::<String>::new());
    write(
        &root.join("needs.yaml"),
        &GOOD.replace("version control", "vcs"),
    );
    assert!(has(&generated_problems(&root).unwrap(), "README.md: stale"));
}

#[test]
fn apt_package_parsing() {
    let runs = [
        "sudo apt-get install -y libfoo-dev libbar-dev && echo done".to_owned(),
        "apt install --no-install-recommends $PKGS x1".to_owned(),
    ];
    let expected: BTreeSet<String> = ["libfoo-dev", "libbar-dev", "x1"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(apt_packages(&runs), expected);
}

#[test]
fn ci_matches_workflow() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let (needs, _) = load_needs(&root);
    assert_eq!(ci_problems(&root, &needs), None);
    write(
        &root.join(".github").join("workflows").join("ci.yml"),
        WORKFLOW,
    );
    assert_eq!(ci_problems(&root, &needs), Some(Vec::new()));
}

#[test]
fn ci_reports_each_difference() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let (needs, _) = load_needs(&root);
    write(
        &root.join(".github").join("workflows").join("ci.yml"),
        &WORKFLOW
            .replace("libbar-dev", "libextra-dev")
            .replace("xvfb-run ", ""),
    );
    let problems = ci_problems(&root, &needs).unwrap();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("libextra-dev") && p.contains("does not declare"))
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("libbar-dev") && p.contains("no workflow installs"))
    );
    assert!(problems.iter().any(|p| p.starts_with("xvfb-run")));
}

/// Run the CLI on the fake host: (exit code, stdout).
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a write to a Vec or non-UTF-8 output fails the test"
)]
fn cli(args: &[&str]) -> (u8, String) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let command_line = std::iter::once("needs").chain(args.iter().copied());
    let code = needs::cli::run(
        command_line,
        &FakeHost::linux(&["git"]),
        &mut stdout,
        &mut stderr,
    )
    .unwrap();
    (code, String::from_utf8(stdout).unwrap())
}

/// `agent-help` is new in the Rust port (not in needs.py): a plain page that names every command and exit code.
#[test]
fn agent_help_lists_the_commands() {
    let (code, out) = cli(&["agent-help"]);
    assert_eq!(code, 0);
    for word in [
        "check",
        "lint [--json | --format check-result]",
        "render",
        "ci [--json | --format check-result]",
        "self-check",
        "--json",
        "2 needs.yaml",
    ] {
        assert!(out.contains(word), "agent-help misses {word}");
    }
    assert!(out.lines().count() < 150);
}

#[test]
fn lint_json_output() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let root = root.to_str().unwrap();
    let (code, out) = cli(&["lint", "--json", "--root", root]);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "{\n  \"ok\": true,\n  \"problems\": []\n}");

    write(
        &dir.path().join("needs.yaml"),
        "version: 1\nneeds: [{kind: nope}]\n",
    );
    let (code, out) = cli(&["lint", "--json", "--root", root]);
    assert_eq!(code, 1);
    assert!(out.contains("\"ok\": false"));
    assert!(out.contains("\"problems\": ["));
    assert!(out.contains("`kind` must be one of"));
}

#[test]
fn ci_json_output() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let root_str = root.to_str().unwrap();
    let (code, out) = cli(&["ci", "--json", "--root", root_str]);
    assert_eq!(code, 0);
    assert_eq!(
        out.trim(),
        "{\n  \"state\": \"n.a.\",\n  \"problems\": []\n}"
    );

    write(
        &root.join(".github").join("workflows").join("ci.yml"),
        WORKFLOW,
    );
    let (code, out) = cli(&["ci", "--json", "--root", root_str]);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "{\n  \"state\": \"ok\",\n  \"problems\": []\n}");

    write(
        &root.join(".github").join("workflows").join("ci.yml"),
        &WORKFLOW.replace("libbar-dev", "libextra-dev"),
    );
    let (code, out) = cli(&["ci", "--json", "--root", root_str]);
    assert_eq!(code, 1);
    assert!(out.contains("\"state\": \"diff\""));
    assert!(out.contains("libextra-dev"));

    write(
        &dir.path().join("needs.yaml"),
        "version: 1\nneeds: [{kind: nope}]\n",
    );
    assert_eq!(cli(&["ci", "--json", "--root", root_str]).0, 2);
}

#[test]
fn self_check_version() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let root_str = root.to_str().unwrap();
    let (code, out) = cli(&["self-check", "--root", root_str]);
    assert_eq!(code, 0);
    assert!(out.contains("ok"));

    let with_min = |min: &str| {
        format!(
            "version: 1\nneeds:\n  - kind: tool\n    name: needs\n    min: \"{min}\"\n    \
             contexts: [develop]\n    level: required\n    why: checks declared needs\n    \
             check: command\n    fix: cargo install --locked evocaslab-needs\n"
        )
    };
    repo(dir.path(), &with_min("0.1.0"));
    let (code, out) = cli(&["self-check", "--root", root_str]);
    assert_eq!(code, 0);
    assert!(out.contains("requires >= 0.1.0"));

    repo(dir.path(), &with_min("99.0.0"));
    let (code, out) = cli(&["self-check", "--root", root_str]);
    assert_eq!(code, 1);
    assert!(out.contains("is older than needs.yaml asks for (>= 99.0.0)"));
    assert!(out.contains("cargo install --locked evocaslab-needs"));

    repo(dir.path(), "version: 1\nneeds: [{kind: nope}]\n");
    assert_eq!(cli(&["self-check", "--root", root_str]).0, 2);
}

#[test]
fn cli_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), GOOD);
    let root = root.to_str().unwrap();
    assert_eq!(cli(&["lint", "--root", root]).0, 0);
    let (code, out) = cli(&["ci", "--root", root]);
    assert_eq!(code, 0);
    assert!(out.contains("n.a."));
    // The host has no display and no `xvfb-run`, so the required display is missing.
    let (code, out) = cli(&["check", "--context", "ci", "--root", root, "--json"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("\"state\": \"MISS\""), "{out}");
    write(
        &dir.path().join("needs.yaml"),
        "version: 1\nneeds: [{kind: nope}]\n",
    );
    assert_eq!(cli(&["lint", "--root", root]).0, 1);
    assert_eq!(cli(&["check", "--context", "run", "--root", root]).0, 2);
}

#[test]
fn toolset_and_override_lint() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join(".pre-commit-config.yaml"), "repos: []\n");
    // pinned_by yields no version from a pre-commit file, so only the override and toolset rules are looked at.
    let problems = lint(&repo(dir.path(), POOL));
    assert!(
        !problems
            .iter()
            .any(|p| p.contains("override") || p.contains("toolset"))
    );
    let bad = POOL
        .replace("toolset: 2026.11.1", "toolset: latest")
        .replace("1.4.3, reason", "1.4.3, why");
    let problems = lint(&repo(dir.path(), &bad));
    assert!(has(&problems, "`toolset` must be a calendar version"));
    assert!(has(&problems, "`override` must be a mapping"));
    let no_version = POOL.replace("    version: 1.4.2\n", "");
    assert!(has(
        &lint(&repo(dir.path(), &no_version)),
        "`override` needs the tool's `version`"
    ));
}

#[test]
fn render_check_verifies_the_named_setup_check_script() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(
        dir.path(),
        "version: 1\nneeds:\n  - kind: tool\n    name: git\n    contexts: [develop]\n    \
         level: required\n    why: version control\n    check: command\n",
    );
    let root = root.to_str().unwrap();
    write(&dir.path().join("README.md"), "# x\n");
    let script = dir.path().join("check.sh");
    write(&script, &format!("{SETUP_BEGIN}\n{SETUP_END}\n"));
    let render = ["render", "--setup-check", "check.sh", "--root", root];
    let check = [
        "render",
        "--check",
        "--setup-check",
        "check.sh",
        "--root",
        root,
    ];
    assert_eq!(cli(&render).0, 0);
    let (code, out) = cli(&check);
    assert_eq!(code, 0, "{out}");
    write(&script, &format!("{SETUP_BEGIN}\nstale\n{SETUP_END}\n"));
    let (code, out) = cli(&check);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("check.sh: stale"), "{out}");
    write(&script, "echo no block here\n");
    let (code, out) = cli(&check);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("check.sh: no-block"), "{out}");
}

#[test]
fn render_check_fails_on_a_setup_check_path_that_does_not_exist() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(dir.path(), "version: 1\nneeds: []\n");
    let root = root.to_str().unwrap();
    write(&dir.path().join("README.md"), "# x\n");
    assert_eq!(cli(&["render", "--root", root]).0, 0);
    let (code, out) = cli(&[
        "render",
        "--check",
        "--setup-check",
        "gone.sh",
        "--root",
        root,
    ]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("gone.sh: no such file"), "{out}");
}

#[test]
fn self_check_fails_on_a_minimum_it_cannot_read() {
    let dir = tempfile::tempdir().unwrap();
    let root = repo(
        dir.path(),
        "version: 1\nneeds:\n  - kind: tool\n    name: needs\n    min: latest\n    contexts: [develop]\n    \
         level: required\n    why: checks\n    check: command\n",
    );
    let (code, out) = cli(&["self-check", "--root", root.to_str().unwrap()]);
    assert_eq!(code, 1, "{out}");
}
