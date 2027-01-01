# fix/desk-bugs-ci-apt-parsing

Closes `B-270101-desk-bugs-ci-apt-parsing`.

## What changed

`needs ci` reads apt installs in workflow scripts more accurately:

- the value of `-o`, `-t`, `-c` (and their long forms) is no longer counted as a package;
- `echo` or `printf` text with a quoted `;`, `|` or `&` no longer counts as a command;
- a comment ending in `\` no longer swallows the next line.

## Tests

Three tests in `crates/needs-core/src/ci.rs`, seen to fail in CI before the fix (PR #125).
