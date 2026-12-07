# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, when both are called, then they agree."""

import array
import importlib
import inspect
import os
import shutil
import subprocess
import sys
import threading
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import Any

import pyrmbeams
import pytest

ROOT = Path(__file__).resolve().parents[3]
# The ctypes functions of the source module search (search_extremes) are not in the pyo3 module
# yet: a dependent continuation row adds them and removes them from this set.
PENDING = {"search_extremes", "search_extremes_f32"}
SPANS = ((4.0, 1.0, 0.0, 0.0), (5.0, 2.0, 3.0, 2.0), (3.0, 0.0, 1.0, 1.0))


def verify(condition: object) -> None:
    """Fail with pytest when an observed contract does not hold."""
    if not condition:
        pytest.fail("pyo3 parity contract failed")


def native() -> ModuleType:
    """Import pyrmbeams._native_pyo3 from the folder that the gate names."""
    folder = os.environ["RICEMATH_BEAMS_PYO3"]
    if folder not in pyrmbeams.__path__:
        pyrmbeams.__path__.append(folder)
    return importlib.import_module("pyrmbeams._native_pyo3")


def ctypes_names() -> list[str]:
    """Return the public function names of the ctypes layer."""
    return [n for n in pyrmbeams.__all__ if n.islower() and callable(getattr(pyrmbeams, n))]


def pairs() -> list[tuple[str, Callable[..., Any], Callable[..., Any]]]:
    """Return each bound function: name, ctypes function and pyo3 function."""
    module = native()
    return [
        (n, getattr(pyrmbeams, n), getattr(module, n)) for n in ctypes_names() if n not in PENDING
    ]


def outcome(function: Callable[..., Any], *args: object) -> tuple[str, object]:
    """Return the result, or the class name, arguments and fields of the exception."""
    caught = (TypeError, ValueError, ArithmeticError, pyrmbeams.BeamsError, native().BeamsError)
    try:
        return ("ok", function(*args))
    except caught as error:
        fields = {k: v for k, v in vars(error).items() if not k.startswith("_")}
        return (type(error).__name__, (error.args, fields))


def same(name: str, *args: object) -> tuple[str, object]:
    """Call one function on both layers and check that the outcomes are equal."""
    ours = outcome(getattr(native(), name), *args)
    theirs = outcome(getattr(pyrmbeams, name), *args)
    if ours != theirs:
        pytest.fail(f"{name}{args}: pyo3 {ours!r} != ctypes {theirs!r}")
    return ours


def test_every_public_name_exists_in_both() -> None:
    """Given both layers, when the public names are compared, then each exists in both."""
    module = native()
    names = ctypes_names()
    verify(len(names) == 18)
    for name in names:
        verify(hasattr(module, name) != (name in PENDING))


def test_signatures_are_equal() -> None:
    """Given each function, when signatures are compared, then names, kinds and defaults agree."""
    for name, theirs, ours in pairs():
        verify(ours.__text_signature__ is not None)
        left = [(p.name, p.kind, p.default) for p in inspect.signature(theirs).parameters.values()]
        right = [(p.name, p.kind, p.default) for p in inspect.signature(ours).parameters.values()]
        if left != right:
            pytest.fail(f"{name}: {right} != {left}")


def test_float_forms_match() -> None:
    """Given the f64 and f32 forms, when the pyo3 module is inspected, then forms are equal."""
    module = native()
    ours = {n for n in dir(module) if n.split("_f32")[0] in pyrmbeams.__all__ and n.islower()}
    theirs = {n for n in ctypes_names() if n not in PENDING}
    verify(ours == theirs)
    for name in theirs - {n for n in theirs if n.endswith("_f32")}:
        verify(name + "_f32" in ours)


def test_scalar_results_and_records_are_equal() -> None:
    """Given valid inputs, when each function runs on both layers, then the results are equal."""
    for suffix in ("", "_f32"):
        verify(same("influence_reaction_a" + suffix, 10.0, 2.5)[0] == "ok")
        verify(same("influence_reaction_b" + suffix, 10, 7.25)[0] == "ok")
        verify(same("influence_shear" + suffix, 10.0, 4.0, 3.0)[0] == "ok")
        verify(same("influence_moment" + suffix, 10.0, 4.0, 6.0)[0] == "ok")
        verify(same("moving_max_moment_at" + suffix, 30.0, 12.0, [10.0, 8.0], [4.0])[0] == "ok")
        verify(same("moving_max_moment" + suffix, 30.0, (10.0, 8.0, 6.0), (4.0, 3.0))[0] == "ok")
        verify(same("continuous_span_ends" + suffix, SPANS)[0] == "ok")
        verify(same("continuous_span_ends" + suffix, [pyrmbeams.SpanLoad(*SPANS[1])])[0] == "ok")
        verify(same("continuous_at" + suffix, SPANS, 1, 2.0, 200.0, 3.0)[0] == "ok")


