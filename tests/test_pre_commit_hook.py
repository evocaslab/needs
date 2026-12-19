"""Tests for `.pre-commit-hooks.yaml`: the hooks a repo adds with a repo URL and a rev, with no local hook to write."""

import shutil
import subprocess
from pathlib import Path
from typing import Final

import pytest

_ROOT: Final[Path] = Path(__file__).resolve().parent.parent
_MANIFEST: Final[Path] = _ROOT / ".pre-commit-hooks.yaml"


def test_manifest_installs_the_checked_out_rev() -> None:
    """The hooks are built from the `rev` a repo names: they pin no version of this tool, published or not."""
    text = _MANIFEST.read_text(encoding="utf-8")
    assert "language: rust\n" in text
    assert "\n  additional_dependencies:" not in text


@pytest.mark.parametrize("hook", ["needs-lint", "needs-render"])
def test_prek_try_repo_runs_the_hook(tmp_path: Path, hook: str) -> None:
    """`prek try-repo` installs the hook from this checkout and runs it: a repo with no needs.yaml fails."""
    prek = shutil.which("prek")
    assert prek is not None
    _ = subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)  # noqa: S603, S607 - fixed git argv, no shell
    result = subprocess.run(  # noqa: S603 - prek from PATH, fixed argv, no shell
        [prek, "try-repo", str(_ROOT), hook, "--files", "x"],
        cwd=tmp_path,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "needs.yaml" in result.stdout
    assert "Failed" in result.stdout
