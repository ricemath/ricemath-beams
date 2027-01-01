# Copyright (c) 2026 Kevin J. Rice
"""Given the number-form catalogue, prove dispatch, coverage and conversion boundaries."""

import csv
import inspect
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathbeams as beams
import pytest

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
    ROWS = list(csv.DictReader(stream, delimiter="\t"))
SCALARS = [r for r in ROWS if r["module"] == "influence"]


@pytest.mark.parametrize("row", SCALARS, ids=lambda r: r["function"])
def test_catalogue_examples(row: dict[str, str]) -> None:
    """Given each scalar example, when every form runs, then it preserves native bits."""
    name = row["function"]
    args = [float(x.strip().removesuffix("_f64")) for x in row["example"].split(",")]
    plain = getattr(beams, name)
    expected = plain(*args)
    for form, convert in (("ratio", Fraction), ("i64", int)):
        call = getattr(beams, name + "_" + form)
        assert struct.pack("d", call(*map(convert, args))) == struct.pack("d", expected)
        assert plain(*map(convert, args)) == expected
        assert list(inspect.signature(call).parameters) == list(inspect.signature(plain).parameters)
    np = pytest.importorskip("numpy")
    assert plain(*map(np.float32, args)) == getattr(beams, name + "_f32")(*args)


@pytest.mark.parametrize("row", SCALARS, ids=lambda r: r["function"])
def test_rounded_integer_boundary(row: dict[str, str]) -> None:
    """Given 2^53+1, when rounded forms receive it, then conversion is refused."""
    name = row["function"]
    args = [int(float(x.strip().removesuffix("_f64"))) for x in row["example"].split(",")]
    for suffix in ("", "_ratio", "_i64"):
        for big in (2**53 + 1, -(2**53 + 1), 2**100):
            with pytest.raises((ValueError, OverflowError)):
                getattr(beams, name + suffix)(big, *args[1:])
    with pytest.raises((ValueError, OverflowError)):
        getattr(beams, name)(2**53 + 1, *map(float, args[1:]))


def test_fraction_and_bool_boundaries() -> None:
    """Given rational and bool inputs, when called, then rounding is explicit and bool fails."""
    assert beams.influence_reaction_a(Fraction(3, 2), Fraction(1, 2)) == 2 / 3
    assert isinstance(beams.influence_reaction_a(4, 2), float)
    with pytest.raises(ZeroDivisionError):
        beams.influence_reaction_a(Fraction(1, 0), 0)
    for suffix in ("", "_f32", "_ratio", "_i64"):
        with pytest.raises(TypeError):
            getattr(beams, "influence_reaction_a" + suffix)(*[True, 0])


def test_f32_range_and_mixed_inputs() -> None:
    """Given f32 inputs, when dispatched, then native f32 is used and overflow fails."""
    np = pytest.importorskip("numpy")
    with pytest.raises((ValueError, OverflowError)):
        beams.influence_reaction_a_f32(2**128, 0.0)
    with pytest.raises(beams.InvalidInputError):
        beams.influence_reaction_a(np.float32("inf"), np.float32(0))
    with pytest.raises(TypeError):
        beams.influence_reaction_a(np.float32(4), 2.0)


@pytest.mark.needs_os
def test_no_numpy_import() -> None:
    """Given a fresh interpreter, when the package runs, then numpy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys, pyrmathbeams as b; b.influence_reaction_a(4, 2); "
                "assert 'numpy' not in sys.modules"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_catalogue_coverage() -> None:
    """Given every catalogue form, when audited, then it is bound or has a page reason."""
    page = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for row in ROWS:
        name = row["function"]
        for form, suffix in (
            ("f64", ""),
            ("f32", "_f32"),
            ("ratio", "_ratio"),
            ("integer", "_i64"),
        ):
            if row[form] == "-":
                continue
            if name in {r["function"] for r in SCALARS}:
                assert callable(getattr(beams, name + suffix, None)), (name, form)
            elif not callable(getattr(beams, name + suffix, None)):
                assert re.search(r"^\| `" + name + r"` \|[^\n]+\|[^\n]+\|$", page, re.MULTILINE), (
                    name,
                    form,
                )
