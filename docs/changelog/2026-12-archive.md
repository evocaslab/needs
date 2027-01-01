# 2026-12

One section per landed branch, oldest first.

## Release pipeline (branch claude/needs-release-pipeline)

Entry: `2026-12-03-release-pipeline`.

Backlog item B-261203-needs-one-implementation-and-release (HQ), request R-2612031226-9d11.

- `crates/needs/pyproject.toml`: the PyPI package `evocaslab-needs`, a maturin `bindings = "bin"` wheel of the `needs`
  binary, version from `Cargo.toml`. The root `pyproject.toml` stays dev tooling.
- `.github/workflows/release.yml`: a `v*` tag runs the gate, builds wheels (Linux manylinux and musl x86_64 and
  aarch64, macOS x86_64 and arm64, Windows) and the sdist, writes `SHA256SUMS` and build-provenance attestations,
  publishes to crates.io and PyPI by trusted publishing and creates the GitHub release. Reruns are idempotent.
- `just release-versions` and `just release-dry-run` (`scripts/release/versions.sh`, `dry-run.sh`).
- README install section (available after v0.1.0); `docs/RELEASING.md` lists the one-time maintainer steps.
- Nothing was published or tagged.

## Pre-public checks and branding (branch feat/public-ready)

Entry: `2026-12-04-public-ready`.

Backlog item B-261204-needs-go-public-checks-and-branding (HQ), request R-2612041409-7922.

- Brand kit (`brand/`, `docs/brand.md`) and a logo in the README.
- `LICENSE`, `LICENSE-MIT`, `LICENSE-APACHE` (MIT OR Apache-2.0) and a README license section.
- Workflows run on GitHub-hosted runners only (the `RUNNER` variable is gone).
- `docs/user-stories.md`, `skills/needs/SKILL.md`, a README "Use with AI agents" section, `dossier.yaml`.
- Three template backlog items moved to HQ's backlog.
- Nothing was made public; that is the maintainer's step.

## Dossier and bulwark scan clean (branch fix/dossier-checks)

Entry: `2026-12-05-dossier-and-bulwark-clean`.

Closes the unknowns of B-261204-needs-go-public-checks-and-branding.

- `dossier check`: all 8 checks ok (decision record `D-261205-one-rust-implementation`, user stories as keyed yaml
  blocks with tests, root `CHANGELOG.md`, crate boundary script `scripts/quality/check-boundaries.sh`).
