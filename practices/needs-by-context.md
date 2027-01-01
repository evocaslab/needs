---
id: P-thgyd
summary: "needs.yaml: what a repo needs to run, develop, test, build in CI and release (tools, display, GPU, services, network), checked and rendered by the released needs app"
binding: "Every repo has needs.yaml; a new tool, package, service, display, GPU, network, env or data need is added to it in the same commit that introduces it."
group: quality
tags: [tooling, ci, gate, docs]
paths: ["needs.yaml"]
applies-to: [all]
reviewed: 2026-12-14
status: stable
visibility: public
---

# Needs by context: `needs.yaml`

A repo states what it needs, **per context**, in one small file at its root: `needs.yaml`. Without it the needs are found
by failure: a GUI test that dies without a display, a gate that wants Chromium, a CI job missing one apt line. The
survey of 26 repositories (2026-11-08) found 14 that need something no README, setup recipe or workflow names (display and GL
in a desktop app, Chromium in two Vue repos, a Docker socket, Postgres, a GPU, a private git dependency's token).
Package-level dependencies (dev-dependencies, dependency groups, `devDependencies`) stay in their native files and never
go here (one place per fact).

## Binding rule

- Every repo has `needs.yaml` (a docs-only repo uses the five-line template below).
- A new tool, package, service, display, GPU, network, env or data need is added to it **in the same commit** that
  introduces it.
- The checker is the released `needs` app ([evocaslab/needs](https://github.com/evocaslab/needs), PyPI
  `evocaslab-needs`, the wheel holds the binary). A repo pins it in a hook (`language: python`,
  `additional_dependencies: ["evocaslab-needs==0.3.0"]`) and its setup installs the same version
  (`uv tool install evocaslab-needs==0.3.0`).
- The needs table and the setup-check tool list are **generated** from the file between markers (`needs render`);
  `render --check` is the freshness gate. Never edit between the markers.
- The table lives in its own page, `docs/needs.md`, and the README links it (needs 0.2.0 or newer). Every icon there
  has its word beside it. A repo pinned at 0.1.x, or with the block still in its README,
  keeps the table in the README until it moves.

## Contexts

| Context | Meaning |
| --- | --- |
| `run` | a user runs the released program |
| `develop` | edit, build and run the gate on a developer machine |
| `test` | what the tests themselves need (a display, a database, a browser) |
| `ci` | the hosted runner (usually `develop` + `test` minus the desktop) |
| `release` | build the artifacts for every target |

A need lists every context it belongs to. An optional `part` narrows it inside the contexts (`gui`, `screenshots`,
`db-tests`, `windows-exe`), so "the CLI and core tests need no display" is expressible without a sixth context.

## Schema (version 1)

```yaml
# needs.yaml: what this repo needs, by context. Convention: evocaslab/needs practices/needs-by-context.md (v1).
# contexts: run | develop | test | ci | release.  level: required | optional.  Never a secret value.
version: 1
needs:
  - kind: tool            # tool | package | hardware | service | network | env | data
    name: cargo           # tool/hardware/service/data: the command or item; optional for package/network/env
    pinned_by: rust-toolchain.toml   # tool only: the native file that holds the version (the checker reads it)
    contexts: [develop, test, ci, release]
    part: gui             # optional sub-scope
    level: required       # required | optional (optional needs a `fallback`)
    why: builds every crate           # one line, at most 110 characters, mandatory
    check: command        # what the checker runs, see below
    fix: install rustup   # optional hint the generated setup-check shows when the tool is missing
    os: [linux]           # optional: only on these OSes (linux, macos, windows)
```

Extra keys per kind (any other key is a lint error):

| Kind | Extra keys | Checks |
| --- | --- | --- |
| `tool` | `pinned_by`, `min`; `version`, `override` (our own tools, below) | `command` (on PATH; `min` compared with `--version`), `none` |
| `package` | `apt`, `brew`, `dnf` (lists) | `package` (`dpkg -s`, `brew list`, `rpm -q`), `none` |
| `hardware` (`display`, `gpu`, `memory`, `disk`) | `protocols`, `virtual_ok`; `api`, `software_ok` | `display` (Wayland or X11, or `xvfb-run` when `virtual_ok`), `gpu` (a render node, `nvidia-smi` for `cuda`; `software_ok` turns a miss into "software"), `none` |
| `service` | `provided_by` (`throwaway-container`, `compose`, `env:VAR`), `version` | `docker` (`docker info`), `service` (the env var is set, or a container can start), `none` |
| `network` | `hosts`, `login` (`gh`, `token:VAR`) | `url` (HEAD, only with `--network`), `none` |
| `env` | `names` (upper-case names), `secret`, `example` | `env` (set; the value is never printed) |
| `data` | `path`, `url`, `fetched_by` | `file` (exists), `none` |

Words are borrowed on purpose: `required`/`optional` from Debian and CycloneDX, `x11`/`wayland`/`opengl` from
Flatpak and Snap, `gpu` and `optional` from Dev Containers. No existing cross-ecosystem convention covers display, GPU,
services and test needs (see Sources).

### Point at the pin, never copy a version

A tool whose version a native file pins carries `pinned_by: <file>[#key.path]` and no `min`. The checker parses
`rust-toolchain.toml` (`toolchain.channel`), `.python-version`, `.node-version`, `package.json#engines.node`,
`pyproject.toml#tool.uv.required-version`; lint fails when the pin file is missing or yields nothing, or when `pinned_by`
and `min` are both set. `min` is for tools with no native pin (just, prek, cargo-deny, docker, gh, jq).

### Our own tools: `toolset`, `version`, `override`

The top level may carry `toolset: YYYY.M.N` (the calendar version of the toolset the repo follows). A `tool` need for one
of our public tools carries `version` (the toolset entry) and, for an urgent fix pinned above the set, `override:
{above_set: <version>, reason: <text>}` (lint needs both keys and the `version`). A pin check compares the prek `rev:`,
workflow `uses: evocaslab/...@sha # tag`, `uvx evocaslab-x==X.Y.Z` and these entries: a floating pin or a disagreement
with `version` fails, and an override in use is named, not failed.

### Rules that keep the file honest

- `why` is mandatory and one line: it is what stops the list growing. Padding is rejected by lint, not by taste.
- `optional` needs a `fallback` (what happens without it: "software GL", "the test is skipped with a reason").
- `check: none` is allowed and listed ("not checked") so a network or run-time service can be stated without
  pretending to verify it.
- `env` holds names only, never values. Needs that every repo of a set shares (git, `gh`) are written out in each
  file: no include mechanism, the file reads on its own.

## Example: Rust desktop GUI with a Docker-only reference model

```yaml
version: 1
needs:
  - {kind: tool, name: cargo, pinned_by: rust/rust-toolchain.toml, contexts: [develop, test, ci, release],
     level: required, why: builds every crate, check: command, fix: install rustup}
  - {kind: tool, name: just, min: "1.40", contexts: [develop, test, ci, release], level: required,
     why: every command is a recipe, check: command}
  - {kind: tool, name: docker, contexts: [develop, test], part: r-model, level: optional,
     fallback: the R parity test is skipped with a reason, why: the R reference model runs only in its pinned image,
     check: command}
  - {kind: package, apt: [libxkbcommon-dev, libwayland-dev, libxcb1-dev], contexts: [develop, ci, release],
     part: gui, os: [linux], level: required, why: eframe links winit's X11 and Wayland backends, check: package}
  - {kind: hardware, name: display, protocols: [wayland, x11], contexts: [run, develop], part: gui, os: [linux],
     level: required, why: the GUI opens a window; the CLI and core need none, check: display}
  - {kind: hardware, name: display, virtual_ok: true, contexts: [test, ci], part: screenshots, level: required,
     why: --screenshot renders real frames; run it under xvfb-run on a server, check: display}
  - {kind: hardware, name: gpu, api: opengl, software_ok: true, contexts: [run, develop, test], part: gui,
     level: optional, fallback: Mesa llvmpipe software GL, why: the glow renderer needs a GL context, check: gpu}
  - {kind: network, hosts: [crates.io, static.crates.io], contexts: [develop, ci, release], level: required,
     why: the first build fetches crates; later builds work offline with --locked, check: none}
```

## Example: Python and uv repo with a browser and a database in its tests

```yaml
version: 1
needs:
  - {kind: tool, name: python, pinned_by: .python-version, contexts: [develop, test, ci], level: required,
     why: the interpreter uv installs, check: command}
  - {kind: tool, name: uv, contexts: [develop, test, ci], level: required, why: runs every script, check: command}
  - {kind: service, name: docker-daemon, contexts: [develop, test], part: db-tests, level: optional,
     provided_by: throwaway-container, fallback: set TEST_DATABASE_URL to a Postgres, check: docker,
     why: the tests start a throwaway Postgres}
  - {kind: env, names: [TEST_DATABASE_URL], contexts: [test, ci], level: optional,
     fallback: a throwaway container is started, why: reuse a running Postgres, check: env}
  - {kind: data, name: chromium, fetched_by: "uv run playwright install chromium", path: ~/.cache/ms-playwright,
     contexts: [test, ci], part: e2e, level: required, why: the browser tests, check: file}
  - {kind: package, apt: [libnss3, libnspr4, libasound2t64], contexts: [test, ci], part: e2e, os: [linux],
     level: required, why: Chromium's shared libraries, check: package}
```

A docs-only repo's file has five needs: git, uv, prek, `gh` (optional), Node for markdownlint (optional).

## How to check

```bash
needs check --context test          # this machine against the file, one line per need
needs check --context ci --json     # machine-readable; exit 1 on a MISS in that context
needs lint                          # schema, vocabularies, pins, `why`; exit 1 on a problem
needs render --check                # needs table, its README link and the setup-check block are current
needs render                        # rewrite them (0.2.0: docs/needs.md and a README link to it)
needs ci                            # workflows against the declared ci needs
```

States of `check`: `ok`, `virt` or `soft` (a virtual display or software GL stands in), `opt` (an optional need is
missing: the fallback applies), `MISS` (a required need is missing), `unknown` (the probe gave no answer, for example
no version in its output; on a required need it fails the check like `MISS`), `n.a.` (other OS), `skip`
(`check: none`).
`--part` limits the run to one sub-scope, `--network` also probes URLs.

**A probe must not install anything.** In a repo with a `rust-toolchain.toml`, running `rustup` or `cargo` can start a
toolchain install; a checker that kills the probe at its timeout leaves the toolchain half-written, without `rustc`
and `cargo` (seen 2026-12-14). Every probe runs with `RUSTUP_AUTO_INSTALL=0` (`needs` after 0.2.0; tested
2026-12-16: both report the missing toolchain and install nothing). With an older `needs`, declare those needs with
`check: none`.

## How CI is checked

The same script runs on the runner (`needs check --context ci`) and `needs ci` compares the
active `.github/workflows/*.yml` with the `ci` needs: the apt packages installed in `run` steps equal the declared `apt`
lists (declare or remove), `xvfb-run` appears iff a `ci` display need has `virtual_ok`, and `playwright install` appears
iff a `ci` need names it in `fetched_by`. A repo whose CI is only a draft (`workflow-drafts/`, `_workflows/`) has no
active workflow: the check is `n.a.`, which is itself a finding. Not compared yet: `services:` blocks.

## Generated blocks

- `docs/needs.md`: a table between `<!-- needs:begin ... -->` and `<!-- needs:end -->` (need, kind, level, contexts,
  why; kind and level carry an icon and the word). The rest of the page is free text that `render` keeps.
- README: a link to `docs/needs.md`; `render` appends a "Needs" section when there is none, `render --check` fails
  when the link is gone. [dossier](https://github.com/evocaslab/dossier)'s `links` check covers the same link.
- A README that holds the block itself keeps the four-column table there (the only form before 0.2.0). To move:
  delete the section, run `needs render`, add `docs/needs.md` to the hook's `files:` pattern.
- Setup-check: the `tool need|want <cmd> "<fix>"` lines between `# [needs]-[BEGIN]` and `# [needs]-[END]`, from the
  `tool` needs with the `develop` context (`required` is `need`, `optional` is `want`).

## Checklist for adopting it

1. Copy one of the examples above (a docs-only repo needs five lines: git, uv, prek, `gh`, Node) and edit it for the
   repo.
2. `needs lint`; add a prek hook running `lint` and `render --check`, on `needs.yaml`, `README.md` and `docs/needs.md`.
3. `needs render`; commit the page, the README link and the generated blocks.
4. Make the workflows match (`needs ci`) and add one line to the repo's AGENTS.md linking this page.

## Sources

- A research report of 2026-11-08 over 26 repositories: the survey table, the mechanism comparison and the schema
  proposal this page follows.
- PEP 735 dependency groups: <https://peps.python.org/pep-0735/>; PEP 725 external dependencies (draft):
  <https://peps.python.org/pep-0725/>
- Cargo manifest and `[package.metadata]`: <https://doc.rust-lang.org/cargo/reference/manifest.html>
- pixi system requirements: <https://pixi.prefix.dev/dev/workspace/system_requirements/>
- Dev Containers `hostRequirements`: <https://containers.dev/implementors/json_reference/>
- Debian Policy ch. 7 (Depends, Recommends, Suggests): <https://www.debian.org/doc/debian-policy/ch-relationships.html>
- CycloneDX 1.6 `scope`: <https://cyclonedx.org/docs/1.6/json/>
- Flatpak sandbox permissions: <https://docs.flatpak.org/en/latest/sandbox-permissions.html>; Snap desktop interfaces:
  <https://snapcraft.io/docs/desktop-interfaces>
- Electron headless CI (`xvfb-run`): <https://electronjs.org/docs/latest/tutorial/testing-on-headless-ci>
- Playwright CI (`install --with-deps`): <https://playwright.bootcss.com/docs/ci>
- egui CI and kittest: <https://raw.githubusercontent.com/emilk/egui/main/.github/workflows/rust.yml>,
  <https://docs.rs/egui_kittest>; Vello CI (llvmpipe and lavapipe apt list):
  <https://skia.googlesource.com/external/github.com/linebender/vello/+/4c6f75f499a2/.github/workflows/ci.yml>
