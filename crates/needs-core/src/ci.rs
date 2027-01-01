//! `ci`: the workflows' `run:` scripts against the needs declared for the `ci` context.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::model::Need;
use crate::py;
use crate::yaml::{self, Value};

static APT_INSTALL: LazyLock<Regex> = LazyLock::new(|| {
    // before `install`: options, some with their value as the next word
    Regex::new(
        r"\bapt(?:-get)?\s+(?:(?:-[otc]|--option|--target-release|--config-file)\s+\S+\s+|-\S+\s+)*install\b(.*)",
    )
    .unwrap_or_else(|_| never())
});

#[expect(
    clippy::panic,
    reason = "the pattern is a constant; a failure is a bug caught by the unit tests"
)]
fn never() -> Regex {
    panic!("a constant regex failed to compile")
}

/// Whether a workflow file can be read: valid YAML that is a mapping, or empty.
#[must_use]
pub fn is_readable(content: &str) -> bool {
    matches!(yaml::load(content), Ok(Value::Map(_) | Value::Null))
}

/// Every `run:` script of one workflow file (none when it is not valid YAML).
#[must_use]
pub fn workflow_runs(content: &str) -> Vec<String> {
    let Ok(Value::Map(top)) = yaml::load(content) else {
        return Vec::new();
    };
    let Some(Value::Map(jobs)) = top.get("jobs") else {
        return Vec::new();
    };
    let mut runs = Vec::new();
    for job in jobs.values() {
        let Some(steps) = job
            .as_map()
            .and_then(|job| job.get("steps"))
            .and_then(Value::as_seq)
        else {
            continue;
        };
        for step in steps {
            if let Some(Value::Str(run)) = step.as_map().and_then(|step| step.get("run")) {
                runs.push(run.clone());
            }
        }
    }
    runs
}

/// The line without its comment: a `#` that starts a word outside quotes.
fn without_comment(line: &str) -> &str {
    let mut quote = None;
    let mut escaped = false;
    let mut word_start = true;
    for (at, c) in line.char_indices() {
        if std::mem::take(&mut escaped) {
            word_start = false;
            continue;
        }
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (None | Some('"'), '\\') => escaped = true,
            (None, '\'' | '"') => quote = Some(c),
            (None, '#') if word_start => return line.get(..at).unwrap_or(line),
            _ => {}
        }
        word_start = quote.is_none() && (c.is_whitespace() || matches!(c, ';' | '&' | '|' | '('));
    }
    line
}

/// The commands of a line, split at `;`, `|` and `&`; the `&` of `2>&1` or `&>` belongs to a redirection.
/// With `keep_quoted`, an operator inside quotes or after `\` splits nothing.
fn commands(line: &str, keep_quoted: bool) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut before = ' ';
    let mut quote = None;
    let mut escaped = false;
    let mut chars = line.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if keep_quoted {
            if std::mem::take(&mut escaped) {
                before = ' ';
                continue;
            }
            match (quote, c) {
                (Some(open), _) if c == open => quote = None,
                (None | Some('"'), '\\') => escaped = true,
                (None, '\'' | '"') => quote = Some(c),
                _ => {}
            }
        }
        let redirect =
            c == '&' && (matches!(before, '<' | '>') || chars.peek().is_some_and(|n| n.1 == '>'));
        if quote.is_none() && matches!(c, ';' | '|' | '&') && !redirect {
            found.extend(line.get(start..at));
            start = at + 1;
        }
        before = c;
    }
    found.extend(line.get(start..));
    found
}

