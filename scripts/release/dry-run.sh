#!/usr/bin/env bash
# Release dry run: everything a release does short of publishing, so the tag is pushed with no surprise.
# Usage: scripts/release/dry-run.sh [<tag>]
#   <tag>  optional, e.g. v0.1.0; passed to versions.sh (default: only the files are compared with each other).
# Steps: versions.sh; `cargo publish --dry-run` for evocaslab-needs-core; the file list of evocaslab-needs (its own
# dry run needs evocaslab-needs-core on crates.io, so it only works after core is published: the workflow runs it
# then); a maturin wheel and sdist into a temp folder, their file names checked against the version. Maturin comes
# from PATH or `uvx`; without either that step is reported as skipped (not as a pass). Nothing is published.
# Bash 3.2 compatible.
set -euo pipefail

usage() {
    sed -n '3,9s/^# \{0,1\}//p' "${0}" >&2
    exit 2
}

[[ "${1:-}" == -h || "${1:-}" == --help ]] && usage

root="$(cd "$(dirname "${0}")/../.." && pwd)"
cd "${root}"

"${root}/scripts/release/versions.sh" ${1:+"$1"}
version="$(sed -n '/^\[workspace\.package\]/,/^\[/{s/^version = "\(.*\)"$/\1/p;}' Cargo.toml | head -n 1)"

echo "release-dry-run: cargo publish --dry-run (evocaslab-needs-core)"
cargo publish --dry-run --locked --allow-dirty -p evocaslab-needs-core

echo "release-dry-run: packaged files of evocaslab-needs"
cargo package --list --locked --allow-dirty -p evocaslab-needs >/dev/null

if command -v maturin >/dev/null 2>&1; then
    maturin=(maturin)
elif command -v uvx >/dev/null 2>&1; then
    maturin=(uvx maturin)
else
    echo "release-dry-run: SKIPPED the wheel build: neither maturin nor uvx is on PATH" >&2
    exit 0
fi

out="$(mktemp -d)"
trap 'rm -rf "${out}"' EXIT
echo "release-dry-run: maturin build (wheel and sdist) into ${out}"
"${maturin[@]}" build --release --manifest-path crates/needs/Cargo.toml --out "${out}"
"${maturin[@]}" sdist --manifest-path crates/needs/Cargo.toml --out "${out}"
ls "${out}"/evocaslab_needs-"${version}"-*.whl >/dev/null
ls "${out}"/evocaslab_needs-"${version}".tar.gz >/dev/null
echo "release-dry-run: ok, wheel and sdist of ${version} build"
