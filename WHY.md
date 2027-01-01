# Why needs

For maintainers, contributors and coding agents who want one checkable list of what a repo needs, `needs` reads
`needs.yaml` and tells, per context (run, develop, test, ci, release), what is missing on this machine and how to fix
it.

## Why use it

- One file feeds the machine check, the needs table and the comparison with the CI workflows.
- Each need has a one-line reason, and an optional one says what happens without it.
- A single binary with the same commands and exit codes for people, CI and agents.

## When not to use it

- You want a tool that installs things: `needs` prints the fix, it does not run it.
- You only need to pin language runtimes or packages: a version manager or a lock file does that.

## Compared with

Checked on 2026-12-31.

| Alternative | Best at | Pick it instead when |
| --- | --- | --- |
| [Pulse](https://github.com/HugoAlvarezAjenjo/pulse) | The same machine check from YAML, with groups, port, HTTP and container checks, local overrides and offered fixes | You need only the machine check, not the needs table or the CI comparison |
| [envcheck](https://github.com/dotandev/envcheck) | A short YAML file for tools, env variables, ports and files | You want the smallest file for one developer machine |
| [mise](https://github.com/jdx/mise) | Installing tool versions, loading env variables and running tasks from `mise.toml` | You want the tools installed, not only checked |
| [Devbox](https://github.com/jetify-com/devbox), [devenv](https://github.com/cachix/devenv) | Nix-based development environments from a project file | Your team builds the environment instead of checking the host |
| [Homebrew Bundle](https://docs.brew.sh/Brew-Bundle-and-Brewfile) | `brew bundle check` and install for a `Brewfile` | Everything you need is a Homebrew package |
| [Dev Container CLI](https://github.com/devcontainers/cli) | A development container from `devcontainer.json` | Everyone works in the same container |

## Decisions

See [docs/decisions/](docs/decisions/).

## Sources

Opened on 2026-12-31: the READMEs of the six GitHub projects above and the
[Homebrew Bundle page](https://docs.brew.sh/Brew-Bundle-and-Brewfile). Only these were compared; other tools exist.
