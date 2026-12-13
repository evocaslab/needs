# Registry copy of the README (branch claude/registry-readme)

- Both crates and the PyPI package use the generated `README.registry.md`, whose links name the release tag. The README
  has relative links again. The published pages change with the next release.
- A `dossier` commit hook (v0.2.0, `registry` check only) fails on a stale copy or a relative link in a published readme.
- The release workflow's `verify` job runs `dossier registry --live` before anything is published.
