//! Cases where `needs` answered ok for what it had not checked.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use needs::check::check_needs;
use needs::host::Host;
use needs::repo::load_needs;
use needs_core::report::Row;

/// A Linux machine where each command line in `outputs` succeeds with that text and every other one fails.
struct Machine {
    outputs: BTreeMap<&'static str, &'static str>,
}

impl Machine {
    fn new(outputs: &[(&'static str, &'static str)]) -> Self {
        Self {
            outputs: outputs.iter().copied().collect(),
        }
    }
}

impl Host for Machine {
    fn os(&self) -> &'static str {
        "linux"
    }
    fn which(&self, name: &str) -> bool {
        self.outputs
            .keys()
            .any(|line| line.split(' ').next() == Some(name))
    }
    fn env(&self, _name: &str) -> Option<String> {
        None
    }
    fn run(&self, argv: &[&str], _timeout: Duration) -> Option<String> {
        self.outputs
            .get(argv.join(" ").as_str())
            .map(|text| (*text).to_owned())
    }
    fn render_node(&self) -> Option<bool> {
        None
    }
    fn head(&self, url: &str) -> bool {
        self.outputs.contains_key(url)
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

/// One required tool with the extra line `key`, checked in `develop`.
fn row(root: &Path, machine: &Machine, name: &str, key: &str) -> Row {
    write(
        &root.join("needs.yaml"),
        &format!(
            "version: 1\nneeds:\n  - kind: tool\n    name: {name}\n    contexts: [develop]\n    \
             level: required\n    why: build\n    check: command\n    {key}\n"
        ),
    );
    let (needs, problems) = load_needs(root);
    assert_eq!(problems, Vec::<String>::new());
    let mut rows = check_needs(machine, &needs, root, "develop", "", false);
    assert_eq!(rows.len(), 1);
    rows.remove(0)
}

#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed temp folder fails the test"
)]
fn state(machine: &Machine, name: &str, key: &str, files: &[(&str, &str)]) -> String {
    let dir = tempfile::tempdir().unwrap();
    for (file, text) in files {
        write(&dir.path().join(file), text);
    }
    row(dir.path(), machine, name, key).state
}

#[test]
fn a_version_that_cannot_be_read_is_unknown() {
    let broken = Machine::new(&[("tool -h", "")]);
    assert_eq!(state(&broken, "tool", "min: \"9.0\"", &[]), "unknown");
    assert_eq!(state(&broken, "tool", "fix: install it", &[]), "unknown");
    let silent = Machine::new(&[("tool --version", "a tool\n")]);
    assert_eq!(state(&silent, "tool", "min: \"9.0\"", &[]), "unknown");
}

#[test]
fn a_tool_with_another_version_option_is_read() {
    let ssh = Machine::new(&[("ssh -V", "OpenSSH_10.0p2\n")]);
    assert_eq!(state(&ssh, "ssh", "min: \"9.0\"", &[]), "ok");
    let cargo = Machine::new(&[("cargo-mutants mutants --version", "cargo-mutants 27.1.0\n")]);
    assert_eq!(state(&cargo, "cargo-mutants", "fix: x", &[]), "ok");
    let unzip = Machine::new(&[("unzip -v", "UnZip 6.00 of 20 April 2009\n")]);
    assert_eq!(state(&unzip, "unzip", "fix: x", &[]), "ok");
    let keygen = Machine::new(&[("ssh-keygen -h", "")]);
    assert_eq!(state(&keygen, "ssh-keygen", "fix: x", &[]), "ok");
}

#[test]
fn a_version_other_than_the_pinned_one_is_missing() {
    let machine = Machine::new(&[("oldtool --version", "oldtool 1.0.0\n")]);
    let key = "pinned_by: .tool-version";
    let pinned = |text| state(&machine, "oldtool", key, &[(".tool-version", text)]);
    assert_eq!(pinned("2.5.0\n"), "MISS");
    assert_eq!(pinned("1.0.1\n"), "MISS");
    assert_eq!(pinned(">=1.1\n"), "MISS");
    assert_eq!(pinned(">=0.9,<1.0\n"), "MISS");
    assert_eq!(pinned("1.0.0\n"), "ok");
    assert_eq!(pinned("1\n"), "ok");
    assert_eq!(pinned(">= 0.9, < 2\n"), "ok");
    assert_eq!(pinned("^1.0 || ^3\n"), "ok");
    assert_eq!(pinned("stable\n"), "ok");
    assert_eq!(pinned("lockfileVersion: '9.0'\n"), "unknown");
}

