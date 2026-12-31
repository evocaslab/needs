# chore/linux-macos-build: macOS wheels are built on Linux (R-2612280904-e0e4)

## What changed

`release.yml` builds the two macOS wheels on `ubuntu-latest` with `maturin build --zig` (maturin and Zig pinned by hash
in `.github/zigbuild/requirements.txt`). Targets, wheel platform tags and artifact names stay. The macOS tests before a
release still run on macOS (`nightly-macos.yml`).

## Tests

Both wheels built on Linux x86_64 with the workflow's command. The trial of 2026-12-20 (zig 0.14.1 and 0.15.2 crashed
linking `aws-lc-sys`) does not repeat with zig 0.16.0.

## Skipped

The wheels were not started on a Mac, and the workflow runs only on a tag, so it has not run on a hosted runner yet.
