#!/usr/bin/env bash
# Cut a release tag: checks, recorded gate pass, CHANGELOG section, dry run, annotated tag. Never pushes.
# (HQ practices/shared-libraries.md rule 4, releases-and-versions.md).
# Usage: scripts/release/release.sh <version>
#   <version>  e.g. 1.2.0, no "v"; must equal the version in Cargo.toml
# Steps: release-check (clean main, tag free, tag = manifest), release-versions (all version copies match tag),
# a recorded gate pass for this tree, a CHANGELOG.md section "## <version>" or "## [<version>]", release-dry-run,
# the optional scripts/release/pre-tag.sh, then `git tag -a v<version>`. Pushing the tag is the maintainer's step.
# Tags are never moved or deleted: a bad release is superseded by the next patch.
set -euo pipefail

usage() {
    sed -n '2,10s/^# \{0,1\}//p' "${0}" >&2
    exit 2
}

[[ "${1:-}" == -h || "${1:-}" == --help || "$#" -ne 1 ]] && usage

version="${1}"
if [[ ! "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
    echo "release: '${version}' is not a SemVer version like 1.2.0" >&2
    exit 2
fi
tag="v${version}"

cd "$(git rev-parse --show-toplevel)"
scripts/release/check.sh "${tag}"
scripts/release/versions.sh "${tag}"
scripts/quality/gate.sh passed
escaped_version="${version//./\\.}"
if ! grep -Eq "^## (\[${escaped_version}\]|${escaped_version}([[:space:]]|$))" CHANGELOG.md; then
    echo "release: CHANGELOG.md has no '## ${version}' or '## [${version}]' section" >&2
    exit 1
fi
# dry-run.sh skips the wheel build, with exit 0, when it has no builder: a tag needs that build verified.
if ! command -v maturin >/dev/null 2>&1 && ! command -v uvx >/dev/null 2>&1; then
    echo "release: neither maturin nor uvx is on PATH, the wheel build cannot be checked; not tagging" >&2
    exit 1
fi
scripts/release/dry-run.sh "${tag}"
if [[ -x scripts/release/pre-tag.sh ]]; then
    scripts/release/pre-tag.sh "${version}"
fi

git tag -a "${tag}" -m "needs ${tag}"
echo "release: created tag ${tag} on $(git rev-parse --short HEAD)"
echo "release: not pushed; pushing is the maintainer's step: git push origin ${tag}"
