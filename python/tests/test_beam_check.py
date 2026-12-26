# Copyright (c) 2026 Kevin J. Rice
"""Given the whole-beam check, when Python calls it, then it gives the numbers of the C library."""

import ctypes as c
import math
import struct

import pyrmathbeams as beams
import pytest
from pyrmathbeams._native import LIB, TYPES, Detail


def near(got: float, want: float) -> None:
    """Check the relative tolerance of 1e-9."""
    assert math.isclose(got, want, rel_tol=1e-9)


def test_simple_uniform_example() -> None:
    """Given a simple span with a uniform load, when called, then the record agrees."""
    r = beams.beam_check(
        length=6.0,
        case=beams.BeamCase.SIMPLE_UNIFORM,
        load=10000.0,
        e=210e9,
        i=8.356e-5,
        extreme_fibre=0.15,
    )
    near(r.force_a, 30000.0)
    near(r.force_b, 30000.0)
    near(r.largest_shear, 30000.0)
    near(r.moment_value, 45000.0)
    near(r.moment_x, 3.0)
    near(r.deflection_value, -0.00961669971962)
    near(r.deflection_x, 3.0)
    near(r.stress, 80780277.6448)
    assert r.span_ratio is not None
    near(r.span_ratio, 623.914666667)
    with pytest.raises(AttributeError):
        r.stress = 0.0  # type: ignore[misc]


def test_cantilever_point_example() -> None:
    """Given a cantilever with an end point load, when called, then the record agrees."""
    r = beams.beam_check(
        length=2.0,
        case=beams.BeamCase.CANTILEVER_POINT,
        a=2.0,
        load=5000.0,
        e=11e9,
        i=0.1 * 0.2**3 / 12,
        extreme_fibre=0.1,
    )
    near(r.force_a, 5000.0)
    near(r.moment_a, -10000.0)
    near(r.moment_value, -10000.0)
    assert r.moment_x == 0.0
    near(r.deflection_value, -0.0181818181818)
    near(r.deflection_x, 2.0)
    near(r.stress, 15000000.0)
    assert r.span_ratio is not None
    near(r.span_ratio, 110.0)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_same_bits_as_the_c_record(suffix: str) -> None:
    """Given the C export, when both are called, then every field has the same bits."""
    scalar = c.c_float if suffix else c.c_double
    code = "f" if suffix else "d"
    out, detail = TYPES[suffix]["BeamCheck"](), Detail()
    args = (6.0, 3, 0.0, 1500.0, 210e9, 8.356e-5, 0.15)
    status = getattr(LIB, "rm_beams_beam_check" + suffix)(*args, c.byref(out), c.byref(detail))
    assert status == 0
    got = getattr(beams, "beam_check" + suffix)(
        length=args[0], case=args[1], load=args[3], e=args[4], i=args[5], extreme_fibre=args[6]
    )
    for name, value in vars(got).items():
        assert struct.pack(code, value) == struct.pack(code, scalar(getattr(out, name)).value)


@pytest.mark.parametrize(
    ("name", "bad"),
    [
        ("length", math.nan),
        ("e", math.inf),
        ("i", -1.0),
        ("extreme_fibre", 0.0),
        ("load", math.nan),
    ],
)
def test_bad_input_names_the_argument(name: str, bad: float) -> None:
    """Given a bad input, when called, then the error names the argument."""
    kwargs = {
        "length": 6.0,
        "case": 1,
        "load": 1000.0,
        "e": 210e9,
        "i": 8.356e-5,
        "extreme_fibre": 0.15,
    }
    kwargs[name] = bad
    with pytest.raises(beams.InvalidInputError) as raised:
        beams.beam_check(**kwargs)
    assert raised.value.name == name


def test_unknown_case_is_refused() -> None:
    """Given a case number outside 0 to 7, when called, then the error names `case`."""
    with pytest.raises(beams.InvalidInputError) as raised:
        beams.beam_check(length=6.0, case=99, load=1.0, e=1.0, i=1.0, extreme_fibre=1.0)
    assert raised.value.name == "case"
