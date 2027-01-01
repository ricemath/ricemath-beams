# Copyright (c) 2026 Kevin J. Rice
"""Given the number-form catalogue, prove dispatch, coverage and conversion boundaries."""

import ast
import csv
import inspect
import re
import struct
import subprocess
import sys
from fractions import Fraction
from operator import itemgetter
from pathlib import Path

import pyrmathbeams as beams
import pytest
from pyrmathbeams._numbers import structured_wrapper, wrapper

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
    ROWS = list(csv.DictReader(stream, delimiter="\t"))
SCALARS = [r for r in ROWS if r["module"] == "influence"]


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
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


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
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


@pytest.mark.parametrize(
    "row", [r for r in ROWS if r["module"] == "moving"], ids=itemgetter("function")
)
def test_moving_catalogue_example(row: dict[str, str]) -> None:
    """Given each moving-load example, when scalar leaves are f32, then native bits agree."""
    np = pytest.importorskip("numpy")
    args = ast.literal_eval(row["example"].replace("&[", "["))
    name = row["function"]
    call = getattr(beams, name)
    singles = [
        np.array(v, dtype=np.float32) if isinstance(v, list) else np.float32(v) for v in args
    ]
    assert call(*singles) == getattr(beams, name + "_f32")(*args)
    integer_args = [list(map(int, v)) if isinstance(v, list) else int(v) for v in args]
    assert call(*integer_args) == call(*args)
    # A one-shot axle iterator is part of the existing ctypes input contract.
    iterators = [iter(v) if isinstance(v, list) else v for v in args]
    assert call(*iterators) == call(*args)
    with pytest.raises(TypeError):
        call(Fraction(args[0]), *args[1:])
    with pytest.raises((ValueError, OverflowError)):
        call(2**53 + 1, *args[1:])


def test_beam_check_catalogue_example() -> None:
    """Given the beam-check example, when all real inputs are f32, then native results agree."""
    np = pytest.importorskip("numpy")
    row = next(r for r in ROWS if r["function"] == "beam_check")
    values = [
        float(v)
        for v in re.findall(
            r"[0-9]+(?:\.[0-9]+)?(?:e[+-]?[0-9]+)?", row["example"].replace("_f64", "")
        )
    ]
    length, load, e, i, fibre = values
    args = (length, beams.BeamCase.SIMPLE_UNIFORM, e, i, fibre)
    singles = (np.float32(length), args[1], *map(np.float32, args[2:]))
    assert beams.beam_check(*singles, w=np.float32(load)) == beams.beam_check_f32(*args, w=load)
    with pytest.raises(TypeError):
        getattr(beams, row["function"])(*args, w=Fraction(load))


def test_coverage_detects_removed_form(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a removed scalar ratio wrapper, when audited, then coverage fails."""
    monkeypatch.delattr(beams, SCALARS[0]["function"] + "_ratio")
    with pytest.raises(AssertionError):
        test_catalogue_coverage()


@pytest.mark.needs_os
def test_generated_files_are_current() -> None:
    """Given the catalogue and header, when regenerated in check mode, then outputs agree."""
    result = subprocess.run(
        [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("structured", [False, True])
@pytest.mark.parametrize("single", [False, True])
def test_dispatch_wrapper_preserves_backend_identity(*, structured: bool, single: bool) -> None:
    """Given a numeric dispatcher, when unwrapped, then its selected backend is exposed."""

    def plain(span: float, load_x: float) -> float:
        return (span - load_x) / span

    def native_single(span: float, load_x: float) -> float:
        return (span + load_x) / span

    if structured:
        call = structured_wrapper(plain, native_single, force_single=single)
    else:
        call = wrapper(plain, native_single, "influence_reaction_a", "f32" if single else "")
    assert inspect.unwrap(call) is (native_single if single else plain)
    assert inspect.signature(call) == inspect.signature(plain)
