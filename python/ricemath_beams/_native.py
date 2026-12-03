# Copyright (c) 2026 Kevin J. Rice
"""C header mirrors and explicitly typed native exports."""

import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The requested shared library could not be loaded."""


def record(name: str, fields: list) -> type[c.Structure]:
    """Build one ABI record with native alignment."""
    return type(name, (c.Structure,), {"_fields_": fields})


Detail = record(
    "Detail",
    [
        ("code", c.c_int32),
        ("set", c.c_uint32),
        *((n, c.c_uint64) for n in ("expected", "found", "index")),
        *((n, c.c_double) for n in ("expected_value", "found_value")),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    ],
)
FIELDS = {
    "Reactions": "force_a force_b moment_a moment_b",
    "Response": "shear moment slope deflection",
    "Extremes": "moment_value moment_x deflection_value deflection_x",
    "MovingMoment": "value section front",
    "SpanLoad": "length w p a",
    "SpanEnds": "moment_left moment_right shear_left shear_right",
}
TYPES, PROTOTYPES = {}, {}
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
    TYPES[suffix] = types
    pointer, count = c.POINTER(scalar), c.c_size_t
    for name, args, output in (
        ("loaded_reactions", [c.POINTER(types["LoadedBeam"])], types["Reactions"]),
        ("loaded_at", [c.POINTER(types["LoadedBeam"]), scalar, scalar, scalar], types["Response"]),
        ("loaded_extremes", [c.POINTER(types["LoadedBeam"]), scalar, scalar], types["Extremes"]),
        ("influence_reaction_a", [scalar, scalar], scalar),
        ("influence_reaction_b", [scalar, scalar], scalar),
        ("influence_shear", [scalar, scalar, scalar], scalar),
        ("influence_moment", [scalar, scalar, scalar], scalar),
        (
            "moving_max_moment_at",
            [scalar, scalar, pointer, count, pointer, count],
            types["MovingMoment"],
        ),
        ("moving_max_moment", [scalar, pointer, count, pointer, count], types["MovingMoment"]),
        ("continuous_span_ends", [c.POINTER(types["SpanLoad"]), count], types["SpanEnds"]),
        (
            "continuous_at",
            [c.POINTER(types["SpanLoad"]), count, count, scalar, scalar, scalar],
            types["Response"],
        ),
        ("reactions", [c.POINTER(types["Beam"])], types["Reactions"]),
        ("at", [c.POINTER(types["Beam"]), scalar, scalar, scalar], types["Response"]),
        ("extremes", [c.POINTER(types["Beam"]), scalar, scalar], types["Extremes"]),
        (
            "search_extremes",
            [c.POINTER(types["Beam"]), scalar, scalar, pointer, count],
            types["Extremes"],
        ),
    ):
        PROTOTYPES[name + suffix] = (c.c_int32, [*args, c.POINTER(output), c.POINTER(Detail)])
PROTOTYPES.update(
    {
        "status_name": (c.c_char_p, [c.c_int32]),
        "error_kind": (c.c_int32, [c.c_int32]),
        "error_kind_name": (c.c_char_p, [c.c_int32]),
        "kind_name": (c.c_char_p, [c.c_uint32]),
        "version": (c.c_char_p, []),
    },
)


def load() -> c.CDLL:
    """Load the override or repository release library, reporting both locations."""
    filename = {"darwin": "libricemath_beams_capi.dylib", "win32": "ricemath_beams_capi.dll"}.get(
        sys.platform,
        "libricemath_beams_capi.so",
    )
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_BEAMS_LIB")
    try:
        library = c.CDLL(str(Path(override).resolve() if override else default))
    except OSError as error:
        message = f"RICEMATH_BEAMS_LIB={override!r}; repository library: {default}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_beams_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
