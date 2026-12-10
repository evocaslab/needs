# CI on Windows, brand values, first release (branch fix/ci-newline-and-brand)

Requests R-2612101552-7ebf and R-2612101557-8e11.

- `.gitattributes` keeps LF in every checkout, so `cargo fmt --check` passes on Windows.
- The brand book states four values; `brand/logo-mark-animated.svg` draws the mark in once.
- Public profile: the superseded CI draft is gone, scanner directives use the `omma:ignore` name, the repo scripts run
  git with `core.fsmonitor=false`.
- `docs/RELEASING.md`: no approval step; version 0.1.0 is dated in `CHANGELOG.md`.
