//! `check`: each need of a context on this machine (`needs.py`'s `evaluate` and `check_needs`).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use needs_core::model::Need;
use needs_core::pin::split_pin;
use needs_core::py;
use needs_core::report::Row;
use regex::Regex;

use crate::host::Host;
use crate::repo::read_pin;

const TIMEOUT: Duration = Duration::from_secs(5);
const DOCKER_TIMEOUT: Duration = Duration::from_secs(3);

static VERSION_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+)*").unwrap_or_else(|_| never()));

#[expect(
    clippy::panic,
    reason = "the pattern is a constant; a failure is a bug caught by the tests"
)]
fn never() -> Regex {
    panic!("a constant regex failed to compile")
}

/// The first dotted version in the text (parts past `u128` saturate).
fn version_tuple(content: &str) -> Option<Vec<u128>> {
    let found = VERSION_NUMBER.find(content)?;
    Some(
        found
            .as_str()
            .split('.')
            .map(|part| part.parse().unwrap_or(u128::MAX))
            .collect(),
    )
}

/// A check's outcome: `Some(true)` ok, `Some(false)` MISS, `None` not applicable.
enum Outcome {
    Found(Option<bool>),
    State(&'static str),
}

fn check_command(host: &dyn Host, need: &Need, root: &Path) -> (bool, String) {
    if !host.which(&need.name) {
        return (
            false,
            if need.fix.is_empty() {
                format!("install {}", need.name)
            } else {
                need.fix.clone()
            },
        );
    }
    let output = host
        .run(&[&need.name, "--version"], TIMEOUT)
        .unwrap_or_default();
    let first = output
        .split_once('\n')
        .map_or(output.as_str(), |(line, _)| line);
    let shown = py::split_words(first).take(4).collect::<Vec<_>>().join(" ");
    let shown = if shown.is_empty() {
        "found".to_owned()
    } else {
        shown
    };
    let pin = if need.pinned_by.is_empty() {
        None
    } else {
        read_pin(root, &need.pinned_by)
    };
    if let (Some(minimum), Some(found)) = (version_tuple(&need.minimum), version_tuple(&output))
        && found < minimum
    {
        return (false, format!("{shown}: needs at least {}", need.minimum));
    }
    match pin {
        Some(pin) => (
            true,
            format!("{shown} (pinned {pin} by {})", split_pin(&need.pinned_by).0),
        ),
        None => (true, shown),
    }
}

fn check_package(host: &dyn Host, need: &Need) -> (Option<bool>, String) {
    let probes: [(&str, &[String], [&str; 2]); 3] = [
        ("apt", &need.apt, ["dpkg", "-s"]),
        ("brew", &need.brew, ["brew", "list"]),
        ("dnf", &need.dnf, ["rpm", "-q"]),
    ];
    for (manager, packages, argv) in probes {
        if !packages.is_empty() && host.which(argv[0]) {
            let missing: Vec<&str> = packages
                .iter()
                .filter(|p| host.run(&[argv[0], argv[1], p.as_str()], TIMEOUT).is_none())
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
    let Some(host_name) = need.hosts.first() else {
        return (true, "no host".to_owned());
    };
    let url = if host_name.contains("://") {
        host_name.clone()
    } else {
        format!("https://{host_name}")
    };
    if host.head(&url) {
        (true, format!("{host_name} reachable"))
    } else {
        (false, format!("{host_name} not reachable"))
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
            let (ok, detail) = check_command(host, need, root);
            (Outcome::Found(Some(ok)), detail)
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
            let relative = if need.path.is_empty() {
                root.to_path_buf()
            } else {
                root.join(&need.path)
            };
            let exists = expand_user(&need.path).exists() || relative.exists();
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

/// Check every need of the context on this machine; an optional need that is missing reads `opt`.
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
            if state == "MISS" && need.level == "optional" {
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
