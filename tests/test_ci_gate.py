"""The one required check of CI needs every other job."""

import re
from pathlib import Path
from typing import Final

_CI: Final[Path] = Path(__file__).resolve().parent.parent / ".github" / "workflows" / "ci.yml"


def test_the_gate_needs_every_job() -> None:
    jobs = _CI.read_text(encoding="utf-8").partition("\njobs:\n")[2]
    names = set(re.findall(r"^  ([\w-]+):$", jobs, flags=re.MULTILINE))
    needs = re.search(r"^  gate:$.*?^    needs: \[([^\]]*)\]", jobs, flags=re.MULTILINE | re.DOTALL)
    assert needs is not None
    assert {name.strip() for name in needs.group(1).split(",")} == names - {"gate"}
