# Copyright (c) 2026 Kevin J. Rice
"""Given the whole check of a beam, when Python calls it, then it matches the worked examples."""

import ctypes as c
import dataclasses
import math
import struct

import pyrmathbeams as beams
import pytest
from pyrmathbeams._native import BEAM_CHECK, LIB, Detail

SIMPLE = {"length": 6.0, "case": beams.BeamCase.SIMPLE_UNIFORM, "load": 10000.0}
SIMPLE |= {"e": 210e9, "i": 8.356e-5, "extreme_fibre": 0.15}


def bits(x: float) -> str:
    """Return the bytes of a double as hex."""
    return struct.pack(">d", x).hex()


def test_simple_span_uniform_load() -> None:
    """Given the simple span example, when called, then each field agrees within 1e-9."""
    r = beams.beam_check(**SIMPLE)
    want = {"largest_shear": 30000.0, "moment": 45000.0, "moment_x": 3.0}
    want |= {"deflection": -0.00961669971962, "stress": 80780277.6448, "span_ratio": 623.914666667}
    for name, value in want.items():
        assert getattr(r, name) == pytest.approx(value, rel=1e-9)
    assert r.reactions.force_a == pytest.approx(30000.0, rel=1e-9)
    assert r.reactions.force_b == pytest.approx(30000.0, rel=1e-9)


def test_cantilever_point_load() -> None:
    """Given the cantilever example, when called, then each field agrees within 1e-9."""
    i = 0.1 * 0.2**3 / 12
    r = beams.beam_check(
        length=2.0,
        case=beams.BeamCase.CANTILEVER_POINT,
        a=2.0,
        load=5000.0,
        e=11e9,
        i=i,
        extreme_fibre=0.1,
    )
    assert r.reactions.moment_a == pytest.approx(-10000.0, rel=1e-9)
    assert r.moment == pytest.approx(-10000.0, rel=1e-9)
    assert r.moment_x == 0.0
    assert r.deflection == pytest.approx(-0.0181818181818, rel=1e-9)
    assert r.deflection_x == pytest.approx(2.0, rel=1e-9)
    assert r.stress == pytest.approx(15000000.0, rel=1e-9)
    assert r.span_ratio == pytest.approx(110.0, rel=1e-9)


def test_bits_are_those_of_the_c_function() -> None:
    """Given the C record, when Python calls, then every field has the same bits (C equals Rust)."""
    out, detail = BEAM_CHECK(), Detail()
    args = (6.0, 1, 0.0, 10000.0, 210e9, 8.356e-5, 0.15)
    assert LIB.rm_beams_beam_check(*args, c.byref(out), c.byref(detail)) == 0
    r = beams.beam_check(**SIMPLE)
    assert bits(r.stress) == bits(out.stress)
    assert bits(r.deflection) == bits(out.deflection_value)
    assert r.span_ratio is not None
    assert bits(r.span_ratio) == bits(out.span_ratio)
    assert bits(r.reactions.force_a) == bits(out.force_a)


def test_absent_span_ratio_is_none_and_record_is_frozen() -> None:
    """Given no load, when called, then span_ratio is None and the record cannot change."""
    r = beams.beam_check(**(SIMPLE | {"load": 0.0}))
    assert r.span_ratio is None
    with pytest.raises(dataclasses.FrozenInstanceError):
        r.stress = 1.0  # type: ignore[misc]


@pytest.mark.parametrize(
    ("field", "value", "name"),
    [
        ("length", math.nan, "length"),
        ("load", math.inf, "load"),
        ("e", 0.0, "e"),
        ("i", -1.0, "i"),
        ("extreme_fibre", 0.0, "extreme_fibre"),
        ("case", 99, "case"),
    ],
)
def test_invalid_input_names_the_argument(field: str, value: float, name: str) -> None:
    """Given an invalid input, when called, then InvalidInputError names the argument."""
    with pytest.raises(beams.InvalidInputError) as caught:
        beams.beam_check(**(SIMPLE | {field: value}))
    assert caught.value.name == name


def test_case_constants_match_the_c_values() -> None:
    """Given the eight cases, when listed, then each has the C constant value 0 to 7."""
    names = [
        beams.BeamCase.SIMPLE_POINT,
        beams.BeamCase.SIMPLE_UNIFORM,
        beams.BeamCase.CANTILEVER_POINT,
        beams.BeamCase.CANTILEVER_UNIFORM,
        beams.BeamCase.FIXED_POINT,
        beams.BeamCase.FIXED_UNIFORM,
        beams.BeamCase.PROPPED_POINT,
        beams.BeamCase.PROPPED_UNIFORM,
    ]
    assert [int(n) for n in names] == list(range(8))
