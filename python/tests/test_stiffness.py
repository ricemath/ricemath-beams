# Copyright (c) 2026 Kevin J. Rice
"""Given the general stiffness method, when Python calls it, then the bits are those of Rust."""

import json
import struct
import subprocess
from pathlib import Path

import pyrmathbeams as beams
import pytest

ROOT = Path(__file__).resolve().parents[2]
# The inputs of wasm/examples/stiffness_results.rs.
LOADS = ((beams.LoadKind.POINT, 1.3, 7.1),)
SPANS = [beams.StiffnessSpan(length, 2.1, 3.0, LOADS) for length in (4.0, 5.3)]
NODES = [beams.NodeSupport.FIXED, beams.NodeSupport.PINNED, beams.NodeSupport.FREE]


def test_results_are_the_rust_bits() -> None:
    """Given the Rust results, when Python calls both functions, then every bit is equal."""
    done = subprocess.run(
        [
            "cargo",
            "run",
            "--offline",
            "--locked",
            "-q",
            "-p",
            "ricemath-beams-wasm",
            "--example",
            "stiffness_results",
        ],
        cwd=ROOT,
        capture_output=True,
        check=True,
        timeout=55,
    )
    native = json.loads(done.stdout)
    for name, suffix in (("f64", ""), ("f32", "_f32")):
        solutions = getattr(beams, "stiffness_solve" + suffix)(SPANS, NODES)
        response = getattr(beams, "stiffness_at" + suffix)(SPANS, NODES, 1, 2.0)
        values = [v for record in (*solutions, response) for v in vars(record).values()]
        got = [struct.pack(">d", v).hex() for v in values]
        if got != native[name]:
            pytest.fail(f"{name}: {got} != {native[name]}")


def test_rejected_inputs_raise() -> None:
    """Given bad node lists, when solved, then the documented error classes are raised."""
    with pytest.raises(beams.LengthMismatchError):
        beams.stiffness_solve(SPANS, NODES[:2])
    with pytest.raises(beams.InvalidInputError):
        beams.stiffness_solve(SPANS, [beams.NodeSupport.FREE] * 3)
    with pytest.raises(beams.InvalidInputError):
        beams.stiffness_at(SPANS, NODES, 2, 1.0)
