# claude/macos-nightly

For `B-261228-needs-macos-tests-nightly`.

## What changed

- The macOS tests (fmt, clippy, `cargo test`) no longer run on pull requests or `main`: GitHub often gives no macOS
  runner. They run in `nightly-macos.yml` daily, on dispatch and before a release, with the same steps (the `macos`
  input of `ci.yml`). A verdict job says "NOT RUN" when no runner came.
- `release.yml` attests and publishes only after the macOS tests pass. Its macOS wheel builds are unchanged.
- `autofix.yml` no longer reports a `test (macos-latest)` status.
