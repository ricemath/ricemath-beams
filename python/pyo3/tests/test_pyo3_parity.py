# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, when both are called, then they agree."""

import array
import asyncio
import inspect
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pyrmathbeams
import pytest
from test_pyo3_errors import native, verify

ROOT = Path(__file__).resolve().parents[3]
# The ctypes functions of the source modules search, continuous extremes and influence deflection
# and slope, and the whole beam check, are not in the pyo3 module yet: a dependent continuation
# row adds them and removes
# them from this set.
PENDING = {"search_extremes", "continuous_extremes", "influence_deflection", "influence_slope"}
PENDING.add("beam_check")
PENDING |= {n + "_f32" for n in PENDING}
SPANS = ((4.0, 1.0, 0.0, 0.0), (5.0, 2.0, 3.0, 2.0), (3.0, 0.0, 1.0, 1.0))
MANY = [(1.0, 1.0, 0.0, 0.0)] * 17
NAMES = [n for n in pyrmathbeams.__all__ if n.islower() and callable(getattr(pyrmathbeams, n))]
# Rounded ratio and integer wrappers use the C exports kept by the extension,
# so they belong to the Python layer rather than the pyo3 callable inventory.
PYTHON_FORMS = {n for n in NAMES if n.endswith(("_ratio", "_i64"))}
PENDING |= PYTHON_FORMS
DONE = [n for n in NAMES if n not in PENDING]
# Calls per f64 name: valid inputs first, then inputs that the C library rejects.
OK = [("influence_reaction_a", 10.0, 2.5), ("influence_reaction_b", 10, 7.25)]
OK += [("influence_shear", 10.0, 4.0, 3.0), ("influence_moment", 10.0, 4.0, 6.0)]
OK += [("moving_max_moment_at", 30.0, 12.0, [10.0, 8.0], [4.0])]
OK += [("moving_max_moment", 30.0, (10.0, 8.0, 6.0), (4.0, 3.0)), ("continuous_span_ends", SPANS)]
OK += [("continuous_span_ends", [pyrmathbeams.SpanLoad(*SPANS[1])])]
OK += [("continuous_at", SPANS, 1, 2.0, 200.0, 3.0)]
BEAM = [
    (4.0, 2.0, 3.0, [(0, 1.5, 7.0)]),
    pyrmathbeams.StiffnessSpan(5.0, 2.0, 3.0, ((1, 1.0, 4.0),)),
]
BEAM += [(3.0, 2.0, 3.0, [(2, 0.5, 2.5, 2.0, 3.0)])]
NODES = [2, 1, 1, 0]
OK += [("stiffness_solve", BEAM, NODES), ("stiffness_at", BEAM, NODES, 1, 2.0)]
BAD = [("influence_reaction_a", -1.0, 0.0), ("influence_reaction_b", 10.0, 11.0)]
BAD += [("influence_shear", 10.0, 12.0, 3.0), ("influence_moment", 0.0, 1.0, 1.0)]
BAD += [("moving_max_moment_at", 30.0, 12.0, [10.0, 8.0], [])]
BAD += [("moving_max_moment_at", 30.0, 40.0, [10.0], []), ("moving_max_moment", 30.0, [], [])]
BAD += [("moving_max_moment", -3.0, [1.0], []), ("continuous_span_ends", [])]
BAD += [("continuous_span_ends", MANY), ("continuous_at", SPANS, 7, 1.0, 200.0, 3.0)]
BAD += [("continuous_at", MANY, 0, 1.0, 200.0, 3.0), ("continuous_at", SPANS, 0, 1.0, -2.0, 3.0)]

BAD += [("stiffness_solve", [], [1]), ("stiffness_solve", BEAM * 6, [1] * 19)]
BAD += [("stiffness_solve", BEAM, [1]), ("stiffness_solve", BEAM, [0, 0, 0, 0])]
BAD += [("stiffness_solve", BEAM, [3, 1, 1, 1]), ("stiffness_at", BEAM, NODES, 9, 1.0)]
BAD += [
    ("stiffness_at", BEAM, NODES, 0, 99.0),
    ("stiffness_at", [(4.0, 1.0, 1.0, [(7,)])], [1, 1], 0, 1.0),
]


