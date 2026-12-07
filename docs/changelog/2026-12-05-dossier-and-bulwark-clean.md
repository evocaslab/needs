# Dossier and bulwark scan clean (branch fix/dossier-checks)

Closes the unknowns of B-261204-needs-go-public-checks-and-branding.

- `dossier check`: all 8 checks ok (decision record `D-261205-one-rust-implementation`, user stories as keyed yaml
  blocks with tests, root `CHANGELOG.md`, crate boundary script `scripts/quality/check-boundaries.sh`).
- `ommascan scan static --preset public`: 0 findings. `tests/golden` is excluded in `ommascan.toml` (byte-parity
  fixtures); two inline `ommascan:ignore` comments carry a reason each (install hint text; a tool name
  from the user's own `needs.yaml`, run without a shell). `just q-bulwark` runs the scan.