#[test]
fn a_pin_of_a_package_manager_asks_for_its_major_version() {
    let machine = Machine::new(&[("pnpm --version", "12.21.0\n")]);
    let key = "pinned_by: package.json#packageManager";
    let pinned = |text| state(&machine, "pnpm", key, &[("package.json", text)]);
    assert_eq!(
        pinned(r#"{"packageManager": "pnpm@12.15.0+sha512.ab"}"#),
        "ok"
    );
    assert_eq!(pinned(r#"{"packageManager": "pnpm@11.0.0"}"#), "MISS");
}

#[test]
fn a_toolchain_pin_of_a_component_is_compared_with_rustc() {
    let machine = Machine::new(&[
        ("rustfmt --version", "rustfmt 1.11.0-stable\n"),
        ("rustc --version", "rustc 1.100.0\n"),
    ]);
    let key = "pinned_by: rust-toolchain.toml";
    let pinned = |text| state(&machine, "rustfmt", key, &[("rust-toolchain.toml", text)]);
    assert_eq!(pinned("[toolchain]\nchannel = \"1.100.0\"\n"), "ok");
    assert_eq!(pinned("[toolchain]\nchannel = \"1.99.0\"\n"), "MISS");
}

#[test]
fn a_component_pin_without_a_rustc_version_is_unknown() {
    // rustfmt answers, rustc does not: its own version is not the toolchain's
    let machine = Machine::new(&[("rustfmt --version", "rustfmt 1.11.0-stable\n")]);
    let files = [("rust-toolchain.toml", "[toolchain]\nchannel = \"1.99.0\"\n")];
    let key = "pinned_by: rust-toolchain.toml";
    assert_eq!(state(&machine, "rustfmt", key, &files), "unknown");
}

#[test]
fn a_needs_file_that_is_not_utf8_is_refused() {
    let dir = repo("");
    std::fs::write(dir.path().join("needs.yaml"), b"version: 1\n# \xff\n").unwrap();
    let (code, out) = cli(dir.path(), &["render", "--check"]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("needs.yaml: cannot be read as UTF-8 text"),
        "{out}"
    );
}

#[test]
fn a_python_that_uv_provides_meets_its_pin() {
    let key = "pinned_by: .python-version";
    let files = [(".python-version", "3.13.2\n")];
    let system = Machine::new(&[("python --version", "Python 3.14.0\n")]);
    assert_eq!(state(&system, "python", key, &files), "MISS");
    let uv = Machine::new(&[
        ("python --version", "Python 3.14.0\n"),
        ("uv python find --no-python-downloads 3.13.2", "/x/python\n"),
    ]);
    assert_eq!(state(&uv, "python", key, &files), "ok");
}

#[test]
fn uv_can_resolve_an_implementation_pin_with_python_on_path() {
    let key = "pinned_by: .python-version";
    let files = [(".python-version", "cpython-3.14\n")];
    let python = ("python --version", "Python 3.13.2\n");
    let system = Machine::new(&[python]);
    assert_eq!(state(&system, "python", key, &files), "unknown");
    let find = "uv python find --no-python-downloads cpython-3.14";
    let uv = Machine::new(&[python, (find, "/x/python\n")]);
    assert_eq!(state(&uv, "python", key, &files), "ok");
}

#[test]
fn a_python_on_path_that_answers_no_version_is_left_to_uv() {
    let key = "pinned_by: .python-version";
    let files = [(".python-version", "3.13.2\n")];
    // a Windows Store stub: on PATH, but `--version` fails
    let stub = Machine::new(&[
        ("python -h", ""),
        ("uv python find --no-python-downloads 3.13.2", "/x/python\n"),
    ]);
    assert_eq!(state(&stub, "python", key, &files), "ok");
    let no_uv = Machine::new(&[("python -h", "")]);
    assert_eq!(state(&no_uv, "python", key, &files), "unknown");
}

#[test]
fn a_pre_release_pin_is_met_only_by_that_pre_release() {
    let key = "pinned_by: rust-toolchain";
    let beta = [("rust-toolchain", "1.91.0-beta.2\n")];
    let same = Machine::new(&[("rustc --version", "rustc 1.91.0-beta.2 (abc 2025-09-01)\n")]);
    assert_eq!(state(&same, "rustc", key, &beta), "ok");
    let next = Machine::new(&[("rustc --version", "rustc 1.91.0-beta.20 (abc 2025-09-01)\n")]);
    assert_eq!(state(&next, "rustc", key, &beta), "unknown");
    let older = Machine::new(&[("rustc --version", "rustc 1.90.0 (abc 2025-09-01)\n")]);
    assert_eq!(state(&older, "rustc", key, &beta), "MISS");
}

#[test]
fn a_variant_the_version_does_not_print_is_left_to_uv() {
    let key = "pinned_by: .python-version";
    for pin in ["3.14t", "3.14.0rc1"] {
        let files = [(".python-version", pin)];
        let plain = Machine::new(&[("python --version", "Python 3.14.0\n")]);
        assert_eq!(state(&plain, "python", key, &files), "unknown", "{pin}");
    }
    let files = [(".python-version", "3.14t\n")];
    let uv = Machine::new(&[
        ("python --version", "Python 3.14.0\n"),
        ("uv python find --no-python-downloads 3.14t", "/x/python\n"),
    ]);
    assert_eq!(state(&uv, "python", key, &files), "ok");
    let rc = [(".python-version", "3.15.0rc1\n")];
    let same = Machine::new(&[("python --version", "Python 3.15.0rc1\n")]);
    assert_eq!(state(&same, "python", key, &rc), "ok");
}

#[test]
fn a_dated_channel_is_not_met_by_any_version() {
    let key = "pinned_by: rust-toolchain";
    let machine = Machine::new(&[("rustc --version", "rustc 1.93.0-nightly (abc 2025-12-31)\n")]);
    let pinned = |pin: &str| state(&machine, "rustc", key, &[("rust-toolchain", pin)]);
    assert_eq!(pinned("nightly-2026-01-01\n"), "unknown");
    assert_eq!(pinned("beta-2026-01-01\n"), "unknown");
    assert_eq!(pinned("nightly\n"), "ok");
    assert_eq!(pinned("nightly-x86_64-unknown-linux-gnu\n"), "ok");
}

#[test]
fn a_key_of_a_script_names_the_assignment_that_holds_the_pin() {
    let machine = Machine::new(&[("tool --version", "tool 0.5.0 (ede52b7)\n")]);
    let script = "#!/bin/sh\nset -e\nA=\"v0.5.0\"\nexport B=0.6.0 # next\nREV=ede52b70113d7649f843\nOLD=465693c1ae3a\n";
    let pinned = |key: &str| {
        let line = format!("pinned_by: pins.sh#{key}");
        state(&machine, "tool", &line, &[("pins.sh", script)])
    };
    assert_eq!(pinned("A"), "ok");
    assert_eq!(pinned("B"), "MISS");
    // a commit is checked only when the tool prints it
    assert_eq!(pinned("REV"), "ok");
    assert_eq!(pinned("OLD"), "unknown");
}

/// Run the command line: (exit code, stdout then stderr).
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a write to a Vec or non-UTF-8 output fails the test"
)]
fn cli(root: &Path, args: &[&str]) -> (u8, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let root = root.to_str().unwrap();
    let line = std::iter::once("needs")
        .chain(args.iter().copied())
        .chain(["--root", root]);
    let machine = Machine::new(&[("tool -h", "")]);
    let code = needs::cli::run(line, &machine, &mut out, &mut err).unwrap();
    out.extend(err);
    (code, String::from_utf8(out).unwrap())
}

const PARTS: &str = "\
version: 1
needs:
  - {kind: tool, name: tool, part: web, contexts: [develop], level: required, why: build, check: command}
  - {kind: tool, name: extra, part: api, contexts: [ci], level: optional, why: build, fallback: skip, check: command}
";

#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed temp folder fails the test"
)]
fn repo(needs: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("needs.yaml"), needs);
    dir
}

