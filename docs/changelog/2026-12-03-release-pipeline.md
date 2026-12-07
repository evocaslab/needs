# Release pipeline (branch claude/needs-release-pipeline)

Backlog item B-261203-needs-one-implementation-and-release (HQ), request R-2612031226-9d11.

- `crates/needs/pyproject.toml`: the PyPI package `evocaslab-needs`, a maturin `bindings = "bin"` wheel of the `needs`
  binary, version from `Cargo.toml`. The root `pyproject.toml` stays dev tooling.
- `.github/workflows/release.yml`: a `v*` tag runs the gate, builds wheels (Linux manylinux and musl x86_64 and
  aarch64, macOS x86_64 and arm64, Windows) and the sdist, writes `SHA256SUMS` and build-provenance attestations,
  publishes to crates.io and PyPI by trusted publishing and creates the GitHub release. Reruns are idempotent.
- `just release-versions` and `just release-dry-run` (`scripts/release/versions.sh`, `dry-run.sh`).
- README install section (available after v0.1.0); `docs/RELEASING.md` lists the one-time maintainer steps.
- Nothing was published or tagged.