def same(name: str, *args: object) -> tuple[str, object]:
    """Call one function on both layers and check that the outcomes (result or error) are equal."""
    caught = (TypeError, ValueError, ArithmeticError, pyrmathbeams.BeamsError, native().BeamsError)
    seen: list[tuple[str, object]] = []
    for layer in (native(), pyrmathbeams):
        try:
            seen.append(("ok", getattr(layer, name)(*args)))
        except caught as error:
            fields = {k: v for k, v in vars(error).items() if not k.startswith("_")}
            seen.append((type(error).__name__, (error.args, fields)))
    if seen[0] != seen[1]:
        pytest.fail(f"{name}{args}: pyo3 {seen[0]!r} != ctypes {seen[1]!r}")
    return seen[0]


def test_every_public_name_exists_in_both_and_float_forms_match() -> None:
    """Given both layers, then each public name and each f64 and f32 form exists in both."""
    module = native()
    verify(len(NAMES) == 30 + len(PYTHON_FORMS))
    verify(all(hasattr(module, n) != (n in PENDING) for n in NAMES))
    ours = {n for n in dir(module) if n.split("_f32")[0] in pyrmathbeams.__all__ and n.islower()}
    verify(ours == set(DONE) and all(n + "_f32" in ours for n in DONE if "_f32" not in n))


def test_signatures_are_equal() -> None:
    """Given each function, when signatures are compared, then names, kinds and defaults agree."""
    for name in DONE:
        ours, theirs = getattr(native(), name), getattr(pyrmathbeams, name)
        verify(getattr(ours, "__text_signature__", None) is not None)
        left, right = (inspect.signature(f).parameters.values() for f in (theirs, ours))
        verify(
            [(p.name, p.kind, p.default) for p in left]
            == [(p.name, p.kind, p.default) for p in right]
        )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_results_and_errors_are_the_same(suffix: str) -> None:
    """Given valid and rejected inputs, then both layers give the same result or error."""
    verify(all(same(name + suffix, *args)[0] == "ok" for name, *args in OK))
    verify(all(same(name + suffix, *args)[0] != "ok" for name, *args in BAD))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_buffer_protocol_inputs(suffix: str) -> None:
    """Given buffers as slice inputs, then results and errors equal the ctypes layer."""
    name, axles, spacings = "moving_max_moment" + suffix, [10.0, 8.0, 6.0], [4.0, 3.0]
    plain = same(name, 30.0, axles, spacings)
    for kind in ("d", "f"):
        a, s = array.array(kind, axles), array.array(kind, spacings)
        verify(same(name, 30.0, a, s) == plain == same(name, 30.0, memoryview(a), memoryview(s)))
    verify(same(name, 30.0, bytearray([10, 8, 6]), bytearray([4, 3]))[0] == "ok")
    strided = memoryview(array.array("d", [10.0, 0.0, 8.0, 0.0, 6.0]))[::2]
    verify(not strided.c_contiguous and same(name, 30.0, strided, spacings) == plain)
    verify(same(name, 30.0, ["a", "b"], [1.0])[0] == same(name, 30.0, 5.0, [1.0])[0] == "TypeError")


def test_gil_is_released_around_pure_math() -> None:
    """Given pure-math functions, when two threads call them, then results equal one thread."""
    module = native()
    calls = [(module.moving_max_moment, 100.0, array.array("d", [1.0] * 60), [0.5] * 59)]
    calls.append((module.continuous_at, SPANS, 1, 2.0, 200.0, 3.0))
    with ThreadPoolExecutor(max_workers=2) as pool:
        for f, *args in calls:
            want = f(*args)
            verify(
                [j.result(timeout=50) for j in [pool.submit(f, *args) for _ in range(6)]]
                == [want] * 6
            )


def test_stubs_match_the_module() -> None:
    """Given the stubs, then each pyo3 function has a stub and mypy --strict reports no error."""
    stub = (ROOT / "python" / "pyrmathbeams" / "_native_pyo3.pyi").read_text()
    verify(all(f"def {n}(" in stub or f"\n{n} = " in stub for n in DONE))
    executable = shutil.which("mypy")
    if executable is not None:
        command = [executable]
    else:
        try:
            __import__("mypy")
        except ImportError:
            pytest.skip("mypy is not installed")
        command = [sys.executable, "-m", "mypy"]

    async def check_types() -> tuple[int, bytes, bytes]:
        process = await asyncio.create_subprocess_exec(
            *command,
            "--strict",
            "--no-incremental",
            "python/pyrmathbeams",
            cwd=ROOT,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        try:
            stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=55)
        except TimeoutError:
            process.kill()
            await process.wait()
            raise
        return process.returncode or 0, stdout, stderr

    status, stdout, stderr = asyncio.run(check_types())
    if status:
        pytest.fail(stdout.decode() + stderr.decode())
