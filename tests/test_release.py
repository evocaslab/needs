"""Tests for scripts/release/release.sh (`just release-tag`)."""

import os
import shutil
import subprocess
from pathlib import Path
from typing import Final

_ROOT: Final[Path] = Path(__file__).resolve().parent.parent
_SCRIPT: Final[Path] = _ROOT / "scripts" / "release" / "release.sh"
_GIT: Final[str] = shutil.which("git") or "/usr/bin/git"


def _git(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(  # noqa: S603 - fixed git argv, no shell
        [_GIT, *args],
        cwd=cwd,
        capture_output=True,
        text=True,
        check=True,
    )


def _write_exec(path: Path, body: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    _ = path.write_text(body, encoding="utf-8")
    path.chmod(0o755)


def _repo(tmp_path: Path, changelog: str, *, dry_run_exit: int = 0) -> Path:
    tmp_path.mkdir(exist_ok=True)
    _ = _git(tmp_path, "init", "-q", "-b", "main")
    _ = _git(tmp_path, "config", "user.email", "test@example.com")
    _ = _git(tmp_path, "config", "user.name", "Test")

    release_dst = tmp_path / "scripts" / "release" / "release.sh"
    release_dst.parent.mkdir(parents=True, exist_ok=True)
    _ = shutil.copy2(_SCRIPT, release_dst)

    _write_exec(
        tmp_path / "scripts" / "release" / "check.sh",
        '#!/usr/bin/env bash\necho "check $*" >> calls.log\n',
    )
    _write_exec(
        tmp_path / "scripts" / "release" / "versions.sh",
        '#!/usr/bin/env bash\necho "versions $*" >> calls.log\n',
    )
    _write_exec(
        tmp_path / "scripts" / "quality" / "gate.sh",
        '#!/usr/bin/env bash\necho "gate $*" >> calls.log\n',
    )
    _write_exec(
        tmp_path / "scripts" / "release" / "dry-run.sh",
        f'#!/usr/bin/env bash\necho "dry-run $*" >> calls.log\nexit {dry_run_exit}\n',
    )
    _ = (tmp_path / "CHANGELOG.md").write_text(changelog, encoding="utf-8")
    _ = _git(tmp_path, "add", ".")
    _ = _git(tmp_path, "commit", "-q", "-m", "init")
    return tmp_path


def _run(cwd: Path, *args: str, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(  # noqa: S603 - the script under test, no shell
        [str(cwd / "scripts" / "release" / "release.sh"), *args],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )


def test_release_runs_checks_dry_run_and_tags_without_pushing(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "# Changelog\n\n## 0.2.0 - 2026-12-14\n\n- Added stuff.\n")
    result = _run(repo, "0.2.0")
    assert result.returncode == 0, result.stderr
    assert (repo / "calls.log").read_text(encoding="utf-8").splitlines() == [
        "check v0.2.0",
        "versions v0.2.0",
        "gate passed",
        "dry-run v0.2.0",
    ]
    tags = _git(repo, "tag", "--list").stdout.splitlines()
    assert tags == ["v0.2.0"]
    assert "not pushed" in result.stdout


def test_release_accepts_bracketed_changelog_heading(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "# Changelog\n\n## [0.2.0] - 2026-12-14\n\n- Added stuff.\n")
    result = _run(repo, "0.2.0")
    assert result.returncode == 0, result.stderr
    assert _git(repo, "tag", "--list").stdout.splitlines() == ["v0.2.0"]


def test_release_fails_without_changelog_section(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "# Changelog\n\n## 0.1.0 - 2026-12-10\n\n- Initial.\n")
    result = _run(repo, "0.2.0")
    assert result.returncode == 1
    assert "CHANGELOG.md has no" in result.stderr
    assert _git(repo, "tag", "--list").stdout.splitlines() == []


def test_release_does_not_tag_when_dry_run_fails(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "# Changelog\n\n## 0.2.0 - 2026-12-14\n\n- Added stuff.\n", dry_run_exit=1)
    result = _run(repo, "0.2.0")
    assert result.returncode == 1
    assert _git(repo, "tag", "--list").stdout.splitlines() == []


def test_release_does_not_tag_without_a_wheel_builder(tmp_path: Path) -> None:
    repo = _repo(tmp_path / "repo", "# Changelog\n\n## 0.2.0 - 2026-12-14\n\n- Added stuff.\n")
    tools = tmp_path / "bin"
    tools.mkdir()
    for name in ("bash", "git", "grep", "sed"):
        found = shutil.which(name)
        assert found is not None
        (tools / name).symlink_to(found)
    result = _run(repo, "0.2.0", env={**os.environ, "PATH": str(tools)})
    assert result.returncode == 1
    assert "neither maturin nor uvx" in result.stderr
    assert _git(repo, "tag", "--list").stdout.splitlines() == []


def test_release_rejects_invalid_version_or_arg(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "# Changelog\n")
    assert _run(repo, "v0.2.0").returncode == 2
    assert _run(repo, "0.2.0", "nope").returncode == 2
