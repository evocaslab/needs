# Commands

Full list of the recipes AGENTS.md points to.

- `just`: list every recipe.
- `just q-fast`: fixers, cargo fmt and clippy, ruff checks, `ty` on changed files.
- `just q-check`: full gate (fixers, cargo fmt, clippy, doc, nextest + doc tests, cargo-deny, ruff, type hatches,
  architecture, basedpyright, pytest); logs in `.quality/logs/`; on a clean tree it records a pass that
  `just q-passed` checks.
- `just q-type-hatches` (a gate stage, `scripts/quality/check_type_hatches.py`): fails on a `cast`,
  `# type: ignore` or `# pyright: ignore` without a reason comment on its line or just above.
- `just q-architecture` (a gate stage, `scripts/docs/check_architecture.py`): `ARCHITECTURE.md` has its review date,
  `accTitle`/`accDescr` on every diagram and only the palette's colours.
- `just q-lint`: cargo fmt and clippy, ruff with unsafe fixes, then the type-hatch check; review `git diff` after it.
- `just q-integrity`: flag a branch diff that weakens a gate unless a commit has a `Gate-change:` line.
- `just q-secrets`: gitleaks over the whole history (the commit hook scans staged changes); a real hit is
  rotated, never allowlisted.
- `just git-cleanup`: delete agent branches already merged into `origin/main`.
- `just setup-all`: set up a machine (just + completion, uv environment + git hooks, `needs-dev` shortcut), then
  `just setup-check` (read-only report). `just setup-upgrade`: uv, uv tools, hook revisions.
- markdownlint (a prek hook) needs Node.js on PATH.

Opt in later, once the suite takes minutes or there is browser e2e (not shipped here, the reasoning is in
HQ practice `quality-gate`): a heavy-check lock so
parallel agent sessions run one full suite per machine (`heavy-lock.sh`, `q-lock`, `GATE_PRIORITY=land` for a
landing run), and a `docs/FLAKY_TESTS.md` table for tests that pass on retry
(HQ practice `testing`).
