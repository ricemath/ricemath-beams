# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the GIL on again in a free-threaded Python."""

import asyncio
import json
import os
import sys
import sysconfig
from pathlib import Path

import pyrmathbeams
import pytest

PROBE = Path(__file__).with_name("gil_probe.py")
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def gil_problem(*, before: bool, after: bool, free_threaded: bool) -> str | None:
    """Return the fault of a pair of GIL states, or None when the pair is right."""
    if free_threaded and (before or after):
        return f"a free-threaded Python has the GIL: before {before}, after {after}"
    if before != after:
        return f"the import changed the GIL: before {before}, after {after}"
    return None


async def run_probe(env: dict[str, str]) -> tuple[int, str, str]:
    """Run the probe in a fresh process and return its exit code, stdout and stderr."""
    pipe = asyncio.subprocess.PIPE
    proc = await asyncio.create_subprocess_exec(
        sys.executable, str(PROBE), env=env, stdout=pipe, stderr=pipe
    )
    out, err = await proc.communicate()
    return proc.returncode or 0, out.decode(), err.decode()


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is right."""
    folder = str(Path(pyrmathbeams.__file__).resolve().parent.parent)
    env = os.environ | {"PYTHONPATH": folder}
    code, out, err = asyncio.run(run_probe(env))
    assert code == 0, f"the probe failed:\n{err}"
    before, after = json.loads(out.splitlines()[-1])
    assert gil_problem(before=before, after=after, free_threaded=FREE_THREADED) is None


@pytest.mark.parametrize(
    "pair",
    [(False, True, False), (True, False, False), (True, True, True), (False, True, True)],
)
def test_wrong_pairs_are_found(pair: tuple[bool, bool, bool]) -> None:
    """Given a wrong pair of states, when it is compared, then the fault is named."""
    before, after, free_threaded = pair
    assert gil_problem(before=before, after=after, free_threaded=free_threaded)


def test_right_pairs_pass() -> None:
    """Given a right pair, when it is compared, then there is no fault."""
    assert gil_problem(before=True, after=True, free_threaded=False) is None
    assert gil_problem(before=False, after=False, free_threaded=True) is None
