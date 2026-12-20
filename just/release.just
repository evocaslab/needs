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

# Check a release (clean main, recorded gate pass, CHANGELOG, dry-run) and create the local v<version> tag
[group('release')]
[positional-arguments]
release *args:
    scripts/release/release.sh "$@"
