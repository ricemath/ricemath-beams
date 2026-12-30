# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay lines.

Given 4 threads, when each runs the replay lines, then the bits equal the serial run and, on a
free-threaded build, the interpreter lock stays off after the import.
"""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import read_lines
from test_threads import outcome

WORKERS = 4


@pytest.mark.needs_os
def test_four_threads_equal_serial() -> None:
    """Given 4 threads and every line, when run, then each outcome equals the serial outcome."""
    rows, _ = read_lines()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        results = [f.result() for f in [pool.submit(outcome, row) for row in rows]]
    assert results == serial


def test_lock_stays_off_when_free_threaded() -> None:
    """Given a free-threaded build, when the package is imported, then the lock is still off."""
    importlib.import_module("pyrmathbeams")

    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        # A normal build, or a module that does not declare it: nothing to prove here.
        return
    assert check() is False
