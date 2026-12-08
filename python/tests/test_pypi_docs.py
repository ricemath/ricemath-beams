# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI page files in docs/, then they exist, link well and their examples run."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-beams/blob/main/"
NAMES = ("python-install", "python-wheels", "python-notes")
FILES = [ROOT / "docs" / f"{name}.md" for name in NAMES]
URL_KEYS = {
    "Install": BASE + "docs/python-install.md",
    "Wheels": BASE + "docs/python-wheels.md",
    "Python notes": BASE + "docs/python-notes.md",
    "Changelog": BASE + "CHANGELOG.md",
}


def test_files_exist_and_start_with_a_title() -> None:
    """Given the three files, when read, then each exists and starts with a title line."""
    for path in FILES:
        if not path.is_file():
            pytest.fail(f"{path} is missing")
        if not path.read_text(encoding="utf-8").startswith("# "):
            pytest.fail(f"{path} does not start with '# '")


def test_relative_links_point_to_files() -> None:
    """Given the three files, when their links are read, then each relative link has a target."""
    for path in FILES:
        text = path.read_text(encoding="utf-8")
        for target in re.findall(r"\]\(([^)\s]+)\)", text):
            if target.startswith(("https://", "#")):
                continue
            if not (path.parent / target.split("#")[0]).exists():
                pytest.fail(f"{path.name} links to {target}, which does not exist")


def test_pyproject_has_the_url_keys() -> None:
    """Given pyproject.toml, when read, then project.urls has the keys with absolute URLs."""
    urls = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]["urls"]
    for key, value in URL_KEYS.items():
        if urls.get(key) != value:
            pytest.fail(f"project.urls {key} is {urls.get(key)!r}, not {value!r}")
    if not (ROOT / "CHANGELOG.md").is_file():
        pytest.fail("CHANGELOG.md is missing")


def test_readme_links_the_documents() -> None:
    """Given python/README.md, when read, then it links the three documents."""
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for name in NAMES:
        if f"{BASE}docs/{name}.md" not in readme:
            pytest.fail(f"python/README.md does not link {name}.md")


def test_no_repository_work_text() -> None:
    """Given the three files, when read, then they hold no text about work on the repository."""
    for path in FILES:
        text = path.read_text(encoding="utf-8")
        # Case matters: the name UnknownError holds the letters of one word in another case.
        words = ("factory-progress", "dev-0", "owner", "path/to/")
        found = [w for w in words if w in text or w.capitalize() in text]
        if found:
            pytest.fail(f"{path.name} holds {found}")


def blocks(path: Path) -> list[str]:
    """Return the python blocks of a file that do not start with '# not run'."""
    text = path.read_text(encoding="utf-8")
    found = re.findall(r"```python\n(.*?)```", text, re.DOTALL)
    return [b for b in found if not b.startswith("# not run")]


@pytest.mark.parametrize("name", ["python-install", "python-notes"])
def test_python_blocks_run(name: str) -> None:
    """Given each python block, when run with the gate environment, then it exits with 0."""
    found = blocks(ROOT / "docs" / f"{name}.md")
    if not found:
        pytest.fail(f"{name}.md has no python block")
    for code in found:
        done = subprocess.run(
            [sys.executable, "-B", "-"],
            input=code,
            capture_output=True,
            encoding="utf-8",
            check=False,
            timeout=30,
            env=os.environ,
        )
        if done.returncode != 0:
            pytest.fail(f"block failed in {name}.md:\n{code}\n{done.stderr}")
