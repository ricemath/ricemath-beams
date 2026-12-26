#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust results, when Python calls C, then all bits and errors survive."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathbeams as beams
import pytest


def verify(condition: object) -> None:
    """Fail with pytest when an observed contract does not hold."""
    if not condition:
        pytest.fail("binding contract failed")


ROOT = Path(__file__).resolve().parents[2]


def cases() -> list[tuple]:
    """Read hex bit patterns from one run of the Rust core, never typed reference values."""
    rows = []
    for line in Path(os.environ["RICEMATH_BEAMS_RESULTS"]).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, what, number, args, status, result, _ = line.split("\t")
        search = name == "simple_couple" and what == "extremes"
        public = "search_extremes" if search else name
        if status != "0" or public not in beams.__all__:
            continue
        values = [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")]
        if search:
            values = [(beams.BeamKind.SIMPLE_COUPLE, values[:3]), *values[3:], [values[1]]]
        elif name.startswith("moving"):
            offset = 2 if name.endswith("_at") else 1
            n, ns = map(int, values[offset : offset + 2])
            tail = values[offset + 2 :]
            values = [*values[:offset], tail[:n], tail[n : n + ns]]
        elif name.startswith("continuous"):
            n = int(values[0])
            values = [[values[k : k + 4] for k in range(1, 4 * n + 1, 4)], *values[4 * n + 1 :]]
            if name.endswith("_at"):
                values[1] = int(values[1])
        suffix = "_f32" if precision == "f32" else ""
        rows.append((public + suffix, values, result, precision, number))
    return rows


@pytest.mark.parametrize(("name", "args", "result", "precision", "_number"), cases())
def test_core_bits(name: str, args: list, result: str, precision: str, _number: str) -> None:
    """Given each fixture input, when called, then results retain Rust core bits."""
    actual = getattr(beams, name)(*args)
    records = actual if isinstance(actual, tuple) else (actual,)
    values = [v for r in records for v in ([r] if isinstance(r, float) else vars(r).values())]
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in result.split(",")]
    fmt = "<f" if precision == "f32" else "<d"
    verify([struct.pack(fmt, v) for v in values] == [struct.pack(fmt, v) for v in expected])


def test_package_contract() -> None:
    """Given exports, when inspected, then stubs, signatures and version match."""
    body = ast.parse((ROOT / "python/pyrmathbeams/__init__.pyi").read_text()).body
    functions = {n.name: n for n in body if isinstance(n, ast.FunctionDef)}
    classes = {n.name for n in body if isinstance(n, ast.ClassDef)}
    for name in beams.__all__:
        verify(name in functions or name in classes)
        if name in functions:
            parameters = list(inspect.signature(getattr(beams, name)).parameters)
            arguments = functions[name].args
            names = [a.arg for a in arguments.posonlyargs + arguments.args + arguments.kwonlyargs]
            verify(parameters == names)
    verify(f'version = "{beams.__version__}"' in (ROOT / "Cargo.toml").read_text())


BAD = [
    ("influence_shear", (-1.0, 0.0, 0.0)),
    ("moving_max_moment", (-1.0, [1.0], [])),
    ("search_extremes", ((beams.BeamKind.SIMPLE_COUPLE, [-1.0, 1.0, 0.0, 0.0]), 1.0, 1.0, [0.5])),
    ("continuous_span_ends", ([(-1.0, 0.0, 0.0, 0.0)],)),
]


@pytest.mark.parametrize(("name", "args"), BAD)
def test_error_fields(name: str, args: tuple) -> None:
    """Given invalid input, when called, then the class carries the C status and detail."""
    with pytest.raises(beams.BeamsError) as caught:
        getattr(beams, name)(*args)
    error = caught.value
    verify(isinstance(error, ValueError | ArithmeticError))
    verify(error.kind == error.status & 255 and error.name and error.reason)
    verify(error.position == ((error.status >> 8) - 1 if error.status >> 8 else None))


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the loader names all three paths."""
    missing = tmp_path / "absent.so"
    process = subprocess.run(
        [sys.executable, "-c", "import pyrmathbeams"],
        env=os.environ | {"RICEMATH_BEAMS_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    verify(process.returncode != 0)
    verify(
        all(
            text in process.stderr
            for text in ("LibraryNotFoundError", str(missing), "_lib", "target/release")
        ),
    )
