---
id: D-261205-one-rust-implementation
status: accepted
date: 2026-12-05
reopen_when: a second language binding is needed, or the Rust binary cannot run on a supported platform
---

# One implementation of needs: the Rust binary, no Python copy

## Context

`needs` started as a single-file Python script (`needs.py`, HQ) that was copied into repos. The Rust port reached byte
parity with it. Keeping both would mean two sources of truth for the same commands and exit codes. Backlog item
`B-261203-needs-one-implementation-and-release`.

## Drivers

- One behaviour for people, CI and agents; no drift between copies.
- A single static binary a public user can install without Python or uv.
- Byte parity with the reference output was proven before the old script was removed.

## Considered options

| Option | Fits the drivers | Cost | Hard to undo | Evidence |
| --- | --- | --- | --- | --- |
| **Rust binary only** (chosen) | one source, no runtime needed | port and golden tests, done | no, the script stays in git history | `crates/needs/tests/golden.rs` |
| Keep the Python script too | fast to edit | two copies drift; Python needed everywhere | no | commit 347f223 removed it |
| Python only | no port | no static binary; slower start | no | `needs.py` 1.1.0 in HQ |

## Decision

In the context of a tool that repos run in hooks and CI, facing two diverging implementations, we chose the Rust binary
as the only implementation over keeping the Python script, to achieve one behaviour and an install with no runtime,
accepting that a change needs a Rust build.

## Consequences

- Good: one place to fix a bug; golden tests guard the output.
- Bad: contributors need a Rust toolchain.

## Confirmation

`crates/needs/tests/golden.rs` and `crates/needs/tests/ported.rs` in the gate.

## Sources

- `crates/needs/tests/golden.rs`, read 2026-12-05
- commit 347f223 (refactor: delete scripts/needs.py)
