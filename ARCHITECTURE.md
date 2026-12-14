# Architecture

Not yet reviewed.

`needs` is a command-line tool. A developer, an agent or a CI job runs it in a repo to check the machine against the
repo's `needs.yaml`, to lint that file, to keep the generated needs table and setup-check block current, and to
compare the CI workflows with the `ci` needs. It is the Rust port of HQ's `scripts/repos/needs.py` 1.1.0 and prints
the same bytes.

Colours repeat what the shapes already say (person: stadium, service: box, store: cylinder, external: dashed outline),
see the [palette](https://github.com/evocaslab/hq/blob/main/practices/architecture-diagrams.md#colour).

## Context

```mermaid
flowchart LR
    accTitle: Context
    accDescr: A developer, an agent or a CI job runs needs in a repo; it reads and writes the repo's files, asks the machine about commands and services, and probes network hosts on request.
    user(["Developer, agent or CI job [person]"]) -->|"runs [CLI]"| needs["needs [Rust]"]
    needs -->|"reads, writes [files]"| repo[("Repo files [directory]")]
    needs -->|"PATH, env, commands [process]"| machine["This machine [external]"]
    needs -->|"HEAD with --network [HTTPS]"| hosts["Network hosts [external]"]
    classDef person fill:#F2E6ED,stroke:#A8558A,stroke-width:2px,color:#1B1F24
    classDef service fill:#D9EAF3,stroke:#0072B2,stroke-width:2px,color:#1B1F24
    classDef store fill:#E0ECE0,stroke:#2E7D32,stroke-width:2px,color:#1B1F24
    classDef external fill:#E9E9E9,stroke:#6E6E6E,stroke-width:2px,color:#1B1F24,stroke-dasharray:5 3
    class user person
    class needs service
    class repo store
    class machine,hosts external
```

## Containers

```mermaid
flowchart TB
    accTitle: Containers
    accDescr: The needs binary parses its arguments and does the IO; needs-core holds the pure rules it calls.
    subgraph host["Host"]
        bin["needs [Rust binary]<br/>CLI, repo files, Host trait"] -->|"calls"| core["needs-core [Rust library]<br/>YAML 1.1, lint, render, ci, report"]
        bin -->|"reads, writes [files]"| repo[("needs.yaml, README.md, docs/needs.md, setup-check.sh, workflows [files]")]
    end
    classDef service fill:#D9EAF3,stroke:#0072B2,stroke-width:2px,color:#1B1F24
    classDef store fill:#E0ECE0,stroke:#2E7D32,stroke-width:2px,color:#1B1F24
    class bin,core service
    class repo store
```

## Codemap

- `crates/needs-core/src/yaml.rs`: YAML events (saphyr-parser) resolved by PyYAML's YAML 1.1 rules (`yes`, `0755`,
  dates, merge keys), so values print as needs.py prints them. Knows nothing of files.
- `crates/needs-core/src/py.rs`: Python's text rules the output depends on (`str.split`, `splitlines`, `repr`,
  float `repr`, `json.dumps`).
- `crates/needs-core/src/model.rs`, `pin.rs`: the schema, `lint`, and reading a version out of a pin file's text.
- `crates/needs-core/src/render.rs`, `ci.rs`, `report.rs`: the generated blocks, the workflow comparison, the
  `check` output.
- `crates/needs/src/repo.rs`: the repo's files (read, write, glob the workflows).
- `crates/needs/src/check.rs`, `host.rs`: `check` per need kind; every question to the machine goes through the
  `Host` trait (`RealHost` here, a fake one in the tests).
- `crates/needs/src/cli.rs`: clap; the commands, their output and exit codes.

## Invariants

- `needs-core` does no IO: it takes text and returns text (its `Cargo.toml` has no IO dependency).
- Output is byte-equal to needs.py 1.1.0: `crates/needs/tests/golden.rs` (fixtures in CI, every clone with
  `just q-golden-live`); the known differences are listed in the README.
- Golden cases are synthetic (`tests/golden/sample-*`), never copies of real repos: the `provenance` test in
  `golden.rs` fails on an unlisted folder or a file without the "Synthetic fixture" line.
