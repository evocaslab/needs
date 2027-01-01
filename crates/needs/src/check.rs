//! `check`: each need of a context on this machine (`needs.py`'s `evaluate` and `check_needs`).

use std::path::{Path, PathBuf};
use std::time::Duration;

use needs_core::model::{Need, version_at_least, version_tuple};
use needs_core::pin::{PinMatch, commit_of, pin_match, pre_release, split_pin};
use needs_core::py;
use needs_core::report::Row;

use crate::host::Host;
use crate::repo::read_pin;

const TIMEOUT: Duration = Duration::from_secs(5);
const DOCKER_TIMEOUT: Duration = Duration::from_secs(3);

/// A check's outcome: `Some(true)` ok, `Some(false)` MISS, `None` not applicable.
enum Outcome {
    Found(Option<bool>),
    State(&'static str),
}

/// Tools that answer no version question at all.
const NO_VERSION_OPTION: [&str; 1] = ["ssh-keygen"];

/// The first line of a tool's version answer, from `--version` or the option the tool has instead.
fn probe(host: &dyn Host, name: &str, folder: Option<&Path>) -> Option<String> {
    let run = |argv: &[&str]| match folder {
        Some(folder) => host.run_in(argv, folder, TIMEOUT),
        None => host.run(argv, TIMEOUT),
    };
    run(&[name, "--version"]).or_else(|| match name {
        "ssh" | "tmux" => run(&[name, "-V"]),
        "go" => run(&[name, "version"]),
        "unzip" => run(&[name, "-v"]),
        _ => run(&[name, name.strip_prefix("cargo-")?, "--version"]),
    })
}

/// Whether the answer holds `version` as a whole word: `beta.2` is not in `beta.20`.
fn names(output: &str, version: &str) -> bool {
    output.match_indices(version).any(|(at, _)| {
        !output
            .get(at + version.len()..)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
    })
}

/// Whether uv runs the pinned Python, which need not be the one on PATH.
fn uv_has(host: &dyn Host, name: &str, pin: &str) -> bool {
    matches!(name, "python" | "python3")
        && host.which("uv")
        && host
            .run(
                &["uv", "python", "find", "--no-python-downloads", pin],
                TIMEOUT,
            )
            .is_some()
}

/// The detail of a pinned Python that only uv can answer for.
fn uv_alone(host: &dyn Host, need: &Need, root: &Path) -> Option<String> {
    if need.pinned_by.is_empty() {
        return None;
    }
    let pin = read_pin(root, &need.pinned_by)?;
    let (file, _) = split_pin(&need.pinned_by);
    uv_has(host, &need.name, &pin).then(|| format!("uv has {pin}, pinned by {file}"))
}

fn check_command(host: &dyn Host, need: &Need, root: &Path) -> (&'static str, String) {
    if !host.which(&need.name) {
        // a Python that uv has for the pin counts, though no `python` is on PATH
        if let Some(detail) = uv_alone(host, need, root) {
            return ("ok", detail);
        }
        return (
            "MISS",
            if need.fix.is_empty() {
                format!("install {}", need.name)
            } else {
                need.fix.clone()
            },
        );
    }
    let (file, _) = split_pin(&need.pinned_by);
    let folder = (!file.is_empty())
        .then(|| root.join(file))
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let folder = folder.as_deref();
    let Some(output) = probe(host, &need.name, folder) else {
        // a `python` that does not answer (the Windows Store stub) does not hide uv's
        if let Some(detail) = uv_alone(host, need, root) {
            return ("ok", detail);
        }
        let unconstrained = need.minimum.is_empty() && need.pinned_by.is_empty();
        return if unconstrained && NO_VERSION_OPTION.contains(&need.name.as_str()) {
            ("ok", "found (it has no version option)".to_owned())
        } else {
            (
                "unknown",
                format!(
                    "`{} --version` failed, so the version is not known",
                    need.name
                ),
            )
        };
    };
    let first = output
        .split_once('\n')
        .map_or(output.as_str(), |(line, _)| line);
    let shown = py::split_words(first).take(4).collect::<Vec<_>>().join(" ");
    let Some(found) = version_tuple(&output) else {
        return ("unknown", format!("{shown}: no version in the answer"));
    };
    if !need.minimum.is_empty() {
        match version_at_least(&output, &need.minimum) {
            Some(true) => {}
            Some(false) => {
                return ("MISS", format!("{shown}: needs at least {}", need.minimum));
            }
            None => {
                return (
                    "unknown",
                    format!("{shown}: the minimum {} holds no version", need.minimum),
                );
            }
        }
    }
    if need.pinned_by.is_empty() {
        return ("ok", shown);
    }
    check_pin(host, need, root, (found, output), &shown)
}

/// Compare the answer of a tool with the pin that `pinned_by` names.
fn check_pin(
    host: &dyn Host,
    need: &Need,
    root: &Path,
    (found, output): (Vec<u128>, String),
    shown: &str,
) -> (&'static str, String) {
    let (file, key) = split_pin(&need.pinned_by);
    let folder = (!file.is_empty())
        .then(|| root.join(file))
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let folder = folder.as_deref();
    let Some(pin) = read_pin(root, &need.pinned_by) else {
        return ("unknown", format!("{shown}: {file} cannot be read"));
    };
    // a component has its own version numbers; the toolchain pin is the compiler's
    let component = matches!(
        need.name.as_str(),
        "rustfmt" | "cargo-clippy" | "clippy-driver"
    ) && file.contains("rust-toolchain");
    let answer = if component && probe(host, "rustc", folder).is_some() {
        probe(host, "rustc", folder)
            .and_then(|output| version_tuple(&output).map(|found| (found, output)))
    } else {
        Some((found, output))
    };
    // what a pin is compared with: the version and the words of the same answer
    let Some((found, output)) = answer else {
        return (
            "unknown",
            format!("{shown}: the toolchain version is not known"),
        );
    };
    let met = ("ok", format!("{shown} (pinned {pin} by {file})"));
    if let Some(commit) = commit_of(&pin) {
        return if output.contains(commit) {
            met
        } else {
            (
                "unknown",
                format!("{shown}: names no commit, so the pin {commit} in {file} is not checked"),
            )
        };
    }
    // a package manager switches to the pinned release itself, so only its major version is asked
    let manager = key.ends_with("packageManager");
    let unprinted = pre_release(&pin).filter(|version| !manager && !names(&output, version));
    match pin_match(&pin, &found, manager) {
        PinMatch::Met if unprinted.is_none() => met,
        PinMatch::NoVersion => (
            "unknown",
            format!("{shown}: {file} holds no version: {pin}"),
        ),
        matched => {
            if uv_has(host, &need.name, &pin) {
                ("ok", format!("{shown}; uv has {pin}, pinned by {file}"))
            } else if matched == PinMatch::Met {
                (
                    "unknown",
                    format!("{shown}: does not say it is {pin}, pinned by {file}"),
                )
            } else {
                ("MISS", format!("{shown}: {file} pins {pin}"))
            }
        }
    }
}

/// Whether `dpkg -s` says the package is installed: it also exits 0 for one that was removed and left its config.
fn dpkg_installed(answer: &str) -> bool {
    answer
        .lines()
        .any(|line| line.starts_with("Status:") && line.ends_with(" ok installed"))
}

fn check_package(host: &dyn Host, need: &Need) -> (Option<bool>, String) {
    let apt: (&str, &[String], [&str; 2]) = ("apt", &need.apt, ["dpkg", "-s"]);
    let dnf: (&str, &[String], [&str; 2]) = ("dnf", &need.dnf, ["rpm", "-q"]);
    let brew: (&str, &[String], [&str; 2]) = ("brew", &need.brew, ["brew", "list"]);
    // The system's own manager answers first: a `dpkg` on macOS is a Homebrew tool, not what installs there, and
    // Homebrew on Linux must not answer before the distribution.
    let probes = if host.os() == "macos" {
        vec![brew]
    } else {
        vec![apt, dnf, brew]
    };
    for (manager, packages, argv) in probes {
        if !packages.is_empty() && host.which(argv[0]) {
            let missing: Vec<&str> = packages
                .iter()
                .filter(|p| {
                    !host
                        .run(&[argv[0], argv[1], p.as_str()], TIMEOUT)
                        .is_some_and(|answer| manager != "apt" || dpkg_installed(&answer))
                })
                .map(String::as_str)
                .collect();
            if missing.is_empty() {
                return (Some(true), format!("{manager}: installed"));
            }
            return (
                Some(false),
                format!("missing {} ({manager})", missing.join(", ")),
            );
        }
    }
    (
        None,
        "no package manager for the listed packages here".to_owned(),
    )
}

/// A Wayland or X11 session, a virtual display, or nothing: `(state, detail)`.
#[must_use]
pub fn check_display(host: &dyn Host, need: &Need) -> (&'static str, String) {
    if host.os() != "linux"
        || host.env("WAYLAND_DISPLAY").is_some()
        || host.env("DISPLAY").is_some()
    {
        return ("ok", "display session".to_owned());
    }
    if need.virtual_ok && host.which("xvfb-run") {
        return ("virt", "no display; run under xvfb-run".to_owned());
    }
    (
        "MISS",
        format!(
            "no WAYLAND_DISPLAY or DISPLAY{}",
            if need.virtual_ok {
                " and no xvfb-run"
            } else {
                ""
            }
        ),
    )
}

fn check_gpu(host: &dyn Host, need: &Need) -> (&'static str, String) {
    let found = if need.api == "cuda" {
        host.which("nvidia-smi") && host.run(&["nvidia-smi", "-L"], TIMEOUT).is_some()
    } else {
        host.render_node().unwrap_or_else(|| host.os() != "linux")
    };
    if found {
        return (
            "ok",
            format!(
                "{} available",
                if need.api.is_empty() {
                    "gpu"
                } else {
                    &need.api
                }
            ),
        );
    }
    if need.software_ok {
        ("soft", "no GPU; software rendering".to_owned())
    } else {
        ("MISS", "no GPU found".to_owned())
    }
}

fn check_docker(host: &dyn Host) -> (bool, String) {
    if !host.which("docker") {
        return (false, "docker is not installed".to_owned());
    }
    if host.run(&["docker", "info"], DOCKER_TIMEOUT).is_none() {
        return (false, "docker daemon does not answer".to_owned());
    }
    (true, "docker daemon answers".to_owned())
}

fn check_service(host: &dyn Host, need: &Need) -> (bool, String) {
    let provided = need.provided_by.as_str();
    let variable = provided.strip_prefix("env:");
    if let Some(name) = variable
        && host.env(name).is_some()
    {
        return (true, format!("{name} is set"));
    }
    if matches!(provided, "throwaway-container" | "compose") {
        let (running, detail) = check_docker(host);
        return (
            running,
            if running {
                "will start a container".to_owned()
            } else {
                detail
            },
        );
    }
    (
        false,
        variable.map_or_else(|| "not provided".to_owned(), |name| format!("set {name}")),
    )
}

fn check_url(host: &dyn Host, need: &Need) -> (bool, String) {
    if need.hosts.is_empty() {
        return (true, "no host".to_owned());
    }
    let unreachable: Vec<&str> = need
        .hosts
        .iter()
        .filter(|name| {
            let url = if name.contains("://") {
                (*name).clone()
            } else {
                format!("https://{name}")
            };
            !host.head(&url)
        })
        .map(String::as_str)
        .collect();
    if unreachable.is_empty() {
        (true, format!("{} reachable", need.hosts.join(", ")))
    } else {
        (false, format!("{} not reachable", unreachable.join(", ")))
    }
}

/// Python's `Path(path).expanduser()`: a leading `~` or `~/` becomes the home folder.
fn expand_user(path: &str) -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    let rest = path
        .strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with('/') || rest.starts_with('\\'));
    match (rest, home) {
        (Some(rest), Some(home)) => PathBuf::from(format!("{}{rest}", home.to_string_lossy())),
        _ => PathBuf::from(if path.is_empty() { "." } else { path }),
    }
}

