# Why needs

For maintainers, contributors and coding agents who want one checkable list of what a repo needs, `needs` reads
`needs.yaml` and tells, per context (run, develop, test, ci, release), what is missing on this machine and how to fix
it.

## Why use it

- One file feeds the machine check, the needs table and the comparison with the CI workflows.
- Each need has a one-line reason, and an optional one says what happens without it.
- A single binary with the same commands and exit codes for people, CI and agents.

## When not to use it

- You want a tool that installs things: `needs` prints the fix, it does not run it.
- You only need to pin language runtimes or packages: a version manager or a lock file does that.

## Decisions

See [docs/decisions/](docs/decisions/).
