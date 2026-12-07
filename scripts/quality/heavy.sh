#!/usr/bin/env bash
# Run a CPU-heavy command (cargo, pnpm) with cargo on PATH, one heavy job at a time on the machine.
# Usage: scripts/quality/heavy.sh <command> [args...]
# Takes HQ's machine-wide heavy lock when it exists (HEAVY_LOCK, default ~/dev/hq/scripts/machine/heavy-lock.sh);
# without it (CI, a fresh clone) the command just runs. Nested calls run at once: the lock sets HQ_HEAVY_HELD.
set -euo pipefail

export PATH="${HOME}/.cargo/bin:${PATH}"
lock="${HEAVY_LOCK:-${HOME}/dev/hq/scripts/machine/heavy-lock.sh}"
if [[ -z "${HQ_HEAVY_HELD:-}" && -x "${lock}" ]]; then
    exec "${lock}" "$@"
fi
exec "$@"