fn evaluate(host: &dyn Host, need: &Need, root: &Path, network: bool) -> (String, String) {
    let (outcome, detail) = match need.check.as_str() {
        "command" => {
            let (state, detail) = check_command(host, need, root);
            (Outcome::State(state), detail)
        }
        "package" => {
            let (ok, detail) = check_package(host, need);
            (Outcome::Found(ok), detail)
        }
        "display" => {
            let (state, detail) = check_display(host, need);
            (Outcome::State(state), detail)
        }
        "gpu" => {
            let (state, detail) = check_gpu(host, need);
            (Outcome::State(state), detail)
        }
        "docker" => {
            let (ok, detail) = check_docker(host);
            (Outcome::Found(Some(ok)), detail)
        }
        "service" => {
            let (ok, detail) = check_service(host, need);
            (Outcome::Found(Some(ok)), detail)
        }
        "env" => {
            let unset: Vec<&str> = need
                .names
                .iter()
                .filter(|n| host.env(n).is_none())
                .map(String::as_str)
                .collect();
            let detail = if unset.is_empty() {
                "set".to_owned()
            } else {
                format!("unset: {}", unset.join(", "))
            };
            (Outcome::Found(Some(unset.is_empty())), detail)
        }
        "file" => {
            let path = expand_user(&need.path);
            // a relative path is under the root, never under the folder the command runs in
            let exists = if path.is_absolute() {
                path.exists()
            } else {
                root.join(&need.path).exists()
            };
            (Outcome::Found(Some(exists)), need.path.clone())
        }
        "url" if network => {
            let (ok, detail) = check_url(host, need);
            (Outcome::Found(Some(ok)), detail)
        }
        _ => return ("skip".to_owned(), "not checked".to_owned()),
    };
    let state = match outcome {
        Outcome::Found(None) => "n.a.",
        Outcome::Found(Some(true)) => "ok",
        Outcome::Found(Some(false)) => "MISS",
        Outcome::State(state) => state,
    };
    (state.to_owned(), detail)
}

/// Check every need of the context on this machine; an optional need that is missing or unknown reads `opt`.
#[must_use]
pub fn check_needs(
    host: &dyn Host,
    needs: &[Need],
    root: &Path,
    context: &str,
    part: &str,
    network: bool,
) -> Vec<Row> {
    let mut rows = Vec::new();
    for need in needs {
        if !need.contexts.iter().any(|c| c == context)
            || (!part.is_empty() && !need.part.is_empty() && need.part != part)
        {
            continue;
        }
        let (state, detail) = if !need.oses.is_empty() && !need.oses.iter().any(|o| o == host.os())
        {
            (
                "n.a.".to_owned(),
                format!("only on {}", need.oses.join(", ")),
            )
        } else {
            let (state, detail) = evaluate(host, need, root, network);
            if matches!(state.as_str(), "MISS" | "unknown") && need.level == "optional" {
                (
                    "opt".to_owned(),
                    format!("{detail}; fallback: {}", need.fallback),
                )
            } else {
                (state, detail)
            }
        };
        rows.push(Row {
            state,
            name: need.label(),
            kind: need.kind.clone(),
            level: need.level.clone(),
            part: need.part.clone(),
            detail: format!("{detail}  [{}]", need.why),
        });
    }
    rows
}
