#!/usr/bin/env bash
# Usage: scripts/quality/check-boundaries.sh
# Crate boundary: the library crate `needs-core` never depends on the CLI crate `needs`. Exit 1 on a violation.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
manifest="${root}/crates/needs-core/Cargo.toml"

if grep -Eq '^[[:space:]]*needs([[:space:]]*=|\.workspace)' "${manifest}"; then
  echo "boundary violated: needs-core depends on the needs CLI crate" >&2
  exit 1
fi
echo "ok: needs-core does not depend on needs"
