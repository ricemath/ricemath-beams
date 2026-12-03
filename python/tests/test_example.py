#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the example, when run, then its output equals docs/python.md and the C example block."""

import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_beams as beams

ROOT = Path(__file__).resolve().parents[2]


def block(path: str, marker: str) -> str:
    """Return the text block that follows a marker line of a document."""
    text = (ROOT / path).read_text()
    found = re.search(re.escape(marker) + r"\n```text\n(.*?)```", text, re.DOTALL)
    if not found or not found.group(1).strip():
        pytest.fail(f"{path}: no text block after {marker}")
    return found.group(1)


def test_example_output_equals_documents() -> None:
    """Given the example, when run, then output equals the python block and the C block."""
    done = subprocess.run(
        [sys.executable, "-m", "examples.example"],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
        cwd=ROOT / "python",
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
    )
    if done.returncode != 0:
        pytest.fail(f"example failed: {done.stderr}")
    marker = "<!-- expected output of python/examples/example.py -->"
    python_block = block("docs/python.md", marker)
    c_block = block("docs/c-api.md", "<!-- expected output of capi/examples/example.c -->")
    if done.stdout != python_block or python_block != c_block:
        shown = f"{done.stdout}\n--- python.md\n{python_block}\n--- c-api.md\n{c_block}"
        pytest.fail(f"output differs:\n{shown}")


def test_api_table_names_every_public_name() -> None:
    """Given docs/python.md, when read, then the API table names every name of __all__."""
    text = (ROOT / "docs/python.md").read_text()
    missing = [n for n in beams.__all__ if f"`{n}`" not in text]
    if missing:
        pytest.fail(f"names missing from docs/python.md: {missing}")
