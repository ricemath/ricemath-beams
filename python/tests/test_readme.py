# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI page python/README.md, then its example runs and its text is fit for PyPI."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def test_example_output_equals_the_readme() -> None:
    """Given the first python block, when run, then it prints the text block after it."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    if not found or not found.group(2).strip():
        pytest.fail("python/README.md has no python block followed by an output block")
    # Standard input keeps the working directory, so a relative PYTHONPATH stays correct.
    done = subprocess.run(
        [sys.executable, "-B", "-"],
        input=found.group(1),
        capture_output=True,
        encoding="utf-8",
        check=False,
        timeout=30,
    )
    if done.returncode != 0:
        pytest.fail(f"example failed: {done.stderr}")
    if done.stdout != found.group(2):
        pytest.fail(f"output differs:\n{done.stdout}\n--- README\n{found.group(2)}")


def test_sections_are_in_order() -> None:
    """Given the README, when read, then the title and the sections are in the PyPI order."""
    if not README.startswith("# pyrmathbeams\n"):
        pytest.fail("the first line is not # pyrmathbeams")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    if headings != expected:
        pytest.fail(f"sections are {headings}")
    if "pip install pyrmathbeams" not in README:
        pytest.fail("the install command is missing")


def test_pyproject_points_to_the_readme() -> None:
    """Given pyproject.toml, when read, then it names the README file and the project URLs."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]
    if project["readme"] != "README.md":
        pytest.fail(f"readme is {project['readme']!r}")
    missing = {"Homepage", "Documentation", "Repository", "Issues"} - set(project["urls"])
    if missing:
        pytest.fail(f"project.urls misses {missing}")
    if len(project["description"]) > 120:
        pytest.fail("the description has more than 120 characters")


def test_every_link_is_absolute() -> None:
    """Given the README, when its links are read, then each starts with https://."""
    # Inline links, reference definitions, HTML attributes and angle-bracket links.
    pattern = r"\]\(\s*([^)\s]+)|^\s*\[[^\]]+\]:\s*(\S+)|(?:href|src)=[\"']([^\"']*)|<(\w+:[^>]*)>"
    links = ["".join(m) for m in re.findall(pattern, README, re.MULTILINE)]
    bad = [link for link in links if not link.startswith("https://")]
    if not links or bad:
        pytest.fail(f"links that are not absolute: {bad}; links found: {len(links)}")


def test_no_repository_work_text() -> None:
    """Given the README, when read, then it holds no text about the work on the repository."""
    # Case matters: the name UnknownError holds the letters of one word in another case.
    found = [
        w
        for w in ("factory-progress", "dev-0", "owner", "path/to/")
        if w in README or w.capitalize() in README
    ]
    if found:
        pytest.fail(f"python/README.md holds {found}")
