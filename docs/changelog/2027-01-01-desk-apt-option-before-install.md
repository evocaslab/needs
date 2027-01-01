# fix/desk-apt-option-before-install

Closes `B-270101-desk-apt-option-before-install`.

## What changed

`needs ci` now sees an apt install when an option with its value as a separate word (`-o`, `-t`, `-c` and their long
forms) stands before `install`.

## Tests

`an_option_with_a_value_may_stand_before_install` in `crates/needs-core/src/ci.rs`, seen to fail in CI before the fix
(PR #128).