- `ommascan scan static --preset public`: 0 findings. `tests/golden` is excluded in `ommascan.toml` (byte-parity
  fixtures); two inline `ommascan:ignore` comments carry a reason each (install hint text; a tool name
  from the user's own `needs.yaml`, run without a shell). `just q-bulwark` runs the scan.

## Development flow model (branch claude/dev-flow-rollout)

Entry: `2026-12-06-dev-flow-rollout`.

- `docs/architecture/dev-flow/`: the path from commit to a release as an Atlas model; T4 (nightly) is marked absent.
- `AGENTS.md`: names the repo kind, links the HQ dev-flow practice, opts into the `dev-flow` conformance check.
- Follow-up: B-261207-needs-release-tag-recipe.
- Skipped: `atlas check` (the command is not installed).

## Synthetic golden cases (branch chore/synthetic-golden)

Entry: `2026-12-07-synthetic-golden-cases`.

Request R-2612070947-852a.

- `tests/golden` now holds 11 synthetic `sample-*` cases in place of the earlier fixtures; their `.out` files are
  written by needs.py 1.1.0 and the binary matches all 33 byte for byte. The cases add the failure outputs (lint,
  ci mismatches, stale and missing blocks, exit 2) and hardware needs.
- `scripts/golden/fixtures.py` only rewrites the `.out` files of those cases; it cannot copy a repository.
- A `provenance` test fails on an unlisted golden folder or an input file without the "Synthetic fixture" line.
- Docs and comments no longer refer to other projects' files; a wrong project name in the artwork notice is fixed.

## CI on Windows, brand values, first release (branch fix/ci-newline-and-brand)

Entry: `2026-12-10-ci-brand-release`.

Requests R-2612101552-7ebf and R-2612101557-8e11.

- `.gitattributes` keeps LF in every checkout, so `cargo fmt --check` passes on Windows.
- The brand book states four values; `brand/logo-mark-animated.svg` draws the mark in once.
- Public profile: the superseded CI draft is gone, scanner directives use the `omma:ignore` name, the repo scripts run
  git with `core.fsmonitor=false`.
- `docs/RELEASING.md`: no approval step; version 0.1.0 is dated in `CHANGELOG.md`.

## Publish both crates in one call (branch fix/publish-cooldown-0.1.2)

Entry: `2026-12-10-publish-cooldown`.

Request R-2612101557-8e11.

- The v0.1.1 run published `evocaslab-needs-core` only: the second `cargo publish` call could not use it, because
  `.cargo/config.toml` holds back versions younger than 7 days.
- `release.yml` publishes both crates in one `cargo publish -p ... -p ...` call; the cooldown stays as it was.
- `verify` and `just release-dry-run` dry-run both crates the same way.
- Version 0.1.2; the earlier tags stay where they are.

## Absolute links in the README (branch fix/readme-absolute-urls)

Entry: `2026-12-10-readme-urls`.

Request R-2612101557-8e11.

- crates.io and PyPI show the root README, where relative image and link targets are dead: they are absolute public
  GitHub URLs now.
- The link into a private repository is gone.
- `README.md` and `AGENTS.md` say that the release dry run covers both crates.
- The published packages carry the old README until the next release.

## Release 0.1.1 (branch fix/aarch64-wheel-0.1.1)

Entry: `2026-12-10-release-0-1-1`.

Request R-2612101557-8e11.

- The v0.1.0 release run published nothing: the linux-aarch64 wheel failed to compile `ring`.
- `release.yml` sets `CFLAGS_aarch64_unknown_linux_gnu=-D__ARM_ARCH=8`, which keeps the wheel on manylinux2014.
- Version 0.1.1; the 0.1.0 tag stays where it is.

## Marker without the script path

Entry: `2026-12-11-marker-without-script-path`.

- Changed: `needs render` marks a new README or setup-check block `generated by needs render`, not
  `scripts/needs.py render`. A block with the old marker is still read and kept as it is.

## Registry copy of the README (branch claude/registry-readme)

Entry: `2026-12-13-registry-readme`.

- Both crates and the PyPI package use the generated `README.registry.md`, whose links name the release tag. The README
  has relative links again. The published pages change with the next release.
- A `dossier` commit hook (v0.2.0, `registry` check only) fails on a stale copy or a relative link in a published readme.
- The release workflow's `verify` job runs `dossier registry --live` before anything is published.

## README masthead from dossier.yaml (branch claude/dossier-masthead)

Entry: `2026-12-14-dossier-masthead`.

- The top of the README (logo for light and dark themes, tagline, badges, links) is generated by `dossier masthead` from
  `dossier.yaml`; the `masthead` CI job fails when the two differ. HQ B-261203-dossier-masthead-improvements.

## The needs table gets its own page (branch feat/needs-doc-file)

Entry: `2026-12-14-needs-page`.

Request R-2612141453-8f25.

- `needs render` writes `docs/needs.md` (icons with words) and links it from the README; `render --check` also
  fails on a missing link. A README that holds the block keeps its table there.
- This repo's own table moved to `docs/needs.md`.
- Version 0.2.0.

## The stale message names the command

Entry: `2026-12-14-render-message-name`.

- Changed: the message about a stale block says `run needs render`; it named `scripts/needs.py render`, a script
  the repos no longer have.

## A check installs no Rust toolchain

Entry: `2026-12-16-probe-no-toolchain-install`.

- Fixed: `needs check` runs its probes with `RUSTUP_AUTO_INSTALL=0`. In a repo with a `rust-toolchain.toml`, the
  `rustup --version` probe could start a toolchain install, and killing it at the timeout broke the toolchain.

- Added: `.pre-commit-hooks.yaml` ships the `needs-lint` and `needs-render` hooks (prek), built from the `rev` a repo names.

Entry: `2026-12-19-shipped-hooks`.

## claude/licence-b-tools-2

Entry: `2026-12-21-licence-b-tools`.

- Changed: `REUSE.toml` marks the test fixtures and the agent skill as code (`MIT OR Apache-2.0`), as the skill's
  front matter already says, and gives the Inter fonts their upstream copyright line.

## needs table: long lists wrap (`claude/fill-261216-needs-table-wrap`)

Entry: `2026-12-21-needs-table-wrap`.

Closes `B-261216-needs-table-long-lists-wrap`.

- `Need::display_label()` joins packages, hosts and names with ", " and is used only in the two table cells of
  `needs render`; `label()` (check output, error names, JSON) is unchanged. A code span with spaces wraps in the
  GitHub and web renderers, so a five-host network row no longer needs a horizontal scrollbar.
- Generated output changes: the `sample-rust-cli` golden README and this repo's `docs/needs.md` and README table are
  re-rendered. No Python parity script exists in HQ any more (only `needs.template.yaml`), so none changed.
- Tests: unit test `display_label_spaces_lists_and_label_does_not`; golden fixtures byte-equal.

## Public-ready: licensing and front door (branch claude/b-261128-public-ready)

Entry: `2026-12-21-public-ready-licensing`.

- Added `TRADEMARKS.md`, `REUSE.toml` with `LICENSES/`, and `CONTRIBUTING.md` with the DCO sign-off line.
  Documentation is declared CC BY 4.0; code stays `MIT OR Apache-2.0`.
- Added `WHY.md`; the README got a maturity line, a Quick start, "How this is built" and security links.
- `ported.rs`: the check for generated blocks must report problems before any block exists, as `test_needs.py` did.

## Release 0.3.0 (branch claude/release-0.3.0)

Entry: `2026-12-22-release-0.3.0`.

Version bump and dated changelog entry, so the no-install probe fix reaches installed copies.
The `v0.3.0` tag is the maintainer's step (docs/RELEASING.md).

## claude/dossier-check-needs

Entry: `2026-12-23-dossier-check-needs`.

Closes HQ's `B-261223-dossier-check-needs` and the dependency bump of pull request #54.

### What changed

- The brand record, the brand book and the user stories are reachable from the README in two links
  (`dossier check reachable`).
- The dossier pre-commit hook moves to v0.4.0, the version CI already runs.

## claude/fill-261223-drop-copied-scripts-needs

Entry: `2026-12-23-drop-copied-scripts`.

Closes HQ's `B-261223-drop-copied-scripts-needs`.

### What changed

- Deleted the copied HQ scripts nothing here needs: the session launcher and Remote Control autostart
  (`scripts/claude/`), and the backlog, chores, questions and manual-action scripts (`scripts/docs/`), with their
  tests, the `backlog` hook, `docs/backlog/` and the `pydantic` dev dependency.
- The core `docs-*` and `cc-*` recipe names stay as `n/a` stubs. Questions and manual actions are GitHub issues made
  with `gh`; tasks live in HQ's backlog.
- `tmux` is no longer a need, and `just setup-check` no longer reports user services.

## claude/dossier-0.6.0-all-pins

Entry: `2026-12-24-dossier-0-6-0`.

Closes HQ's `B-261224-pr-red-evocaslab-needs-54` and replaces pull request #54.

### What changed

- dossier v0.6.0 in all three places that pin it: the commit hook, the CI README-header check and the release workflow's
  `registry --live` step (which was still on v0.3.0).

## claude/fill-261224-pr-verdict-evocaslab-needs-41

Entry: `2026-12-24-fill-261224-pr-verdict-evocaslab-needs-41`.

Lands Dependabot PR #41 (dev dependencies): pytest-xdist 3.8.0 to 3.9.0, ruff 0.17.6 to 0.17.7.

Checked before merging: the project runs Python 3.14 and pluggy 1.7.0 (xdist needs pluggy 1.2 or newer),
`ruff check` and `ruff format --check` are clean with 0.17.7, and its release notes list no change that needs code.

Backlog: `B-261224-pr-verdict-evocaslab-needs-41`.

## claude/fill-261224-rebase-needs-claude-licence-b-tools

Entry: `2026-12-24-monthly-chores`.

### What changed

- The `deps-audit` chore runs `uv audit --locked`; the old `uvx osv-scanner` command could not resolve a package.
- Rust toolchain 1.100.1 and a `cargo update` of the locked dependencies.

### Chores run

- `deps-audit`: no known vulnerabilities in 31 packages.
- `cargo-deny`: advisories, bans, licences and sources ok.

## claude/review-bugs-1

Entry: `2026-12-25-review-bugs`.

Wrong answers of `check`, `render --check`, `ci` and `self-check`, each with a failing test first. The user-visible
changes are listed in [CHANGELOG.md](../../CHANGELOG.md) under Unreleased.

## claude/small-wrong-results

Entry: `2026-12-25-small-wrong-results`.

### What changed

Pin channels and unknown operators, the order of package managers, quotes and `echo` in the workflow scan, a version
after a name that starts with a digit, fences around the README link, and exact number keys in YAML. The user-visible
lines are in [CHANGELOG.md](../../CHANGELOG.md).

### Tests

One test per fix, run by CI.

## chore/dossier-0.7.0

Entry: `2026-12-27-dossier-0-7-0`.

Closes `B-261227-adopt-dossier-0-7-0`.

### What changed

- dossier v0.7.0 in all three places that pin it: the commit hook, the CI README-header check and the release
  workflow's `registry --live` step.
- Nothing in this repo needed fixing for the stricter `check links` and the new `placeholders` check.

### Skipped

- The opt-in `readme:` blocks and `docs/features.yaml`: there is no local code here that they would replace.

## chore/dossier-0.8.1

Entry: `2026-12-28-dossier-0-8-1`.

Closes `B-261228-adopt-dossier-0-8-0` and `B-261228-adopt-dossier-0-8-1`.

### What changed

- dossier v0.8.1 (which includes 0.8.0) in all three places that pin it: the commit hook, the CI README-header check
  and the release workflow's `registry --live` step. The release step also gets its retry on 429 and 5xx answers.

### Skipped

- The license badge stays off the masthead: the dual-licence fix is in the opt-in `readme:` badge block only, the
  masthead badge still asks GitHub, which cannot name this licence.

## chore/dossier-0.8.2

Entry: `2026-12-28-dossier-0-8-2`.

Closes `B-261228-adopt-dossier-0-8-2`.

### What changed

- dossier v0.8.2 in all three places that pin it: the commit hook, the CI README-header check and the release
  workflow's `registry --live` step.
- Nothing else to adopt: the release changes the opt-in `readme:` blocks and the license badge link, and this repo uses
  neither.

## chore/adopt-dossier-0-9-0

Entry: `2026-12-28-dossier-0-9-0`.

Closes `B-261228-adopt-dossier-0-9-0`.

### What changed

- dossier v0.9.0 in all three places that pin it: the commit hook, the CI README-header check and the release
  workflow's `registry --live` step.
- dossier is now a Rust binary: the first run of the commit hook and the release step compile it, so they are slower.
- Nothing else to adopt: the release keeps the same commands and output, and this repo never imported the removed
  Python API.

## claude/macos-nightly

Entry: `2026-12-28-macos-nightly`.

For `B-261228-needs-macos-tests-nightly`.

### What changed

- The macOS tests (fmt, clippy, `cargo test`) no longer run on pull requests or `main`: GitHub often gives no macOS
  runner. They run in `nightly-macos.yml` daily, on dispatch and before a release, with the same steps (the `macos`
  input of `ci.yml`). A verdict job says "NOT RUN" when no runner came.
- `release.yml` attests and publishes only after the macOS tests pass. Its macOS wheel builds are unchanged.
- `autofix.yml` no longer reports a `test (macos-latest)` status.

## feat/docs-site: docs site and its Pages workflow

Entry: `2026-12-29-docs-site`.

### What changed

`docs/site/` holds the site served at <https://docs.evocaslab.com/needs/>: overview, install, commands, 404 page,
`llms.txt` and sitemap. `.github/workflows/pages.yml` (moved from the drafts folder) deploys it on a push to `main`
that changes it. The README links it.

### Skipped

Pages is not enabled yet: it is the maintainer's step, written at the top of the workflow.

## chore/linux-macos-build: macOS wheels are built on Linux (R-2612280904-e0e4)

Entry: `2026-12-29-linux-macos-build`.

### What changed

`release.yml` builds the two macOS wheels on `ubuntu-latest` with `maturin build --zig` (maturin and Zig pinned by hash
in `.github/zigbuild/requirements.txt`). Targets, wheel platform tags and artifact names stay. The macOS tests before a
release still run on macOS (`nightly-macos.yml`).

### Tests

Both wheels built on Linux x86_64 with the workflow's command. The trial of 2026-12-20 (zig 0.14.1 and 0.15.2 crashed
linking `aws-lc-sys`) does not repeat with zig 0.16.0.

