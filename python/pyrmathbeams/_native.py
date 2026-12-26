# Copyright (c) 2026 Kevin J. Rice
"""C header mirrors and explicitly typed native exports."""

import ctypes as c
import os
import sys
from pathlib import Path
from typing import Any


class LibraryNotFoundError(OSError):
    """The requested shared library could not be loaded."""


def record(name: str, fields: list) -> type[c.Structure]:
    """Build one ABI record with native alignment."""
    return type(name, (c.Structure,), {"_fields_": fields})


class Detail(c.Structure):
    """The C error detail record."""

    _fields_ = [
        ("code", c.c_int32),
        ("set", c.c_uint32),
        *((n, c.c_uint64) for n in ("expected", "found", "index")),
        *((n, c.c_double) for n in ("expected_value", "found_value")),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    ]


FIELDS = {
    "Reactions": "force_a force_b moment_a moment_b",
    "Response": "shear moment slope deflection",
    "Extremes": "moment_value moment_x deflection_value deflection_x",
    "MovingMoment": "value section front",
    "SpanLoad": "length w p a",
    "SpanEnds": "moment_left moment_right shear_left shear_right",
    "SpanSolution": "force_a force_b moment_a moment_b deflection_a slope_a deflection_b slope_b",
}
TYPES: dict[str, Any] = {}
PROTOTYPES: dict[str, tuple[Any, list[Any]]] = {}  # name: (result type, argument types)
for suffix, scalar in (("", c.c_double), ("_f32", c.c_float)):
    types = {
        name: record(name + suffix, [(f, scalar) for f in fields.split()])
        for name, fields in FIELDS.items()
    }
    types["Beam"] = record("Beam" + suffix, [("kind", c.c_uint32), ("args", scalar * 4)])
    types["Load"] = record("Load" + suffix, [("kind", c.c_uint32), ("args", scalar * 4)])
    types["LoadedBeam"] = record(
        "LoadedBeam" + suffix,
        [
            ("length", scalar),
            ("supports", c.c_uint32),
            ("loads", c.POINTER(types["Load"])),
            ("count", c.c_size_t),
        ],
    )
    types["StiffnessSpan"] = record(
        "StiffnessSpan" + suffix,
        [
            *((n, scalar) for n in ("length", "e", "i")),
            ("loads", c.POINTER(types["Load"])),
            ("count", c.c_size_t),
        ],
    )
    TYPES[suffix] = types
    pointer, count = c.POINTER(scalar), c.c_size_t
    kinds = {
        "f": scalar,
        "p": pointer,
        "n": count,
        "b": c.POINTER(types["Beam"]),
        "l": c.POINTER(types["LoadedBeam"]),
        "s": c.POINTER(types["SpanLoad"]),
        "t": c.POINTER(types["StiffnessSpan"]),
        "u": c.POINTER(c.c_uint32),
    }
    # Export order follows engine_exports!, then pairs!, in capi/src/lib.rs.
    table = """loaded_reactions l Reactions
loaded_at lfff Response
loaded_extremes lff Extremes
influence_reaction_a ff f
influence_reaction_b ff f
influence_shear fff f
influence_moment fff f
influence_deflection fffff f
influence_slope fffff f
moving_max_moment_at ffpnpn MovingMoment
moving_max_moment fpnpn MovingMoment
continuous_span_ends sn SpanEnds
continuous_at snnfff Response
continuous_extremes snff Extremes
stiffness_solve tnun SpanSolution
stiffness_at tnunnf Response
reactions b Reactions
at bfff Response
extremes bff Extremes
search_extremes bffpn Extremes"""
    for row in table.splitlines():
        name, args, output = row.split()
        result = scalar if output == "f" else types[output]
        PROTOTYPES[name + suffix] = (
            c.c_int32,
            [*(kinds[a] for a in args), c.POINTER(result), c.POINTER(Detail)],
        )
BEAM_CHECK = record(
    "BeamCheck",
    [
        ("force_a", c.c_double),
        ("force_b", c.c_double),
        ("moment_a", c.c_double),
        ("moment_b", c.c_double),
        ("largest_shear", c.c_double),
        ("moment_value", c.c_double),
        ("moment_x", c.c_double),
        ("deflection_value", c.c_double),
        ("deflection_x", c.c_double),
        ("stress", c.c_double),
        ("span_ratio", c.c_double),
        ("has_span_ratio", c.c_int32),
    ],
)
PROTOTYPES["beam_check"] = (
    c.c_int32,
    [c.c_double, c.c_int32, *(c.c_double,) * 5, c.POINTER(BEAM_CHECK), c.POINTER(Detail)],
)
PROTOTYPES.update(
    {
        name: (c.c_char_p, [kind])
        for name, kind in (
            ("status_name", c.c_int32),
            ("error_kind_name", c.c_int32),
            ("kind_name", c.c_uint32),
        )
    },
)
PROTOTYPES.update({"error_kind": (c.c_int32, [c.c_int32]), "version": (c.c_char_p, [])})


def load() -> c.CDLL:
    """Load the override, the wheel library or the repository library, reporting all three."""
    filename = {"darwin": "libricemath_beams_capi.dylib", "win32": "ricemath_beams_capi.dll"}.get(
        sys.platform,
        "libricemath_beams_capi.so",
    )
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    override = os.environ.get("RICEMATH_BEAMS_LIB")
    if override:
        candidates = [Path(override).resolve()]
    else:
        candidates = [path for path in (bundled, default) if path.is_file()] or [default]
    errors = []
    for path in candidates:
        try:
            library = c.CDLL(str(path))
            break
        except OSError as error:
            errors.append(f"{path}: {error}")
    else:
        message = (
            f"RICEMATH_BEAMS_LIB={override!r}; wheel library: {bundled}; "
            f"repository library: {default}; " + "; ".join(errors)
        )
        raise LibraryNotFoundError(message)
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_beams_" + name)
        for attribute, value in (("restype", result), ("argtypes", arguments)):
            setattr(function, attribute, value)
    return library


LIB = load()
