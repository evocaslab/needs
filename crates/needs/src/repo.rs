//! The repo's files: `needs.yaml`, pin files, the generated blocks and the workflows.

use std::path::{Component, Path, PathBuf};

use needs_core::model::{self, NEEDS_FILE, Need};
use needs_core::pin::{pin_value, split_pin};
use needs_core::render::{
    self, DOC_FILE, README_BEGIN, README_END, SETUP_BEGIN, SETUP_CHECK_FILES, SETUP_END,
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
            vec![if root.join(NEEDS_FILE).is_file() {
                format!("{NEEDS_FILE}: cannot be read as UTF-8 text")
            } else {
                format!("{NEEDS_FILE}: not found in {}", root.display())
            }],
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

/// Replace the block of one file: the state is current, stale, updated or no-block.
fn settle(
    path: &Path,
    old: &str,
    new: Option<String>,
    write: bool,
) -> std::io::Result<&'static str> {
    Ok(match new {
        None => "no-block",
        Some(new) if new == old => "current",
        Some(new) if write => {
            write_text(path, &new)?;
            "updated"
        }
        Some(_) => "stale",
    })
}

fn read_generated(path: &Path, name: &str) -> std::io::Result<String> {
    // temporary mutation, reverted in the next commit: the new test must fail
    read_text(path)
        .or_else(|| Some(name.to_owned()))
        .ok_or_else(|| std::io::Error::other(format!("{name}: not UTF-8 text")))
}

/// The needs table: in `docs/needs.md`, linked from the README, unless the README holds the block itself. A README
/// without a block and no needs page reads as `no-block` when verifying; writing creates the page and the link.
fn render_table(
    root: &Path,
    needs: &[Need],
    write: bool,
) -> std::io::Result<Vec<(String, String)>> {
    let readme = root.join("README.md");
    let doc = root.join(DOC_FILE);
    let readme_old = if readme.is_file() {
        Some(read_generated(&readme, "README.md")?)
    } else {
        None
    };
    let doc_old = if doc.is_file() {
        Some(read_generated(&doc, DOC_FILE)?)
    } else {
        None
    };
    let has_block =
        |text: &str| render::replace_block(text, README_BEGIN, README_END, "").is_some();
    let inline = readme_old.as_deref().is_some_and(has_block);
    let page = doc_old.as_deref().is_some_and(has_block);
    let mut out = Vec::new();
    let Some(readme_old) = readme_old else {
        out.push(("README.md".to_owned(), "absent".to_owned()));
        if let Some(old) = doc_old.filter(|_| page) {
            let body = render::doc_table(needs);
            let new = render::replace_block(&old, README_BEGIN, README_END, &body);
            let state = settle(&doc, &old, new, write)?;
            out.push((DOC_FILE.to_owned(), state.to_owned()));
        }
        return Ok(out);
    };
    if inline {
        let body = render::readme_table(needs);
        let new = render::replace_block(&readme_old, README_BEGIN, README_END, &body);
        let state = settle(&readme, &readme_old, new, write)?;
        out.push(("README.md".to_owned(), state.to_owned()));
        if !page {
            return Ok(out);
        }
    } else if !page && !write {
        out.push(("README.md".to_owned(), "no-block".to_owned()));
        return Ok(out);
    } else {
        let state = if render::links_doc(&readme_old) {
            "current"
        } else if write {
            write_text(&readme, &render::append_link(&readme_old))?;
            "updated"
        } else {
            "no-link"
        };
        out.push(("README.md".to_owned(), state.to_owned()));
    }
    let body = render::doc_table(needs);
    let state = match doc_old {
        None => {
            if let Some(folder) = doc.parent() {
                std::fs::create_dir_all(folder)?;
            }
            write_text(&doc, &render::new_doc(&body))?;
            "updated"
        }
        Some(old) => {
            let new = render::replace_block(&old, README_BEGIN, README_END, &body)
                .or_else(|| write.then(|| render::append_doc(&old, &body)));
            settle(&doc, &old, new, write)?
        }
    };
    out.push((DOC_FILE.to_owned(), state.to_owned()));
    Ok(out)
}

/// Render or verify the generated blocks: `(file, state)` with state current, stale, updated, no-block, no-link or
/// absent.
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
    let mut out = render_table(root, needs, write)?;
    let script = if setup_check.is_empty() {
        SETUP_CHECK_FILES
            .iter()
            .map(|name| root.join(name))
            .find(|path| path.is_file())
    } else {
        Some(root.join(setup_check)).filter(|path| path.is_file())
    };
    if let Some(script) = script {
        let name = posix_name(root, &script);
        let old = read_generated(&script, &name)?;
        let body = render::setup_check_body(needs);
        let new = render::replace_block(&old, SETUP_BEGIN, SETUP_END, &body);
        let state = settle(&script, &old, new, write)?;
        out.push((name, state.to_owned()));
    }
    Ok(out)
}

/// What is wrong with the generated blocks: a missing README block or link, or a stale block.
///
/// # Errors
///
/// A generated file that cannot be read.
pub fn generated_problems(root: &Path) -> std::io::Result<Vec<String>> {
    let (needs, problems) = load_needs(root);
    if !problems.is_empty() {
        return Ok(problems);
    }
    stale_blocks(root, &needs, "")
}

/// `generated_problems` of needs that are loaded, with the setup-check script `render` would write.
///
/// # Errors
///
/// A generated file that cannot be read.
pub fn stale_blocks(
    root: &Path,
    needs: &[Need],
    setup_check: &str,
) -> std::io::Result<Vec<String>> {
    // a script that was asked for must hold the block; one that was only found may go without
    let asked = (!setup_check.is_empty()).then(|| posix_name(root, &root.join(setup_check)));
    let mut bad: Vec<String> = render(root, needs, setup_check, false)?
        .into_iter()
        .filter(|(name, state)| {
            let needed = name == "README.md" || asked.as_ref() == Some(name);
            (needed && state != "current") || state == "stale"
        })
        .map(|(name, state)| format!("{name}: {state} (run needs render)"))
        .collect();
    // a script that was asked for and is not there was not checked
    if !setup_check.is_empty() && !root.join(setup_check).is_file() {
        bad.push(format!("{setup_check}: no such file"));
    }
    Ok(bad)
}

/// The active workflow files, sorted.
fn workflow_files(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root.join(".github").join("workflows")) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| is_workflow_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .collect();
    files.sort();
    files
}

/// The active workflows that cannot be read, as paths under the root.
#[must_use]
pub fn unread_workflows(root: &Path) -> Vec<String> {
    workflow_files(root)
        .iter()
        .filter(|file| !read_text(file).is_some_and(|content| ci::is_readable(&content)))
        .map(|file| posix_name(root, file))
        .collect()
}

/// Every `run:` script of the active workflows, or `None` when the repo has no active workflow.
#[must_use]
pub fn workflow_runs(root: &Path) -> Option<Vec<String>> {
    let files = workflow_files(root);
    if files.is_empty() {
        return None;
    }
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
