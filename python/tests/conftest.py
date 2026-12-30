# Copyright (c) 2026 Kevin J. Rice
"""Skip the tests that need threads, processes or a compiler when Python runs in Pyodide."""

import sys

import pytest


def pytest_collection_modifyitems(items: list[pytest.Item]) -> None:  # noqa: vulture hook
    """Skip each test with the marker needs_os on Emscripten, with the reason."""
    if sys.platform != "emscripten":
        return
    skip = pytest.mark.skip(reason="Pyodide has no threads, processes or compiler")
    for item in items:
        if "needs_os" in item.keywords:
            item.add_marker(skip)
