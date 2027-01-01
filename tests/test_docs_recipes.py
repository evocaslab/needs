"""Tests that docs name real just recipes, match the Rust gate, and document setup and check-result exits."""

import re
from pathlib import Path
from typing import Final

import pytest

_ROOT: Final[Path] = Path(__file__).resolve().parent.parent
_RECIPE_DEF: Final[re.Pattern[str]] = re.compile(r"^@?([a-z][a-z0-9-]*)(?::(?!=)|\s+[^:\n]*:(?!=))", re.MULTILINE)
_INLINE_JUST: Final[re.Pattern[str]] = re.compile(r"`just ([a-z][a-z0-9-]*)\b")
_LINE_JUST: Final[re.Pattern[str]] = re.compile(r"^just ([a-z][a-z0-9-]*)\b", re.MULTILINE)


def _defined_recipes() -> set[str]:
    files = [_ROOT / "justfile", *sorted((_ROOT / "just").glob("*.just"))]
    return {m.group(1) for path in files for m in _RECIPE_DEF.finditer(path.read_text(encoding="utf-8"))}


def _referenced_recipes(path: Path) -> set[str]:
    text = path.read_text(encoding="utf-8")
    return {m.group(1) for pattern in (_INLINE_JUST, _LINE_JUST) for m in pattern.finditer(text)}


@pytest.mark.parametrize("rel", ["docs/agents/commands.md", "README.md", "README.registry.md"])
def test_documented_just_recipes_exist(rel: str) -> None:
    missing = sorted(_referenced_recipes(_ROOT / rel) - _defined_recipes())
    assert not missing, f"{rel} names nonexistent just recipes: {missing}"


def test_ci_story_covers_workflow_checks() -> None:
    stories = (_ROOT / "docs/user-stories.md").read_text(encoding="utf-8")
    acceptance = stories.split("id: US-4", 1)[1].split("accept:", 1)[1].split("proof:", 1)[0]
    for subject in ("apt", "xvfb-run", "playwright install"):
        assert subject in acceptance
    assert "tool" not in acceptance


def test_practice_pins_the_same_checker_for_hooks_and_setup() -> None:
    practice = (_ROOT / "practices/needs-by-context.md").read_text(encoding="utf-8")
    # The newest version on PyPI: a pin of an unreleased one cannot be installed.
    assert 'additional_dependencies: ["evocaslab-needs==0.2.0"]' in practice
    assert "uv tool install evocaslab-needs==0.2.0" in practice


def test_skill_supports_self_check_and_json_commands() -> None:
    skill = (_ROOT / "skills/needs/SKILL.md").read_text(encoding="utf-8")
    header = skill.split("---", 2)[1]
    assert "compatibility: needs 0.2.0 or newer" in header
    assert "need 0.3.0, which is not released yet" in header
    allowed = next(line for line in header.splitlines() if line.startswith("allowed-tools:"))
    assert "Bash(needs self-check *)" in allowed


def test_q_check_doc_matches_rust_gate() -> None:
    gate_extra = (_ROOT / "scripts" / "quality" / "gate-extra.sh").read_text(encoding="utf-8")
    commands = (_ROOT / "docs" / "agents" / "commands.md").read_text(encoding="utf-8")
    match = re.search(r"^- `just q-check`:.*?(?=^\S|\n\n|\Z)", commands, re.MULTILINE | re.DOTALL)
    assert match is not None
    entry = match.group(0)
    assert "pytest_args=()" in gate_extra
    assert "pytest with coverage" not in entry
    for stage in ("cargo fmt", "clippy", "doc", "nextest", "cargo-deny"):
        assert stage in entry, f"q-check doc misses {stage}"


@pytest.mark.parametrize("rel", ["README.md", "README.registry.md"])
def test_readme_documents_setup_just_path_and_check_result_empty_part(rel: str) -> None:
    text = (_ROOT / rel).read_text(encoding="utf-8")
    setup_block = re.search(r"bash scripts/setup/setup-just\.sh(.*?)just setup-all", text, re.DOTALL)
    assert setup_block is not None
    between = setup_block.group(1)
    assert "new shell" in between or "PATH" in between

    check_result = re.search(r"--format check-result.*?(?=\n\n|\Z)", text, re.DOTALL)
    assert check_result is not None
    paragraph = " ".join(check_result.group(0).split())
    assert "nothing to check in the context" in paragraph
    assert "exits 2" in paragraph
