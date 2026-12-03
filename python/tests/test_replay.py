#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the native replay lines, when the package runs each call, then bits and errors match."""

import ctypes as c
import os
import struct
from collections.abc import Callable
from pathlib import Path
from typing import Any, NamedTuple

import pytest
import ricemath_beams as beams
from ricemath_beams import _native as native
from ricemath_beams._errors import check

VARIABLE = "RICEMATH_BEAMS_RESULTS"
WHATS = ("new", "reactions", "at", "extremes", "value")
EXTRA = {"new": 0, "reactions": 0, "at": 3, "extremes": 2}
ROW_FIELDS = 9


class Row(NamedTuple):
    """One decoded `R` line."""

    precision: str
    function: str
    what: str
    case: str
    args: list[float]
    status: int
    results: str
    detail: str


def to_hex(values: list[float]) -> str:
    """Return the bit patterns of the values, in the file format."""
    return ",".join(struct.pack(">d", v).hex() for v in values) or "-"


def from_hex(text: str) -> list[float]:
    """Return the doubles of a field of bit patterns."""
    if text == "-":
        return []
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]


def results_path() -> Path:
    """Return the replay file; fail, never skip, when the variable is unset."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"environment variable {VARIABLE} is not set: run the pytest step of the gate")
    return Path(value)


def decode(line: str) -> Row:
    """Split an `R` line into its fields."""
    fields = line.split("\t")
    if len(fields) != ROW_FIELDS or fields[0] != "R":
        pytest.fail(f"bad replay line: {line!r}")
    _, precision, function, what, case, args, status, results, detail = fields
    return Row(precision, function, what, case, from_hex(args), int(status), results, detail)


def read_lines() -> tuple[list[Row], int | None]:
    """Return every decoded `R` line and the count of the `END` line."""
    rows, end = [], None
    for line in results_path().read_text().splitlines():
        if line.startswith("END "):
            end = int(line[4:])
        elif line:
            rows.append(decode(line))
    return rows, end


def whole(value: float) -> int:
    """Return an integer argument; the fixture holds whole numbers there."""
    if value != int(value):
        pytest.fail(f"integer argument {value!r} is not whole")
    return int(value)


def flat(result: object) -> list[float]:
    """Return the result values of a package call in the order of the file."""
    if isinstance(result, float):
        return [result]
    if isinstance(result, tuple):
        return [v for item in result for v in flat(item)]
    return list(vars(result).values())


def spans_of(numbers: list[float], count: int) -> list[tuple[float, ...]]:
    """Group the flat numbers of `count` spans."""
    return [tuple(numbers[4 * k : 4 * k + 4]) for k in range(count)]


def with_suffix(name: str, row: Row) -> Callable[..., Any]:
    """Return the package function, or its `_f32` twin."""
    return getattr(beams, name + ("_f32" if row.precision == "f32" else ""))


def influence(name: str) -> Callable[[Row], object]:
    """Build the adapter of an influence function."""
    return lambda row: with_suffix(name, row)(*row.args)


def moving(name: str, lead: int) -> Callable[[Row], object]:
    """Build the adapter of a moving load function: `lead` values, two counts, two lists."""

    def run(row: Row) -> object:
        a = row.args
        n, ns = whole(a[lead]), whole(a[lead + 1])
        tail = a[lead + 2 :]
        return with_suffix(name, row)(*a[:lead], tail[:n], tail[n : n + ns])

    return run


def span_ends(row: Row) -> object:
    """Adapter of `continuous_span_ends`."""
    return with_suffix("continuous_span_ends", row)(spans_of(row.args[1:], whole(row.args[0])))


def span_at(row: Row) -> object:
    """Adapter of `continuous_at`."""
    a, n = row.args, whole(row.args[0])
    span = whole(a[4 * n + 1])
    return with_suffix("continuous_at", row)(spans_of(a[1:], n), span, *a[4 * n + 2 :])


def native_call(row: Row, name: str, *args: object, output: str) -> object:
    """Call an export of the C layer of the package, which has no public name."""
    suffix = "_f32" if row.precision == "f32" else ""
    result = native.TYPES[suffix][output]()
    detail = native.Detail()
    function = getattr(native.LIB, "rm_beams_" + name + suffix)
    check(function(*args, c.byref(result), c.byref(detail)), detail)
    return result


def struct_values(result: object, output: str) -> list[float]:
    """Return the fields of a C record."""
    return [getattr(result, f) for f in native.FIELDS[output].split()]


def beam_type(index: int) -> Callable[[Row], object]:
    """Build the adapter of a beam type through the C export of the package layer."""

    def run(row: Row) -> object:
        scalar = c.c_float if row.precision == "f32" else c.c_double
        extra = EXTRA[row.what]
        count = len(row.args) - extra
        types = native.TYPES["_f32" if row.precision == "f32" else ""]
        padded = [*row.args[:count], 0.0, 0.0, 0.0, 0.0][:4]
        beam = c.byref(types["Beam"](index, (scalar * 4)(*padded)))
        rest = row.args[count:]
        if row.what == "extremes":
            out = native_call(row, "extremes", beam, *rest, output="Extremes")
            return struct_values(out, "Extremes")
        if row.what == "at":
            return struct_values(native_call(row, "at", beam, *rest, output="Response"), "Response")
        out = native_call(row, "reactions", beam, output="Reactions")
        return [] if row.what == "new" else struct_values(out, "Reactions")

    return run


def loaded(*, with_supports: bool) -> Callable[[Row], object]:
    """Build the adapter of a loaded beam: optional support code, length, count, loads, rest."""

    def run(row: Row) -> object:
        a = list(row.args)
        suffix = "_f32" if row.precision == "f32" else ""
        types = native.TYPES[suffix]
        scalar = c.c_float if suffix else c.c_double
        code = whole(a.pop(0)) if with_supports else 0
        length, count = a[0], whole(a[1])
        raw = (types["Load"] * count)()
        for k in range(count):
            at = 2 + 5 * k
            raw[k].kind = whole(a[at])
            raw[k].args = (scalar * 4)(*a[at + 1 : at + 5])
        rest = a[2 + 5 * count :]
        beam = c.byref(types["LoadedBeam"](length, code, raw, count))
        if row.what == "extremes":
            out = native_call(row, "loaded_extremes", beam, *rest, output="Extremes")
            return struct_values(out, "Extremes")
        if row.what == "at":
            out = native_call(row, "loaded_at", beam, *rest, output="Response")
            return struct_values(out, "Response")
        out = native_call(row, "loaded_reactions", beam, output="Reactions")
        return [] if row.what == "new" else struct_values(out, "Reactions")

    return run


# Function name of the file -> adapter and positions of its integer arguments (None: it varies
# with the number of loads or spans, and the adapter reads the counts itself).
TABLE: dict[str, tuple[Callable[[Row], object], tuple[int, ...] | None]] = {
    **{
        name: (beam_type(k), ())
        for k, name in enumerate(
            [
                *("simple_point", "simple_uniform", "simple_partial_uniform"),
                *("simple_triangular", "simple_couple", "simple_end_moments"),
                *("cantilever_point", "cantilever_uniform", "cantilever_end_couple"),
                *("cantilever_partial_uniform", "cantilever_triangular"),
                *("fixed_point", "fixed_uniform", "propped_point", "propped_uniform"),
                *("overhang_point", "overhang_uniform"),
            ],
        )
    },
    "loaded_beam": (loaded(with_supports=False), None),
    "loaded_beam_supports": (loaded(with_supports=True), None),
    "influence_reaction_a": (influence("influence_reaction_a"), ()),
    "influence_reaction_b": (influence("influence_reaction_b"), ()),
    "influence_shear": (influence("influence_shear"), ()),
    "influence_moment": (influence("influence_moment"), ()),
    "moving_max_moment_at": (moving("moving_max_moment_at", 2), (2, 3)),
    "moving_max_moment": (moving("moving_max_moment", 1), (1, 2)),
    "continuous_span_ends": (span_ends, (0,)),
    "continuous_at": (span_at, None),
}


def replay(row: Row) -> tuple[int, str, str]:
    """Run one line through the package; return status, result bits and detail name."""
    adapter = TABLE[row.function][0]
    try:
        result = adapter(row)
    except beams.BeamsError as error:
        return error.status, "-", error.name or "-"
    values = result if isinstance(result, list) else flat(result)
    return 0, to_hex(values), "-"


def difference(row: Row) -> str | None:
    """Compare one line with the package; return the text of a difference, or None."""
    status, results, detail = replay(row)
    at = f"{row.precision} {row.function} {row.what} case {row.case}"
    if status != row.status:
        return f"{at}: status {status}, native {row.status}"
    if status:
        return None if detail == row.detail else f"{at}: name {detail!r}, native {row.detail!r}"
    return None if results == row.results else f"{at}: results {results}, native {row.results}"


def test_fixture_rows_replay() -> None:
    """Given every R line, when called through the package, then status, bits and name are equal."""
    rows, _ = read_lines()
    differences = [d for d in map(difference, rows) if d]
    if differences:
        shown = "\n".join(differences[:10])
        pytest.fail(f"{len(differences)} of {len(rows)} lines differ; first ten:\n{shown}")


def test_every_function_covered() -> None:
    """Given the file, when read, then each function has a table entry and R count equals END."""
    rows, end = read_lines()
    missing = sorted({r.function for r in rows} - TABLE.keys())
    if missing:
        pytest.fail(f"functions of the file without a table entry: {missing}")
    if end != len(rows):
        pytest.fail(f"{len(rows)} R lines, END line says {end}")
