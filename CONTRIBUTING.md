# Contributing

needs is a small hobby project with one maintainer: there is no SLA or support contract, a first answer is meant to
come within a week, and a closed issue is not a verdict on you. Forks are welcome.

## Set up and check

```bash
bash scripts/setup/setup-just.sh                # install just (needs uv)
# open a new shell (or add ~/.local/bin to PATH) if just was not already on PATH
# needs rustup, gh (`gh auth login`), cargo-nextest and cargo-deny (`cargo install --locked`). Not `just setup-all`:
# its shortcut is named `needs` and would shadow the `needs` binary, so the shortcut gets another name here.
just setup-just && just setup-hooks && just setup-shortcuts needs-dev && just setup-check
just q-check                                    # the full gate: fmt, clippy, doc, tests, cargo-deny, script checks
```

All steps must pass. Changed behaviour comes with tests. The working rules are in [AGENTS.md](AGENTS.md).

## Pull requests

Every commit of an outside contribution carries a `Signed-off-by` line (`git commit -s`): with it you certify the
[Developer Certificate of Origin 1.1](https://developercertificate.org/). There is no contributor agreement. Say in
the pull request if an AI tool wrote part of the change; you must understand and be able to explain all of it. A
vulnerability goes through the [security policy](https://github.com/evocaslab/.github/blob/main/SECURITY.md), not an
issue.

## Questions

Open an issue. Larger changes: an issue first, then a decision record in [docs/decisions/](docs/decisions/).
