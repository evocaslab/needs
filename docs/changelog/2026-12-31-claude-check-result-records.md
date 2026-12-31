# claude/check-result-records

## What changed

`needs check`, `lint` and `ci` take `--format check-result` and print `check-result/1` records on stdout:
`needs-check` (one per need, its part the need), `needs-lint` and `needs-ci`. The exit code is that of the text run; a
run that cannot check prints one `error` record and exits 2. Text and `--json` output are unchanged.

## Tests

`crates/needs/tests/check_result.rs` and the unit test in `crates/needs-core/src/record.rs`.

## Skipped

`render --check` and `self-check` keep text only. Part of HQ item `B-261224-checker-rules-and-fixes-one-shape`
(gap R).
