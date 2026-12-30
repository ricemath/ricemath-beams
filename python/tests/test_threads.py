#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given 8 threads that run every function, when compared with a serial run, then bits are equal."""

from concurrent.futures import ThreadPoolExecutor

import pyrmathbeams as beams
import pytest
from test_replay import call, flat, read_lines, to_hex

REPEATS = 4
WORKERS = 8


def outcome(row: list[str]) -> tuple:
    """Return the value bits of one call, or the class, status and name of its error."""
    try:
        return ("value", to_hex(flat(call(row))))
    except beams.BeamsError as error:
        return ("error", type(error), error.status, error.name)


@pytest.mark.needs_os
def test_threads_equal_serial() -> None:
    """Given 8 threads and 4 runs of each line, when run, then each equals the serial outcome."""
    # The C library has no state, each call makes its own detail struct, and ctypes releases the
    # interpreter lock during a foreign call, so the calls overlap without any shared data.
    rows, _ = read_lines()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        futures = [pool.submit(outcome, row) for _ in range(REPEATS) for row in rows]
        results = [f.result() for f in futures]
    differences = [
        (rows[k % len(rows)][:4], got)
        for k, got in enumerate(results)
        if got != serial[k % len(rows)]
    ]
    if differences:
        pytest.fail(f"{len(differences)} threaded calls differ; first: {differences[0]}")
    if len(results) != REPEATS * len(rows):
        pytest.fail("a threaded call is missing")
