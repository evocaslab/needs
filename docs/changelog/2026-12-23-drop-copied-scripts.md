# claude/fill-261223-drop-copied-scripts-needs

Closes HQ's `B-261223-drop-copied-scripts-needs`.

## What changed

- Deleted the copied HQ scripts nothing here needs: the session launcher and Remote Control autostart
  (`scripts/claude/`), and the backlog, chores, questions and manual-action scripts (`scripts/docs/`), with their
  tests, the `backlog` hook, `docs/backlog/` and the `pydantic` dev dependency.
- The core `docs-*` and `cc-*` recipe names stay as `n/a` stubs. Questions and manual actions are GitHub issues made
  with `gh`; tasks live in HQ's backlog.
- `tmux` is no longer a need, and `just setup-check` no longer reports user services.
