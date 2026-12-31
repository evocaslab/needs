# claude/fill-261224-rebase-needs-claude-licence-b-tools

## What changed

- The `deps-audit` chore runs `uv audit --locked`; the old `uvx osv-scanner` command could not resolve a package.
- Rust toolchain 1.100.1 and a `cargo update` of the locked dependencies.

## Chores run

- `deps-audit`: no known vulnerabilities in 31 packages.
- `cargo-deny`: advisories, bans, licences and sources ok.
