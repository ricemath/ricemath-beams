# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI page python/README.md, then its examples run and its text is fit for PyPI."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
FUNCTIONS = [
    "influence_reaction_a",
    "influence_reaction_b",
    "influence_shear",
    "influence_moment",
    "moving_max_moment_at",
    "moving_max_moment",
    "continuous_span_ends",
    "continuous_at",
    "search_extremes",
]
FORMS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
PAIRS = re.findall(
    r"```python\n((?:(?!```).)*)```\s*It prints:\s*```text\n(.*?)```", README, re.DOTALL
)


def test_there_is_an_output_block_for_every_python_block() -> None:
    """Given the README, when counted, then each python block has an output block after it."""
    blocks = README.count("```python\n")
    # One block only shows the import line.
    if len(PAIRS) < len(FUNCTIONS) + 3 or len(PAIRS) != blocks - 1:
        pytest.fail(f"{blocks} python blocks, {len(PAIRS)} with an output block")


@pytest.mark.parametrize("index", range(len(PAIRS)))
def test_example_output_equals_the_readme(index: int) -> None:
    """Given a python block, when run, then it prints the text block after it."""
    code, expected = PAIRS[index]
    # Standard input keeps the working directory, so a relative PYTHONPATH stays correct.
    done = subprocess.run(
        [sys.executable, "-B", "-"],
        input=code,
        capture_output=True,
        encoding="utf-8",
        check=False,
        timeout=30,
    )
    if done.returncode != 0:
        pytest.fail(f"example failed: {done.stderr}")
    if not expected.strip() or done.stdout != expected:
        pytest.fail(f"output differs:\n{done.stdout}\n--- README\n{expected}")


def test_sections_are_in_order() -> None:
    """Given the README, when read, then the title and the sections are in the PyPI order."""
    if not README.startswith("# pyrmathbeams\n"):
        pytest.fail("the first line is not # pyrmathbeams")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    if headings != expected:
        pytest.fail(f"sections are {headings}")
    if "pip install pyrmathbeams" not in README:
        pytest.fail("the install command is missing")
    if README.rstrip().splitlines()[-1] != "<!-- user-page -->":
        pytest.fail("the page does not end with the user-page line")


def test_each_function_has_a_full_section() -> None:
    """Given the README, when read, then each function has a section of the full form."""
    stub = (ROOT / "python/pyrmathbeams/__init__.pyi").read_text(encoding="utf-8")
    public = [
        n
        for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE)
        if not n.endswith("_f32")
    ]
    if sorted(public) != sorted(FUNCTIONS):
        pytest.fail(f"the stub has {public}")
    for name in FUNCTIONS:
        found = re.search(
            rf"^### `{name}`$(.*?)(?=^#{{1,3}} )", README, re.MULTILINE | re.DOTALL
        )
        if not found:
            pytest.fail(f"no section for {name}")
        body = found.group(1)
        for label in FORMS:
            if f"**{label}:**" not in body:
                pytest.fail(f"{name} has no {label}")
        if f"{name}_f32" not in body or f"](#{name})" not in README:
            pytest.fail(f"{name}: no _f32 form named or no index link")


def test_pyproject_points_to_the_readme() -> None:
    """Given pyproject.toml, when read, then it names the README file and the project URLs."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]
    if project["readme"] != "README.md":
        pytest.fail(f"readme is {project['readme']!r}")
    base = "https://github.com/ricemath/ricemath-beams"
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        if not project["urls"].get(key, "").startswith(base):
            pytest.fail(f"project.urls {key} is {project['urls'].get(key)!r}")
    if project["urls"]["Repository"] != base:
        pytest.fail("the Repository URL is wrong")
    if len(project["description"]) > 120 or not project["keywords"]:
        pytest.fail("the description is too long or the keywords are missing")
    if any(c.startswith("License ::") for c in project["classifiers"]):
        pytest.fail("a licence classifier with a licence expression")


def test_every_link_is_absolute_or_in_page() -> None:
    """Given the README, when its links are read, then each is https:// or a # link."""
    # Inline links, reference definitions, HTML attributes and angle-bracket links.
    pattern = r"\]\(\s*([^)\s]+)|^\s*\[[^\]]+\]:\s*(\S+)|(?:href|src)=[\"']([^\"']*)|<(\w+:[^>]*)>"
    links = ["".join(m) for m in re.findall(pattern, README, re.MULTILINE)]
    bad = [link for link in links if not link.startswith(("https://", "#"))]
    if not links or bad:
        pytest.fail(f"links that are not absolute: {bad}; links found: {len(links)}")
    anchors = set(re.findall(r"^#{2,3} `?([\w ]+)`?$", README, re.MULTILINE))
    for link in links:
        if link.startswith("#") and link[1:] not in anchors:
            pytest.fail(f"the in-page link {link} has no heading")


def test_no_repository_work_text() -> None:
    """Given the README, when read, then it holds no text about the work on the repository."""
    # Case matters: the name UnknownError holds the letters of one word in another case.
    found = [
        w
        for w in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3")
        if w in README or w.capitalize() in README
    ]
    if found:
        pytest.fail(f"python/README.md holds {found}")
