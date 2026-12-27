---
id: B-261227-adopt-dossier-0-7-0
status: todo
requested: 2026-12-27
area: tooling
priority: 0
size: s
source: adopt-dossier
---

# adopt dossier 0.7.0

evocaslab/dossier released 0.7.0; this repo uses 0.6.0.

## Uses

- `.github/workflows/ci.yml`: `evocaslab/dossier` v0.6.0
- `.pre-commit-config.yaml`: `https://github.com/evocaslab/dossier` v0.6.0

## Dependants of this release

evocaslab/anchor, evocaslab/atlas, evocaslab/auth, evocaslab/brandforge, evocaslab/keel,
evocaslab/needs, evocaslab/ommascore, evocaslab/public-ready, evocaslab/routes,
evocaslab/rs_lib_i_app_root_folder, evocaslab/shelfkeeper, evocaslab/tgferry, evocaslab/tierline,
evocaslab/ui (and 2 not named here)

## Public API

API change since v0.6.0: 2 removed or changed, 33 added.

Removed or changed:

```text
src/dossier/cli.py: def check( name: Annotated[ str | None, typer.Argument(help=f"One check ({', ...
src/dossier/registry.py: def render(root: Path, source: Path, version: str, repo: str) -> str
```

Added or new form:

```text
src/dossier/cli.py: def check( # noqa: PLR0913 (one keyword per CLI option) name: Annotated[ str ...
src/dossier/cli.py: def readme_cmd( *, root: Annotated[Path, typer.Option(exists=True, file_okay=...
src/dossier/config.py: class Readme
src/dossier/contracts.py: class Render
src/dossier/contracts.py: def render(root: Path, entry: config.Generated) -> Render
src/dossier/contracts.py: def span(lines: list[str], name: str) -> tuple[int, int] | None
src/dossier/contracts.py: def with_block(text: str, name: str, rendered: str) -> str
src/dossier/features.py: class Feature
src/dossier/features.py: class FeaturesError(Exception)
src/dossier/features.py: def check(root: Path) -> Result
src/dossier/features.py: def load(root: Path) -> list[Feature]
src/dossier/features.py: def published(found: list[Feature]) -> list[Feature]
src/dossier/fix.py: class Change
src/dossier/fix.py: def patch(change: Change) -> str
src/dossier/fix.py: def plan(root: Path, selected: Iterable[str]) -> list[Change]
(18 more)
```

## Changelog highlights

**0.7.0**
- **Generated README blocks**: `dossier readme [--write]` and the check `readme-current` keep
  badges, install lines, `just` commands, doc links and public features in step with the repo, opted
  in with `readme:` in `dossier.yaml`.
- **New check `features`** (stricter for a repo that has `docs/features.yaml`): a `built` feature
  that names a story that is not `built`, or a malformed entry, fails.
- **`check drift` is faster on a large repo**: it reads the history once for all pages, and only
  below the folders their `rests_on:` paths can match.
- Fixed: `check drift` counts a file moved out of the watched paths, and sees paths with non-ASCII
  letters. A page may report more commits than before.
- Fixed: `check drift` reads a history with a path or a commit subject that is not UTF-8, or that
  holds control characters.
- Fixed: `check links` accepts a link to an HTML anchor (`<a id="x">`, `<a name="x">`, any opening
  tag's `id`; quoted or not, over several lines too). One inside code or an HTML comment, or escaped
  with `\<`, does not count.
- **`check links` is stricter**: a link to a file outside the repo fails, also when the file exists
  on this machine. In a folder of a larger git repo, links to the rest of that repo still pass.
- Fixed: `quality --write` and `check --fix` put the index between the marker lines, not inside a
  sentence or code block that only mentions the markers.
- Fixed: `contracts` and `boundaries` look up a command such as `./scripts/gen.sh` in the checked
  repo, also when run from another folder.
- Fixed: the target of a link around an image (`[![badge](img.svg)](page.md)`) is read.
- Fixed: `check links` and `frontdoor` accept `%20` escapes, `?query` and links from the repo root
  (`/docs/x.md`). `check links` no longer passes a path that exists only on the machine.
- Fixed: a broken `pyproject.toml`, `Cargo.toml` or `package.json` is `unknown` in `contracts` and
  `boundaries`, and a masthead badge that is not a word is a config error; both used to crash.
- **`check --fix` and `--diff`**: the safe fixes of `contracts` (marked `generated:` blocks),
  `claims`, `quality` and `registry`; only derived text is rewritten, a second run changes nothing.
- **What did not run is visible** (changed output): a check with nothing to apply to (not opted in,
  nothing declared, exempt or optional in the internal profile) is `n-a`, not `ok`; `--skip` writes
  an `info` record in `--format check-result` and a `skipped` list in `--json`; the text output ends
  with a `summary:` line. Exit codes are unchanged. A baseline for `ommascore diff` that holds a
  `pass` of such a check has to be taken again.
- **New check `placeholders`** (stricter): a page `dossier new` writes that still holds a `<...>` of
  its template fails, each named with file and line. Fill in or delete what it lists; to quote a
  placeholder, put it in code; to postpone, pass `--skip placeholders`. Code, HTML comments, `\<`
  escapes and `<file>` in a story's `cmd:` do not count; `...` counts on decision pages only.
- Fixed: `check links` no longer checks a link written inside inline code, or inside a fenced block
  that is quoted or holds a shorter fence.
- Fixed: `check links` keeps an underscore inside a word (and inside code) in a heading's anchor, as
(5 more)

## Done when

- This repo uses dossier 0.7.0 and its gate passes.
- New features that replace local code are used, and workarounds the release makes needless are removed.
- With nothing to adopt, the bump is the updater's pull request, merged by the PR step
  (`B-261204-open-prs-have-an-owner`).
