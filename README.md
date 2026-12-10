# needs

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/evocaslab/needs/main/brand/generated/lockup-dark.svg">
  <img alt="needs: what a repo needs, written down and checked" src="https://raw.githubusercontent.com/evocaslab/needs/main/brand/logo-full.svg" width="300">
</picture>

`needs` reads a repo's `needs.yaml` (what it needs to run, develop, test, build in CI and release) and checks this
machine against it, lints the file, renders the README table and the setup-check block, and compares the CI
workflows with the `ci` needs. It is the Rust port of HQ's `scripts/repos/needs.py` 1.1.0, with the same commands,
output and exit codes.

Package `evocaslab-needs` (the binary is `needs`), library `evocaslab-needs-core`.

## Install

Published from 0.1.2 on to crates.io and PyPI (a `v*` tag releases: [docs/RELEASING.md](https://github.com/evocaslab/needs/blob/main/docs/RELEASING.md)); to build
from source use `just dev-build`.

```bash
cargo install --locked evocaslab-needs   # from crates.io
pipx install evocaslab-needs             # from PyPI, a per-platform wheel holding the binary
uvx --from evocaslab-needs needs check --context develop   # run once without installing
```

The package name is `evocaslab-needs`, the command is `needs` (hence `--from` for `uvx`). Each release also lists the
wheels, the sdist and `SHA256SUMS` on its GitHub release page; verify a download with
`gh attestation verify <file> --repo evocaslab/needs`.

## Run

```bash
just setup-all                                  # tools and hooks (needs rustup; cargo-nextest and cargo-deny via `cargo install --locked`)
just dev-run check --context develop            # this machine against the develop needs of the current folder
just dev-run lint --root ~/dev/some-repo        # validate a needs.yaml
just dev-run render --check                     # exit 1 when the README table or setup-check block is stale
just dev-run ci                                 # do the workflows install what the ci needs say?
just dev-build                                  # release build: target/release/needs
```

| Command | Exit codes |
| --- | --- |
| `check --context <run\|develop\|test\|ci\|release> [--part P] [--network] [--json]` | 0 ok, 1 a required need is missing, 2 needs.yaml does not lint |
| `lint` | 0 ok, 1 problems |
| `render [--check] [--setup-check FILE]` | 0 ok, 1 stale (with `--check`), 2 needs.yaml does not lint |
| `ci` | 0 match or no workflow, 1 differences, 2 needs.yaml does not lint |

Every command takes `--root` (default: the current folder).

## Use with AI agents

A coding agent can read what a repo needs and check the machine with `needs check --context develop --json`; the
exit codes are in the table above; `needs agent-help` prints them with the JSON shape on one page. The skill
[`skills/needs/SKILL.md`](https://github.com/evocaslab/needs/blob/main/skills/needs/SKILL.md) tells an agent how to use the commands (it needs `needs` 0.1.2 or
newer on `PATH`):

```bash
npx skills add evocaslab/needs
```

Agents read `AGENTS.md` for the rules of this repo.

## Develop

```bash
just q-fast          # edit loop: fmt, clippy, ruff, ty on changed files
just q-check         # full gate: fmt, clippy -D warnings, doc, nextest + doc tests, cargo-deny, script checks
just q-clippy        # clippy only; q-test runs the tests, q-deny the supply-chain check (network)
just q-golden-live   # byte parity with HQ's needs.py on HQ and every clone under its repos/ (local only)
just q-golden-bless  # rewrite the .out files of the synthetic cases in tests/golden with HQ's needs.py
just release-check   # on a clean main: the tag equals the `version` in Cargo.toml
just release-versions [vX.Y.Z]  # Cargo.toml, the needs_core pin, Cargo.lock and the wheel metadata agree (and the tag)
just release-dry-run [vX.Y.Z]   # cargo publish --dry-run for both crates, wheel and sdist build; publishes nothing
```

Tests: `crates/needs/tests/ported.rs` holds every case of HQ's `test_needs.py`; `crates/needs/tests/golden.rs`
compares the binary with needs.py's output stored in `tests/golden/`. Those cases are synthetic (`sample-*`, never
copies of real repos); the module docs of `golden.rs` list what each covers, and its `provenance` test fails on any
other folder or on a file without the "Synthetic fixture" line. CI (`.github/workflows/ci.yml`) runs fmt, clippy and
the tests on Linux, macOS and Windows, and cargo-deny. A daily `nightly` workflow runs the full gate (`just q-check`)
and `just q-secrets` on `main`.

Known differences from needs.py: the text after `invalid YAML:` comes from another parser; a file that
is not UTF-8 is reported instead of a traceback; `--version` prints `needs <version>`; usage errors are clap's; version
digits are ASCII only; `*.toml` pins are read as TOML 1.1; commands that `check` runs get an empty stdin.

## Needs

Generated from `needs.yaml` (`scripts/needs.py render`).

<!-- needs:begin (generated by scripts/needs.py render; do not edit) -->
| Need | Contexts | Level | Why |
| --- | --- | --- | --- |
| `git` (tool) | develop, release | required | version control and worktrees |
| `uv` (tool) | develop, test, ci | required | runs the Python tools, helper scripts and the hooks |
| `python` (tool) | develop, test | required | the interpreter uv installs for the packages and scripts |
| `just` (tool) | develop, test, release | required | every command is a recipe |
| `prek` (tool) | develop | required | runs the gate hooks (.pre-commit-config.yaml) |
| `gh` (tool) | develop, release | required | pull requests, issues and the template clones |
| `node` (tool) | develop | optional | the markdownlint hook runs on Node |
| `tmux` (tool) | develop | optional | hosts the Claude Code sessions (just cc-1) |
| `claude` (tool) | develop | optional | Claude Code is the agent that works in this repo |
| `cargo` (tool) | develop, test, ci, release | required | builds and checks the Rust workspace |
| `cargo-nextest` (tool) | develop, test, ci | required | runs the Rust tests (just q-test) |
| `cargo-deny` (tool) | develop, ci, release | required | advisories, licenses, bans and sources of the Rust dependencies (just q-deny) |
| `pypi.org,files.pythonhosted.org,github.com,index.crates.io,static.crates.io` (network) | develop, test, release | required | uv sync, cargo fetch, the hook repos and the cargo-deny advisory database are fetched on first use |
<!-- needs:end -->

New code goes into the crates above; IO stays out of `needs-core`. Lints are in the root `Cargo.toml`.

## License

`MIT OR Apache-2.0`, at your option: [LICENSE](https://github.com/evocaslab/needs/blob/main/LICENSE),
[LICENSE-MIT](https://github.com/evocaslab/needs/blob/main/LICENSE-MIT),
[LICENSE-APACHE](https://github.com/evocaslab/needs/blob/main/LICENSE-APACHE).
The name and the logo are not licensed.
