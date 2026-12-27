# Copyright (c) 2026 Kevin J. Rice
"""C header mirrors and explicitly typed native exports."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path
from typing import Any, cast


class LibraryNotFoundError(OSError):
    """The requested shared library could not be loaded."""


def record(name: str, fields: list[tuple[str, Any]]) -> type[c.Structure]:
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
    types["StiffnessSpan"] = record(
        "StiffnessSpan" + suffix,
        [
            *((n, scalar) for n in ("length", "e", "i")),
            ("loads", c.POINTER(types["Load"])),
            ("count", c.c_size_t),
        ],
    )
    check_fields = "force_a force_b moment_a moment_b largest_shear moment_value moment_x"
    check_fields += " deflection_value deflection_x stress span_ratio"
    types["BeamCheck"] = record(
        "BeamCheck" + suffix,
        [*((f, scalar) for f in check_fields.split()), ("has_span_ratio", c.c_int32)],
    )
    PROTOTYPES["beam_check" + suffix] = (
        c.c_int32,
        [scalar, c.c_int32, *(scalar,) * 5, c.POINTER(types["BeamCheck"]), c.POINTER(Detail)],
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
        PROTOTYPES[name + suffix] = cast(
            "tuple[Any, list[Any]]",
            (
                c.c_int32,
                [*(kinds[a] for a in args), c.POINTER(result), c.POINTER(Detail)],
            ),
        )
PROTOTYPES.update(
    {
        name: cast("tuple[Any, list[Any]]", (c.c_char_p, [kind]))
        for name, kind in (
            ("status_name", c.c_int32),
            ("error_kind_name", c.c_int32),
            ("kind_name", c.c_uint32),
        )
    },
)
PROTOTYPES.update(
    {
        "error_kind": (c.c_int32, [c.c_int32]),
        "version": cast("tuple[Any, list[Any]]", (c.c_char_p, [])),
    }
)


def compiled_module_file() -> Path | None:
    """Return the file of pyrmathbeams._native_pyo3 when that module has a file."""
    spec = importlib.util.find_spec("pyrmathbeams._native_pyo3")
    origin = None if spec is None else spec.origin
    if not origin:
        return None
    path = Path(origin)
    return path if path.is_file() else None


def load() -> c.CDLL:
    """Load the override, _lib/, the repository build, or the compiled module file."""
    filename = {"darwin": "libricemath_beams_capi.dylib", "win32": "ricemath_beams_capi.dll"}.get(
        sys.platform,
        "libricemath_beams_capi.so",
    )
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    compiled = compiled_module_file()
    override = os.environ.get("RICEMATH_BEAMS_LIB")
    if override:
        # A set variable is the only candidate: a missing file must not fall through.
        candidates = [Path(override).resolve()]
    else:
        ordered = [bundled, default]
        if compiled is not None:
            ordered.append(compiled)
        candidates = [path for path in ordered if path.is_file()] or [default]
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
            f"repository library: {default}; compiled module: {compiled}; " + "; ".join(errors)
        )
        raise LibraryNotFoundError(message)
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_beams_" + name)
        for attribute, value in (("restype", result), ("argtypes", arguments)):
            setattr(function, attribute, value)
    return library


LIB = load()
