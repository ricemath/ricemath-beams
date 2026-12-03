#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust results, when Python calls C, then all bits and errors survive."""

import ast
import dataclasses
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_beams as beams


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
    values = [
        v
        for r in records
        for v in (dataclasses.astuple(r) if dataclasses.is_dataclass(r) else (r,))
    ]
    expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in result.split(",")]
    fmt = "<f" if precision == "f32" else "<d"
    verify([struct.pack(fmt, v) for v in values] == [struct.pack(fmt, v) for v in expected])


def test_package_contract() -> None:
    """Given exports, when inspected, then stubs, signatures and version match."""
    nodes = {
        n.name: n
        for n in ast.parse((ROOT / "python/ricemath_beams/__init__.pyi").read_text()).body
        if isinstance(n, (ast.ClassDef, ast.FunctionDef))
    }
    for name in beams.__all__:
        verify(name in nodes)
        value = getattr(beams, name)
        if inspect.isfunction(value):
            verify(
                list(inspect.signature(value).parameters) == [a.arg for a in nodes[name].args.args],
            )
    verify(f'version = "{beams.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the loader names both paths."""
    missing = tmp_path / "absent.so"
    process = subprocess.run(
        [sys.executable, "-c", "import ricemath_beams"],
        env={**os.environ, "RICEMATH_BEAMS_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    verify(process.returncode != 0)
    verify(
        all(
            text in process.stderr
            for text in ("LibraryNotFoundError", str(missing), "target/release")
        ),
    )