#[test]
fn an_unknown_version_fails_the_check() {
    let dir = repo(PARTS);
    let (code, out) = cli(dir.path(), &["check", "--context", "develop"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("1 needs, 0 missing, 1 unknown"), "{out}");
}

#[test]
fn a_part_that_no_need_has_is_refused() {
    let dir = repo(PARTS);
    let (code, out) = cli(dir.path(), &["check", "--context", "ci", "--part", "wbe"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("`wbe`") && out.contains("api, web"), "{out}");
}

#[test]
fn a_part_with_nothing_to_check_in_the_context_is_not_ok() {
    let dir = repo(PARTS);
    let (code, out) = cli(dir.path(), &["check", "--context", "ci", "--part", "web"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("nothing was checked"), "{out}");
    let (code, out) = cli(dir.path(), &["check", "--context", "ci", "--part", "api"]);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_workflow_that_is_not_read_is_unknown() {
    let dir = repo("version: 1\nneeds: []\n");
    write(
        &dir.path().join(".github/workflows/ci.yml"),
        "jobs:\n  a: [unclosed\n",
    );
    let (code, out) = cli(dir.path(), &["ci"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("ci.yml: not read"), "{out}");
    let (code, out) = cli(dir.path(), &["ci", "--json"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains(r#""state": "unknown""#), "{out}");
}

#[test]
fn a_minimum_that_cannot_be_read_is_unknown_and_zeros_are_no_difference() {
    let machine = Machine::new(&[("tool --version", "tool 2.0\n")]);
    assert_eq!(state(&machine, "tool", "min: latest", &[]), "unknown");
    assert_eq!(state(&machine, "tool", "min: \"2.0.0\"", &[]), "ok");
    assert_eq!(state(&machine, "tool", "min: \"2.0.1\"", &[]), "MISS");
}

#[test]
fn a_component_is_pinned_by_what_the_compiler_says() {
    let machine = Machine::new(&[
        ("rustfmt --version", "rustfmt 1.8.0-beta (abc 2025-10-01)\n"),
        ("rustc --version", "rustc 1.91.0-beta.2 (abc 2025-10-01)\n"),
    ]);
    let files = [(
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"1.91.0-beta.2\"\n",
    )];
    let key = "pinned_by: rust-toolchain.toml";
    assert_eq!(state(&machine, "rustfmt", key, &files), "ok");
}

/// The one row of a need of `kind` with the lines `keys`, checked in `develop` with the network.
#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed temp folder fails the test"
)]
fn need_state(machine: &Machine, kind: &str, keys: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    write(
        &dir.path().join("needs.yaml"),
        &format!(
            "version: 1\nneeds:\n  - kind: {kind}\n    name: thing\n    contexts: [develop]\n    \
             level: required\n    why: build\n    {keys}\n"
        ),
    );
    let (needs, problems) = load_needs(dir.path());
    assert_eq!(problems, Vec::<String>::new());
    let mut rows = check_needs(machine, &needs, dir.path(), "develop", "", true);
    assert_eq!(rows.len(), 1);
    rows.remove(0).state
}

#[test]
fn a_package_that_was_removed_and_left_its_config_is_missing() {
    let keys = "apt: [libfoo]\n    check: package";
    for (status, want) in [
        ("Status: deinstall ok config-files\n", "MISS"),
        ("Status: install ok half-installed\n", "MISS"),
        ("Status: install ok installed\n", "ok"),
        ("Status: hold ok installed\n", "ok"),
    ] {
        let machine = Machine::new(&[("dpkg -s libfoo", status)]);
        assert_eq!(need_state(&machine, "package", keys), want, "{status}");
    }
}

#[test]
fn the_distribution_answers_before_homebrew() {
    let keys = "brew: [foo]\n    dnf: [libfoo-devel]\n    check: package";
    let machine = Machine::new(&[("rpm -q libfoo-devel", ""), ("brew --version", "")]);
    assert_eq!(need_state(&machine, "package", keys), "ok");
}

#[test]
fn a_relative_file_is_looked_for_under_the_root_only() {
    // the tests run in the crate folder, which has a `Cargo.toml`; the root here has none
    let keys = "path: Cargo.toml\n    check: file";
    assert_eq!(need_state(&Machine::new(&[]), "data", keys), "MISS");
}

#[test]
fn a_minimum_that_yaml_reads_as_a_number_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let lint = |min: &str| {
        write(
            &dir.path().join("needs.yaml"),
            &format!(
                "version: 1\nneeds:\n  - kind: tool\n    name: thing\n    contexts: [develop]\n    \
                 level: required\n    why: build\n    check: command\n    min: {min}\n"
            ),
        );
        load_needs(dir.path()).1
    };
    // 3.20 as a number is 3.2, so a 3.14 would have passed
    let problems = lint("3.20");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("must be quoted"), "{problems:?}");
    for min in ["\"3.20\"", "20", "1.2.3"] {
        assert_eq!(lint(min), Vec::<String>::new(), "{min}");
    }
}

#[test]
fn a_docker_daemon_that_does_not_answer_is_missing() {
    let keys = "check: docker";
    // on PATH, but `docker info` fails
    let stopped = Machine::new(&[("docker --version", "Docker version 29.0.0\n")]);
    assert_eq!(need_state(&stopped, "service", keys), "MISS");
    let running = Machine::new(&[("docker info", "")]);
    assert_eq!(need_state(&running, "service", keys), "ok");
}

#[test]
fn every_host_of_a_url_need_is_asked() {
    let keys = "hosts: [one.example, two.example]\n    check: url";
    let first = Machine::new(&[("https://one.example", "")]);
    assert_eq!(need_state(&first, "network", keys), "MISS");
    let both = Machine::new(&[("https://one.example", ""), ("https://two.example", "")]);
    assert_eq!(need_state(&both, "network", keys), "ok");
}
