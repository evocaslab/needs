"""Tests that the default repo shortcut does not take the name of the `needs` binary, and that setup-check sees it."""

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Final

import pytest

_SETUP: Final[Path] = Path(__file__).resolve().parent.parent / "scripts" / "setup"


@pytest.mark.skipif(sys.platform == "win32", reason="the setup scripts run on Linux and macOS")
def test_default_shortcut_has_dev_suffix_and_setup_check_finds_it(tmp_path: Path) -> None:
    bash = shutil.which("bash")
    assert bash is not None
    _ = subprocess.run(  # noqa: S603 -- fixed script of this repo
        [bash, str(_SETUP / "setup-shortcuts.sh")], check=True, env={**os.environ, "HOME": str(tmp_path)}
    )
    bin_dir = tmp_path / ".local" / "bin"
    commands = [path.name for path in bin_dir.iterdir()]
    assert len(commands) == 1
    assert commands[0].endswith("-dev")

    # exits 1 on a machine missing some tool; only the command's row matters here
    report = subprocess.run(  # noqa: S603 -- fixed script of this repo
        [bash, str(_SETUP / "setup-check.sh")],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}"},
    )
    assert re.search(rf"^ok\s+{re.escape(commands[0])} command", report.stdout, re.MULTILINE), report.stdout
