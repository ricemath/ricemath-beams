# Copyright (c) 2026 Kevin J. Rice
"""Given the wheel built by maturin and installed in a fresh virtual environment, then it works.

The gate runs this file in its wheel step, against the installed wheel, with the environment
variables RICEMATH_BEAMS_WHEEL (the wheel file) and RICEMATH_BEAMS_ROOT (the repository).
"""

import importlib
import inspect
import os
import sys
import zipfile
from pathlib import Path
from types import ModuleType
from typing import cast

import pyrmathbeams
import pytest
from pyrmathbeams import _functions

ROOT = Path(os.environ.get("RICEMATH_BEAMS_ROOT", Path(__file__).resolve().parents[2]))
# The functions of the fixture replay (python/tests/test_replay.py) with a public Python name.
REPLAYED = [
    *("influence_reaction_a", "influence_reaction_b", "influence_shear", "influence_moment"),
    *("moving_max_moment_at", "moving_max_moment", "continuous_span_ends", "continuous_at"),
    *("stiffness_solve", "stiffness_at"),
]


def verify(condition: object, message: str) -> None:
    """Fail with pytest and the message when an observed contract does not hold."""
    if not condition:
        pytest.fail(message)


def innermost(function: object) -> object:
    """Follow the __wrapped__ chain to the function that does the work."""
    while (inner := getattr(function, "__wrapped__", None)) is not None:
        function = inner
    return function


