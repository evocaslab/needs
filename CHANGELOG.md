# Changelog

All notable changes. Versions follow semver. Per-branch notes are in [docs/changelog/](docs/changelog/).

## Unreleased

- Changed (stricter): an unquoted `min` such as `3.20` no longer lints: YAML reads it as the number 3.2, so `check`
  passed versions below the minimum. Write `min: "3.20"`.
- Added: `check`, `lint` and `ci` take `--format check-result` and print `check-result/1` records; a run that cannot
  check prints one `error` record and exits 2.
- Fixed: a Python that `uv` has for the pin counts when no `python` is on `PATH`, and a `needs.yaml` that is not UTF-8
  is no longer reported as not found.
- Changed: the macOS wheels are cross-built on Linux with Zig; the release builds nothing on a macOS runner.
- Changed (stricter): only `lts`, `lts/*`, `stable`, `beta` and the like, alone or with a target, are channels;
  `lts/jod` is now `unknown` and `beta-cli@3.0.0` is compared as a version. A pin with an operator that is not known
  (`<>2`, `!1.0`) is `unknown`.
- Changed: a package need asks `apt` or `dnf` before Homebrew on Linux, and only Homebrew on macOS.
- Fixed: `needs ci` reads no quote as part of a package name, and nothing from what `echo` or `printf` print.
- Fixed: in `7z 23.01` or `2to3 3.12.0` the number that heads the name is no longer read as the version.
- Fixed: a line that starts with inline code no longer hides the README's link to the needs page, and a fence closes
  only at its own mark.
- Fixed: number keys in YAML are equal only when exactly equal, as in Python.
- Changed (stricter): `needs check` asks every host of a `check: url` need, not only the first.
- Changed (stricter): an apt package is installed only when `dpkg -s` ends its status with `installed`: one that was
  removed and left its configuration is `MISS`, and so is one in `triggers-pending` or `triggers-awaited`.
- Changed (stricter): a `min` that holds no version is `unknown` in `check` and fails `self-check`; `2.0` now meets
  `min: 2.0.0`.
- Changed (stricter): the relative `path` of a `check: file` need is looked for under the repository root only.
- Changed (stricter): `needs render --check --setup-check FILE` checks that file, and reports it when it is not there.
- Changed (stricter): `needs ci` also reads a second `apt-get install` after `;` on one line, so it can report more
  undeclared packages. Comments, redirections and operators stuck to a name are no longer read as packages.
- Changed (stricter): CI's required `gate` also needs the README top block check.
- Fixed: a whole number that ends a word (the `4` of `m4`, the `256` of `sha256sum`) or stands on a copyright line is
  no longer read as a version. A dotted number is read wherever it stands.
- Fixed: a pinned pre-release or commit of `rustfmt` or `clippy` is looked for in the compiler's answer.
- Fixed: a probed command whose child keeps the output open no longer hangs `needs check`; it reads `unknown`.

- Changed (stricter): a pin of a pre-release or variant (`3.15.0rc1`, `3.14t`, `1.91.0-beta.2`) is met only when the tool's answer says
  it, or for Python when `uv` has it; otherwise the result is `unknown`.
- Changed (stricter): a dated channel (`nightly-2026-01-01`) is no longer met by any installed version: the result is `unknown`. Pin a
  channel without a date, or a version number.
- Changed (stricter): `check --part` with no need to check in the asked context exits 1 and says so. Ask only for a context the part has
  needs in.

- Changed (stricter): `needs check` reports `unknown`, and exits 1 for a required need, when a tool's version cannot
  be read. Fix the tool, or set `check: none` for a need whose version cannot be asked.
- Changed (stricter): a tool with `pinned_by` must have a version that fits the pin, else `MISS`. Install the pinned
  version or correct the pin; a pin file that holds no version reads `unknown`, so point `pinned_by` at one that does.
- Added: `pinned_by: script.sh#NAME` reads the assignment `NAME=value`; a name that is not assigned is a lint problem.
- Changed (stricter): `needs check --part` with a part that no need has exits 2.
- Changed (stricter): `needs ci` reports `unknown` and exits 1 when a workflow file is not valid YAML. A reader of
  `ci --json` has to treat the state `unknown` as a failure.
- Fixed: `needs ci` no longer counts a commented-out or echoed `xvfb-run` or `playwright install` as use.

## 0.3.0 - 2026-12-22

- Fixed: `needs check` runs its probes with `RUSTUP_AUTO_INSTALL=0`, so a check never starts a toolchain install.
- Fixed: the stale-table message says to run `needs render`.
- Added: `--json` for `needs lint` and `needs ci`, and a check of the version of `needs` itself.
- Added: the repository ships the `needs-lint` and `needs-render` prek hooks.
- Changed: `needs render` joins the lists in the Need cell (hosts, packages, names) with ", ", so a long list wraps
  instead of needing a horizontal scrollbar. Re-run `needs render` to refresh a repo's table.

## 0.2.0 - 2026-12-14

- Changed: `needs render` writes the table to `docs/needs.md`, with an icon and a word for each kind and level, and
  links it from the README. A README that holds the `needs:begin` block keeps its table there.
- Changed: `needs render --check` also fails when the README lost the link to `docs/needs.md`.

## 0.1.2 - 2026-12-10

First release of all packages: crates `evocaslab-needs-core` and `evocaslab-needs`, PyPI package `evocaslab-needs`.

- Fixed: the release publishes both crates in one `cargo publish` call, so the publish-age cooldown no longer refuses
  the sibling published a moment before.

## 0.1.1 - 2026-12-10

Only the crate `evocaslab-needs-core` was published: `evocaslab-needs`, the PyPI package and the GitHub release failed
or were skipped on the publish-age cooldown.

- Fixed: the linux-aarch64 wheel builds (`ring` needs `__ARM_ARCH`, which the manylinux2014 cross compiler lacks).

## 0.1.0 - 2026-12-10

Tagged, but nothing was published (no crate, PyPI package or GitHub release): the linux-aarch64 wheel build failed.
Its content ships in 0.1.2.

- Rust port of the needs tool with byte parity to the reference output.
- `needs agent-help`, `skills/needs/SKILL.md`, a brand kit, user stories and a dual MIT OR Apache-2.0 license, ready
  for the public switch.
