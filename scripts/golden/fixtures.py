#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.14"
# dependencies = []
# ///
"""Rewrite the `.out` files of the synthetic golden cases with needs.py.

Usage:
    uv run --script scripts/golden/fixtures.py bless --needs-py ~/dev/hq/scripts/repos/needs.py

Every case is `tests/golden/sample-<what>/`, written by hand for this repo: invented names, `example.*` hosts, and a
"Synthetic fixture" line at the top of each input file. This script reads only those folders and writes only their
`<command>.out` files (needs.py's exit code, stdout and stderr). It never copies files from another repository, and
must not learn to: this repo is public. `crates/needs/tests/golden.rs` checks both the outputs and the rule.

A new case: write the folder, render its README block with `needs.py render --root <folder>` (unless the case is about a
stale or missing block), add its name to `CASES` in golden.rs, then bless.
"""

import argparse
import subprocess
import sys
from pathlib import Path
from typing import Final

GOLDEN: Final[Path] = Path(__file__).resolve().parents[2] / "tests" / "golden"
COMMANDS: Final[dict[str, tuple[str, ...]]] = {
    "lint": ("lint",),
    "ci": ("ci",),
    "render-check": ("render", "--check"),
}


class Args(argparse.Namespace):
    """The parsed command line, typed."""

    command: str = ""
    needs_py: Path = Path()


def record(needs_py: Path, case: Path, args: tuple[str, ...]) -> str:
    """One command's result in the `.out` format golden.rs builds too."""
    result = subprocess.run(  # noqa: S603 - fixed argv: uv, the given needs.py and a case folder
        ["uv", "run", "--script", str(needs_py), *args, "--root", str(case)],  # noqa: S607 - uv from PATH, as every recipe
        capture_output=True,
        text=True,
        check=False,
    )
    return f"exit {result.returncode}\n--- stdout\n{result.stdout}--- stderr\n{result.stderr}"


def bless(needs_py: Path) -> int:
    """Rewrite the `.out` files of every synthetic case."""
    if not needs_py.is_file():
        _ = sys.stderr.write(f"no needs.py at {needs_py}\n")
        return 2
    for case in sorted(GOLDEN.glob("sample-*")):
        for name, args in COMMANDS.items():
            _ = (case / f"{name}.out").write_text(record(needs_py, case, args), encoding="utf-8")
        _ = sys.stdout.write(f"blessed {case.name}\n")
    return 0


def main() -> int:
    """Run the command line."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n", maxsplit=1)[0])
    sub = parser.add_subparsers(dest="command", required=True)
    command = sub.add_parser("bless")
    _ = command.add_argument("--needs-py", type=Path, required=True, help="HQ's scripts/repos/needs.py 1.1.0")
    args = parser.parse_args(namespace=Args())
    return bless(args.needs_py.expanduser().resolve())


if __name__ == "__main__":
    sys.exit(main())
