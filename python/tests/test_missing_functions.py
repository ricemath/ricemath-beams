# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/data, when Python calls the C functions, then values agree."""

import sys
from pathlib import Path

import pyrmathbeams as beams
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests/data"
EPS = {"": sys.float_info.epsilon, "_f32": 2.0**-23}


def rows(name: str, suffix: str) -> list[list[str]]:
    """Read the data rows of one reference file."""
    path = DATA / (name + ("_f32" if suffix else "") + ".tsv")
    lines = [x for x in path.read_text().splitlines() if x and not x.startswith("#")]
    return [x.split("\t") for x in lines[1:]]


def klass(o: str) -> type:
    """Map the error name of a reference row to the Python class."""
    return getattr(beams, o.split(":")[1] + "Error", beams.BeamsError)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["influence_deflection", "influence_slope"])
def test_influence_matches_reference(name: str, suffix: str) -> None:
    """Given the reference rows, when called, then the value is within k eps scale."""
    seen = 0
    for function, _, _, args, o, scale, k in rows("influence_deflection", suffix):
        if function != name:
            continue
        values = [float(v) for v in args.split(";")[0].split(",")]
        call = getattr(beams, name + suffix)
        if o.startswith("err:"):
            with pytest.raises(klass(o)):
                call(*values)
            continue
        assert abs(call(*values) - float(o)) <= float(k) * EPS[suffix] * float(scale) * 2
        seen += 1
    assert seen > 0


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_continuous_extremes_matches_reference(suffix: str) -> None:
    """Given the reference rows, when called, then every value is within k eps scale."""
    seen = 0
    for _, _, _, args, o, scale, k in rows("continuous_extremes", suffix):
        left, right = args.split(";")
        head = left.split(",")
        count = int(head[0])
        data = [float(v) for v in head[1:]]
        spans = [tuple(data[4 * j : 4 * j + 4]) for j in range(count)]
        e, i = (float(v) for v in right.split(","))
        call = getattr(beams, "continuous_extremes" + suffix)
        if o.startswith("err:"):
            with pytest.raises(klass(o)):
                call(spans, e, i)
            continue
        got = [v for r in call(spans, e, i) for v in vars(r).values()]
        want, size = o.split(","), scale.split(",")
        assert len(got) == len(want)
        for g, w, s in zip(got, want, size, strict=True):
            assert abs(g - float(w)) <= float(k) * EPS[suffix] * float(s) * 2
        seen += 1
    assert seen > 0


def test_influence_rejects_invalid_input() -> None:
    """Given a section beyond the span, when called, then InvalidInputError is raised."""
    with pytest.raises(beams.InvalidInputError):
        beams.influence_slope(4.0, 5.0, 2.0, 1.0, 1.0)
    with pytest.raises(beams.InvalidInputError):
        beams.continuous_extremes([], 1.0, 1.0)
