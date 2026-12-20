# Releases: checks before tagging a version (scripts/release/). Practice: HQ practices/releases-and-versions.md.

# Check a release is ready: clean tree on main, tag (default v<version>) free and equal to the pyproject version
[group('release')]
[positional-arguments]
release-check *args:
    scripts/release/check.sh "$@"

# Package versions equal each other and the tag: Cargo.toml, the needs_core pin, Cargo.lock, the wheel metadata
[group('release')]
[positional-arguments]
release-versions *args:
    scripts/release/versions.sh "$@"

# Dry run of a release: versions, `cargo publish --dry-run` for needs-core, wheel and sdist build; publishes nothing
[group('release')]
[positional-arguments]
release-dry-run *args:
    scripts/release/dry-run.sh "$@"

# Pre-tag release gate: the full gate (q-check) first, then the three checks above; it never tags
[group('release')]
release: q-check release-check release-versions release-dry-run

# Check, verify recorded gate pass and CHANGELOG section, dry-run, then create local tag v<version>; never pushes
[group('release')]
[positional-arguments]
release-tag *args:
    scripts/release/release.sh "$@"
