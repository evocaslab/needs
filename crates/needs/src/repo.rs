//! The repo's files: `needs.yaml`, pin files, the generated blocks and the workflows.

use std::path::{Component, Path, PathBuf};

use needs_core::model::{self, NEEDS_FILE, Need};
use needs_core::pin::{pin_value, split_pin};
use needs_core::render::{
    self, README_BEGIN, README_END, SETUP_BEGIN, SETUP_CHECK_FILES, SETUP_END,
};
use needs_core::{ci, py};

/// A text file as Python's `Path.read_text(encoding="utf-8")` gives it (universal newlines); `None` when it cannot
/// be read or is not UTF-8 (needs.py stops with a traceback on the latter).
#[must_use]
pub fn read_text(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    String::from_utf8(bytes)
        .ok()
        .map(|text| py::universal_newlines(&text))
}

/// Write text as Python's `Path.write_text` does (`\r\n` line ends on Windows).
fn write_text(path: &Path, text: &str) -> std::io::Result<()> {
    if cfg!(windows) {
        std::fs::write(path, text.replace('\n', "\r\n"))
    } else {
        std::fs::write(path, text)
    }
}

/// The version a `pinned_by` spec yields, or `None` when the file or the key is missing.
#[must_use]
pub fn read_pin(root: &Path, spec: &str) -> Option<String> {
    let (file, key) = split_pin(spec);
    let path = root.join(file);
    let content = read_text(&path)?;
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    pin_value(&name, key, &content)
}

/// The needs of a repo whose file lints clean, else no needs and the problems.
#[must_use]
pub fn load_needs(root: &Path) -> (Vec<Need>, Vec<String>) {
    let Some(content) = read_text(&root.join(NEEDS_FILE)) else {
        return (
            Vec::new(),
            vec![format!("{NEEDS_FILE}: not found in {}", root.display())],
        );
    };
    model::lint_all(&content, &mut |spec| read_pin(root, spec))
}

/// Every problem of the repo's `needs.yaml`.
#[must_use]
pub fn lint(root: &Path) -> Vec<String> {
    load_needs(root).1
}

/// A path relative to the root, with `/` separators (Python's `relative_to(root).as_posix()`).
fn posix_name(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<String> = relative
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            Component::ParentDir => Some("..".to_owned()),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => None,
        })
        .collect();
    parts.join("/")
}

/// Render or verify the generated blocks: `(file, state)` with state current, stale, updated, no-block or absent.
///
/// # Errors
///
/// A generated file that cannot be written.
pub fn render(
    root: &Path,
    needs: &[Need],
    setup_check: &str,
    write: bool,
) -> std::io::Result<Vec<(String, String)>> {
    let mut targets: Vec<(PathBuf, &str, &str, String, bool)> = vec![(
        root.join("README.md"),
        README_BEGIN,
        README_END,
        render::readme_table(needs),
        true,
    )];
    let script = if setup_check.is_empty() {
        SETUP_CHECK_FILES
            .iter()
            .map(|name| root.join(name))
            .find(|path| path.is_file())
    } else {
        Some(root.join(setup_check)).filter(|path| path.is_file())
    };
    if let Some(script) = script {
        targets.push((
            script,
            SETUP_BEGIN,
            SETUP_END,
            render::setup_check_body(needs),
            false,
        ));
    }
    let mut out = Vec::new();
    for (path, begin, end, body, required) in targets {
        let name = posix_name(root, &path);
        if !path.is_file() {
            out.push((name, "absent".to_owned()));
            continue;
        }
        let old = read_text(&path)
            .ok_or_else(|| std::io::Error::other(format!("{name}: not UTF-8 text")))?;
        let mut new = render::replace_block(&old, begin, end, &body);
        if new.is_none() && write && required {
            new = Some(render::append_readme(&old, &body));
        }
        let state = match new {
            None => "no-block",
            Some(new) if new == old => "current",
            Some(new) if write => {
                write_text(&path, &new)?;
                "updated"
            }
            Some(_) => "stale",
        };
        out.push((name, state.to_owned()));
    }
    Ok(out)
}

/// What is wrong with the generated blocks: a missing README block, or a stale block.
///
/// # Errors
///
/// A generated file that cannot be read.
pub fn generated_problems(root: &Path) -> std::io::Result<Vec<String>> {
    let (needs, problems) = load_needs(root);
    if !problems.is_empty() {
        return Ok(problems);
    }
    Ok(render(root, &needs, "", false)?
        .into_iter()
        .filter(|(name, state)| (name == "README.md" && state != "current") || state == "stale")
        .map(|(name, state)| format!("{name}: {state} (run scripts/needs.py render)"))
        .collect())
}

/// Every `run:` script of the active workflows, or `None` when the repo has no active workflow.
#[must_use]
pub fn workflow_runs(root: &Path) -> Option<Vec<String>> {
    let folder = root.join(".github").join("workflows");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .ok()?
        .flatten()
        .filter(|entry| is_workflow_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .collect();
    if files.is_empty() {
        return None;
    }
    files.sort();
    Some(
        files
            .iter()
            .filter_map(|file| read_text(file))
            .flat_map(|content| ci::workflow_runs(&content))
            .collect(),
    )
}

/// Python's `glob("*.yml")` / `glob("*.yaml")`: a bare `.yml` matches too; case-insensitive on Windows and macOS.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the case rule is per platform, as Python's glob"
)]
fn is_workflow_name(name: &str) -> bool {
    let name = if cfg!(any(windows, target_os = "macos")) {
        name.to_lowercase()
    } else {
        name.to_owned()
    };
    name.ends_with(".yml") || name.ends_with(".yaml")
}

/// How the workflows differ from the `ci` needs, or `None` when there is no active workflow.
#[must_use]
pub fn ci_problems(root: &Path, needs: &[Need]) -> Option<Vec<String>> {
    workflow_runs(root).map(|runs| ci::ci_problems(&runs, needs))
}