/// The packages of one command: its words, without redirections, their targets and option values.
fn add_installed(command: &str, found: &mut BTreeSet<String>) {
    let Some(rest) = APT_INSTALL.captures(command).and_then(|c| c.get(1)) else {
        return;
    };
    let mut skip_next = false;
    for token in py::split_words(rest.as_str()) {
        if std::mem::take(&mut skip_next) {
            continue;
        }
        let word = match token.find(['<', '>']) {
            Some(at) => {
                let (word, redirection) = token.split_at(at);
                skip_next = redirection.trim_start_matches(['<', '>', '&']).is_empty();
                // the `2` of `2>` and the `&` of `&>` name streams
                if word == "&" || word.bytes().all(|b| b.is_ascii_digit()) {
                    continue;
                }
                word
            }
            None => token,
        };
        // a package name holds no quote: `bash -c "apt-get install libfoo"`, `install 'libfoo'`
        let word = word.trim_matches(['"', '\'']);
        if matches!(
            word,
            "-o" | "--option" | "-t" | "--target-release" | "-c" | "--config-file"
        ) {
            skip_next = true;
            continue;
        }
        if !word.is_empty() && !word.starts_with('-') && !word.contains('$') {
            found.insert(word.to_owned());
        }
    }
}

/// The lines of a script without comments, continuations joined. A comment is never continued.
fn logical_lines(script: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = String::new();
    for line in py::splitlines(script) {
        pending.push_str(line);
        let code = without_comment(&pending);
        if code.len() == pending.len() && pending.ends_with('\\') {
            pending.pop();
            pending.push(' ');
            continue;
        }
        found.push(code.to_owned());
        pending.clear();
    }
    if !pending.is_empty() {
        found.push(pending);
    }
    found
}

fn is_print(command: &str) -> bool {
    // `then echo`, `do echo`, `{ echo`: the keyword before a command is not the command
    let word = command.split_whitespace().find(|word| {
        !matches!(
            *word,
            "if" | "then" | "elif" | "else" | "while" | "until" | "do" | "{" | "!"
        )
    });
    matches!(word, Some("echo" | "printf"))
}

/// The commands of the scripts: continuations joined, comments removed, `echo`/`printf` skipped.
fn cleaned_commands(runs: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    for line in runs.iter().flat_map(|script| logical_lines(script)) {
        // what `echo` and `printf` print runs nothing, operators inside its quotes included
        for command in commands(&line, true).into_iter().filter(|c| !is_print(c)) {
            // split again inside quotes: `bash -c "a && b"` runs both
            found.extend(
                commands(command, false)
                    .into_iter()
                    .filter(|c| !is_print(c))
                    .map(str::to_owned),
            );
        }
    }
    found
}

/// The package names installed by apt or apt-get in the scripts (variables and flags are skipped).
#[must_use]
pub fn apt_packages(runs: &[String]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for command in cleaned_commands(runs) {
        add_installed(&command, &mut found);
    }
    found
}

/// Whether a command runs `playwright install`; a continued line or a double space leaves more than one space.
fn installs_browser(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    words.join(" ").contains("playwright install")
}

