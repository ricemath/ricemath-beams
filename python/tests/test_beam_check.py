# Copyright (c) 2026 Kevin J. Rice
"""Given the worked examples, when beam_check is called, then Rust agrees and bad input fails."""

import json
import math
import shutil
import struct
import subprocess
from pathlib import Path

import pyrmathbeams as beams
import pytest

ROOT = Path(__file__).resolve().parents[2]
UNIFORM = {"length": 6.0, "e": 210e9, "i": 8.356e-5, "extreme_fibre": 0.15}
CANTILEVER = {"length": 2.0, "e": 11e9, "i": 0.1 * 0.2**3 / 12, "extreme_fibre": 0.1}


def run(suffix: str = "", **kw: object) -> beams.BeamCheck:
    """Call the uniform example with changes."""
    args = {"case": beams.BeamCase.SIMPLE_UNIFORM, "w": 10000.0, **UNIFORM, **kw}
    return getattr(beams, "beam_check" + suffix)(**args)


def cantilever(suffix: str = "") -> beams.BeamCheck:
    """Call the cantilever example."""
    args = {"case": beams.BeamCase.CANTILEVER_POINT, "a": 2.0, "p": 5000.0, **CANTILEVER}
    return getattr(beams, "beam_check" + suffix)(**args)


def near(got: float | None, want: float) -> None:
    """Relative tolerance 1e-9."""
    assert got is not None
    assert abs(got - want) <= 1e-9 * abs(want)


def test_uniform_example() -> None:
    """Given a simple span with 10000 N/m, when called, then each field is within 1e-9."""
    c = run()
    near(c.reactions.force_a, 30000.0)
    near(c.reactions.force_b, 30000.0)
    near(c.largest_shear, 30000.0)
    near(c.extremes.moment_value, 45000.0)
    near(c.extremes.moment_x, 3.0)
    near(c.extremes.deflection_value, -0.00961669971962)
    near(c.extremes.deflection_x, 3.0)
    near(c.stress, 80780277.6448)
    near(c.span_ratio, 623.914666667)


def test_cantilever_example() -> None:
    """Given a cantilever with an end force, when called, then each field is within 1e-9."""
    c = cantilever()
    near(c.reactions.force_a, 5000.0)
    near(c.reactions.moment_a, -10000.0)
    near(c.extremes.moment_value, -10000.0)
    assert c.extremes.moment_x == 0.0
    near(c.extremes.deflection_value, -0.0181818181818)
    near(c.extremes.deflection_x, 2.0)
    near(c.stress, 15000000.0)
    near(c.span_ratio, 110.0)


def flat(c: beams.BeamCheck) -> list[float]:
    """Return the eleven values in the order of the Rust example."""
    r, x = c.reactions, c.extremes
    first = [r.force_a, r.force_b, r.moment_a, r.moment_b, c.largest_shear]
    return [
        *first,
        x.moment_value,
        x.moment_x,
        x.deflection_value,
        x.deflection_x,
        c.stress,
        c.span_ratio,
    ]


def test_same_bits_as_rust() -> None:
    """Given each worked example, when called, then the numbers have the bits of the Rust result."""
    done = subprocess.run(
        [
            shutil.which("cargo") or "cargo",
            "run",
            "--offline",
            "--locked",
            "--quiet",
            "-p",
            "ricemath-beams-wasm",
            "--example",
            "beam_check_results",
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    native = json.loads(done.stdout)
    for suffix, key in (("", "f64"), ("_f32", "f32")):
        values = [*flat(run(suffix)), *flat(cantilever(suffix))]
        bits = [struct.pack(">d", v).hex() for v in values]  # type: ignore[arg-type]
        assert bits == native[key], key


def test_no_deflection_gives_none() -> None:
    """Given a load of 0, when called, then span_ratio is None."""
    assert run(w=0.0).span_ratio is None


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("bad", [math.nan, math.inf, -1.0, 0.0])
def test_bad_input_names_the_argument(suffix: str, bad: float) -> None:
    """Given an input outside its range, when called, then the error names the argument."""
    for name in ("length", "e", "i", "extreme_fibre"):
        with pytest.raises(beams.InvalidInputError) as caught:
            run(suffix, **{name: bad})
        assert caught.value.name == name
    with pytest.raises(beams.InvalidInputError) as caught:
        run(suffix, w=math.nan)
    assert caught.value.name == "w"


def test_point_load_errors_and_argument_shape() -> None:
    """Given a force outside the beam or the wrong load arguments, then the error is clear."""
    with pytest.raises(beams.InvalidInputError) as caught:
        beams.beam_check(2.0, beams.BeamCase.FIXED_POINT, 1.0, 1.0, 1.0, a=5.0, p=1.0)
    assert caught.value.name == "a"
    with pytest.raises(beams.InvalidInputError) as caught:
        beams.beam_check(2.0, beams.BeamCase.FIXED_POINT, 1.0, 1.0, 1.0, a=1.0, p=math.inf)
    assert caught.value.name == "p"
    with pytest.raises(TypeError):
        beams.beam_check(2.0, beams.BeamCase.FIXED_UNIFORM, 1.0, 1.0, 1.0, a=1.0, p=1.0)
    with pytest.raises(TypeError):
        beams.beam_check(2.0, beams.BeamCase.FIXED_POINT, 1.0, 1.0, 1.0, w=1.0)
    with pytest.raises(ValueError, match="9"):
        beams.beam_check(2.0, 9, 1.0, 1.0, 1.0, w=1.0)  # type: ignore[arg-type]


def test_record_is_frozen() -> None:
    """Given a result, when a field is set, then it fails."""
    with pytest.raises(AttributeError):
        run().stress = 0.0  # type: ignore[misc]
