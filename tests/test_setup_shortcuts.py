"""Tests that the default repo shortcut does not take the name of the `needs` binary."""

import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Final

import pytest

_SCRIPT: Final[Path] = Path(__file__).resolve().parent.parent / "scripts" / "setup" / "setup-shortcuts.sh"


@pytest.mark.skipif(sys.platform == "win32", reason="the setup scripts run on Linux and macOS")
def test_default_shortcut_name_has_dev_suffix(tmp_path: Path) -> None:
    bash = shutil.which("bash")
    assert bash is not None
    _ = subprocess.run([bash, str(_SCRIPT)], check=True, env={**os.environ, "HOME": str(tmp_path)})  # noqa: S603 -- fixed script of this repo

    commands = [path.name for path in (tmp_path / ".local" / "bin").iterdir()]
    assert len(commands) == 1
    assert commands[0].endswith("-dev")
