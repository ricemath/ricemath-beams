#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the native replay lines, when the package runs each call, then bits and errors match."""

import ctypes as c
import os
import struct
from pathlib import Path
from typing import Any

import pytest
import ricemath_beams as beams
from ricemath_beams import _native as native
from ricemath_beams._errors import check

VARIABLE = "RICEMATH_BEAMS_RESULTS"
BEAM_NAMES = [
    *("simple_point", "simple_uniform", "simple_partial_uniform"),
    *("simple_triangular", "simple_couple", "simple_end_moments"),
    *("cantilever_point", "cantilever_uniform", "cantilever_end_couple"),
    *("cantilever_partial_uniform", "cantilever_triangular"),
    *("fixed_point", "fixed_uniform", "propped_point", "propped_uniform"),
    *("overhang_point", "overhang_uniform"),
]
# Function name of the file -> (kind of adapter, parameter). The parameter is the beam type index,
# or for moving loads the count of leading values; the integer arguments sit at that position.
TABLE: dict[str, tuple[str, int]] = {
    **{name: ("beam", k) for k, name in enumerate(BEAM_NAMES)},
    "loaded_beam": ("loaded", 0),
    "loaded_beam_supports": ("loaded", 1),
    "influence_reaction_a": ("influence", 0),
    "influence_reaction_b": ("influence", 0),
    "influence_shear": ("influence", 0),
    "influence_moment": ("influence", 0),
    "moving_max_moment_at": ("moving", 2),
    "moving_max_moment": ("moving", 1),
    "continuous_span_ends": ("span_ends", 0),
    "continuous_at": ("span_at", 0),
}
FIELD_COUNT = 9
EXTRA = {"new": 0, "reactions": 0, "at": 3, "extremes": 2}


def to_hex(values: list[float]) -> str:
    """Return the bit patterns of the values, in the file format."""
    return ",".join(struct.pack(">d", v).hex() for v in values) or "-"


def from_hex(text: str) -> list[float]:
    """Return the doubles of a field of bit patterns."""
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]
    )


def read_lines() -> tuple[list[list[str]], int | None]:
    """Return the split `R` lines and the count of the `END` line; fail when unset."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"environment variable {VARIABLE} is not set: run the pytest step of the gate")
    rows, end = [], None
    for line in Path(value).read_text().splitlines():
        if line.startswith("END "):
            end = int(line[4:])
        elif line:
            fields = line.split("\t")
            if len(fields) != FIELD_COUNT or fields[0] != "R":
                pytest.fail(f"bad replay line: {line!r}")
            rows.append(fields[1:])
    return rows, end


def flat(result: object) -> list[float]:
    """Return the result values of a package call in the order of the file."""
    if isinstance(result, float):
        return [result]
    if isinstance(result, list):
        return result
    if isinstance(result, tuple):
        return [v for item in result for v in flat(item)]
    return list(vars(result).values())


def call(row: list[str]) -> object:
    """Call the package (or its C layer, for beam types) for one decoded line."""
    precision, function, what, _, args = row[:5]
    a = from_hex(args)
    kind, param = TABLE[function]
    suffix = "_f32" if precision == "f32" else ""
    target: Any = getattr(beams, function + suffix, None)
    if kind == "influence":
        return target(*a)
    if kind == "moving":
        n, ns = int(a[param]), int(a[param + 1])
        tail = a[param + 2 :]
        return target(*a[:param], tail[:n], tail[n : n + ns])
    if kind in ("span_ends", "span_at"):
        n = int(a[0])
        spans = [tuple(a[1 + 4 * k : 5 + 4 * k]) for k in range(n)]
        return (
            target(spans)
            if kind == "span_ends"
            else target(spans, int(a[4 * n + 1]), *a[4 * n + 2 :])
        )
    types = native.TYPES[suffix]
    scalar = c.c_float if suffix else c.c_double
    if kind == "beam":
        count = len(a) - EXTRA[what]
        padded = [*a[:count], 0.0, 0.0, 0.0, 0.0][:4]
        beam, rest, prefix = types["Beam"](param, (scalar * 4)(*padded)), a[count:], ""
    else:
        a = a.copy()
        code = int(a.pop(0)) if param else 0
        count = int(a[1])
        raw = (types["Load"] * count)()
        for k in range(count):
            raw[k] = types["Load"](int(a[2 + 5 * k]), (scalar * 4)(*a[3 + 5 * k : 7 + 5 * k]))
        beam, rest, prefix = (
            types["LoadedBeam"](a[0], code, raw, count),
            a[2 + 5 * count :],
            "loaded_",
        )
    output = {"new": "Reactions", "reactions": "Reactions", "at": "Response"}.get(what, "Extremes")
    result, detail = types[output](), native.Detail()
    export = getattr(
        native.LIB,
        f"rm_beams_{prefix}{'reactions' if what == 'new' else what}{suffix}",
    )
    # Beam types and loaded beams have no public Python name: their C export is called directly.
    check(export(c.byref(beam), *rest, c.byref(result), c.byref(detail)), detail)
    return [] if what == "new" else [getattr(result, f) for f in native.FIELDS[output].split()]


def expected_status(row: list[str]) -> int:
    """Add the C argument position to the fixture's core status, preserving its field name."""
    _, function, what, _, _, status, _, field = row
    code = int(status)
    if field == "-":
        return code
    kind = TABLE[function][0]
    if kind in ("beam", "loaded"):
        tail = {"new": (), "reactions": (), "at": ("x", "e", "i"), "extremes": ("e", "i")}
        arguments = ("beam", *tail[what], "out")
    elif kind == "influence":
        middle = ("section",) if function in ("influence_shear", "influence_moment") else ()
        arguments = ("span", *middle, "load_x", "out")
    elif kind == "moving":
        middle = ("section",) if function.endswith("_at") else ()
        arguments = ("span", *middle, "axles", "axle_count", "spacings", "spacing_count", "out")
    else:
        tail = ("span", "x", "e", "i") if kind == "span_at" else ()
        arguments = ("spans", "n", *tail, "out")
    if field in arguments:
        return code + 256 * (arguments.index(field) + 1)
    return code + 256 if "beam" in arguments else code


def difference(row: list[str]) -> str | None:
    """Replay one line; return the text of a difference from the native result, or None."""
    precision, function, what, case, _, status, results, detail = row[:8]
    at = f"{precision} {function} {what} case {case}"
    try:
        got = (0, to_hex(flat(call(row))), "-")
    except beams.BeamsError as error:
        got = (error.status, "-", error.name or "-")
    want = (
        expected_status(row),
        results if status == "0" else "-",
        detail if status != "0" else "-",
    )
    return None if got == want else f"{at}: package {got}, native {want}"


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
    missing = sorted({r[1] for r in rows} - TABLE.keys())
    if missing or end != len(rows):
        pytest.fail(f"no table entry: {missing}; {len(rows)} R lines, END line says {end}")