/// How the workflows' scripts differ from the `ci` needs.
#[must_use]
pub fn ci_problems(runs: &[String], needs: &[Need]) -> Vec<String> {
    let ci: Vec<&Need> = needs
        .iter()
        .filter(|n| {
            n.contexts.iter().any(|c| c == "ci")
                && (n.oses.is_empty() || n.oses.iter().any(|o| o == "linux"))
        })
        .collect();
    let declared: BTreeSet<String> = ci
        .iter()
        .filter(|n| n.kind == "package")
        .flat_map(|n| n.apt.iter().cloned())
        .collect();
    let cleaned = cleaned_commands(runs);
    let mut used = BTreeSet::new();
    for command in &cleaned {
        add_installed(command, &mut used);
    }
    let mut problems: Vec<String> = used
        .difference(&declared)
        .map(|p| {
            format!("workflow installs {p} with apt but needs.yaml does not declare it for ci")
        })
        .collect();
    problems.extend(
        declared
            .difference(&used)
            .map(|p| format!("needs.yaml declares apt {p} for ci but no workflow installs it")),
    );
    let wants_xvfb = ci
        .iter()
        .any(|n| n.kind == "hardware" && n.name == "display" && n.virtual_ok);
    let uses_xvfb = cleaned.iter().any(|c| c.contains("xvfb-run"));
    if wants_xvfb != uses_xvfb {
        problems.push(
            if wants_xvfb {
                "xvfb-run: declared (display with virtual_ok) but no workflow uses it"
            } else {
                "xvfb-run: used but no ci display need has virtual_ok"
            }
            .to_owned(),
        );
    }
    let wants_browser = ci.iter().any(|n| installs_browser(&n.fetched_by));
    let runs_browser = cleaned.iter().any(|c| installs_browser(c));
    if wants_browser != runs_browser {
        problems.push(
            if wants_browser {
                "playwright install: declared (fetched_by) but no workflow runs it"
            } else {
                "playwright install: run in a workflow but no ci need names it in fetched_by"
            }
            .to_owned(),
        );
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apt_package_parsing() {
        let runs = [
            "sudo apt-get install -y libfoo-dev libbar-dev && echo done".to_owned(),
            "apt install --no-install-recommends $PKGS x1".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["libbar-dev", "libfoo-dev", "x1"]);
    }

    #[test]
    fn a_comment_installs_nothing_and_a_command_ends_at_its_operator() {
        let runs = [
            "  # sudo apt-get install -y libcomment-dev".to_owned(),
            "apt-get install -y liba-dev; echo done".to_owned(),
            "apt-get install -y libb-dev|| exit 1".to_owned(),
            "apt-get install -y libc-dev&& make".to_owned(),
            "apt-get install -y libd-dev 2>/dev/null".to_owned(),
            "apt-get install -y libe-dev>log".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(
            found,
            ["liba-dev", "libb-dev", "libc-dev", "libd-dev", "libe-dev"]
        );
    }

    #[test]
    fn a_hash_in_quotes_or_in_a_word_starts_no_comment() {
        let runs = [
            "echo \"PR #5\" && sudo apt-get install -y liba-dev".to_owned(),
            "echo 'a # b'; echo c\\ #d; apt-get install -y libb-dev".to_owned(),
            "apt-get install -y libc-dev\t# for bar".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["liba-dev", "libb-dev", "libc-dev"]);
    }

    #[test]
    fn quotes_are_not_part_of_a_package_and_echo_installs_nothing() {
        let runs = [
            "echo \"sudo apt-get install fake\"".to_owned(),
            "printf 'apt install other\\n'".to_owned(),
            "bash -c \"apt-get install -y libfoo-dev\"".to_owned(),
            "apt-get install -y 'libbar-dev'".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["libbar-dev", "libfoo-dev"]);
    }

    #[test]
    fn a_package_after_a_redirection_is_found() {
        let runs = [
            "apt-get install -y -qq >/dev/null liba-dev".to_owned(),
            "apt-get install -y -qq 2> errors.log libb-dev".to_owned(),
            "apt-get install -y -qq 2>&1 libc-dev".to_owned(),
            "apt-get install -y -qq &>/dev/null libd-dev".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["liba-dev", "libb-dev", "libc-dev", "libd-dev"]);
    }

    #[test]
    fn every_install_of_a_line_is_read() {
        let runs = ["apt-get install -y a; apt-get install -y b".to_owned()];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["a", "b"]);
    }

    #[test]
    fn the_value_of_an_apt_option_is_not_a_package() {
        let runs = [
            "apt-get install -y -t bookworm-backports liba-dev".to_owned(),
            "apt-get install -y -o Dpkg::Options::=--force-confnew libb-dev".to_owned(),
            "apt-get install -c apt.conf --target-release stable libc-dev".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["liba-dev", "libb-dev", "libc-dev"]);
    }

    #[test]
    fn a_separator_in_a_quoted_echo_starts_no_command() {
        let runs = [
            "echo \"note; apt-get install -y libfake-dev\"".to_owned(),
            "printf 'a && apt-get install libother\\n' && apt-get install -y liba-dev".to_owned(),
            "bash -c \"apt-get install -y libb-dev && make all\"".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["liba-dev", "libb-dev"]);
    }

    #[test]
    fn a_comment_ending_in_a_backslash_continues_nothing() {
        let runs = [
            "# install deps \\\nsudo apt-get install -y liba-dev".to_owned(),
            "apt-get update # then \\\napt-get install -y libb-dev".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["liba-dev", "libb-dev"]);
    }

    #[test]
    fn an_option_with_a_value_may_stand_before_install() {
        let runs = [
            "sudo apt-get -o Acquire::Retries=3 install -y liba-dev".to_owned(),
            "apt-get -y -t bookworm-backports install libb-dev".to_owned(),
            "apt --config-file apt.conf install libc-dev".to_owned(),
        ];
        let found: Vec<String> = apt_packages(&runs).into_iter().collect();
        assert_eq!(found, ["liba-dev", "libb-dev", "libc-dev"]);
    }

    fn display_need() -> Need {
        Need {
            kind: "hardware".to_owned(),
            name: "display".to_owned(),
            contexts: vec!["ci".to_owned()],
            virtual_ok: true,
            ..Need::default()
        }
    }

    fn playwright_need() -> Need {
        Need {
            kind: "data".to_owned(),
            name: "browsers".to_owned(),
            contexts: vec!["ci".to_owned()],
            fetched_by: "pnpm exec playwright  install --with-deps".to_owned(),
            ..Need::default()
        }
    }

    #[test]
    fn commented_or_echoed_xvfb_is_not_counted_as_use() {
        let missing = "xvfb-run: declared (display with virtual_ok) but no workflow uses it";
        let commented = ["# xvfb-run just test".to_owned()];
        let echoed = [
            "echo \"xvfb-run just test\"".to_owned(),
            "printf 'xvfb-run\\n'".to_owned(),
            "just test # xvfb-run not needed".to_owned(),
        ];
        assert_eq!(ci_problems(&commented, &[display_need()]), [missing]);
        assert_eq!(ci_problems(&commented, &[]), Vec::<String>::new());
        assert_eq!(ci_problems(&echoed, &[display_need()]), [missing]);
        assert_eq!(ci_problems(&echoed, &[]), Vec::<String>::new());
    }

    #[test]
    fn commented_or_echoed_playwright_install_is_not_counted() {
        let missing = "playwright install: declared (fetched_by) but no workflow runs it";
        let echoed = ["echo \"playwright install\"".to_owned()];
        let commented = [
            "# playwright install".to_owned(),
            "printf 'playwright install\\n'".to_owned(),
            "just test # playwright install happens elsewhere".to_owned(),
        ];
        assert_eq!(ci_problems(&echoed, &[playwright_need()]), [missing]);
        assert_eq!(ci_problems(&echoed, &[]), Vec::<String>::new());
        assert_eq!(ci_problems(&commented, &[playwright_need()]), [missing]);
        assert_eq!(ci_problems(&commented, &[]), Vec::<String>::new());
    }

    #[test]
    fn echo_after_a_shell_keyword_is_not_counted() {
        let runs = [
            "if true; then echo \"apt-get install -y libfake-dev\"; fi".to_owned(),
            "for a in 1; do echo \"xvfb-run just test\"; done".to_owned(),
            "if false; then :; else printf 'playwright install\\n'; fi".to_owned(),
            "{ echo \"apt-get install -y libbrace-dev\"; }".to_owned(),
        ];
        assert_eq!(ci_problems(&runs, &[]), Vec::<String>::new());
        let real = ["if true; then apt-get install -y liba-dev; fi".to_owned()];
        assert_eq!(apt_packages(&real), BTreeSet::from(["liba-dev".to_owned()]));
    }

    #[test]
    fn real_xvfb_and_playwright_install_commands_still_count() {
        let runs = [
            "xvfb-run just test".to_owned(),
            "echo prep && pnpm exec playwright install --with-deps".to_owned(),
        ];
        let continued = [
            "xvfb-run \\\n  just test".to_owned(),
            "pnpm exec playwright \\\n  install --with-deps".to_owned(),
        ];
        let needs = [display_need(), playwright_need()];
        assert_eq!(ci_problems(&runs, &needs), Vec::<String>::new());
        assert_eq!(ci_problems(&continued, &needs), Vec::<String>::new());
        assert_eq!(
            ci_problems(&runs, &[]),
            [
                "xvfb-run: used but no ci display need has virtual_ok",
                "playwright install: run in a workflow but no ci need names it in fetched_by",
            ]
        );
    }
}
