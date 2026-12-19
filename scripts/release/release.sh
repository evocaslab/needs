#!/usr/bin/env bash
# Cut a release: release-check, release-versions, recorded gate pass, CHANGELOG section, release-dry-run, then
# `git tag -a v<version>`. Pushing the tag stays the maintainer's step.
# Usage: scripts/release/release.sh [<version>]
#   <version>  e.g. 1.2.0 or v1.2.0 (default: [workspace.package] version in Cargo.toml)
# Steps: release-check (clean main, tag free, tag = manifest), release-versions, a recorded gate pass for this tree,
# a CHANGELOG.md section "## <version>" (or "## [<version>]"), release-dry-run, optional scripts/release/pre-tag.sh,
# then `git tag -a v<version>`. Tags are never moved or deleted: a bad release is superseded by the next patch.
set -euo pipefail

usage() {
    sed -n '3,8s/^# \{0,1\}//p' "${0}" >&2
    exit 2
}

[[ "${1:-}" == -h || "${1:-}" == --help ]] && usage
[[ $# -le 1 ]] || usage

root="$(cd "$(dirname "${0}")/../.." && pwd)"
cd "${root}"

version="${1:-}"
version="${version#v}"
if [[ -z "${version}" ]]; then
    version="$(sed -n '/^\[workspace\.package\]/,/^\[/{s/^version = "\(.*\)"$/\1/p;}' Cargo.toml | head -n 1)"
fi
if [[ ! "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
    echo "release: '${version}' is not a SemVer version like 1.2.0" >&2
    exit 2
fi
tag="v${version}"

scripts/release/check.sh "${tag}"
scripts/release/versions.sh "${tag}"
scripts/quality/gate.sh passed
if ! grep -Eq "^## (\[${version//./\\.}\]|${version//./\\.}( |$))" CHANGELOG.md; then
    echo "release: CHANGELOG.md has no '## ${version}' or '## [${version}]' section" >&2
    exit 1
fi
scripts/release/dry-run.sh "${tag}"
if [[ -x scripts/release/pre-tag.sh ]]; then
    scripts/release/pre-tag.sh "${version}"
fi

git tag -a "${tag}" -m "Release ${tag}"
echo "release: created tag ${tag} on $(git rev-parse --short HEAD)"
echo "release: not pushed; run 'git push origin ${tag}'"