### Skipped

The wheels were not started on a Mac, and the workflow runs only on a tag, so it has not run on a hosted runner yet.

## claude/check-result-records

Entry: `2026-12-31-claude-check-result-records`.

### What changed

`needs check`, `lint` and `ci` take `--format check-result` and print `check-result/1` records on stdout:
`needs-check` (one per need, its part the need), `needs-lint` and `needs-ci`. The exit code is that of the text run; a
run that cannot check prints one `error` record and exits 2. Text and `--json` output are unchanged.

### Tests

`crates/needs/tests/check_result.rs` and the unit test in `crates/needs-core/src/record.rs`.

### Skipped

`render --check` and `self-check` keep text only. Part of HQ item `B-261224-checker-rules-and-fixes-one-shape`
(gap R).

## chore/adopt-dossier-0-10-0

Entry: `2026-12-31-dossier-0-10-0`.

Closes `B-261230-adopt-dossier-0-10-0`.

### What changed

- dossier v0.10.0 in all three places that pin it: the commit hook, the CI README-header check and the release
  workflow's `registry --live` step.
- Nothing in this repo needed fixing for the strict `stories` YAML parsing (`dossier check stories`: 5 valid).

### Skipped

- `check stories --results`, `dossier index` and `dossier trace`: there is no local code here that they would replace.
