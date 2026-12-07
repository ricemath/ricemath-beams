# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 module, when it maps C statuses, then it raises what the ctypes layer raises."""

import importlib
import importlib.machinery
import json
import os
import re
import shutil
import subprocess
from pathlib import Path
from types import ModuleType

import pyrmbeams
import pytest
from pyrmbeams import _errors
from pyrmbeams._native import Detail

ROOT = Path(__file__).resolve().parents[3]
KNOWN = range(1, 7)
UNKNOWN = (7, 8, 99, 255, -1, 256, 512 + 99)
DETAIL = {"field": "span", "reason": "is not greater than 0", "expected": 3, "found": 2}


def verify(condition: object) -> None:
    """Fail with pytest when an observed contract does not hold."""
    if not condition:
        pytest.fail("pyo3 error contract failed")


def native() -> ModuleType:
    """Import pyrmbeams._native_pyo3 from the folder that the gate names."""
    folder = os.environ["RICEMATH_BEAMS_PYO3"]
    if folder not in pyrmbeams.__path__:
        pyrmbeams.__path__.append(folder)
    return importlib.import_module("pyrmbeams._native_pyo3")


def ctypes_error(status: int, detail: dict) -> _errors.BeamsError:
    """Return the exception that the ctypes layer raises for a status and a detail record."""
    record = Detail(
        field=detail.get("field", "").encode(), reason=detail.get("reason", "").encode()
    )
    for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
        if name in detail:
            setattr(record, name, detail[name])
            record.set |= 1 << bit
    with pytest.raises(_errors.BeamsError) as caught:
        _errors.check(status, record)
    return caught.value


def pyo3_error(status: int, detail: dict) -> Exception:
    """Return the exception that the pyo3 module raises for a status and a detail record."""
    module = native()
    with pytest.raises(module.BeamsError) as caught:
        module.check(status, **detail)
    return caught.value


def same(left: Exception, right: Exception) -> None:
    """Check one class name, one argument tuple and one field set."""
    verify(type(left).__name__ == type(right).__name__)
    verify(left.args == right.args)
    verify(vars(left) == vars(right))


def test_pyo3_package_is_excluded_from_the_root_workspace() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    out = subprocess.run(
        [
            shutil.which("cargo") or "cargo",
            "metadata",
            "--offline",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    ).stdout
    members = json.loads(out)["workspace_members"]
    verify(members)
    verify(not any("pyrmbeams-pyo3" in m or "python/pyo3" in m for m in members))


def test_native_module_builds_and_imports() -> None:
    """Given the debug build, when imported, then the module loads with the abi3 tag."""
    module = native()
    verify(module.__name__ == "pyrmbeams._native_pyo3")
    verify(module.__file__.endswith(".abi3.so"))
    verify(".abi3.so" in importlib.machinery.EXTENSION_SUFFIXES)
    verify(module.ABI_TAG == "cp311-abi3")


def test_error_classes_match_the_ctypes_layer() -> None:
    """Given both layers, when the classes are compared, then names, bases and fields agree."""
    module = native()
    verify([c.__name__ for c in module.ERRORS] == [c.__name__ for c in _errors.ERRORS])
    for theirs in _errors.ERRORS:
        ours = getattr(module, theirs.__name__)
        verify(ours.__module__ == "pyrmbeams._native_pyo3")
        verify([b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__])
        verify([b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__])
    for status in KNOWN:
        same(pyo3_error(status, DETAIL), ctypes_error(status, DETAIL))
        same(pyo3_error(status, {}), ctypes_error(status, {}))


def test_status_maps_to_the_same_class() -> None:
    """Given each mapped status, with and without a position, then class and status agree."""
    module = native()
    for kind in KNOWN:
        for position in range(4):
            status = kind + 256 * position
            ours, theirs = pyo3_error(status, DETAIL), ctypes_error(status, DETAIL)
            same(ours, theirs)
            verify(ours.status == theirs.status == status)
            verify(isinstance(ours, module.ERRORS[kind]))
    verify(module.check(0) is None)


def test_core_errors_map_to_the_ctypes_class() -> None:
    """Given each crate error, when raised by pyo3, then it equals the C status result."""
    cases = (
        ("invalid_input", 1, {"name": "span", "reason": "is not greater than 0"}),
        ("length_mismatch", 2, {"name": "spacings", "expected": 3, "found": 2}),
        ("no_value", 3, {"reason": "overflow"}),
    )
    module = native()
    for variant, status, detail in cases:
        with pytest.raises(module.BeamsError) as caught:
            module.raise_core_error(variant, **detail)
        record = {("field" if k == "name" else k): v for k, v in detail.items()}
        same(caught.value, ctypes_error(status, record))
    with pytest.raises(ValueError, match="unknown variant"):
        module.raise_core_error("other")


def test_unknown_status_uses_the_fallback_class() -> None:
    """Given an unknown status, when mapped, then the fallback class equals the ctypes one."""
    for status in UNKNOWN:
        ours, theirs = pyo3_error(status, DETAIL), ctypes_error(status, DETAIL)
        same(ours, theirs)
        verify(ours.status == status)


def test_lints_pass_and_no_unsafe() -> None:
    """Given the package source, when searched, then no unsafe exists and the lints are copied."""
    for path in (ROOT / "python" / "pyo3" / "src").rglob("*.rs"):
        verify(not re.search(r"\bunsafe\b", path.read_text()))
    root = (ROOT / "Cargo.toml").read_text()
    copied = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text()
    lints = root[root.index("[workspace.lints.rust]") : root.index("\n[lints]")]
    verify(lints.replace("[workspace.lints.", "[lints.").strip() in copied)