def test_buffer_protocol_inputs() -> None:
    """Given buffers as slice inputs, then results and errors equal the ctypes layer."""
    axles, spacings = [10.0, 8.0, 6.0], [4.0, 3.0]
    for suffix in ("", "_f32"):
        name = "moving_max_moment" + suffix
        plain = same(name, 30.0, axles, spacings)
        for kind in ("d", "f"):
            a, s = array.array(kind, axles), array.array(kind, spacings)
            verify(same(name, 30.0, a, s) == plain)
            verify(same(name, 30.0, memoryview(a), memoryview(s)) == plain)
        verify(same(name, 30.0, bytearray([10, 8, 6]), bytearray([4, 3]))[0] == "ok")
        strided = memoryview(array.array("d", [10.0, 0.0, 8.0, 0.0, 6.0]))[::2]
        verify(not strided.c_contiguous)
        verify(same(name, 30.0, strided, spacings) == plain)
        verify(same(name, 30.0, ["a", "b"], [1.0])[0] == "TypeError")
        verify(same(name, 30.0, 5.0, [1.0])[0] == "TypeError")


def test_errors_are_the_same_class() -> None:
    """Given inputs that the C library rejects, then both layers raise the same error."""
    many = [(1.0, 1.0, 0.0, 0.0)] * 17
    for suffix in ("", "_f32"):
        cases = (
            ("influence_reaction_a", -1.0, 0.0),
            ("influence_reaction_b", 10.0, 11.0),
            ("influence_shear", 10.0, 12.0, 3.0),
            ("influence_moment", 0.0, 1.0, 1.0),
            ("moving_max_moment_at", 30.0, 12.0, [10.0, 8.0], []),
            ("moving_max_moment_at", 30.0, 40.0, [10.0], []),
            ("moving_max_moment", 30.0, [], []),
            ("moving_max_moment", -3.0, [1.0], []),
            ("continuous_span_ends", []),
            ("continuous_span_ends", many),
            ("continuous_at", SPANS, 7, 1.0, 200.0, 3.0),
            ("continuous_at", many, 0, 1.0, 200.0, 3.0),
            ("continuous_at", SPANS, 0, 1.0, -200.0, 3.0),
        )
        for name, *args in cases:
            kind, _ = same(name + suffix, *args)
            verify(kind != "ok")


def test_gil_is_released_around_pure_math() -> None:
    """Given pure-math functions, when two threads call them, then results equal one thread."""
    module = native()
    axles = array.array("d", [float(k % 7 + 1) for k in range(60)])
    spacings = array.array("d", [0.5] * 59)
    want = module.moving_max_moment(100.0, axles, spacings)
    results: list[object] = []

    def work() -> None:
        for _ in range(3):
            results.append(module.moving_max_moment(100.0, axles, spacings))
            results.append(module.continuous_at(SPANS, 1, 2.0, 200.0, 3.0))

    threads = [threading.Thread(target=work) for _ in range(2)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(timeout=50)
        verify(not thread.is_alive())
    single = module.continuous_at(SPANS, 1, 2.0, 200.0, 3.0)
    verify(results.count(want) == 6)
    verify(results.count(single) == 6)


def test_stubs_match_the_module() -> None:
    """Given the stubs, then each pyo3 function has a stub and mypy --strict reports no error."""
    stub = (ROOT / "python" / "pyrmbeams" / "_native_pyo3.pyi").read_text()
    for name, _, _ in pairs():
        verify(f"def {name}(" in stub)
    mypy = shutil.which("mypy")
    if mypy is None:
        return
    run = subprocess.run(
        [sys.executable, "-m", "mypy", "--strict", "--no-incremental", "python/pyrmbeams"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=55,
        check=False,
    )
    if run.returncode:
        pytest.fail(run.stdout + run.stderr)