def compiled() -> ModuleType:
    """Return the compiled module in use, or fail."""
    module = sys.modules.get("pyrmathbeams._native_pyo3")
    if module is None:
        pytest.fail("pyrmathbeams._native_pyo3 is not imported")
    return module


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathbeams is imported, then _native_pyo3 is in use."""
    module = compiled()
    location = module.__file__
    if location is None:
        pytest.fail("pyrmathbeams._native_pyo3 has no file location")
    origin = Path(location)
    backend = vars(pyrmathbeams)["_BACKEND"]
    verify(backend == "pyo3", f"backend is {backend}")
    verify(".abi3." in origin.name, f"{origin} is not an abi3 extension")
    verify(ROOT / "python" not in origin.parents, f"{origin} is not the installed module")
    verify(
        ROOT / "python" not in Path(pyrmathbeams.__file__).parents,
        "the repository copy is used",
    )


def test_fallback_to_the_ctypes_layer() -> None:
    """Given _native_pyo3 cannot be imported, when pyrmathbeams is imported, then ctypes is used."""
    saved = {k: v for k, v in sys.modules.items() if k.split(".")[0] == "pyrmathbeams"}
    for name in saved:
        del sys.modules[name]
    # A None entry in sys.modules makes the import raise ImportError (documented import behaviour).
    sys.modules["pyrmathbeams._native_pyo3"] = cast("ModuleType", None)
    try:
        fallback = importlib.import_module("pyrmathbeams")
    finally:
        for name in [k for k in sys.modules if k.split(".")[0] == "pyrmathbeams"]:
            del sys.modules[name]
        sys.modules.update(saved)
    missing = [n for n in pyrmathbeams.__all__ if not hasattr(fallback, n)]
    verify(vars(fallback)["_BACKEND"] == "ctypes", "the fallback does not use ctypes")
    verify(not missing, f"names missing in the ctypes fallback: {missing}")
    verify(
        not hasattr(innermost(fallback.influence_moment), "__wrapped__"),
        "influence_moment is not ctypes",
    )
    verify(
        innermost(fallback.influence_moment) is not innermost(pyrmathbeams.influence_moment),
        "influence_moment is not ctypes",
    )
    verify(
        fallback.influence_moment(10.0, 4.0, 6.0) == pyrmathbeams.influence_moment(10.0, 4.0, 6.0),
        "ctypes and pyo3 results differ",
    )


def test_replay_runs_through_the_pyo3_module() -> None:
    """Given the installed wheel, when the replay calls each function, then pyo3 answers it."""
    module = compiled()
    for name in REPLAYED:
        for full in (name, name + "_f32"):
            wrapped = innermost(getattr(pyrmathbeams, full))
            verify(wrapped is getattr(module, full), f"{full} is not the pyo3 function")


def test_names_signatures_and_error_classes_match_the_ctypes_layer() -> None:
    """Given both layers, then each name has one signature and raises the same error class."""
    module = compiled()
    for name in REPLAYED:
        for suffix in ("", "_f32"):
            ours = getattr(pyrmathbeams, name + suffix)
            theirs = _functions.factory(name, suffix)
            left, right = inspect.signature(ours), inspect.signature(theirs)
            verify(list(left.parameters) == list(right.parameters), f"{name}{suffix}: {left}")
            verify(hasattr(module, name + suffix), f"{name}{suffix} missing in pyo3")
    for layer in (pyrmathbeams.influence_moment, _functions.factory("influence_moment")):
        with pytest.raises(pyrmathbeams.InvalidInputError) as caught:
            layer(0.0, 1.0, 1.0)
        verify(type(caught.value) is pyrmathbeams.InvalidInputError, repr(caught.value))
    errors = []
    for layer in (pyrmathbeams.influence_moment, _functions.factory("influence_moment")):
        try:
            layer(0.0, 1.0, 1.0)
        except pyrmathbeams.BeamsError as error:
            errors.append((type(error), error.args, vars(error)))
    verify(len(errors) == 2 and errors[0] == errors[1], repr(errors))


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    wheel = Path(os.environ["RICEMATH_BEAMS_WHEEL"])
    verify("-cp311-abi3-" in wheel.name, f"{wheel.name} is not an abi3 wheel")
    names = zipfile.ZipFile(wheel).namelist()
    verify(
        any(n.startswith("pyrmathbeams/_native_pyo3.") and "abi3" in n for n in names)
        or "pyrmathbeams/_native_pyo3.pyd" in names,
        f"no pyo3 module in {names}",
    )
    for part in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "py.typed"):
        verify(f"pyrmathbeams/{part}" in names, f"no pyrmathbeams/{part} in the wheel")
    verify(
        any(n.startswith("pyrmathbeams/_lib/") for n in names),
        "no C library in pyrmathbeams/_lib/",
    )


def test_workflow_builds_and_publishes_by_trusted_publishing() -> None:
    """Given the wheel workflow, when read, then publishing is trusted publishing."""
    workflows = ROOT / ".github/workflows"
    caller = (workflows / "wheels.yml").read_text()
    build, publish = caller.split("\n  publish:\n", 1)
    shared = (workflows / "platform-wheels.yml").read_text()
    verify(
        "uses: ./.github/workflows/platform-wheels.yml" in caller,
        "wheels.yml does not call platform-wheels.yml",
    )
    verify(
        "needs: [wheels, pyodide]" in publish,
        "publish does not need the platform-wheels call and the pyodide job",
    )
    verify("maturin-action@" in shared, "platform-wheels does not build with maturin")
    verify(
        "cibuildwheel" not in caller.split("\n  # Pyodide (", 1)[0],
        "wheels.yml uses cibuildwheel outside the pyodide job",
    )
    verify("cibuildwheel" not in publish, "publish uses cibuildwheel")
    verify("uses: ricemath/" not in caller, "wheels.yml calls another repository")
    verify(
        "pypa/gh-action-pypi-publish@" in publish,
        "wheels.yml has no trusted publish step",
    )
    verify("pypa/gh-action-pypi-publish@" not in build, "build job publishes")
    verify("id-token:" not in build, "build job requests an identity token")
    for text in (build, publish):
        lowered = text.lower()
        for word in ("secrets.", "twine", "pypi_token", "upload-release"):
            verify(word not in lowered, f"wheel workflow has {word}")


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the overhead note."""
    text = (ROOT / "docs/python.md").read_text()
    verify("pyrmathbeams._native_pyo3" in text, "docs/python.md does not name the compiled module")
    verify("call overhead" in text.lower(), "docs/python.md has no call-overhead note")
