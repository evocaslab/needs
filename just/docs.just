# Docs: needs' backlog, maintainer questions, manual actions and chores have no tooling in this repo (HQ keeps the
# backlog; questions and actions are GitHub issues). The core vocabulary names stay as `n/a` stubs
# (HQ practices/just-recipe-vocabulary.md).

# n/a: the backlog is kept in HQ
[group('docs')]
docs-backlog *args:
    @echo "n/a: tasks live in HQ's backlog (hq MCP backlog_* tools)"

# n/a: there are no backlog files to check
[group('docs')]
docs-backlog-check *args:
    @echo "n/a: tasks live in HQ's backlog, there are no item files"

# n/a: list the questions with gh
[group('docs')]
docs-questions *args:
    @echo "n/a: gh issue list --label maintainer-question"

# n/a: ask with gh
[group('docs')]
docs-questions-ask *args:
    @echo "n/a: gh issue create --label maintainer-question"

# n/a: list the manual actions with gh
[group('docs')]
docs-actions *args:
    @echo "n/a: gh issue list --label manual-action"

# n/a: leave a manual action with gh
[group('docs')]
docs-actions-add *args:
    @echo "n/a: gh issue create --label manual-action"

# n/a: the chores are a table in docs/CHORES.md
[group('docs')]
docs-chores *args:
    @echo "n/a: see docs/CHORES.md; last runs: git log --grep='^Chore:'"
