# Publish both crates in one call (branch fix/publish-cooldown-0.1.2)

Request R-2612101557-8e11.

- The v0.1.1 run published `evocaslab-needs-core` only: the second `cargo publish` call could not use it, because
  `.cargo/config.toml` holds back versions younger than 7 days.
- `release.yml` publishes both crates in one `cargo publish -p ... -p ...` call; the cooldown stays as it was.
- `verify` and `just release-dry-run` dry-run both crates the same way.
- Version 0.1.2; the earlier tags stay where they are.
