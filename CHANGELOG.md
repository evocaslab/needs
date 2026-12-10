# Changelog

All notable changes. Versions follow semver. Per-branch notes are in [docs/changelog/](docs/changelog/).

## 0.1.1 - 2026-12-10

First published release: crates `evocaslab-needs-core` and `evocaslab-needs`, PyPI package `evocaslab-needs`.

- Fixed: the linux-aarch64 wheel builds (`ring` needs `__ARM_ARCH`, which the manylinux2014 cross compiler lacks).

## 0.1.0 - 2026-12-10

Tagged, but nothing was published (no crate, PyPI package or GitHub release): the linux-aarch64 wheel build failed.
Its content ships in 0.1.1.

- Rust port of the needs tool with byte parity to the reference output.
- `needs agent-help`, `skills/needs/SKILL.md`, a brand kit, user stories and a dual MIT OR Apache-2.0 license, ready
  for the public switch.
