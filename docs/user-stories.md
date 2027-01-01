# User stories: needs

Reviewed against the code on 2026-12-05.

One entry per goal a person or agent reaches with `needs`, with the Given/When/Then lines that confirm it. Status:
`built` (the behaviour exists and a test covers it), `planned`. The code map is in [ARCHITECTURE.md](../ARCHITECTURE.md);
the commands are in the [README](../README.md).

## Index

| Id | Goal | Actor | Status |
| --- | --- | --- | --- |
| US-1 | learn what is missing on my machine before I start work | developer | built |
| US-2 | fail a CI job when a required need is missing | CI job | built |
| US-3 | keep the needs table current without hand edits | maintainer | built |
| US-4 | compare apt packages, Xvfb and Playwright with declared CI needs | maintainer | built |
| US-5 | find out what a repo needs, and read it as data | coding agent | built |

## US-1: learn what is missing on my machine before I start work

```yaml
schema: 1
id: US-1
actor: developer
goal: learn what is missing on my machine before I start work
why: so that I install a tool before the work fails
status: built
accept:
  - gwt: "Given a repo with a `needs.yaml` that lists `cargo` as required for `develop`, when I run `needs check --context develop` on a machine without `cargo`, then the output names `cargo` as missing and the exit code is 1."
    test: check_finds_present_and_missing_tools
  - gwt: "Given every required need is present, when I run the same command, then the exit code is 0 and optional gaps are only listed."
    test: cli_exit_codes
proof:
  cmd: needs check --context develop
```

## US-2: fail a CI job when a required need is missing

```yaml
schema: 1
id: US-2
actor: CI job
goal: fail a CI job when a required need is missing
why: so that a broken environment stops the build early
status: built
accept:
  - gwt: "Given `needs check --context ci` runs as a workflow step, when a required tool or pinned version is absent, then the step fails with exit code 1 and the output says which need and why it is needed."
    test: cli_exit_codes
  - gwt: "Given `needs.yaml` does not lint, when `check`, `render`, `ci` or `self-check` runs, then the exit code is 2 (`lint` exits 1), so a broken file is not read as a missing tool."
    test: invalid_yaml_and_wrong_shape
proof:
  cmd: needs check --context ci
```

## US-3: keep the needs table current without hand edits

```yaml
schema: 1
id: US-3
actor: maintainer
goal: keep the needs table current without hand edits
why: so that the table never drifts from needs.yaml
status: built
accept:
  - gwt: "Given the table between the `needs:begin` and `needs:end` markers is stale, when I run `needs render --check`, then the exit code is 1; `needs render` rewrites the block and a second run changes nothing."
    test: render_writes_blocks_and_check_detects_staleness
  - gwt: "Given a README without a needs block, when I run `needs render`, then `docs/needs.md` holds the table with an icon and a word for each kind and level and the README links it; `needs render --check` fails when the link or the table is stale."
    test: render_writes_a_linked_needs_page
proof:
  cmd: needs render --check
```

## US-4: compare apt packages, Xvfb and Playwright with declared CI needs

```yaml
schema: 1
id: US-4
actor: maintainer
goal: compare apt packages, Xvfb and Playwright with declared CI needs
why: so that workflow changes stay in sync with needs.yaml
status: built
accept:
  - gwt: "Given active workflows whose apt packages, use of `xvfb-run` or `playwright install` steps differ from the declared `ci` needs, when I run `needs ci`, then the differences are printed and the exit code is 1."
    test: ci_reports_each_difference
proof:
  cmd: needs ci
```

## US-5: find out what a repo needs, and read it as data

```yaml
schema: 1
id: US-5
actor: coding agent
goal: find out what a repo needs, and read it as data
why: so that an agent acts on the result without parsing prose
status: built
accept:
  - gwt: "Given a repo with a `needs.yaml`, when an agent runs `needs check --context develop --json`, then it gets one machine-readable result per need and the same exit codes as above."
    test: agent_help_lists_the_commands
  - gwt: "Given the agent runs `check`, when it only reads the output, then nothing is installed and no file is changed (`check` is read-only)."
    test: check_filters_by_context_and_part
proof:
  cmd: needs check --context develop --json
```

Tests: `crates/needs/tests/ported.rs` (every case of the original tool) and `crates/needs/tests/golden.rs` (byte
parity with the reference output).
